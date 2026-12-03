"""Check the runbook text helpers without Docker."""

import importlib.util
import pathlib
import re
import unittest
from unittest import mock


RUNBOOK_SPEC = importlib.util.spec_from_file_location(
    "test_upgrade_runbook", pathlib.Path(__file__).with_name("test_upgrade_runbook.py"))
runbook = importlib.util.module_from_spec(RUNBOOK_SPEC)
RUNBOOK_SPEC.loader.exec_module(runbook)

runbook_deleted_service_starts = runbook.runbook_deleted_service_starts
runbook_inline_code_spans = runbook.runbook_inline_code_spans
runbook_bash_blocks = runbook.runbook_bash_blocks
runbook_heading_section = runbook.runbook_heading_section
runbook_fence_lines = runbook.runbook_fence_lines


class RunbookDeletedServiceStartsTests(unittest.TestCase):
    def test_command_substitutions_keep_forbidden_calls(self):
        cases = (('out="$(docker compose start app)"', 'Run `{command}`.'),
                 ('x=`docker compose start app`', '```bash\n{command}\n```'),
                 ('echo "$(docker compose start app)"', 'Run `{command}`.'))
        for command, template in cases:
            with self.subTest(command=command):
                self.assertEqual(runbook_deleted_service_starts(
                    template.format(command=command)), [command])

    def test_docker_global_options_keep_forbidden_compose_calls(self):
        commands = ("docker --context x compose start app",
                    "docker -c x compose start app",
                    "docker --host=unix:///x compose restart backup",
                    "docker -H x compose start app")
        for command in commands:
            with self.subTest(command=command):
                self.assertEqual(runbook_deleted_service_starts(f"Run `{command}`."), [command])

    def test_docker_global_options_allow_compose_logs(self):
        command = "docker --context x compose logs app"
        self.assertEqual(runbook_deleted_service_starts(f"Run `{command}`."), [])

    def test_global_options_before_start_and_restart(self):
        options = ("--project-name", "-p", "-f", "--file", "--profile", "--ansi",
                   "--env-file", "--project-directory", "--progress", "--parallel")
        for option in options:
            forms = (f"{option} x", f"{option}=x") if option.startswith("--") else (f"{option} x",)
            for form in forms:
                for subcommand in ("start", "restart"):
                    command = f"docker compose {form} {subcommand} proxy backup"
                    with self.subTest(command=command):
                        self.assertEqual(runbook_deleted_service_starts(f"Run `{command}`."), [command])

    def test_forbidden_commands_and_each_compose_pair(self):
        commands = ("docker compose -f x start app",
                    "docker compose --profile=x start backup",
                    "docker compose restart app",
                    "docker compose -p x restart proxy backup",
                    "docker compose start proxy backup && echo ok",
                    "docker-compose --compatibility restart backup",
                    "docker compose logs app && docker compose restart app",
                    "docker-compose start app && docker compose restart backup")
        for command in commands:
            with self.subTest(command=command):
                self.assertEqual(runbook_deleted_service_starts(f"Run `{command}`."), [command])

    def test_commands_in_fences_with_any_info_string(self):
        command = "docker compose start app"
        for info in ("", "text", "sql", "yaml", "bash"):
            for marker in ("```", "~~~"):
                with self.subTest(info=info, marker=marker):
                    section = f"{marker}{info}\n{command}\n{marker}"
                    self.assertEqual(runbook_deleted_service_starts(section), [command])

    def test_fenced_lines_join_at_a_final_backslash(self):
        command = "docker compose \\\n  start app"
        for info in ("text", "bash"):
            with self.subTest(info=info):
                section = f"```{info}\n{command}\n```"
                self.assertEqual(runbook_deleted_service_starts(section), [command.replace("\\\n", "")])

    def test_allowed_commands(self):
        commands = ("docker compose start", "docker compose restart",
                    "docker compose up -d --no-deps app", "docker compose start proxy",
                    "docker compose logs --no-color app backup > start.txt",
                    "docker compose -f /srv/start/app/compose.yaml rm -s -f app",
                    "docker compose -f 'start app' rm -s -f app",
                    "docker compose start app-copy backup-copy")
        for command in commands:
            with self.subTest(command=command):
                self.assertEqual(runbook_deleted_service_starts(f"Run `{command}`."), [])

    def test_shell_operators_end_the_service_list(self):
        for operator in ("&&", "||", ";", "|"):
            command = f"docker compose start proxy {operator} echo app backup"
            with self.subTest(operator=operator):
                self.assertEqual(runbook_deleted_service_starts(f"Run `{command}`."), [])

    def test_redirections_keep_later_services(self):
        for operator in (">", ">start.txt", "<", "<start.txt"):
            command = f"docker compose start proxy {operator} echo app backup"
            with self.subTest(operator=operator):
                self.assertEqual(runbook_deleted_service_starts(f"Run `{command}`."), [command])

    def test_adjacent_shell_operators_keep_forbidden_commands(self):
        commands = ("docker compose start backup;", "docker compose start app;",
                    "docker compose start app&&echo", "$(docker compose start app)",
                    "true&&(docker compose start app);")
        for command in commands:
            with self.subTest(command=command):
                self.assertEqual(runbook_deleted_service_starts(f"Run `{command}`."), [command])

    def test_redirection_before_a_service_keeps_the_hit(self):
        command = "docker compose start >/dev/null app"
        self.assertEqual(runbook_deleted_service_starts(f"Run `{command}`."), [command])

    def test_hash_inside_a_word_keeps_the_later_command(self):
        command = "docker compose ps --filter label=a#b && docker compose start app"
        self.assertEqual(runbook_deleted_service_starts(f"Run `{command}`."), [command])

    def test_placeholders_and_input_redirections_keep_current_hits(self):
        commands = ("RECIPE_VERSION=<previous tag> docker compose start app",
                    "docker compose --env-file <file> start app",
                    "docker compose start 2>/dev/null app",
                    "docker compose exec -T db psql <dump.sql && docker compose start app >/dev/null",
                    "cat <in.txt | docker compose start app >/dev/null")
        for command in commands:
            with self.subTest(command=command):
                self.assertEqual(runbook_deleted_service_starts(f"Run `{command}`."), [command])

    def test_shell_quotes_and_whitespace_fallback(self):
        for command in ("docker compose -f 'compose file.yaml' start 'app'",
                        "docker compose start app 'unclosed"):
            with self.subTest(command=command):
                self.assertEqual(runbook_deleted_service_starts(f"Run `{command}`."), [command])


