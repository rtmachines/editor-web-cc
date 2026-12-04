"""Check the runbook text without Docker."""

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
    key_check = ('if ! test -L "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && test -f "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && test -s "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; '
                 "then printf 'exit 0\\n'; else printf 'exit 1\\n'; fi")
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
    key_file = runbook.KEY_FILE_TEXT
    chown = f"chown 65532 {key_file}"
    chmod = f"chmod 0400 {key_file}"
    form_check = f"perl -e '{runbook.KEY_FORM_PROGRAM}' < {key_file}"
    owner_check = f"stat -c '%a %u' {key_file}"
    old_checks = (f"stat -c '%s' {key_file}", f"grep -c -E '^[0-9a-f]{{64}}$' {key_file}")
    perl_line = "The form check runs `perl` on the Docker host."
    intro_line = "Run the steps before step 8, so `docker compose up` finds the file."
    perl_sentences = ('Before step 1, also run `perl -v`. The form check of the text block "Key file of step 6" '
                      "needs it. Install Perl from the distribution if the command fails.")
    manifest_paragraph = 'Before step 1, do the check of the text block "Manifest key file before step 1".'
    step_lines = tuple(line for line in runbook.KEY_BLOCK_STEPS if line[0] in "1234" and line[1] == ".")
    after_fence = runbook.KEY_BLOCK_STEPS[9]
    unreadable_line = runbook.KEY_BLOCK_STEPS[10]

    def section(self, text=None):
        section = self.upgrade_section(text)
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
        self.assertIn(self.form_check, commands, "Check the key file form.")
        self.assertIn(self.owner_check, commands, "Check the key file owner and mode.")
        self.assertNotRegex(block, r"stat -c '%s'|grep -c", "Remove the size check and the line count.")
        prose = " ".join(block.split())
        for text in (f"{self.intro_line} {self.perl_line}", self.after_fence, self.unreadable_line):
            self.assertIn(text, prose, f"The step 6 block lacks the sentence {text!r}.")
        self.assertEqual(re.findall(r"^\d+\. .*$", block, re.M), list(self.step_lines),
                         "The step 6 block has wrong numbered lines.")
        self.require_form_check_outputs(next(line for line in commands if line.startswith("perl ")))
        lines = [line for line in block.splitlines() if line.strip()]  # design D10.2 text (R3C-15), exact (R5C-11)
        lines = lines[next((n for n, line in enumerate(lines) if line.startswith("1. ")), len(lines)):]
        self.assertEqual(lines, list(runbook.KEY_BLOCK_STEPS), "The step 6 block differs from the approved text.")

    def require_form_check_outputs(self, command):
        wrong = runbook.key_form_check_wrong_samples(command, self.key_name)
        self.assertEqual(wrong, [], "The form check gives a wrong output for these samples.")

    def require_perl_sentences(self, text=None):
        section = self.upgrade_section(text)
        before_step_one = re.split(r"^1\. ", section, maxsplit=1, flags=re.M)[0]
        paragraphs = [" ".join(paragraph.split()) for paragraph in before_step_one.split("\n\n")]
        holders = [paragraph for paragraph in paragraphs if "Manifest key file before step 1" in paragraph]
        self.assertEqual(len(holders), 1, "Name the manifest key block in one paragraph before step 1.")
        self.assertNotIn("perl -v", holders[0], "Keep the perl -v sentences out of the manifest paragraph.")
        self.assertEqual([item for item in paragraphs if item][-1], self.perl_sentences, "Give the perl -v sentences the last paragraph before step 1.")

    def upgrade_section(self, text=None):
        if text is None:
            return runbook_heading_section("Upgrade", 3)
        with mock.patch.object(pathlib.Path, "read_text", return_value=text):
            return runbook_heading_section("Upgrade", 3)

    def runbook_text(self):
        commands = f"{self.chown}\n{self.chmod}\n{self.form_check}\n{self.owner_check}"
        first, second, third, fourth = self.step_lines
        steps = "\n\n".join([
            first, f"```bash\n{self.chown}\n{self.chmod}\n```",
            second, f"```bash\n{self.form_check}\n```", self.after_fence, self.unreadable_line,
            third, f"```bash\n{self.owner_check}\n```", "\n".join((fourth, *runbook.KEY_BLOCK_STEPS[-2:]))])
        return (f"### Upgrade\n\n{self.manifest_paragraph}\n\n{self.perl_sentences}\n\n1. Read the release notes.\n\n"
                f"{self.heading} (ADR-0236):\nThis block checks the file. {self.intro_line} {self.perl_line}\n\n"
                f"{steps}\n\nInstallation of step 2 (ADR-0105):\n\n```bash\n{commands}\n```\n")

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

    def test_negative_case_missing_command_in_step_six_fails(self):
        for command, message in ((self.chown, "Set the key file owner with chown"),
                                 (self.chmod, "Set the key file mode with chmod"),
                                 (self.form_check, "Check the key file form")):
            with self.subTest(command=command):
                self.require_rejection_without_command(command, message)

    def test_negative_case_old_checks_in_step_six_fail(self):
        for old in self.old_checks:
            with self.subTest(old=old):
                text = self.runbook_text().replace(f"```bash\n{self.form_check}\n```",
                                                   f"```bash\n{self.form_check}\n{old}\n```", 1)
                with self.assertRaisesRegex(AssertionError, "Remove the size check and the line count"):
                    self.require_existing_key_file_checks(text)

    def test_negative_case_changed_form_check_in_step_six_fails(self):
        for old, new in (("\\A", ""), ("\\z", ""), ("\\z", "$"), ("{64}", "{64,}"), ("valid", "ok")):
            with self.subTest(old=old, new=new):
                text = self.runbook_text().replace(self.form_check, self.form_check.replace(old, new, 1))
                with self.assertRaisesRegex(AssertionError, "Check the key file form"):
                    self.require_existing_key_file_checks(text)

    def test_negative_case_wrong_sentences_and_lines_in_step_six_fail(self):
        lacks, approved = "lacks the sentence", "differs from the approved text"
        for old, new, message in (
                (self.perl_line, "", lacks), (self.after_fence, "", lacks), (self.unreadable_line, "", lacks),
                (self.step_lines[1], "2. Check it:", "wrong numbered lines"),
                (self.chmod, f"{self.chmod}\nchmod 0644 {self.key_file}", approved),
                (self.owner_check, f"{self.owner_check}\ntrue", approved),
                (self.unreadable_line, f"{self.unreadable_line}\nRun it twice.", approved)):
            with self.subTest(old=old, new=new):
                text = self.runbook_text().replace(old, new, 1)
                with self.assertRaisesRegex(AssertionError, message):
                    self.require_existing_key_file_checks(text)

    def test_negative_case_form_check_gives_a_wrong_output_fails(self):
        check = self.form_check
        wrong = [check.replace(old, new) for old, new in (
            ("\\A", ""), ("\\z", ""), ("\\z", "$"), ("{64}", "{64,}"), ("[0-9a-f]", "[0-9a-fA-F]"),
            ("exit 1", "exit 0"), ("sysread STDIN", "read STDIN"))]
        wrong += ["cat " + self.key_file, check + "; cat " + self.key_file]
        for command in wrong:
            with self.subTest(command=command):
                with self.assertRaisesRegex(AssertionError, "wrong output"):
                    self.require_form_check_outputs(command)

    def test_negative_case_wrong_perl_sentences_before_step_one_fail(self):
        text = self.runbook_text()
        merged = text.replace(f"\n\n{self.perl_sentences}", f" {self.perl_sentences}", 1)
        cases = ((text.replace(self.perl_sentences, "", 1), "Give"), (text.replace("Before step 1, also run `perl -v`. ", "", 1), "Give"), (merged, "Keep"))
        for changed, message in cases:
            with self.assertRaisesRegex(AssertionError, f"{message} the perl -v sentences"):
                self.require_perl_sentences(changed)

    def test_fixture_text_passes_the_checks_and_the_samples(self):
        self.require_existing_key_file_checks(self.runbook_text())
        self.require_perl_sentences(self.runbook_text())

    def test_runbook_checks_the_existing_key_file_in_step_six(self):
        self.require_perl_sentences()
        self.require_existing_key_file_checks()


