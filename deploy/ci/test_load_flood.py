"""Check the flood gates without Docker or a network connection."""

import contextlib
import importlib.util
import io
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import unittest
import urllib.parse
from unittest.mock import patch


# Model the default JSON output of oha v1.16.0, without success breakdown.
# https://github.com/hatoo/oha/blob/v1.16.0/src/printer.rs
# Summary, histogram, percentile, and detail times use seconds.
# Only metrics.latency_ms uses milliseconds.
OHA_JSON = r'''{
  "summary": {"successRate": 1.0, "total": 4.0, "slowest": 3.0,
    "fastest": 0.5, "average": 2.0, "requestsPerSec": 50.0,
    "totalData": 20000, "sizePerRequest": 100, "sizePerSec": 5000.0},
  "metrics": {"success_rate": 1.0, "requests_per_sec": 50.0,
    "latency_ms": {"min": 500.0, "mean": 2000.0, "p50": 2000.0,
      "p95": 2500.0, "p99": 2750.0, "max": 3000.0}},
  "responseTimeHistogram": {"0.5": 10, "2": 90, "3": 100},
  "latencyPercentiles": {"p10": 0.5, "p25": 1.0, "p50": 2.0,
    "p75": 2.25, "p90": 2.4, "p95": 2.5, "p99": 2.75,
    "p99.9": 3.0, "p99.99": 3.0},
  "firstByteHistogram": {"0.25": 10, "1": 90, "2": 100},
  "firstBytePercentiles": {"p10": 0.25, "p25": 0.5, "p50": 1.0,
    "p75": 1.25, "p90": 1.4, "p95": 1.5, "p99": 1.75,
    "p99.9": 2.0, "p99.99": 2.0},
  "rps": {"mean": 50.0, "stddev": null, "max": 80.0, "min": 20.0,
    "percentiles": {"p10": 20.0, "p25": 30.0, "p50": 50.0,
      "p75": 60.0, "p90": 70.0, "p95": 75.0, "p99": 80.0,
      "p99.9": 80.0, "p99.99": 80.0}},
  "details": {"DNSDialup": {"average": 0.02, "fastest": 0.01, "slowest": 0.03},
    "DNSLookup": {"average": 0.002, "fastest": 0.001, "slowest": 0.003},
    "firstByte": {"average": 1.0, "fastest": 0.25, "slowest": 2.0}},
  "statusCodeDistribution": {"401": 80, "429": 20, "503": 100},
  "errorDistribution": {}
}'''

BUDGET_NOTICE = "budget filled before the permit timeout"
UNREAD_LOG = "the flood check could not read the app log of the flood window"
NEGATIVE_TIME = "oha schema: times must be nonnegative"
NONFINITE_RATE = "oha schema: the login rate must be finite"
NONNEGATIVE_INTEGER = "oha schema: expected a nonnegative integer"
DUPLICATE_FIELD = "oha schema: duplicate field names"
WRONG_ANSWER_COUNT = "flood must have exactly 200 answers"
SLOW_REQUEST = "slowest request exceeds 5 s"
CAUSE_MISMATCH = "password hash permit count differs from 503 count"
HISTOGRAMS = ("responseTimeHistogram", "firstByteHistogram")
SIGNED_ZERO_TOKENS = ("-0", "-0.0", "-0e0")


def fixture(section=None, **changes):
    document = json.loads(OHA_JSON)
    if section:
        document[section].update(changes)
    return document


def budget_fixture(slowest=3.0):
    document = fixture("summary", slowest=slowest)
    document["statusCodeDistribution"] = {"401": 101, "429": 99, "503": 0}
    return document


def bound_failure_cases():
    statuses = "statusCodeDistribution"
    slow = fixture(statuses, **{"401": 100, "429": 97, "503": 3})
    slow["summary"]["slowest"] = 6.0
    return {
        "B1": (fixture(statuses, **{"401": 104, "429": 0, "503": 96}), 96, 0,
               "flood 401 count 104 exceeds the upper bound 103"),
        "B2": (fixture(statuses, **{"401": 99, "429": 101, "503": 0}), 0, 0,
               "flood has no 503 answer and its 401 count 99 is below the range 100 to 103"),
        "B3": (fixture(), None, 0, UNREAD_LOG),
        "B4": (fixture(), 100, 7, "oha exited with status 7"),
        "B5": (fixture(statuses, **{"503": 99}), 99, 0,
               WRONG_ANSWER_COUNT),
        "B6": (fixture("errorDistribution", **{"connection closed": 1}), 100, 0,
               "oha reported errors"),
        "B7": (fixture(statuses, **{"503": 99, "500": 1}), 99, 0,
               "unexpected HTTP status: 500"),
        "B8": (fixture(), 99, 0, CAUSE_MISMATCH),
        "B9": (slow, 3, 0, SLOW_REQUEST),
    }


def bound_rule_ran(*args):
    raise AssertionError("bound rule ran")


class BoundProbe:
    __eq__ = __ne__ = __lt__ = __le__ = __gt__ = __ge__ = bound_rule_ran
    __add__ = __radd__ = __sub__ = __rsub__ = __mul__ = __rmul__ = bound_rule_ran
    __truediv__ = __rtruediv__ = __bool__ = bound_rule_ran


class StatusProbe(str):
    __eq__ = __ne__ = bound_rule_ran
    __hash__ = str.__hash__