class RunbookDeletedServiceSelectionTests(unittest.TestCase):
    def test_window_subcommands_refuse_up_with_clustered_timeout(self):
        command = "docker compose up -dt 10 --no-deps"
        self.assertEqual(
            runbook_deleted_service_starts(
                f"Run `{command}`.", subcommands=("up", "create", "run", "start", "restart")),
            [command],
        )

    def test_window_subcommands_refuse_unsafe_calls(self):
        commands = ("docker compose up -d --no-deps app backup",
                    "docker compose run --rm backup sh", "docker compose up -d",
                    "docker compose up -d proxy",
                    "docker compose up -d --no-deps --wait-timeout 180",
                    "docker compose create --no-deps --pull never",
                    "docker compose run --rm --no-deps -v x:/data", "(docker compose up -d);")
        for command in commands:
            with self.subTest(command=command):
                self.assertEqual(runbook_deleted_service_starts(
                    f"Run `{command}`.", subcommands=("up", "create", "run", "start", "restart")),
                    [command])

    def test_window_subcommands_allow_safe_calls(self):
        commands = ("docker compose up -d --no-deps proxy", "docker compose start",
                    "docker compose up -d --no-deps --wait --wait-timeout 180 proxy",
                    'docker compose run --rm --no-deps -T -v '
                    '"<new volume>:/var/lib/postgresql/data" restore-volume <stamp>')
        for command in commands:
            with self.subTest(command=command):
                self.assertEqual(runbook_deleted_service_starts(
                    f"Run `{command}`.", subcommands=("up", "create", "run", "start", "restart")), [])

    def test_default_subcommands_allow_up(self):
        for command in ("docker compose up -d --no-deps app", "docker compose up -d"):
            with self.subTest(command=command):
                self.assertEqual(runbook_deleted_service_starts(f"Run `{command}`."), [])

    def test_selected_walarchive_start_has_one_hit(self):
        command = "docker compose start walarchive"
        self.assertEqual(
            runbook_deleted_service_starts(f"Run `{command}`.", services=("walarchive",)),
            [command],
        )

    def test_default_services_allow_walarchive_start(self):
        self.assertEqual(
            runbook_deleted_service_starts("Run `docker compose start walarchive`."),
            [],
        )

    def test_selected_services_allow_proxy_start(self):
        self.assertEqual(
            runbook_deleted_service_starts(
                "Run `docker compose start proxy`.", services=("app", "backup", "walarchive")),
            [],
        )


class RunbookInlineCodeSpansTests(unittest.TestCase):
    def test_list_items_end_code_spans(self):
        command = "docker compose start app"
        for marker in ("-", "*", "+", "1.", "1)", "   2."):
            for text in (f"{marker} Type a lone ` here.\n{marker} Run `{command}`.",
                         f"{marker}\tType a lone ` here.\n{marker}\tRun `{command}`.",
                         f"Text ` here.\n{marker}\nRun `{command}`."):
                with self.subTest(marker=marker, text=text):
                    self.assertEqual(runbook_inline_code_spans(text), [command])
                    self.assertEqual(runbook_deleted_service_starts(text), [command])

    def test_headings_and_table_rows_end_code_spans(self):
        command = "docker compose start app"
        for prefix in ("Text ` here\n## Heading ` x", "## Heading ` x",
                       "Text ` here\n## Heading", "| a ` b |", "   | a ` b |"):
            with self.subTest(prefix=prefix):
                tail = f"| Run `{command}` |" if "|" in prefix else f"Run `{command}`."
                text = f"{prefix}\n{tail}"
                self.assertEqual(runbook_inline_code_spans(text), [command])
                self.assertEqual(runbook_deleted_service_starts(text), [command])

    def test_wrapped_nonmarkers_keep_one_code_span(self):
        for continuation in ("--no-deps app", "-text", "*text", "+text", "1.text", "1)text"):
            with self.subTest(continuation=continuation):
                text = f"Run `docker compose up\n{continuation}`."
                self.assertEqual(runbook_inline_code_spans(text), [f"docker compose up {continuation}"])

    def test_two_spans_on_one_line(self):
        self.assertEqual(runbook_inline_code_spans("Run `first` and `second`."),
                         ["first", "second"])

    def test_spans_inside_fenced_blocks_do_not_count(self):
        for fence in ("```", "~~~"):
            with self.subTest(fence=fence):
                text = f"`before`\n  {fence}bash\nprintf `hidden`\n  {fence}\n`after`"
                self.assertEqual(runbook_inline_code_spans(text), ["before", "after"])

    def test_line_without_a_backtick_has_no_span(self):
        self.assertEqual(runbook_inline_code_spans("No code on this line."), [])

    def test_double_backtick_span(self):
        self.assertEqual(runbook_inline_code_spans("Run ``docker compose start app``."),
                         ["docker compose start app"])

    def test_span_can_hold_a_backtick(self):
        self.assertEqual(runbook_inline_code_spans("Run `` a`b ``."), ["a`b"])

    def test_unmatched_backtick_run_has_no_span(self):
        self.assertEqual(runbook_inline_code_spans("Run ``unmatched ` tail."), [])

    def test_only_an_exact_backtick_run_closes_a_span(self):
        self.assertEqual(runbook_inline_code_spans("`a``b`"), ["a``b"])

    def test_space_normalization_preserves_all_spaces_and_single_ends(self):
        self.assertEqual(runbook_inline_code_spans("`  ` ` a` `b ` `  c  `"),
                         ["  ", " a", "b ", " c "])

    def test_span_can_cross_a_line_break(self):
        for ending in ("\n", "\r\n", "\r"):
            with self.subTest(ending=ending):
                text = f"Run `docker compose{ending}start proxy backup`."
                self.assertEqual(runbook_inline_code_spans(text),
                                 ["docker compose start proxy backup"])

    def test_line_endings_become_spaces_without_collapsing_other_whitespace(self):
        text = "Run `\nfoo  \n bar\t\n` now."
        self.assertEqual(runbook_inline_code_spans(text), ["foo    bar\t"])

    def test_span_cannot_cross_a_paragraph_or_fence(self):
        for separator in ("\n\n", "\n \t\n", "\n```bash\n`hidden`\n```\n"):
            with self.subTest(separator=separator):
                self.assertEqual(runbook_inline_code_spans(f"`first{separator}second`"), [])

    def test_escaped_backtick_without_another_opener_has_no_span(self):
        # CommonMark 2.4: the escape leaves only one unescaped backtick, with no closer.
        self.assertEqual(runbook_inline_code_spans(r"\`docker compose start app`"), [])

    def test_escaped_backtick_before_an_unescaped_opener(self):
        # The first backtick is literal. The next backtick opens the span (CommonMark 2.4).
        self.assertEqual(runbook_inline_code_spans(r"Run \``docker compose start app`."),
                         ["docker compose start app"])

    def test_escaped_backslash_does_not_escape_the_opener(self):
        for count in (2, 4):
            with self.subTest(count=count):
                self.assertEqual(runbook_inline_code_spans("\\" * count + "`code`"), ["code"])
        self.assertEqual(runbook_inline_code_spans("\\" * 3 + "`code`"), [])

    def test_backslashes_inside_a_span_stay_literal(self):
        # CommonMark 6.1: a backslash cannot escape the closing backtick inside a span.
        self.assertEqual(runbook_inline_code_spans(r"`foo\`bar`"), ["foo\\"])
        self.assertEqual(runbook_inline_code_spans(r"``foo\`bar``"), [r"foo\`bar"])