class CreatePlcCredentialKeyRunbookTests(unittest.TestCase):
    heading = "Create a new PLC credential key"
    secret_link = "[Create the secret files](#create-the-secret-files)"
    create_key = (r"""new=$(mktemp "${RECIPE_SECRETS_DIR:?}/plc_credential_key.new.XXXXXX") && openssl rand -hex 32 > "${new:?}" && test "$(perl -e 'my $d = ""; while (1) { my $n = sysread STDIN, $d, 4096, length $d; defined $n or do { print "unreadable\n"; exit 1 }; $n or last } print $d =~ /\A[0-9a-f]{64}\n?\z/ ? "valid\n" : "invalid\n"' < "${new:?}")" = valid && chown 65532 "${new:?}" && chmod 0400 "${new:?}" && ln -T -- "${new:?}" "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && rm -- "${new:?}" && printf 'created\n'""")
    create_key_block = f"```bash\n{create_key}\n```\n\n"
    restart = "Run the check of the PLC credential key again, at the place where it failed."
    copy_search = "Search every copy of the secret files for `plc_credential_key`."
    password_stop = ("Tell the persons with the permission `MachineManage` "
                     "to enter no PLC password")
    stop_until = "until the upgrade ends."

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
        search = re.search(r"(?im)^\d+\. (?:search|check|look)\b[^.!?]*?\b(?:every|each|all)\s+cop(?:y|ies)\s+"
                           r"of\s+(?:the\s+)?secret\s+files\b", prose[:link.start()])
        self.assertIsNotNone(search, "Search every copy in a numbered step before creating a key.")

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
        self.assertLess(search_line, stop_line, "Search the copies before the MachineManage password stop.")
        self.assertIn(f"{self.password_stop} {self.stop_until}", lines[stop_line],
                      "Keep the MachineManage password stop until the upgrade ends.")
        after_stop = "\n".join(lines[stop_line + 1:])
        self.assertTrue(any(re.search(query, block) for block in runbook_bash_blocks(after_stop)),
                        stop_message)

        prose = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", " ".join(prose.split())).replace("`", "")
        restart = re.search(r"(?i)\brun the check of the PLC credential key again, at the place where it failed\.", prose)
        self.assertIsNotNone(restart, "Run the key check again at the place where it failed.")
        entry = re.search(r"(?i)\b(?:after the upgrade|when the upgrade (?:ends|is complete))\b"
                          r"[^.!?]*\b(?:enter|re-?enter)s?\b[^.!?]*\bpassword\b[^.!?]*", prose)
        self.assertIsNotNone(entry, "Enter the PLC password after the upgrade.")
        self.assertRegex(entry.group(), r"\bMachineManage\b", "Require MachineManage to enter the password.")
        self.assertLess(restart.end(), entry.start(), "Put the password entry after the restart.")

    def runbook_text(self):
        return (f"### {self.heading}\n\n1. {self.copy_search}\n"
                f"2. {self.password_stop} {self.stop_until}\n"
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

    def test_negative_case_unnumbered_search_fails(self):
        self.require_rejection(f"1. {self.copy_search}", self.copy_search, "Search every copy in a numbered step")

    def test_negative_case_search_after_password_stop_fails(self):
        self.require_rejection(
            f"1. {self.copy_search}\n2. {self.password_stop} {self.stop_until}",
            f"1. {self.password_stop} {self.stop_until}\n2. {self.copy_search}",
            "Search the copies before the MachineManage password stop",
        )

    def test_negative_case_password_stop_until_end_of_section_fails(self):
        self.require_rejection(self.stop_until, "until the end of this section.",
                               "Keep the MachineManage password stop until the upgrade ends")

    def test_negative_case_missing_secret_files_link_fails(self):
        self.require_rejection(self.secret_link, "Create the secret files", "Link to #create-the-secret-files")

    def test_negative_case_missing_key_creation_block_fails(self):
        self.require_rejection(self.create_key_block, "", "Create the PLC credential key before the SELECT block")

    def test_negative_case_wrong_password_query_fails(self):
        self.require_rejection("IS NOT NULL", "IS NULL", "Query the machines with password_sealed IS NOT NULL")

    def test_negative_case_query_without_archive_filter_fails(self):
        self.require_rejection("  AND machine.archived_at IS NULL\n", "", "Limit the query to live machines")

    def test_negative_case_password_stop_after_restart_fails(self):
        stop = f"2. {self.password_stop} {self.stop_until}"
        text = self.runbook_text().replace(stop + "\n", "")
        text = text.replace(self.restart, f"{self.restart}\n{stop}")
        with self.assertRaisesRegex(AssertionError, "Put the MachineManage password stop before the SELECT block"):
            self.require_recovery_steps(text)

    def test_negative_case_wrong_restart_point_fails(self):
        self.require_rejection("at the place where it failed", "at step 1", "Run the key check again")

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