@contextlib.contextmanager
def bound_rule_probes(flood, document):
    probe = BoundProbe()
    document["statusCodeDistribution"][StatusProbe("500")] = 1
    with patch.multiple(flood, IP_BUDGET=probe, PERMITS=probe,
                        REQUESTS=probe, MAX_SECONDS=probe):
        yield probe


def time_field_paths(document):
    for key in ("total", "slowest", "fastest", "average"):
        yield "summary", key
    for section in ("latencyPercentiles", "firstBytePercentiles"):
        for key in document[section]:
            yield section, key
    for key in document["metrics"]["latency_ms"]:
        yield "metrics", "latency_ms", key
    for detail in ("DNSDialup", "DNSLookup", "firstByte"):
        for key in ("average", "fastest", "slowest"):
            yield "details", detail, key


def set_time_field(document, path, value):
    target = document
    for key in path[:-1]:
        target = target[key]
    target[path[-1]] = value


def replace_first_boundary(document, section, boundary):
    histogram = document[section]
    first = next(iter(histogram))
    document[section] = {
        boundary if key == first else key: count for key, count in histogram.items()
    }


class FloodTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        path = pathlib.Path(__file__).with_name("load_flood.py")
        if not path.exists():
            raise AssertionError("load_flood.py does not exist")
        spec = importlib.util.spec_from_file_location("load_flood", path)
        cls.flood = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.flood)

    def reject(self, document, message, count=100):
        with self.assertRaisesRegex(self.flood.FloodError, message):
            self.flood.check_flood(document, count)

    def assert_no_report(self, document, message, count=100, *, oha_status=0):
        with self.assertRaises(self.flood.FloodError) as error:
            self.flood.check_flood(document, count, oha_status=oha_status)
        self.assertEqual(str(error.exception), message)
        self.assertIsNone(error.exception.report)

    def test_budget_constants_equal_the_defaults_in_the_code(self):
        root = pathlib.Path(__file__).resolve().parents[2]
        defaults = (
            ("IP_BUDGET", "crates/recipe-domain/src/identity/throttle.rs",
             "const ADDRESS_BUDGET: u32"),
            ("PERMITS", "crates/recipe-app/src/identity/settings.rs",
             "const DEFAULT_ARGON2_PERMITS: usize"),
        )
        for name, source, declaration in defaults:
            with self.subTest(constant=name):
                rust = (root / source).read_text(encoding="utf-8")
                matches = re.findall(rf"^[ \t]*{declaration} = ([0-9]+);[ \t]*$", rust, re.M)
                self.assertEqual(len(matches), 1, f"Expected one {declaration} in {source}")
                self.assertTrue(hasattr(self.flood, name), f"load_flood.{name} is missing")
                self.assertEqual(getattr(self.flood, name), int(matches[0]))

    def test_reports_statuses_and_completed_logins_per_second(self):
        report = self.flood.check_flood(fixture(), 100)
        self.assertEqual(report["path"], "semaphore")
        self.assertEqual(report["status_counts"], {"401": 80, "429": 20, "503": 100})
        self.assertEqual(report["logins_per_second"], 25.0)
        self.assertEqual(report["total_seconds"], 4.0)
        self.assertEqual(report["slowest_seconds"], 3.0)
        self.assertEqual(report["p99_seconds"], 2.75)

    def test_missing_429_reports_zero(self):
        document = fixture()
        document["statusCodeDistribution"] = {"401": 100, "503": 100}
        report = self.flood.check_flood(document, 100)
        self.assertEqual(report["status_counts"]["429"], 0)
        self.assertEqual(report["logins_per_second"], 25.0)

    def test_answer_count_below_200_fails(self):
        self.reject(fixture("statusCodeDistribution", **{"401": 79}), "exactly 200 answers")

    def test_answer_count_above_200_fails(self):
        self.reject(fixture("statusCodeDistribution", **{"401": 81}), "exactly 200 answers")

    def test_slowest_above_five_seconds_fails(self):
        self.reject(fixture("summary", slowest=5.001), "slowest request exceeds 5 s")

    def test_five_seconds_passes(self):
        self.flood.check_flood(fixture("summary", slowest=5.0), 100)

    def test_error_distribution_fails_without_printing_its_text(self):
        self.reject(fixture("errorDistribution", **{"private-value": 1}), "^oha reported errors$")

    def test_budget_path_passes(self):
        document = fixture("statusCodeDistribution", **{"401": 101, "429": 99, "503": 0})
        report = self.flood.check_flood(document, 0)
        self.assertEqual(report["path"], "budget")

    def test_budget_path_at_the_lower_bound_passes(self):
        document = fixture()
        document["statusCodeDistribution"] = {"401": 100, "429": 100}
        report = self.flood.check_flood(document, 0)
        self.assertEqual(report["path"], "budget")

    def test_budget_path_at_the_upper_bound_passes(self):
        document = fixture("statusCodeDistribution", **{"401": 103, "429": 97, "503": 0})
        report = self.flood.check_flood(document, 0)
        self.assertEqual(report["path"], "budget")

    def test_budget_path_below_the_lower_bound_fails(self):
        document = fixture("statusCodeDistribution", **{"401": 99, "429": 101, "503": 0})
        with self.assertRaisesRegex(self.flood.FloodError, "no 503 answer.*100 to 103") as error:
            self.flood.check_flood(document, 0)
        self.assertEqual(error.exception.report["path"], "budget")

    def test_budget_path_above_the_upper_bound_fails(self):
        document = fixture("statusCodeDistribution", **{"401": 104, "429": 96, "503": 0})
        self.reject(document, r"^[^.]*upper bound 103$", 0)

    def test_semaphore_path_above_the_upper_bound_fails(self):
        document = fixture()
        document["statusCodeDistribution"] = {"401": 104, "503": 96}
        with self.assertRaisesRegex(self.flood.FloodError, "upper bound 103") as error:
            self.flood.check_flood(document, 96)
        self.assertEqual(error.exception.report["path"], "semaphore")

    def test_semaphore_path_at_the_upper_bound_passes(self):
        document = fixture()
        document["statusCodeDistribution"] = {"401": 103, "503": 97}
        report = self.flood.check_flood(document, 97)
        self.assertEqual(report["path"], "semaphore")

    def test_budget_path_with_a_permit_log_fails(self):
        document = fixture("statusCodeDistribution", **{"401": 101, "429": 99, "503": 0})
        self.reject(document, "^password hash permit count differs from 503 count$", 1)

    def test_unexpected_status_fails(self):
        document = fixture()
        document["statusCodeDistribution"] = {"401": 79, "429": 20, "503": 100, "403": 1}
        self.reject(document, "unexpected HTTP status: 403")

    def test_permit_log_count_must_equal_503_count(self):
        for count in (99, 101):
            with self.subTest(count=count):
                self.reject(fixture(), "password hash permit count differs from 503 count", count)

    def test_each_time_field_has_a_finite_value(self):
        for path in time_field_paths(fixture()):
            for value in (float("nan"), float("inf"), -float("inf"), None):
                with self.subTest(path=path, value=value):
                    document = fixture()
                    set_time_field(document, path, value)
                    self.reject(document, "finite")

    def test_time_with_a_negative_sign_has_no_report(self):
        for slowest in (3.0, 6.0):
            for path in time_field_paths(fixture()):
                if path in (("summary", "total"), ("summary", "slowest")):
                    continue
                cases = [("S1", -0.0), ("S1", -1.0)]
                if path[:2] == ("metrics", "latency_ms"):
                    cases.append(("S3", -1e-321))
                for row, value in cases:
                    with self.subTest(row=row, slowest=slowest, path=path, value=value):
                        document = fixture("summary", slowest=slowest)
                        set_time_field(document, path, value)
                        self.assert_no_report(document, NEGATIVE_TIME)
            for section in HISTOGRAMS:
                for boundary in ("-0", "-1e-400", "-0.25"):
                    with self.subTest(row="S4", slowest=slowest, section=section, boundary=boundary):
                        document = fixture("summary", slowest=slowest)
                        replace_first_boundary(document, section, boundary)
                        self.assert_no_report(document, NEGATIVE_TIME)
        for value in (-0.0, -1.0):
            with self.subTest(row="S2", value=value):
                self.assert_no_report(fixture("summary", slowest=value), NEGATIVE_TIME)
        text = self.replace_text(OHA_JSON, '"fastest": 0.5,', '"fastest": 0,')
        text = self.replace_text(text, '"p99": 2.75', '"p99": -0')
        self.assert_no_report(self.flood.decode_oha(text), NEGATIVE_TIME)

    def test_negative_time_with_a_bound_failure_has_no_report(self):
        for bound, (document, count, status, _) in bound_failure_cases().items():
            with self.subTest(row="S5", bound=bound):
                document["latencyPercentiles"]["p99"] = -0.0
                self.assert_no_report(document, NEGATIVE_TIME, count, oha_status=status)
        document = fixture("latencyPercentiles", p99=-0.0)
        with self.subTest(row="S6"), bound_rule_probes(self.flood, document) as status:
            self.assert_no_report(document, NEGATIVE_TIME, oha_status=status)

    def test_sign_rule_precedes_the_rate_rule(self):
        document = fixture("latencyPercentiles", p99=-0.0)
        with self.subTest(row="S7"):
            document["summary"]["total"] = 1e-307
            self.assert_no_report(document, NEGATIVE_TIME)
        document = fixture("latencyPercentiles", p99=-0.0)
        with self.subTest(row="S8"):
            document["statusCodeDistribution"]["401"] = 10**400
            self.assert_no_report(document, NEGATIVE_TIME)

    def test_each_single_bound_failure_has_a_report(self):
        for bound, (document, count, status, message) in bound_failure_cases().items():
            with self.subTest(bound=bound):
                with self.assertRaises(self.flood.FloodError) as error:
                    self.flood.check_flood(document, count, oha_status=status)
                self.assertEqual(str(error.exception), message)
                report = error.exception.report
                self.assertIsNotNone(report)
                self.assertEqual(report["failures"], [message])
                if bound == "B7":
                    self.assertEqual(report["status_counts"], {"401": 80, "429": 20, "503": 99, "500": 1})

    def test_cause_mismatch_with_a_slow_request_names_both_failures(self):
        document, _, status, _ = bound_failure_cases()["B9"]
        with self.assertRaises(self.flood.FloodError) as error:
            self.flood.check_flood(document, 2, oha_status=status)
        self.assertEqual(str(error.exception), f"{SLOW_REQUEST}. {CAUSE_MISMATCH}")
        report = error.exception.report
        self.assertIsNotNone(report)
        self.assertEqual(report["failures"], [SLOW_REQUEST, CAUSE_MISMATCH])
        self.assertEqual(report["status_counts"]["503"], 3)
        self.assertEqual(report["permit_log_count"], 2)

    def test_negative_zero_total_time_has_no_report(self):
        self.assert_no_report(fixture("summary", total=-0.0), "flood total time must be positive")

    def test_zero_time_and_zero_boundary_pass(self):
        document = fixture("summary", fastest=0)
        document["latencyPercentiles"]["p10"] = 0
        document["metrics"]["latency_ms"]["min"] = 0
        for section in HISTOGRAMS:
            replace_first_boundary(document, section, "0")
        report = self.flood.check_flood(document, 100)
        self.assertEqual(report["failures"], [])

    def test_login_rate_that_is_not_finite_has_no_report(self):
        for slowest in (3.0, 6.0):
            with self.subTest(row="R1", slowest=slowest):
                document = fixture("summary", total=1e-307, slowest=slowest)
                self.assert_no_report(document, NONFINITE_RATE)
        for bound, (document, count, status, _) in bound_failure_cases().items():
            with self.subTest(row="R2", bound=bound):
                document["summary"]["total"] = 1e-307
                self.assert_no_report(document, NONFINITE_RATE, count, oha_status=status)
        document = fixture("summary", total=1e-307)
        with self.subTest(row="R3"), bound_rule_probes(self.flood, document) as status:
            self.assert_no_report(document, NONFINITE_RATE, oha_status=status)

    def test_rate_at_the_smallest_total_time_passes(self):
        total = 1e-307
        document = fixture("statusCodeDistribution", **{"401": 17, "429": 0, "503": 183})
        document["summary"]["total"] = total
        report = self.flood.check_flood(document, 183)
        self.assertEqual(report["failures"], [])
        self.assertEqual(report["logins_per_second"], 17 / total)
        self.assertEqual(report["total_seconds"], total)

    def assert_count_failure_rate(self, document, count, rate):
        with self.assertRaises(self.flood.FloodError) as error:
            self.flood.check_flood(document, count)
        self.assertEqual(str(error.exception), WRONG_ANSWER_COUNT)
        report = error.exception.report
        self.assertIsNotNone(report)
        self.assertEqual(report["logins_per_second"], rate)
        return report

    def test_large_503_count_keeps_its_report(self):
        document = fixture("statusCodeDistribution", **{"503": 10**400})
        self.assert_count_failure_rate(document, 10**400, 25.0)

    def test_finite_quotient_of_large_integers_keeps_its_report(self):
        total = 10**300
        document = fixture("statusCodeDistribution", **{"429": 10**400})
        document["summary"]["total"] = total
        report = self.assert_count_failure_rate(document, 100, (80 + 10**400) / total)
        self.assertEqual(report["total_seconds"], total)

    def replace_text(self, text, original, replacement):
        self.assertEqual(text.count(original), 1, original)
        return text.replace(original, replacement, 1)

    def budget_text(self):
        return self.replace_text(OHA_JSON, '"401": 80, "429": 20, "503": 100',
                                 '"401": 101, "429": 99, "503": 0')

    def text_with_slowest(self, text, slowest):
        if slowest == 6.0:
            return self.replace_text(text, '"slowest": 3.0,', '"slowest": 6.0,')
        return text

    def test_decoded_negative_time_has_no_report(self):
        cases = (
            ('"p99": 2.75', '"p99": -0'),
            ('"p99": 2.75', '"p99": -1e-400'),
            ('"min": 500.0', '"min": -1e-400'),
            ('"0.5": 10', '"-1e-400": 10'),
        )
        for slowest in (3.0, 6.0):
            for original, replacement in cases:
                with self.subTest(row="T1", slowest=slowest, replacement=replacement):
                    text = self.text_with_slowest(OHA_JSON, slowest)
                    text = self.replace_text(text, original, replacement)
                    self.assert_no_report(self.flood.decode_oha(text), NEGATIVE_TIME)

    def test_signed_zero_integer_fails_the_schema(self):
        budget = self.budget_text()
        fields = (
            ('"503"', "0"), ('"totalData"', "20000"), ('"sizePerRequest"', "100"),
            ('"0.5"', "10"), ('"0.25"', "10"),
        )
        for token in SIGNED_ZERO_TOKENS:
            for field, value in fields:
                with self.subTest(row="T2", field=field, token=token):
                    text = self.replace_text(budget, f"{field}: {value}", f"{field}: {token}")
                    self.assert_no_report(self.flood.decode_oha(text), NONNEGATIVE_INTEGER, 0)
            with self.subTest(row="T3", token=token):
                text = self.replace_text(budget, '"errorDistribution": {}',
                                         f'"errorDistribution": {{"x": {token}}}')
                self.assert_no_report(self.flood.decode_oha(text), NONNEGATIVE_INTEGER, 0)

    def test_signed_zero_number_passes(self):
        budget = self.budget_text()
        for field, value in (('"min"', "20.0"), ('"stddev"', "null")):
            for token in (*SIGNED_ZERO_TOKENS, "-1"):
                with self.subTest(row="T4", field=field, token=token):
                    text = self.replace_text(budget, f"{field}: {value}", f"{field}: {token}")
                    report = self.flood.check_flood(self.flood.decode_oha(text), 0)
                    self.assertEqual(report["failures"], [])

    def test_decode_oha_rejects_a_duplicate_member(self):
        cases = (
            ('"p99": 2.75', '"p99": -0, "p99": 2.75'),
            ('"p99": 2.75', '"p99": 2.75, "p99": 2.75'),
            ('"statusCodeDistribution": {"401": 80,',
             '"statusCodeDistribution": {"401": 80, "401": 80,'),
            ('"errorDistribution": {}', '"errorDistribution": {}, "errorDistribution": {}'),
            ('"stddev": null, "max": 80.0', '"stddev": null, "max": 80.0, "stddev": 1.0'),
        )
        for original, replacement in cases:
            with self.subTest(row="T5", replacement=replacement):
                text = self.replace_text(OHA_JSON, original, replacement)
                with self.assertRaises(self.flood.FloodError) as error:
                    self.flood.decode_oha(text)
                self.assertEqual(str(error.exception), DUPLICATE_FIELD)
                self.assertIsNone(error.exception.report)

    def test_decode_oha_keeps_the_other_integers(self):
        budget = self.replace_text(self.budget_text(), '"fastest": 0.5,', '"fastest": 0,')
        budget = self.replace_text(budget, '"totalData": 20000', '"totalData": 9007199254740993')
        for text, count in ((OHA_JSON, 100), (budget, 0)):
            with self.subTest(row="T6", count=count):
                document = self.flood.decode_oha(text)
                self.assertEqual(json.dumps(document), json.dumps(json.loads(text)))
                if count == 0:
                    total_data = document["summary"]["totalData"]
                    self.assertIs(type(total_data), int)
                    self.assertEqual(total_data, 9007199254740993)
                report = self.flood.check_flood(document, count)
                self.assertEqual(report["failures"], [])

    def test_decoded_negative_count_has_no_report(self):
        text = self.replace_text(OHA_JSON, '"401": 80', '"401": -80')
        with self.subTest(stage="decode"):
            count = self.flood.decode_oha(text)["statusCodeDistribution"]["401"]
            self.assertEqual(count, -80)
            self.assertIs(type(count), int)
        with self.subTest(stage="cli"):
            self.assert_check_cli_has_no_report(text, NONNEGATIVE_INTEGER)

    def test_invalid_output_never_builds_a_report(self):
        original_report = self.flood.flood_report
        original_check = self.flood.check_flood

        def check_with_counter(*args, **kwargs):
            reports = []

            def build_report(*args, **kwargs):
                report = original_report(*args, **kwargs)
                reports.append(report)
                return report

            with patch.object(self.flood, "flood_report", side_effect=build_report) as builder:
                try:
                    report = original_check(*args, **kwargs)
                except self.flood.FloodError as error:
                    if error.report is None:
                        builder.assert_not_called()
                    else:
                        builder.assert_called_once()
                        self.assertIs(error.report, reports[0])
                    raise
                builder.assert_called_once()
                self.assertIs(report, reports[0])
                return report

        with patch.object(self.flood, "check_flood", new=check_with_counter):
            for test in (
                self.test_time_with_a_negative_sign_has_no_report,
                self.test_negative_time_with_a_bound_failure_has_no_report,
                self.test_sign_rule_precedes_the_rate_rule,
                self.test_negative_zero_total_time_has_no_report,
                self.test_login_rate_that_is_not_finite_has_no_report,
                self.test_each_single_bound_failure_has_a_report,
                self.test_cause_mismatch_with_a_slow_request_names_both_failures,
                self.test_zero_time_and_zero_boundary_pass,
                self.test_rate_at_the_smallest_total_time_passes,
                self.test_large_503_count_keeps_its_report,
                self.test_finite_quotient_of_large_integers_keeps_its_report,
                self.test_decoded_negative_time_has_no_report,
                self.test_signed_zero_integer_fails_the_schema,
                self.test_signed_zero_number_passes,
                self.test_decode_oha_keeps_the_other_integers,
            ):
                with self.subTest(case=test.__name__):
                    test()

    def test_histogram_time_keys_must_be_finite(self):
        for section in HISTOGRAMS:
            document = fixture()
            document[section] = {"NaN": 200}
            self.reject(document, "finite")

    def test_time_units_of_every_field(self):
        times = dict(self.flood.time_fields(fixture()))
        expected = {
            "summary.total": 4.0, "summary.slowest": 3.0,
            "summary.fastest": 0.5, "summary.average": 2.0,
            "metrics.latency_ms.min": 0.5, "metrics.latency_ms.mean": 2.0,
            "metrics.latency_ms.p50": 2.0, "metrics.latency_ms.p95": 2.5,
            "metrics.latency_ms.p99": 2.75, "metrics.latency_ms.max": 3.0,
            "responseTimeHistogram.0.5": 0.5, "responseTimeHistogram.2": 2.0,
            "responseTimeHistogram.3": 3.0, "firstByteHistogram.0.25": 0.25,
            "firstByteHistogram.1": 1.0, "firstByteHistogram.2": 2.0,
        }
        percentiles = ("p10", "p25", "p50", "p75", "p90", "p95", "p99", "p99.9", "p99.99")
        for section, values in (
            ("latencyPercentiles", (0.5, 1, 2, 2.25, 2.4, 2.5, 2.75, 3, 3)),
            ("firstBytePercentiles", (0.25, 0.5, 1, 1.25, 1.4, 1.5, 1.75, 2, 2)),
        ):
            expected.update((f"{section}.{key}", value) for key, value in zip(percentiles, values))
        for detail, values in (
            ("DNSDialup", (0.02, 0.01, 0.03)), ("DNSLookup", (0.002, 0.001, 0.003)),
            ("firstByte", (1.0, 0.25, 2.0)),
        ):
            expected.update((f"details.{detail}.{key}", value)
                            for key, value in zip(("average", "fastest", "slowest"), values))
        self.assertEqual(times, expected)

    def test_missing_or_extra_schema_fields_fail(self):
        for section in (None, "summary", "metrics", "latencyPercentiles", "rps", "details"):
            for change in ("missing", "extra"):
                document = fixture()
                target = document if section is None else document[section]
                if change == "missing":
                    del target[next(iter(target))]
                else:
                    target["unknown"] = 1
                with self.subTest(section=section, change=change):
                    self.reject(document, "oha schema")

    def test_wrong_schema_types_fail(self):
        for section, key, value in (
            ("summary", "total", "4s"), ("summary", "totalData", True),
            ("statusCodeDistribution", "401", "80"),
            ("statusCodeDistribution", "401", -1), ("rps", "mean", []),
        ):
            with self.subTest(section=section, key=key):
                self.reject(fixture(section, **{key: value}), "oha schema")

    def test_zero_or_negative_total_fails(self):
        for value in (0, -1):
            self.reject(fixture("summary", total=value), "total time must be positive")

    def test_log_count_requires_json_code_and_permit_stage(self):
        chain = "The request took too long and was stopped. Try again."
        entry = {
            "timestamp": "2026-11-05T13:50:01.123Z", "level": "ERROR",
            "fields": {"message": "request failed", "error_code": "E-WEB-009",
                       "request_id": "0b6c...", "chain": chain,
                       "stage": "password hash permit"},
            "target": "recipe_web::error::log",
            "span": {"route": "/login", "name": "request"},
        }
        matching = json.dumps(entry)
        self.assertEqual(self.flood.permit_log_count((matching + "\n") * 100), 100)
        rejected = [
            {**entry, "fields": {**entry["fields"], "stage": "request"}},
            {**entry, "fields": {**entry["fields"], "error_code": "E-WEB-001"}},
            {**entry, "fields": {**entry["fields"], "stage": "password hash permit extra"}},
            {**entry, "fields": {**entry["fields"], "stage": " password hash permit"}},
            {**entry, "fields": {"error_code": "E-WEB-009",
                                "chain": chain + ": stage password hash permit"}},
            {**entry, "fields": {"error_code": "E-WEB-009"}},
            {**entry, "fields": [entry["fields"]]},
            {**entry, "fields": None},
            {}, [entry], 9,
        ]
        rejected += [{**entry, "fields": {**entry["fields"], "stage": stage}}
                     for stage in (None, 9, True, ["password hash permit"], {})]
        lines = [json.dumps(value) for value in rejected]
        lines += ['E-WEB-009 cause="password hash permit"', "startup text", ""]
        for line in lines:
            with self.subTest(line=line):
                self.assertEqual(self.flood.permit_log_count(line), 0)
        self.assertEqual(self.flood.permit_log_count("\n".join([matching] + lines)), 1)

    def invoke(self, *args):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            self.flood.main(list(args))
        return output.getvalue()

    def test_runner_checks_each_condition_at_its_boundary(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            meminfo = root / "meminfo"
            controllers = root / "cgroup.controllers"
            for cpus, kib, v2, message in (
                (4, 8388608, True, None), (8, 16777216, True, None),
                (3, 8388608, True, "at least 4 vCPU"),
                (4, 8388607, True, "at least 8 GiB"),
                (4, 8388608, False, "cgroup v2"),
                (None, 8388608, True, "vCPU"),
            ):
                meminfo.write_text(f"MemTotal: {kib} kB\nMemFree: 1 kB\n", encoding="ascii")
                controllers.write_text("cpu memory\n", encoding="ascii")
                if not v2:
                    controllers.unlink()
                with self.subTest(cpus=cpus, kib=kib, v2=v2), patch.object(self.flood.os, "cpu_count", return_value=cpus):
                    args = ("runner", "--meminfo", str(meminfo), "--cgroup-root", str(root))
                    if message:
                        with self.assertRaisesRegex(self.flood.FloodError, message):
                            self.invoke(*args)
                    else:
                        self.assertIn("runner check passed", self.invoke(*args))

    def test_preflight_checks_each_condition(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            cpu, memory, failures = [root / name for name in ("cpu.max", "memory.max", "failures")]
            cases = (
                ("100000 100000", "536870912", "0", None),
                ("50000 50000", "536870912", "0", None),
                ("200000 100000", "536870912", "0", "CPU limit must be 1"),
                ("50000 100000", "536870912", "0", "CPU limit must be 1"),
                ("max 100000", "536870912", "0", "CPU limit must be 1"),
                ("0 0", "536870912", "0", "CPU limit must be 1"),
                ("100000 100000", "536870911", "0", "memory.max must be 512 MiB"),
                ("100000 100000", "536870913", "0", "memory.max must be 512 MiB"),
                ("100000 100000", "max", "0", "memory.max must be 512 MiB"),
                ("100000 100000", "536870912", "1", "failed login count must be 0"),
                ("100000 100000", "536870912", "unavailable", "failed login count must be 0"),
            )
            for cpu_value, memory_value, count, message in cases:
                for path, value in ((cpu, cpu_value), (memory, memory_value), (failures, count)):
                    path.write_text(value + "\n", encoding="ascii")
                with self.subTest(cpu=cpu_value, memory=memory_value, count=count):
                    args = ("preflight", str(cpu), str(memory), str(failures))
                    if message:
                        with self.assertRaisesRegex(self.flood.FloodError, message):
                            self.invoke(*args)
                    else:
                        self.assertIn("preflight check passed", self.invoke(*args))

    def test_body_has_2000_random_encoded_logins_and_one_token(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            token, password, body = [root / name for name in ("csrf_pre", "password", "body")]
            token.write_text("a+b/c=& token\n", encoding="ascii")
            password.write_text("not+a&real=password\n", encoding="ascii")
            output = self.invoke("body", str(token), str(password), str(body))
            lines = body.read_text(encoding="ascii").splitlines()
            self.assertEqual(len(lines), 2000)
            logins = set()
            for line in lines:
                self.assertNotIn(" ", line)
                fields = urllib.parse.parse_qs(line, strict_parsing=True)
                self.assertEqual(set(fields), {"login", "password", "csrf_pre"})
                self.assertEqual(fields["csrf_pre"], ["a+b/c=& token"])
                self.assertEqual(fields["password"], ["not+a&real=password"])
                self.assertRegex(fields["login"][0], r"\A[a-z0-9._-]{3,64}\Z")
                logins.add(fields["login"][0])
            self.assertEqual(len(logins), 2000)
            self.invoke("body", str(token), str(password), str(body))
            self.assertNotEqual(lines, body.read_text(encoding="ascii").splitlines())
            self.assertNotIn(password.read_text().strip(), output)
            self.assertNotIn(token.read_text().strip(), output)

    def run_check_cli(self, document, app_log, *flags):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            source, logs, report, summary = [root / name for name in ("oha.json", "app.log", "report.json", "summary")]
            text = document if isinstance(document, str) else json.dumps(document)
            source.write_text(text, encoding="utf-8", newline="\n")
            if isinstance(app_log, str):
                logs.write_text(app_log, encoding="ascii")
            elif app_log is not None:
                logs.write_bytes(app_log)
            summary.touch()
            result = subprocess.run(
                [sys.executable, "-I", "-B", self.flood.__file__, "check", str(source),
                 str(logs), "--output", str(report), *flags],
                env={**os.environ, "GITHUB_STEP_SUMMARY": str(summary)},
                capture_output=True, text=True, check=False,
            )
            report_text = report.read_text(encoding="utf-8") if report.exists() else None
            return result, report_text, summary.read_text(encoding="utf-8")

    def assert_flood_path(self, summary, path):
        lines = [line for line in summary.splitlines() if line.startswith("Flood:")]
        self.assertEqual(len(lines), 1, summary)
        self.assertRegex(lines[0], rf"(?:^|\s)path={path}(?:,|\s|$)")
        return lines[0]

    def budget_check_cli(self, *, slowest=3.0, app_log=""):
        result, _, summary = self.run_check_cli(budget_fixture(slowest), app_log)
        return result, summary

    def test_check_cli_budget_pass_writes_notice(self):
        result, summary = self.budget_check_cli()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(BUDGET_NOTICE, summary.splitlines())
        self.assert_flood_path(summary, "budget")

    def test_check_cli_slow_budget_omits_notice(self):
        result, summary = self.budget_check_cli(slowest=6.0)
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("slowest request exceeds 5 s", result.stderr)
        self.assert_flood_path(summary, "budget")
        self.assertNotIn(BUDGET_NOTICE, summary)

    def test_check_cli_budget_permit_mismatch_omits_notice(self):
        line = json.dumps({"fields": {"error_code": "E-WEB-009", "stage": "password hash permit"}})
        result, summary = self.budget_check_cli(app_log=line + "\n")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("password hash permit count differs from 503 count", result.stderr)
        self.assert_flood_path(summary, "budget")
        self.assertNotIn(BUDGET_NOTICE, summary)

    def test_check_cli_oha_failure_keeps_budget_metrics(self):
        result, report_text, summary = self.run_check_cli(budget_fixture(), "", "--oha-status", "7")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("oha exited with status 7", result.stderr)
        self.assertIsNotNone(report_text)
        report = json.loads(report_text)
        self.assertEqual(report["failures"], ["oha exited with status 7"])
        self.assertEqual(report["logins_per_second"], 50.0)
        self.assertEqual(report["path"], "budget")
        self.assert_flood_path(summary, "budget")
        self.assertNotIn(BUDGET_NOTICE, summary)

    def test_check_cli_rejects_invalid_oha_status_arguments(self):
        invalid_flags = [("--oha-status", value) for value in ("+0", "0_0", "-0", "-1", "256", "07", "٧")]
        invalid_flags.append(("--oha-status", "0", "--oha-status", "7"))
        for flags in invalid_flags:
            with self.subTest(flags=flags):
                result, report_text, summary = self.run_check_cli(budget_fixture(), "", *flags)
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertEqual(result.stderr, "invalid flood command arguments\n")
                self.assertIsNone(report_text)
                self.assertEqual(result.stdout, "")
                self.assertEqual(summary, "")

    def test_check_cli_accepts_oha_status_boundaries(self):
        for value, exit_code, failures in (("0", 0, []), ("255", 1, ["oha exited with status 255"])):
            with self.subTest(value=value):
                result, report_text, _ = self.run_check_cli(budget_fixture(), "", "--oha-status", value)
                self.assertEqual(result.returncode, exit_code, result.stderr)
                self.assertIsNotNone(report_text)
                self.assertEqual(json.loads(report_text)["failures"], failures)

    def assert_cli_unread_log(self, app_log, *flags):
        result, report_text, summary = self.run_check_cli(budget_fixture(), app_log, *flags)
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn(UNREAD_LOG, result.stderr)
        self.assertIsNotNone(report_text)
        report = json.loads(report_text)
        self.assertEqual(report["failures"], [UNREAD_LOG])
        self.assertIsNone(report["permit_log_count"])
        self.assertEqual(report["logins_per_second"], 50.0)
        self.assertEqual(report["path"], "budget")
        self.assert_flood_path(summary, "budget")
        self.assertNotIn(BUDGET_NOTICE, summary)

    def test_check_cli_log_unread_flag(self):
        self.assert_cli_unread_log(None, "--log-unread")

    def test_check_cli_missing_log(self):
        self.assert_cli_unread_log(None)

    def test_check_cli_invalid_utf8_log(self):
        self.assert_cli_unread_log(b"\xff\n")

    def test_log_unread_flag_skips_opening_the_log(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            source, log = root / "oha.json", root / "app.log"
            source.write_text(json.dumps(budget_fixture()), encoding="ascii")
            log.touch()
            log_paths = (str(log), os.fsencode(log))
            opens = []
            armed = False

            def record_open(event, args):
                if armed and event == "open" and args[0] in log_paths:
                    opens.append(args[0])

            sys.addaudithook(record_open)
            args = ("check", str(source), str(log))
            with patch.dict(os.environ, GITHUB_STEP_SUMMARY=str(root / "summary")):
                armed = True
                try:
                    with self.assertRaises(self.flood.FloodError) as failure:
                        self.invoke(*args, "--log-unread")
                    self.assertEqual(opens, [])
                    self.invoke(*args)
                    self.assertTrue(opens, "The control must open the app log.")
                finally:
                    armed = False
            self.assertIn(UNREAD_LOG, str(failure.exception))

    def permit_app_log(self, count=100):
        line = json.dumps({
            "timestamp": "2026-11-05T13:50:01.123Z", "level": "ERROR",
            "fields": {"message": "request failed", "error_code": "E-WEB-009",
                       "request_id": "0b6c...",
                       "chain": "The request took too long and was stopped. Try again.",
                       "stage": "password hash permit"},
            "target": "recipe_web::error::log",
            "span": {"route": "/login", "name": "request"},
        })
        return (line + "\n") * count

    def test_check_cli_accepts_a_zero_login_rate(self):
        document = fixture()
        document["statusCodeDistribution"] = {"503": 200}
        result, report_text, _ = self.run_check_cli(document, self.permit_app_log(200))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIsNotNone(report_text)
        report = json.loads(report_text)
        self.assertEqual(report["failures"], [])
        self.assertEqual(report["logins_per_second"], 0.0)

    def test_check_cli_writes_metrics_and_fails_safely(self):
        for document, status, message in (
            (fixture(), 0, ""),
            (fixture("errorDistribution", **{"private-response": 1}), 1, "oha reported errors"),
        ):
            with self.subTest(status=status):
                result, report, summary = self.run_check_cli(document, self.permit_app_log())
                self.assertEqual(result.returncode, status, result.stderr)
                self.assertIn(message, result.stderr)
                self.assertNotIn("private-response", result.stdout + result.stderr + report)
                self.assertEqual(json.loads(report)["logins_per_second"], 25.0)
                self.assertIn("429=20", self.assert_flood_path(summary, "semaphore"))
                self.assertNotIn(BUDGET_NOTICE, summary)

    def assert_check_cli_has_no_report(self, document, message):
        result, report, summary = self.run_check_cli(document, self.permit_app_log())
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertEqual(result.stderr, message + "\n")
        self.assertIsNone(report)
        self.assertEqual(result.stdout, "")
        self.assertEqual(summary, "")

    def test_check_cli_rejects_a_negative_zero_token(self):
        for slowest in (3.0, 6.0):
            with self.subTest(row="T7", slowest=slowest):
                text = self.text_with_slowest(OHA_JSON, slowest)
                text = self.replace_text(text, '"p99": 2.75', '"p99": -0')
                self.assert_check_cli_has_no_report(text, NEGATIVE_TIME)

    def test_check_cli_rejects_a_duplicate_member(self):
        text = self.replace_text(OHA_JSON, '"p99": 2.75', '"p99": -0, "p99": 2.75')
        self.assert_check_cli_has_no_report(text, DUPLICATE_FIELD)

    def test_check_cli_keeps_the_generic_failure_of_a_rate_overflow(self):
        document = fixture("statusCodeDistribution", **{"401": 10**400})
        self.assert_check_cli_has_no_report(document, "CI flood input could not be read.")

    def test_check_cli_keeps_the_generic_failure_of_an_integer_overflow(self):
        with self.subTest(stage="schema"):
            document = fixture("summary", total=10**400)
            self.assert_check_cli_has_no_report(document, "CI flood input could not be read.")
        with self.subTest(stage="rate"):
            document = fixture("summary", total=1)
            document["statusCodeDistribution"]["429"] = 10**400
            self.assert_check_cli_has_no_report(document, "CI flood input could not be read.")

    def test_bad_json_cli_fails_without_echoing_input(self):
        with tempfile.TemporaryDirectory() as directory:
            source = pathlib.Path(directory) / "bad.json"
            source.write_text('{"private-value":', encoding="ascii")
            result = subprocess.run(
                [sys.executable, "-I", "-B", self.flood.__file__, "check", str(source), str(source)],
                capture_output=True, text=True, check=False,
            )
            self.assertEqual(result.returncode, 1)
            self.assertNotIn("private-value", result.stderr)
            self.assertIn("flood input", result.stderr)


if __name__ == "__main__":
    unittest.main()