class RunbookFenceTests(unittest.TestCase):
    def test_fences_keep_their_body_out_of_prose_and_inside_bash(self):
        cases = (
            ("````bash", "```\n`hidden`\n### Hidden", "````"),
            ("```bash", "```bash\n`hidden`\n### Hidden", "```"),
            ("~~~~bash", "~~~\n```\n`hidden`\n### Hidden", "~~~~"),
            ("   ````bash", "  ```\n`hidden`\n### Hidden", "   ````` \t"),
        )
        for opener, body, closer in cases:
            with self.subTest(opener=opener, body=body):
                text = f"#### Target\n`before`\n{opener}\n{body}\n{closer}\n`after`"
                self.assertEqual(runbook_inline_code_spans(text), ["before", "after"])
                self.assertEqual(runbook_bash_blocks(text), [body])
                with mock.patch.object(pathlib.Path, "read_text", return_value=text + "\n### Next"):
                    self.assertEqual(runbook_heading_section("Target", 4), text)

    def test_four_spaces_do_not_open_a_fence(self):
        text = "    ```bash\n`visible`"
        self.assertEqual(runbook_inline_code_spans(text), ["visible"])
        self.assertEqual(runbook_bash_blocks(text), [])


class RunbookHeadingSectionTests(unittest.TestCase):
    def section(self, text, title="Target", level=4):
        with mock.patch.object(pathlib.Path, "read_text", return_value=text):
            return runbook_heading_section(title, level)

    def test_text_fence_before_the_bash_block_keeps_the_scope(self):
        for fence in ("```", "~~~"):
            with self.subTest(fence=fence):
                section = f"#### Target\n  {fence}text\n# note\n  {fence}\n```bash\nprintf ok\n```"
                self.assertEqual(self.section(section + "\n### Next\n"), section)
                self.assertEqual(runbook_bash_blocks(self.section(section)), ["printf ok"])

    def test_crlf_copy_gives_the_same_section(self):
        text = "### Parent\n#### Target\n```text\n# note\n```\n##### Note\nbody\n#### Next\n"
        self.assertEqual(self.section(text.replace("\n", "\r\n")), self.section(text))

    def test_lower_level_heading_stays_in_the_scope(self):
        section = "#### Target\nbody\n##### Note\n```bash\nprintf ok\n```"
        self.assertEqual(self.section(section + "\n#### Next\n"), section)

    def test_same_or_higher_level_heading_ends_the_scope(self):
        for level in (1, 2, 3, 4):
            with self.subTest(level=level):
                self.assertEqual(self.section(f"#### Target\nbody\n{'#' * level} Next\ntail"),
                                 "#### Target\nbody")

    def test_each_level_matches_with_trailing_white_space(self):
        for level in range(1, 7):
            with self.subTest(level=level):
                section = f"{'#' * level} Target \t\nbody"
                self.assertEqual(self.section(section, level=level), section)

    def test_fenced_duplicate_and_fenced_end_do_not_change_the_scope(self):
        text = ("```text\n#### Target\n```\n#### Target\n~~~text\n"
                "#### Target\n### End\n~~~\nbody\n### Next\ntail")
        expected = "#### Target\n~~~text\n#### Target\n### End\n~~~\nbody"
        self.assertEqual(self.section(text), expected)

    def test_unclosed_fence_keeps_the_rest_of_the_file(self):
        text = "#### Target\n```text\n### Next\ntail"
        self.assertEqual(self.section(text), text)

    def test_missing_heading_fails(self):
        for text in ("### Target\n", " #### Target\n", "#### Target extra\n",
                     "```text\n#### Target\n```\n"):
            with self.subTest(text=text), self.assertRaisesRegex(AssertionError, "exactly once, found 0"):
                self.section(text)

    def test_duplicate_heading_fails_even_outside_the_first_scope(self):
        text = "#### Target\nbody\n### Next\n#### Target \t\n"
        with self.assertRaisesRegex(AssertionError, "exactly once, found 2"):
            self.section(text)


ROLLBACK_HEADING = "Roll back on the newer schema"
LOAD_COUNT_LINK = "adapter-account.md#roll-back-the-code"
DELETE_COMMAND = "docker compose rm -s -f app"
ADAPTER_WORD = re.compile(r"\badapter", re.IGNORECASE)
STOP_TEXT = "stops every adapter"
COUNT_MARKERS = ("utf8_machines", "seven load actions")
COUNT_NOT_ZERO_TEXT = "a count is not 0"
ROLL_FORWARD_COMMAND = "docker compose up -d --no-deps app"
RESTORE_LINK = "#roll-back-with-the-_premigrate-set"


def runbook_numbered_steps(section):
    """Split a section into numbered steps.

    A step keeps its indented lines, its blank lines, and its fenced blocks.
    An unindented prose line or an unindented fence ends the step.
    """
    steps = []
    open_step = False
    for line, previous, _ in runbook_fence_lines(section.splitlines()):
        if previous is not None:
            if open_step:
                steps[-1].append(line)
        elif re.match(r"^\d+\. ", line):
            steps.append([line])
            open_step = True
        elif open_step and (not line.strip() or line[0] in " \t"):
            steps[-1].append(line)
        else:
            open_step = False
    return ["\n".join(step) for step in steps]


class RunbookNumberedStepsTests(unittest.TestCase):
    def test_trailing_unindented_paragraph_is_not_in_the_last_step(self):
        section = "1. First.\n2. Last.\n   Indented continuation.\n\nThen do the steps below:\n"
        steps = runbook_numbered_steps(section)
        self.assertEqual(len(steps), 2)
        self.assertIn("Indented continuation.", steps[1])
        self.assertNotIn("Then do the steps below", steps[1])

    def test_numbered_line_inside_a_fence_does_not_start_a_step(self):
        section = "1. First.\n\n```bash\n2. not a step\n```\n\n3. Real.\n"
        steps = runbook_numbered_steps(section)
        self.assertEqual(len(steps), 2)
        self.assertNotIn("not a step", "\n".join(steps))

    def test_numbered_line_inside_an_indented_fence_stays_in_its_step(self):
        section = "1. First.\n   ```bash\n   2. not a step\n   ```\n2. Second.\n"
        steps = runbook_numbered_steps(section)
        self.assertEqual(len(steps), 2)
        self.assertIn("2. not a step", steps[0])
        self.assertTrue(steps[1].startswith("2. Second."))

    def test_indented_fenced_block_stays_in_its_step(self):
        section = "1. First.\n   ```bash\n   docker compose up\n   ```\n   After the block.\n2. Second.\n"
        steps = runbook_numbered_steps(section)
        self.assertEqual(len(steps), 2)
        self.assertIn("docker compose up", steps[0])
        self.assertIn("After the block.", steps[0])
        self.assertNotIn("docker compose up", steps[1])


