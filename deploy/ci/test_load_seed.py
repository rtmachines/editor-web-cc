"""Check the load seed through fake connections and database answers."""

import contextlib
import importlib.util
import io
import json
import pathlib
import stat
import tempfile
import unittest
import urllib.parse
from unittest.mock import Mock, patch


def response(status=200, body="", headers=()):
    return Mock(status=status, read=Mock(return_value=body.encode()),
                getheaders=Mock(return_value=list(headers)))


def form(action, version=None, extra=""):
    fields = '<input name="csrf_token" value="seed-token">'
    if version is not None:
        fields += f'<input name="row_version" value="{version}">'
    return response(body=f'<form action="{action}">{fields}{extra}</form>')


def recipe_form():
    options = '<option value="">Select a machine</option>'
    options += '<option value="00000000-0000-4000-8000-000000000010">M10 Load machine</option>'
    options += '<option value="00000000-0000-4000-8000-000000000001">M&#49; Load machine</option>'
    for number in range(1, 7):
        options += (f'<option value="00000000-0000-4000-8000-{9000000 + number:012d}">'
                    f'M900000{number} Load machine</option>')
    return form("/recipes", extra=f'<select name="machine_id">{options}</select>')


class LoadSeedTests(unittest.TestCase):
    def setUp(self):
        path = pathlib.Path(__file__).with_name("load_seed.py")
        self.assertTrue(path.exists(), "load_seed.py does not exist")
        spec = importlib.util.spec_from_file_location("load_seed", path)
        self.seed = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.seed)
        self.state = pathlib.Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(patch("ssl.create_default_context"))
        self.sent = []
        self.additions = 0
        self.factory = Mock(side_effect=self.connection)
        self.client = self.seed.Client(self.state, connection_factory=self.factory)

    def connection(self, *args, **kwargs):
        connection = Mock()
        connection.request.side_effect = self.request
        connection.getresponse.side_effect = lambda: self.answer
        return connection

    def request(self, method, path, body, headers):
        fields = urllib.parse.parse_qs(body.decode()) if body else {}
        self.sent.append((method, path, fields, headers))
        if (method, path) == ("GET", "/recipes/new"):
            self.answer = recipe_form()
        elif (method, path) == ("GET", "/machines/M9000001/types/new"):
            self.answer = form("/machines/M9000001/types", extra=(
                '<input type="hidden" name="machine_id" value="00000000-0000-4000-8000-000009000001">'))
        elif method == "GET":
            action = path.split("?")[0].removesuffix("/new")
            self.answer = form(action, 1 if path.endswith("?unit=U1") else None)
        elif path.endswith("/parameters"):
            self.additions += 1
            self.answer = response(headers=[("HX-Trigger", json.dumps({"rowVersion": self.additions + 1}))])
        else:
            destination = {"/machines": "/machines/M9000001",
                           "/machines/M9000001/types": "/machines/M9000001/types/ST_Load",
                           "/recipes": "/recipes/LOAD-1/versions/1"}[path]
            self.answer = response(303, headers=[("Location", destination)])

    def run_seed(self):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            result = self.seed.seed(self.client, clock=Mock(side_effect=range(20)))
        return result, output.getvalue()

    def value_request(self, method, path, body, headers):
        fields = urllib.parse.parse_qs(body.decode()) if body else {}
        self.sent.append((method, path, fields, headers))
        if (method, path) == ("GET", "/login"):
            self.answer = response(body='<form action="/login">'
                                        '<input name="csrf_pre" value="pre-token"></form>')
        elif path == "/login":
            self.answer = response(303, headers=[("Location", "/recipes"),
                                    ("Set-Cookie", "__Host-recipe_session=seed-session")])
        elif (method, path) == ("GET", "/recipes/new"):
            self.answer = recipe_form()
        elif method == "GET":
            action = path.split("?")[0].removesuffix("/new")
            version = 10 + int(path.split("/")[2][-1]) if "?unit=U1" in path else None
            self.answer = form(action, version)
        elif path == "/machines":
            destination = f"/machines/{fields['code'][0]}"
            self.answer = response(303, headers=[("Location", destination)])
        elif path == "/recipes":
            destination = f"/recipes/{fields['reference_number'][0]}/versions/1"
            self.answer = response(303, headers=[("Location", destination)])
        else:
            number = int(path.split("/")[2][-1])
            key = f"00000000-0000-4000-8000-{number:012d}"
            trigger = json.dumps({"rowVersion": 11 + number})
            self.answer = response(body=f'<tr><td><a href="{path}/{key}" autofocus>BIG</a>'
                                        '</td></tr>', headers=[("HX-Trigger", trigger)])

    def run_value_seed(self):
        self.request = self.value_request
        (self.state / "new_password").write_text("seed-password\n", encoding="ascii")
        with patch.dict("os.environ", {"CI_STATE": str(self.state)}), \
                patch.object(self.seed, "Client", return_value=self.client), \
                patch("sys.argv", ["load_seed.py", "value"]), \
                contextlib.redirect_stdout(io.StringIO()), \
                contextlib.redirect_stderr(io.StringIO()) as errors:
            status = self.seed.cli()
        return status, errors.getvalue()

    def test_value_seed_sends_five_machine_recipe_and_ldt_parameter_requests(self):
        status, errors = self.run_value_seed()
        posts = [(path, fields, headers) for method, path, fields, headers in self.sent
                 if method == "POST"]
        self.assertEqual(len(posts), 16)
        self.assertEqual(posts[0][:2], ("/login", {"login": ["ci-admin"],
                         "password": ["seed-password"], "csrf_pre": ["pre-token"]}))
        for number in range(1, 6):
            machine = f"M900000{number + 1}"
            reference = f"LOAD-V{number}"
            start = 1 + (number - 1) * 3
            machine_post, recipe_post, parameter_post = posts[start:start + 3]
            self.assertEqual(machine_post[:2], ("/machines", {
                "code": [machine], "name": ["Load machine"], "plc_platform": ["CodesysIec"],
                "string_encoding": ["Latin1"], "main_unit_name": ["Line"],
                "csrf_token": ["seed-token"],
            }))
            self.assertEqual(recipe_post[:2], ("/recipes", {
                "machine_id": [f"00000000-0000-4000-8000-{9000001 + number:012d}"],
                "reference_number": [reference],
                "name": ["Load recipe"], "change_note": ["Seed the load draft"],
                "csrf_token": ["seed-token"],
            }))
            self.assertEqual(parameter_post[:2], (f"/recipes/{reference}/versions/1/parameters", {
                "unit_path": ["U1"], "tag": ["BIG"], "name_en": ["Big"],
                "description_en": ["Load seed parameter"], "type": ["LDT"], "value_type": ["LDT"],
                "ordinal": ["1"], "value": ["LDT#1970-01-01-00:00:00.000000001"],
                "csrf_token": ["seed-token"], "row_version": [str(10 + number)],
            }))
            self.assertEqual(parameter_post[2]["HX-Request"], "true")
            for _, _, headers in (machine_post, recipe_post, parameter_post):
                self.assertEqual(headers["Cookie"], "__Host-recipe_session=seed-session")
        self.assertEqual(status, 0, errors)

    def test_create_draft_sends_the_option_id_for_each_exact_machine_code(self):
        self.request = self.value_request
        for machine, machine_id in (
            ("M1", "00000000-0000-4000-8000-000000000001"),
            ("M10", "00000000-0000-4000-8000-000000000010"),
        ):
            with self.subTest(machine=machine):
                self.seed.create_draft(self.client, machine, machine, f"/recipes/{machine}/versions/1")
                method, path, fields, _ = self.sent[-1]
                self.assertEqual((method, path), ("POST", "/recipes"))
                self.assertEqual(fields.get("machine_id"), [machine_id])
                self.assertNotIn("machine_code", fields)

    def test_create_draft_stops_when_no_option_matches_the_exact_code(self):
        self.request = self.value_request
        with self.assertRaisesRegex(self.seed.HttpCheckError, "expected one machine option"):
            self.seed.create_draft(self.client, "M9", "LOAD-1", "/recipes/LOAD-1/versions/1")
        self.assertEqual([(method, path) for method, path, _, _ in self.sent],
                         [("GET", "/recipes/new")])

    def test_value_seed_writes_private_state_with_five_distinct_drafts(self):
        path = self.state / "load-value-state.json"
        path.touch()
        path.chmod(0o644)
        status, errors = self.run_value_seed()
        self.assertEqual(stat.S_IMODE(path.stat().st_mode), 0o600)
        self.assertEqual(json.loads(path.read_text(encoding="utf-8")), {
            "cookie": "__Host-recipe_session=seed-session", "csrf_token": "seed-token",
            "drafts": [
                {"reference": f"LOAD-V{number}", "machine": f"M900000{number + 1}",
                 "key": f"00000000-0000-4000-8000-{number:012d}",
                 "row_version": 11 + number, "unit_path": "U1", "ordinal": 1}
                for number in range(1, 6)
            ],
        })
        self.assertEqual(status, 0, errors)

    def test_seed_defines_codesys_udt_with_eight_array_members(self):
        self.run_seed()
        posts = {path: fields for method, path, fields, _ in self.sent if method == "POST"}
        self.assertEqual(posts["/machines"]["plc_platform"], ["CodesysIec"])
        self.assertEqual(posts["/machines"]["string_encoding"], ["Latin1"])
        fields = posts["/machines/M9000001/types"]
        self.assertEqual(fields.get("machine_id"), ["00000000-0000-4000-8000-000009000001"])
        self.assertEqual(fields["name"], ["ST_Load"])
        members = {key: value for key, value in fields.items() if key.startswith("members[")}
        expected = {}
        for index in range(8):
            expected[f"members[{index}].name"] = [f"m{index + 1}"]
            expected[f"members[{index}].type"] = ["ARRAY[1..8] OF INT"]
        self.assertEqual(members, expected)
        self.assertEqual(fields["csrf_token"], ["seed-token"])

    def test_each_parameter_post_carries_values_limits_and_current_version(self):
        self.run_seed()
        posts = [item for item in self.sent if item[0] == "POST" and item[1].endswith("/parameters")]
        self.assertEqual(len(posts), 4000)
        for index, (_, _, fields, headers) in enumerate(posts, 1):
            self.assertEqual(fields["row_version"], [str(index)])
            self.assertEqual(fields["tag"], [f"P{index}"])
            self.assertEqual(headers["HX-Request"], "true")
        fields = posts[0][2]
        self.assertEqual(fields["type"], ["ST_Load@1"])
        self.assertEqual(fields["value_type"], ["ST_Load@1"])
        self.assertEqual(fields["unit_path"], ["U1"])
        self.assertNotIn("s7_address", fields)
        self.assertNotIn("fields", fields)
        values = {key: value for key, value in fields.items() if key.startswith("value.")}
        self.assertEqual(values, {f"value.m{m}[{i}]": ["1"] for m in range(1, 9) for i in range(1, 9)})
        limits = {key: value for key, value in fields.items() if key.startswith("limits[")}
        expected = {}
        for index in range(8):
            expected.update({f"limits[{index}].leaf_path": [f".m{index + 1}[*]"],
                             f"limits[{index}].min": ["0"], f"limits[{index}].max": ["100"]})
        self.assertEqual(limits, expected)
        self.assertFalse(any("/limits" in path for _, path, _, _ in self.sent))

    def test_progress_reports_each_500_completed_requests_and_elapsed_time(self):
        checkpoints = []
        output = Mock()
        output.write.side_effect = lambda text: checkpoints.append((self.additions, text)) if text.strip() else None
        with contextlib.redirect_stdout(output):
            result = self.seed.seed(self.client, clock=Mock(side_effect=range(20)))
        self.assertEqual([count for count, _ in checkpoints], list(range(500, 4001, 500)))
        for elapsed, (count, line) in enumerate(checkpoints, 1):
            self.assertIn(str(count), line)
            self.assertIn(f"{elapsed:.3f} s", line)
        self.assertEqual(result["seed_seconds"], 9)
        self.assertEqual(result["draft_path"], "/recipes/LOAD-1/versions/1")

    def test_count_check_accepts_exact_counts_and_names_each_wrong_count(self):
        counts = {"parameters": 4000, "leaves": 256000, "limit_rows": 32000}
        self.seed.check_counts(counts)
        for name in counts:
            for wrong in (counts[name] - 1, counts[name] + 1, None, True):
                with self.subTest(name=name, wrong=wrong):
                    with self.assertRaisesRegex(ValueError, name):
                        self.seed.check_counts(dict(counts, **{name: wrong}))

    def test_count_reader_uses_database_output_and_rejects_bad_answers(self):
        with patch.object(self.seed.subprocess, "run") as run:
            run.return_value = Mock(returncode=0, stdout="4000|256000|32000\n")
            self.assertEqual(self.seed.read_counts("LOAD-1"),
                             {"parameters": 4000, "leaves": 256000, "limit_rows": 32000})
            args, options = run.call_args
            self.assertIn("LOAD-1", args[0])
            self.assertIn("recipe_version", options["input"])
            self.assertIn("parameter_limit", options["input"])
            self.assertIn("jsonb_path_query", options["input"])
            self.assertIn("strict", options["input"])
            self.assertIn("v.status = 'draft'", options["input"])
            self.assertIn("v.deleted_at IS NULL", options["input"])
            for answer in ("", "4000|256000", "4000|bad|32000", "4000|256000|32000\n0|0|0"):
                run.return_value = Mock(returncode=0, stdout=answer)
                with self.assertRaisesRegex(ValueError, "counts"):
                    self.seed.read_counts("LOAD-1")
            run.return_value = Mock(returncode=1, stdout="hidden-value", stderr="hidden-value")
            with self.assertRaisesRegex(ValueError, "^cannot read draft counts$"):
                self.seed.read_counts("LOAD-1")

    def test_failed_parameter_stops_before_progress_and_hides_response_body(self):
        original = self.request

        def fail(method, path, body, headers):
            original(method, path, body, headers)
            if path.endswith("/parameters") and method == "POST":
                self.answer = response(422, "password-like-value E-RCP-021")

        self.request = fail
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            with self.assertRaisesRegex(self.seed.HttpCheckError, "HTTP 422, code E-RCP-021") as raised:
                self.seed.seed(self.client)
        self.assertNotIn("password-like-value", str(raised.exception))
        self.assertEqual(self.additions, 1)
        self.assertEqual(output.getvalue(), "")

    def test_main_checks_database_before_writing_seed_artifact(self):
        with patch.dict("os.environ", {"CI_STATE": str(self.state)}), \
                patch.object(self.seed, "Client", return_value=self.client), \
                patch.object(self.client, "login") as login, \
                patch.object(self.seed, "read_counts", return_value={"parameters": 4000, "leaves": 256000, "limit_rows": 31999}):
            with contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaisesRegex(ValueError, "limit_rows"):
                    self.seed.main()
            login.assert_called_once_with("ci-admin", "new_password")
        self.assertFalse((self.state / "load-seed.json").exists())

    def test_cli_names_wrong_count_but_hides_untrusted_errors(self):
        self.assertTrue(hasattr(self.seed, "cli"), "the CLI must report count failures")
        try:
            self.seed.check_counts({"parameters": 4000, "leaves": 256000, "limit_rows": 31999})
        except ValueError as error:
            count_error = error
        for error, wanted in ((count_error, "limit_rows"),
                              (OSError("password-like-value"), "CI load seed failed.")):
            with patch.object(self.seed, "main", side_effect=error), \
                    contextlib.redirect_stderr(io.StringIO()) as output:
                self.assertEqual(self.seed.cli([]), 1)
            self.assertIn(wanted, output.getvalue())
            self.assertNotIn("password-like-value", output.getvalue())

    def test_main_writes_only_checked_counts_and_seed_metadata(self):
        counts = {"parameters": 4000, "leaves": 256000, "limit_rows": 32000}
        with patch.dict("os.environ", {"CI_STATE": str(self.state)}), \
                patch.object(self.seed, "Client", return_value=self.client), \
                patch.object(self.client, "login"), \
                patch.object(self.seed, "read_counts", return_value=counts), \
                contextlib.redirect_stdout(io.StringIO()):
            self.seed.main()
        result = json.loads((self.state / "load-seed.json").read_text())
        self.assertEqual(result["counts"], counts)
        self.assertEqual(result["row_version"], 4001)
        self.assertGreaterEqual(result["seed_seconds"], 0)
        self.assertEqual(result["draft_path"], "/recipes/LOAD-1/versions/1")


if __name__ == "__main__":
    unittest.main()