class RollbackCountRunbookTests(unittest.TestCase):
    """Check the steps of the rollback to 0.8.0, before the subsection of the rollback to 0.9.0."""

    def section(self, text=None):
        if text is None:
            section = runbook_heading_section(ROLLBACK_HEADING, 4)
        else:
            with mock.patch.object(pathlib.Path, "read_text", return_value=text):
                section = runbook_heading_section(ROLLBACK_HEADING, 4)
        return section.split("\n##### ", 1)[0]

    def require_count_text(self, section):
        for text in ("utf8_machines", "encoding_entries", "three counts"):
            self.assertIn(text, section, f"the section {ROLLBACK_HEADING!r} lacks {text!r}")

    def require_link_in_load_step(self, section):
        steps = [step for step in runbook_numbered_steps(section) if "seven load actions" in step]
        self.assertTrue(steps, "no step names the seven load actions")
        for step in steps:
            self.assertIn(LOAD_COUNT_LINK, step,
                          f"the step that names the seven load actions lacks the link "
                          f"{LOAD_COUNT_LINK!r}: {' '.join(step.split())!r}")

    def require_unconditional_delete_step(self, section):
        steps = [step for step in runbook_numbered_steps(section) if DELETE_COMMAND in step]
        self.assertTrue(steps, f"no step runs {DELETE_COMMAND!r}")
        for step in steps:
            self.assertIsNone(ADAPTER_WORD.search(step),
                              f"the step that runs {DELETE_COMMAND!r} has an adapter condition: "
                              f"{' '.join(step.split())!r}")

    def require_stop_and_delete_before_counts(self, section):
        steps = runbook_numbered_steps(section)
        count_steps = [i for i, step in enumerate(steps) if any(m in step for m in COUNT_MARKERS)]
        self.assertTrue(count_steps, f"no step holds a count marker {COUNT_MARKERS!r}")
        first_count = count_steps[0]
        stop_steps = [i for i, step in enumerate(steps) if STOP_TEXT in step.lower()]
        self.assertTrue(stop_steps, f"no step stops the adapters (text {STOP_TEXT!r})")
        self.assertLess(stop_steps[0], first_count,
                        f"the step with {STOP_TEXT!r} does not come before the first count step")
        delete_steps = [i for i, step in enumerate(steps) if DELETE_COMMAND in step]
        self.assertTrue(delete_steps, f"no step runs {DELETE_COMMAND!r}")
        for index in delete_steps:
            self.assertLess(index, first_count,
                            f"the step that runs {DELETE_COMMAND!r} does not come before "
                            "the first count step")

    def require_decision_and_both_paths(self, section):
        steps = runbook_numbered_steps(section)
        self.assertTrue(any(COUNT_NOT_ZERO_TEXT in step.lower() for step in steps),
                        f"no step has the condition {COUNT_NOT_ZERO_TEXT!r}")
        self.assertTrue(any(ROLL_FORWARD_COMMAND in step for step in steps),
                        f"no step rolls forward with {ROLL_FORWARD_COMMAND!r}")
        self.assertTrue(any(RESTORE_LINK in step for step in steps),
                        f"no step holds the link {RESTORE_LINK!r}")

    def runbook_text(self, load_step_link=True, delete_condition=False,
                     stop_step=True, delete_after_counts=False,
                     roll_forward_step=True, restore_link_step=True, decision_step=True):
        link = f" Run the query of [Roll back the code]({LOAD_COUNT_LINK})." if load_step_link else ""
        condition = "At a site with an adapter, run" if delete_condition else "At each site, run"
        stop = (f"At a site with an adapter, do step 1 of [Roll back the code]({LOAD_COUNT_LINK}). "
                f"It {STOP_TEXT}.") if stop_step else "Read the site notes."
        delete = f"{condition} `{DELETE_COMMAND}`."
        counts = [
            "Run the query below. It gives `utf8_machines` and `encoding_entries`.",
            "Count the audit entries of the seven load actions." + link,
        ]
        steps = [stop, *counts, delete] if delete_after_counts else [stop, delete, *counts]
        steps.append("If all three counts are 0, start the previous `app`.")
        if decision_step:
            steps.append(f"If {COUNT_NOT_ZERO_TEXT}, do not use this path. Select one of the two paths.")
        if roll_forward_step:
            steps.append(f"To roll forward, run `{ROLL_FORWARD_COMMAND}`.")
        if restore_link_step:
            steps.append(f"To go back, use [Roll back with the _premigrate set]({RESTORE_LINK}).")
        numbered = "".join(f"{number}. {step}\n" for number, step in enumerate(steps, 1))
        return f"#### {ROLLBACK_HEADING}\n\n{numbered}\n#### Next\n"

    def test_negative_case_missing_third_count_and_link_fails(self):
        text = self.runbook_text(load_step_link=False).replace("three counts", "two counts")
        section = self.section(text)
        with self.assertRaisesRegex(AssertionError, "three counts"):
            self.require_count_text(section)
        with self.assertRaisesRegex(AssertionError, "adapter-account.md#roll-back-the-code"):
            self.require_link_in_load_step(section)

    def test_negative_case_link_in_another_step_does_not_count(self):
        section = self.section(self.runbook_text(load_step_link=False))
        self.assertIn(LOAD_COUNT_LINK, runbook_numbered_steps(section)[0])
        with self.assertRaisesRegex(AssertionError, "seven load actions"):
            self.require_link_in_load_step(section)

    def test_negative_case_second_load_step_without_the_link_fails(self):
        text = self.runbook_text().replace(
            "\n#### Next\n", "9. Count the seven load actions a second time.\n\n#### Next\n")
        section = self.section(text)
        steps = [step for step in runbook_numbered_steps(section) if "seven load actions" in step]
        self.assertEqual(len(steps), 2)
        self.assertIn(LOAD_COUNT_LINK, steps[0])
        with self.assertRaisesRegex(AssertionError, "Count the seven load actions a second time"):
            self.require_link_in_load_step(section)

    def test_negative_case_delete_step_with_adapter_condition_fails(self):
        section = self.section(self.runbook_text(delete_condition=True))
        with self.assertRaisesRegex(AssertionError, "At a site with an adapter"):
            self.require_unconditional_delete_step(section)

    def test_negative_case_delete_step_with_reworded_adapter_condition_fails(self):
        text = self.runbook_text().replace("At each site, run", "Where an adapter runs, run")
        section = self.section(text)
        with self.assertRaisesRegex(AssertionError, "Where an adapter runs"):
            self.require_unconditional_delete_step(section)

    def test_negative_case_missing_delete_step_fails(self):
        section = self.section(self.runbook_text().replace(DELETE_COMMAND, "docker compose stop app"))
        with self.assertRaisesRegex(AssertionError, "docker compose rm -s -f app"):
            self.require_unconditional_delete_step(section)

    def test_negative_case_missing_count_names_fail(self):
        section = self.section(self.runbook_text().replace("encoding_entries", "entries"))
        with self.assertRaisesRegex(AssertionError, "encoding_entries"):
            self.require_count_text(section)

    def test_negative_case_missing_stop_step_fails(self):
        section = self.section(self.runbook_text(stop_step=False))
        with self.assertRaisesRegex(AssertionError, "stops every adapter"):
            self.require_stop_and_delete_before_counts(section)

    def test_negative_case_delete_step_after_the_count_steps_fails(self):
        section = self.section(self.runbook_text(delete_after_counts=True))
        with self.assertRaisesRegex(AssertionError, "docker compose rm -s -f app.*before"):
            self.require_stop_and_delete_before_counts(section)

    def test_negative_case_missing_decision_step_fails(self):
        section = self.section(self.runbook_text(decision_step=False))
        with self.assertRaisesRegex(AssertionError, "a count is not 0"):
            self.require_decision_and_both_paths(section)

    def test_negative_case_missing_roll_forward_step_fails(self):
        section = self.section(self.runbook_text(roll_forward_step=False))
        with self.assertRaisesRegex(AssertionError, "docker compose up -d --no-deps app"):
            self.require_decision_and_both_paths(section)

    def test_negative_case_missing_restore_link_fails(self):
        section = self.section(self.runbook_text(restore_link_step=False))
        with self.assertRaisesRegex(AssertionError, "#roll-back-with-the-_premigrate-set"):
            self.require_decision_and_both_paths(section)

    def test_positive_case_synthetic_section_passes_every_check(self):
        section = self.section(self.runbook_text())
        self.require_count_text(section)
        self.require_link_in_load_step(section)
        self.require_unconditional_delete_step(section)
        self.require_stop_and_delete_before_counts(section)
        self.require_decision_and_both_paths(section)

    def test_runbook_names_three_counts(self):
        self.require_count_text(self.section())

    def test_runbook_links_the_load_count_query_in_the_load_step(self):
        self.require_link_in_load_step(self.section())

    def test_runbook_deletes_app_at_each_site(self):
        self.require_unconditional_delete_step(self.section())

    def test_runbook_stops_adapters_and_deletes_app_before_the_counts(self):
        self.require_stop_and_delete_before_counts(self.section())

    def test_runbook_decides_between_roll_forward_and_premigrate_restore(self):
        self.require_decision_and_both_paths(self.section())


COUNTS_090_HEADING = "Counts of a rollback to 0.9.0"
COUNTS_090_QUERY = re.compile(r"\brun the query\b", re.IGNORECASE)
STOP_EACH_ADAPTER = re.compile(r"\bstop each adapter\b", re.IGNORECASE)


class RollbackTo090CountRunbookTests(unittest.TestCase):
    def section(self, text=None):
        if text is None:
            return runbook_heading_section(COUNTS_090_HEADING, 5)
        with mock.patch.object(pathlib.Path, "read_text", return_value=text):
            return runbook_heading_section(COUNTS_090_HEADING, 5)

    def require_stop_and_delete_before_counts(self, section):
        steps = runbook_numbered_steps(section)
        count_steps = [i for i, step in enumerate(steps) if COUNTS_090_QUERY.search(step)]
        self.assertTrue(count_steps, "no step runs the count query")
        before = steps[:count_steps[0]]
        stop_steps = [step for step in before if STOP_EACH_ADAPTER.search(step)]
        self.assertTrue(stop_steps, "no step before the counts tells the operator to stop each adapter")
        delete_steps = [step for step in before if DELETE_COMMAND in step]
        self.assertTrue(delete_steps, f"no step before the counts runs {DELETE_COMMAND!r}")

    def runbook_text(self, stop_step=True, delete_step=True, order_after_counts=False):
        stop = "Stop each adapter. Do step 1 of [Roll back the code](adapter-account.md#roll-back-the-code)."
        delete = f"At each site, run `{DELETE_COMMAND}`."
        count = "Run the query below. It counts the two kinds of row."
        before = [step for step, keep in ((stop, stop_step), (delete, delete_step)) if keep]
        steps = [count, *before] if order_after_counts else [*before, count]
        steps.append("Write the two results into the change log.")
        numbered = "".join(f"{number}. {step}\n" for number, step in enumerate(steps, 1))
        return f"##### {COUNTS_090_HEADING}\n\n{numbered}\n#### Next\n"

    def test_negative_case_missing_stop_step_fails(self):
        section = self.section(self.runbook_text(stop_step=False))
        with self.assertRaisesRegex(AssertionError, "stop each adapter"):
            self.require_stop_and_delete_before_counts(section)

    def test_negative_case_missing_delete_step_fails(self):
        section = self.section(self.runbook_text(delete_step=False))
        with self.assertRaisesRegex(AssertionError, "docker compose rm -s -f app"):
            self.require_stop_and_delete_before_counts(section)

    def test_negative_case_steps_after_the_count_step_fail(self):
        section = self.section(self.runbook_text(order_after_counts=True))
        with self.assertRaisesRegex(AssertionError, "before the counts"):
            self.require_stop_and_delete_before_counts(section)

    def test_negative_case_no_count_step_fails(self):
        text = self.runbook_text().replace("Run the query below", "Count the rows")
        with self.assertRaisesRegex(AssertionError, "no step runs the count query"):
            self.require_stop_and_delete_before_counts(self.section(text))

    def test_negative_case_runbook_without_steps_1_and_2_fails(self):
        text = (pathlib.Path(runbook.__file__).resolve().parents[2] / "docs" / "ops"
                / "runbook.md").read_text(encoding="utf-8")
        start = text.index(f"##### {COUNTS_090_HEADING}")
        head, tail = text[:start], text[start:]
        for number in (1, 2):
            tail = re.sub(rf"^{number}\. .*(?:\n {{3}}.*)*\n", "", tail, count=1, flags=re.MULTILINE)
        self.assertNotIn(DELETE_COMMAND, tail.split("```bash", 1)[0])
        section = self.section(head + tail)
        with self.assertRaisesRegex(AssertionError, "stop each adapter"):
            self.require_stop_and_delete_before_counts(section)

    def test_positive_case_synthetic_section_passes(self):
        self.require_stop_and_delete_before_counts(self.section(self.runbook_text()))

    def test_runbook_stops_adapters_and_deletes_app_before_the_two_counts(self):
        self.require_stop_and_delete_before_counts(self.section())


class RecoveryAdapterEntryRunbookTests(unittest.TestCase):
    headings = ("Restore into production", "Recover from the WAL archive")
    adapter_link = "](adapter-account.md#restore-the-database)"
    from_step_four = "come from step 4"
    return_to_step_five = "step 5 of that section"

    def section(self, heading, text=None):
        if text is None:
            return runbook_heading_section(heading, 3)
        with mock.patch.object(pathlib.Path, "read_text", return_value=text):
            return runbook_heading_section(heading, 3)

    def require_adapter_entry(self, heading, text=None):
        before_step_one = []
        for line, previous, fence in runbook_fence_lines(self.section(heading, text).splitlines()):
            if previous is not None or fence is not None:
                continue
            if line.startswith("1. "):
                break
            before_step_one.append(line)
        else:
            self.fail(f"The section {heading!r} lacks step 1.")
        introduction = " ".join(" ".join(before_step_one).split())
        for marker in (self.adapter_link, self.from_step_four, self.return_to_step_five):
            self.assertIn(marker, introduction, f"The section {heading!r} lacks {marker!r} before step 1.")

    def runbook_text(self, changed_heading=None, misplaced_marker=None):
        sections = []
        for heading in self.headings:
            introduction = [
                f"At a site with an adapter, start at [Restore the database{self.adapter_link}.",
                f"If you {self.from_step_four} of that section, continue at step 1 below.",
                f"After the last step, return to {self.return_to_step_five}.",
            ]
            first_step = "1. Start the recovery."
            if heading == changed_heading:
                misplaced = next(line for line in introduction if misplaced_marker in line)
                introduction.remove(misplaced)
                first_step += " " + misplaced
            paragraph = "\n".join(introduction)
            sections.append(f"### {heading}\n\n{paragraph}\n\n{first_step}\n\n")
        return "".join(sections)

    def require_rejection_when_marker_is_in_step_one(self, marker):
        for heading in self.headings:
            with self.subTest(heading=heading):
                text = self.runbook_text(changed_heading=heading, misplaced_marker=marker)
                with self.assertRaisesRegex(AssertionError, re.escape(marker) + r".*before step 1"):
                    self.require_adapter_entry(heading, text)

    def test_negative_case_missing_adapter_link_before_step_one_fails(self):
        self.require_rejection_when_marker_is_in_step_one(self.adapter_link)

    def test_negative_case_missing_step_four_text_before_step_one_fails(self):
        self.require_rejection_when_marker_is_in_step_one(self.from_step_four)

    def test_negative_case_missing_step_five_text_before_step_one_fails(self):
        self.require_rejection_when_marker_is_in_step_one(self.return_to_step_five)

    def test_positive_case_synthetic_recovery_sections_pass(self):
        text = self.runbook_text()
        for heading in self.headings:
            self.require_adapter_entry(heading, text)

    def require_adapter_restore_steps(self):
        heading = "Restore the database"
        guide_path = pathlib.Path(__file__).resolve().parents[2] / "docs" / "ops" / "adapter-account.md"
        steps = runbook_numbered_steps(runbook_heading_section(heading, 2, guide_path))
        self.assertGreaterEqual(len(steps), 4, f"{heading} lacks step 4.")
        self.assertTrue(steps[3].startswith("4. "), f"{heading} must number its fourth step 4.")
        restore_step = "\n".join(
            line for line, previous, fence in runbook_fence_lines(steps[3].splitlines())
            if previous is None and fence is None
        )
        for anchor in ("restore-into-production", "recover-from-the-wal-archive"):
            link = f"](runbook.md#{anchor})"
            self.assertIn(link, restore_step, f"{heading} step 4 lacks {link!r}.")
        self.assertTrue(len(steps) >= 5 and steps[4].startswith("5. "),
                        f"{heading} must have step 5 immediately after step 4.")

    def require_recovery_cross_references(self):
        for heading in self.headings:
            self.require_adapter_entry(heading)
        self.require_adapter_restore_steps()

    def test_negative_case_inserted_adapter_step_moves_the_restore(self):
        guide = (
            "## Restore the database\n\n"
            "1. Stop load requests.\n"
            "2. Stop every adapter.\n"
            "3. Wait for each load to end.\n"
            "4. Check the backup set.\n"
            "5. Run [Restore into production](runbook.md#restore-into-production)\n"
            "   or [Recover from the WAL archive](runbook.md#recover-from-the-wal-archive).\n"
            "6. Check that the app is healthy.\n"
        )
        runbook_text = self.runbook_text()

        def read_text(path, **_):
            return guide if path.name == "adapter-account.md" else runbook_text

        with mock.patch.object(pathlib.Path, "read_text", autospec=True, side_effect=read_text):
            with self.assertRaisesRegex(AssertionError, "Restore the database step 4 lacks"):
                self.require_recovery_cross_references()

    def test_runbook_and_adapter_guide_agree_on_recovery_steps(self):
        self.require_recovery_cross_references()


class UpgradeKeyCheckRunbookTests(unittest.TestCase):
    key_check = 'test -s "$RECIPE_SECRETS_DIR/plc_credential_key"'
    stop_text = "Stop the upgrade if the check fails."
    backup_link = "[Copy the backups off site](#copy-the-backups-off-site)"
    recovery_link = "[Create a new PLC credential key](#create-a-new-plc-credential-key)"

    def section(self, text=None):
        if text is None:
            return runbook_heading_section("Upgrade", 3)
        with mock.patch.object(pathlib.Path, "read_text", return_value=text):
            return runbook_heading_section("Upgrade", 3)

    def require_key_check(self, text=None):
        introduction = []
        prose = []
        for line, previous, fence in runbook_fence_lines(self.section(text).splitlines()):
            if previous is None and fence is None:
                if line.startswith("1. "):
                    break
                prose.append(line)
            introduction.append(line)
        else:
            self.fail("The Upgrade section lacks step 1.")
        self.assertIn(self.key_check, "\n".join(introduction), "Check the PLC credential key before step 1.")
        prose = " ".join(" ".join(prose).split())
        self.assertRegex(prose, r"(?i)\b(?:stop|do not start|do not continue) (?:the|this) upgrade\b",
                         "Tell the operator to stop the upgrade before step 1.")
        self.assertRegex(prose, r"\[[^\]]+\]\(#copy-the-backups-off-site\)",
                         "Link to #copy-the-backups-off-site before step 1.")
        self.assertRegex(prose, r"\[[^\]]+\]\(#create-a-new-plc-credential-key\)",
                         "Link to #create-a-new-plc-credential-key before step 1.")

    def runbook_text(self):
        return (f"### Upgrade\n\nRun `{self.key_check}`.\n{self.stop_text}\n"
                f"See {self.backup_link}.\nSee {self.recovery_link}.\n\n1. Read the release notes.")

    def test_negative_case_wrong_key_file_fails(self):
        text = self.runbook_text().replace("plc_credential_key", "backup_manifest_key")
        text += f" Run `{self.key_check}`."
        with self.assertRaisesRegex(AssertionError, "Check the PLC credential key before step 1"):
            self.require_key_check(text)

    def test_negative_case_no_stop_before_step_one_fails(self):
        text = self.runbook_text().replace(self.stop_text + "\n", "") + " " + self.stop_text
        with self.assertRaisesRegex(AssertionError, "stop the upgrade before step 1"):
            self.require_key_check(text)

    def test_negative_case_no_backup_link_before_step_one_fails(self):
        text = self.runbook_text().replace(self.backup_link, "Copy the backups off site")
        text += f" See {self.backup_link}."
        with self.assertRaisesRegex(AssertionError, "#copy-the-backups-off-site before step 1"):
            self.require_key_check(text)

    def test_negative_case_no_recovery_link_before_step_one_fails(self):
        text = self.runbook_text().replace(self.recovery_link, "Create a new PLC credential key")
        text += f" See {self.recovery_link}."
        with self.assertRaisesRegex(AssertionError, "#create-a-new-plc-credential-key before step 1"):
            self.require_key_check(text)

    def test_runbook_has_plc_credential_key_check_before_step_one(self):
        self.require_key_check()


class UpgradeStepSixKeyFileRunbookTests(unittest.TestCase):
    heading = "Key file of step 6"
    key_name = "plc_credential_key"
    key_file = f'"$RECIPE_SECRETS_DIR/{key_name}"'
    chown = f"chown 65532 {key_file}"
    chmod = f"chmod 0400 {key_file}"
    size_check = f"stat -c '%s' {key_file}"
    form_check = f"grep -c -E '^[0-9a-f]{{64}}$' {key_file}"

    def section(self, text=None):
        if text is None:
            section = runbook_heading_section("Upgrade", 3)
        else:
            with mock.patch.object(pathlib.Path, "read_text", return_value=text):
                section = runbook_heading_section("Upgrade", 3)

        in_block = False
        block = []
        for line, previous, fence in runbook_fence_lines(section.splitlines()):
            if previous is None and fence is None:
                if not in_block and re.fullmatch(rf"{self.heading}(?: \(ADR-.*\))?:\s*", line):
                    in_block = True
                    continue
                if in_block and re.match(r"^#{1,6} |^[A-Z].* \(ADR-.*\):\s*$", line):
                    break
            if in_block:
                block.append(line)
        self.assertTrue(in_block, f"The Upgrade section lacks {self.heading!r}.")
        return "\n".join(block)

    def require_existing_key_file_checks(self, text=None):
        block = self.section(text)
        self.assertNotRegex(block, r"\bopenssl\s+rand\b", "Remove openssl rand from the step 6 block.")
        self.assertNotIn("SettingChanged", block, "Remove SettingChanged from the step 6 block.")
        commands = runbook_inline_code_spans(block)
        key_path = (rf'"(?:[^"\n]*/)?{self.key_name}"'
                    rf"|'(?:[^'\n]*/)?{self.key_name}'"
                    rf"""|(?:[^\s"'<>|&();]*/)?{self.key_name}""")
        redirect = rf">>?[ \t]*(?:{key_path})(?=$|[\s<>|&();])"
        write_message = "Remove writes to the PLC credential key file from step 6."
        for bash in runbook_bash_blocks(block):
            for line in bash.replace("\\\n", "").splitlines():
                self.assertNotRegex(line, redirect, write_message)
                for command in runbook.docker_calls.shell_commands(line):
                    if pathlib.PurePosixPath(command[0]).name == "tee":
                        targets = [pathlib.PurePosixPath(path).name for path in command[1:]]
                        self.assertNotIn(self.key_name, targets, write_message)
            commands.extend(line.strip() for line in bash.splitlines())
        self.assertIn(self.chown, commands, "Set the key file owner with chown.")
        self.assertIn(self.chmod, commands, "Set the key file mode with chmod.")
        self.assertIn(self.size_check, commands, "Check the key file size.")
        self.assertIn(self.form_check, commands, "Check the key file form.")

    def runbook_text(self):
        commands = f"{self.chown}\n{self.chmod}\n{self.size_check}\n{self.form_check}"
        return (f"### Upgrade\n\n{self.heading} (ADR-0236):\n\n```bash\n{commands}\n```\n\n"
                f"Installation of step 2 (ADR-0105):\n\n```bash\n{commands}\n```\n")

    def require_rejection_without_command(self, command, message):
        text = self.runbook_text().replace(command + "\n", "", 1)
        with self.assertRaisesRegex(AssertionError, message):
            self.require_existing_key_file_checks(text)

    def test_negative_case_openssl_rand_in_step_six_fails(self):
        text = self.runbook_text().replace("```bash\n", "```bash\nopenssl rand -hex 32\n", 1)
        with self.assertRaisesRegex(AssertionError, "Remove openssl rand"):
            self.require_existing_key_file_checks(text)

    def test_negative_case_writes_to_key_file_in_step_six_fail(self):
        commands = (
            f"head -c 32 /dev/urandom | od -An -tx1 > {self.key_file}",
            "printf '%s' key >>${RECIPE_SECRETS_DIR}/plc_credential_key",
            f"printf '%s' key | tee {self.key_file}",
            f"printf '%s' key | tee -a other-file {self.key_file}",
        )
        for command in commands:
            with self.subTest(command=command):
                text = self.runbook_text().replace("```bash\n", f"```bash\n{command}\n", 1)
                with self.assertRaisesRegex(AssertionError, "writes to the PLC credential key file"):
                    self.require_existing_key_file_checks(text)

    def test_negative_case_setting_changed_in_step_six_fails(self):
        text = self.runbook_text().replace("```bash", "The audit entry is `SettingChanged`.\n\n```bash", 1)
        with self.assertRaisesRegex(AssertionError, "Remove SettingChanged"):
            self.require_existing_key_file_checks(text)

    def test_negative_case_missing_chown_in_step_six_fails(self):
        self.require_rejection_without_command(self.chown, "Set the key file owner with chown")

    def test_negative_case_missing_chmod_in_step_six_fails(self):
        self.require_rejection_without_command(self.chmod, "Set the key file mode with chmod")

    def test_negative_case_missing_size_check_in_step_six_fails(self):
        self.require_rejection_without_command(self.size_check, "Check the key file size")

    def test_negative_case_missing_form_check_in_step_six_fails(self):
        self.require_rejection_without_command(self.form_check, "Check the key file form")

    def test_runbook_checks_the_existing_key_file_in_step_six(self):
        self.require_existing_key_file_checks()


class CreatePlcCredentialKeyRunbookTests(unittest.TestCase):
    heading = "Create a new PLC credential key"
    secret_link = "[Create the secret files](#create-the-secret-files)"
    create_key = '( umask 077 && openssl rand -hex 32 > "$RECIPE_SECRETS_DIR/plc_credential_key" )'
    create_key_block = f"```bash\n{create_key}\n```\n\n"
    restart = "Start the upgrade again at the check before step 1."
    password_stop = ("Tell the persons with the permission `MachineManage` "
                     "to enter no PLC password until the end of this section.")

    def section(self, text=None):
        if text is None:
            return runbook_heading_section(self.heading, 3)
        with mock.patch.object(pathlib.Path, "read_text", return_value=text):
            return runbook_heading_section(self.heading, 3)

    def require_recovery_steps(self, text=None):
        section = self.section(text)
        lines = section.splitlines()
        prose = "\n".join(line if previous is None and fence is None else ""
                          for line, previous, fence in runbook_fence_lines(lines))
        link = re.search(r"\[[^\]]+\]\(#create-the-secret-files\)", prose)
        self.assertIsNotNone(link, "Link to #create-the-secret-files.")
        search = re.search(r"(?i)\b(?:search|check|look)\b[^.!?]*?\b(?:every|each|all)\s+cop(?:y|ies)\s+"
                           r"of\s+(?:the\s+)?secret\s+files\b", prose[:link.start()])
        self.assertIsNotNone(search, "Search every copy before creating a key.")

        query = (r"(?is)\bSELECT\b[^;]*\b(?:FROM|JOIN)\s+(?:public\.)?plc_connection\b[^;]*"
                 r"\bWHERE\s+\(?\s*(?:\w+\.)?password_sealed\s+IS\s+NOT\s+NULL\b")
        blocks = runbook_bash_blocks(section)
        query_index = next((index for index, block in enumerate(blocks) if re.search(query, block)), None)
        self.assertIsNotNone(query_index, "Query the machines with password_sealed IS NOT NULL.")
        live_query = query + r"\s+AND\s+machine\.archived_at\s+IS\s+NULL\b"
        self.assertIsNotNone(re.search(live_query, blocks[query_index]),
                             "Limit the query to live machines with machine.archived_at IS NULL.")
        search_line = prose.count("\n", 0, search.end())
        first_block_after_search = len(runbook_bash_blocks("\n".join(lines[:search_line])))
        commands = [line.strip() for block in blocks[first_block_after_search:query_index]
                    for line in block.splitlines()]
        self.assertIn(self.create_key, commands, "Create the PLC credential key before the SELECT block.")

        stop_line = next(
            (index for index, (line, previous, fence) in enumerate(runbook_fence_lines(lines))
             if previous is None and fence is None and self.password_stop in line),
            None,
        )
        stop_message = "Put the MachineManage password stop before the SELECT block."
        self.assertIsNotNone(stop_line, stop_message)
        after_stop = "\n".join(lines[stop_line + 1:])
        self.assertTrue(any(re.search(query, block) for block in runbook_bash_blocks(after_stop)),
                        stop_message)

        prose = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", " ".join(prose.split())).replace("`", "")
        restart = re.search(r"(?i)\b(?:start|restart|resume) (?:the )?upgrade(?: again)? (?:at|from)\b"
                            r"[^.!?]*\bcheck\b[^.!?]*\bbefore step 1\b", prose)
        self.assertIsNotNone(restart, "Restart the upgrade at the check before step 1.")
        entry = re.search(r"(?i)\b(?:after the upgrade|when the upgrade (?:ends|is complete))\b"
                          r"[^.!?]*\b(?:enter|re-?enter)s?\b[^.!?]*\bpassword\b[^.!?]*", prose)
        self.assertIsNotNone(entry, "Enter the PLC password after the upgrade.")
        self.assertRegex(entry.group(), r"\bMachineManage\b", "Require MachineManage to enter the password.")
        self.assertLess(restart.end(), entry.start(), "Put the password entry after the restart.")

    def runbook_text(self):
        return (f"### {self.heading}\n\n{self.password_stop}\n"
                "Search every copy of the secret files for `plc_credential_key`.\n"
                f"If none has the key, follow {self.secret_link} for this file.\n\n"
                f"{self.create_key_block}"
                "```bash\ndocker compose exec -T -u postgres db psql -d recipe -v ON_ERROR_STOP=1 <<'SQL'\n"
                "SELECT machine.code FROM plc_connection\n"
                "JOIN machine ON machine.id = plc_connection.machine_id\n"
                "WHERE plc_connection.password_sealed IS NOT NULL\n"
                "  AND machine.archived_at IS NULL\nORDER BY machine.code;\nSQL\n```\n\n"
                f"{self.restart}\n"
                "After the upgrade, a person with `MachineManage` enters the password for each listed machine.\n")

    def require_rejection(self, old, new, message):
        with self.assertRaisesRegex(AssertionError, message):
            self.require_recovery_steps(self.runbook_text().replace(old, new))

    def test_negative_case_search_of_one_copy_fails(self):
        self.require_rejection("every copy", "one copy", "Search every copy")

    def test_negative_case_missing_secret_files_link_fails(self):
        self.require_rejection(self.secret_link, "Create the secret files", "Link to #create-the-secret-files")

    def test_negative_case_missing_key_creation_block_fails(self):
        self.require_rejection(self.create_key_block, "", "Create the PLC credential key before the SELECT block")

    def test_negative_case_wrong_password_query_fails(self):
        self.require_rejection("IS NOT NULL", "IS NULL", "Query the machines with password_sealed IS NOT NULL")

    def test_negative_case_query_without_archive_filter_fails(self):
        self.require_rejection("  AND machine.archived_at IS NULL\n", "", "Limit the query to live machines")

    def test_negative_case_password_stop_after_restart_fails(self):
        text = self.runbook_text().replace(self.password_stop + "\n", "")
        text = text.replace(self.restart, f"{self.restart}\n{self.password_stop}")
        with self.assertRaisesRegex(AssertionError, "Put the MachineManage password stop before the SELECT block"):
            self.require_recovery_steps(text)

    def test_negative_case_wrong_restart_point_fails(self):
        self.require_rejection("the check before step 1", "step 1", "Restart the upgrade at the check before step 1")

    def test_negative_case_password_entry_without_machine_manage_fails(self):
        self.require_rejection(" with `MachineManage`", "", "Require MachineManage")

    def test_negative_case_password_entry_before_upgrade_ends_fails(self):
        self.require_rejection("After the upgrade", "During the upgrade", "Enter the PLC password after the upgrade")

    def test_negative_case_password_entry_before_restart_fails(self):
        text = self.runbook_text().replace(self.restart + "\n", "") + self.restart
        with self.assertRaisesRegex(AssertionError, "Put the password entry after the restart"):
            self.require_recovery_steps(text)

    def test_positive_case_synthetic_key_recovery_passes(self):
        self.require_recovery_steps(self.runbook_text())

    def test_runbook_has_plc_credential_key_recovery_steps(self):
        self.require_recovery_steps()


if __name__ == "__main__":
    unittest.main()
