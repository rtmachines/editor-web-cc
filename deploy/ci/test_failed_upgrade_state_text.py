"""Check the state of `.env` after a failed upgrade in the runbook without Docker (CC-06, ADR-0238).

The probe of the previous image prints `check` or `no-check`. Step 12 of "Upgrade" adds `COMPOSE_FILE` only for `no-check`.
So every state of `.env` after a failed upgrade has the previous tag, and only the state of `no-check` has `COMPOSE_FILE`.
The checks read the section "Roll back with the _premigrate set" and the section "Failed rollback restore after a failed upgrade"
of `docs/ops/runbook.md`. They also read each prose sentence of the whole runbook outside fences, for example in "Restore into production".
A sentence that holds `.env`, the previous tag, and `COMPOSE_FILE` must give the condition `no-check`.
The sentence on the mode `--check-only` names an image without the tag check, not the previous image.
Every negative case puts one old text back into the real section and keeps the other texts.
Pinned runs (D10.7 items 1 to 6) compare whole sentences, in order, with their approved text: parts 2 and 3 of step 12,
the case "Step 8 or 9 fails", step 2 of the _premigrate rollback, the sentence of "Leave the file compose.previous.yaml",
the state sentences and the three sentences of step 6 in `reliability.md`, and the lead of the failed restore.
The module imports only helpers of test_upgrade_path_text.py and no test class.
"""

import importlib.util
import pathlib
import re
import unittest


TEXT_SPEC = importlib.util.spec_from_file_location(
    "test_upgrade_path_text", pathlib.Path(__file__).with_name("test_upgrade_path_text.py"))
if TEXT_SPEC is None or TEXT_SPEC.loader is None:
    raise ImportError("cannot load test_upgrade_path_text.py")
path_text = importlib.util.module_from_spec(TEXT_SPEC)
TEXT_SPEC.loader.exec_module(path_text)

PREMIGRATE_HEADING = path_text.PREMIGRATE_HEADING
fail = path_text.fail
read_section = path_text.read_section
replacing = path_text.replacing
rewrite_sentence = path_text.rewrite_sentence
sentences = path_text.sentences

FAILED_HEADING = "Failed rollback restore after a failed upgrade"
RESTORE_HEADING = "Restore into production"
UPGRADE_HEADING = path_text.UPGRADE_HEADING
LEAVE_HEADING = "Leave the file compose.previous.yaml"
RELIABILITY = path_text.REPO / "docs" / "architecture" / "reliability.md"
RUNBOOK_STATE_SENTENCES = 5
STATE_PARTS = ("`.env`", "previous tag", "`COMPOSE_FILE`")
STATE_CONDITION = re.compile(r"`COMPOSE_FILE`\W.*\bonly (?:after|when|if)\b(?:(?!\b(?:not|no|never)\b|n't)[^`])*`no-check`")
PROBE_SENTENCE = ("After a failed upgrade and in a rollback with the result `no-check`, `COMPOSE_FILE` in `.env` names "
                  "`compose.yaml` and `compose.previous.yaml` while `.env` holds that tag.")
CHECK_ONLY = "no mode `--check-only`"
IMAGE_WITHOUT_CHECK = "without the tag check"
PREVIOUS_IMAGE = "previous image"

PROBE_ADD_LINE = ("If the probe of the previous image printed `no-check`, add the line "
                  "`COMPOSE_FILE=compose.yaml:compose.previous.yaml` to `.env`.")
DELETE_OLD_LINE = "Delete each older line `COMPOSE_FILE`."
STEP_12_PARTS = (PROBE_ADD_LINE, DELETE_OLD_LINE, "For the same probe result, run `docker compose up -d --no-deps --force-recreate backup`.",
                 "The running `backup` then runs the previous image without the key and without the weekly `restore-test`.")
STEP_8_OR_9_CASE = ("Step 8 or 9 fails: nothing changed.", "Set the previous tag in `.env` and stop.",
                    "If the probe printed `no-check`, also do parts 2 and 3 of step 12.")
PREMIGRATE_STEP_2 = (PROBE_ADD_LINE, DELETE_OLD_LINE, "Run the probe again when you did not note its result.", 'See the section "Upgrade".')
LEAVE_SENTENCE = ("They set `COMPOSE_FILE` when the probe finds no tag check.",)
RELIABILITY_78_STATE = ("`deploy/.env` keeps the previous tag.",
                        "It keeps `COMPOSE_FILE` only when the probe finds no tag check (ADR-0174 (aj), ADR-0238 (q)).")
RELIABILITY_710_STATE = ("After a failed upgrade, a failed check or a failed `restore-volume <stamp>` keeps the previous tag in `deploy/.env`.",
                         "It keeps `COMPOSE_FILE` there only when the probe finds no tag check (ADR-0238 (q)).",
                         "No step then starts a container of the new image.")
RELIABILITY_710_SENTENCES = (
    ("When the probe finds no tag check, the previous image does not check the tag of that set.",),
    ("An image without the tag check stops with `usage: restore-volume <stamp>` (the usage check of `restore-volume`).",),
    ("The order of the commands matters.", "The new image with `deploy/compose.previous.yaml` has no key, so its check stops.",
     "An image without the tag check has no mode `--check-only`."))
FAILED_LEAD = ("Use this section after a failed upgrade, when the `_premigrate` restore of "
               "[Roll back with the _premigrate set](#roll-back-with-the-_premigrate-set) fails.",
               "`.env` then holds the previous tag, and `COMPOSE_FILE` only when the probe of the previous image printed `no-check`.",
               "No step starts a container of the new image.",
               "Only `backup` starts again.", "`app` stays stopped until the owner decides the next action.")

OLD_STEP_1_STATE = "After a failed upgrade, `.env` holds the previous tag and `COMPOSE_FILE`."
OLD_STEP_1_FAILED_CHECK = "After a failed upgrade, a failed command 1 keeps the previous tag and `COMPOSE_FILE` in `.env`."
OLD_STEP_3_STATE = "For a failed upgrade, `.env` keeps the previous tag and `COMPOSE_FILE`."
OLD_FAILED_LEAD = "`.env` then holds the previous tag and `COMPOSE_FILE`."
OLD_CHECK_ONLY = "The previous image has no mode `--check-only`."


def runbook_prose():
    """Return the lines of the whole runbook outside fences."""
    lines = path_text.RUNBOOK.read_text(encoding="utf-8").splitlines()
    return "\n".join(line for line, previous, fence in path_text.runbook_fence_lines(lines)
                     if previous is None and fence is None)


def state_sentences(section):
    """Return the sentences of the section that name `.env`, the previous tag, and `COMPOSE_FILE`."""
    return [line for line in sentences(section) if all(part in line for part in STATE_PARTS)]


def require_conditional_states(section, title, minimum):
    """Each state sentence names the condition `no-check` for `COMPOSE_FILE`, and the section has enough of them."""
    found = state_sentences(section)
    if len(found) < minimum:
        fail(f"{title!r} has {len(found)} sentences on the state of `.env` after a failed upgrade, it needs {minimum}")
    for line in found:
        if not STATE_CONDITION.search(line):
            fail(f"{title!r} holds `COMPOSE_FILE` without the condition `no-check`: {line!r}")


def require_probe_sentence(text):
    """The probe block gives the result `no-check` as the condition of `COMPOSE_FILE`, in the exact sentence of the design."""
    if PROBE_SENTENCE not in sentences(text):
        fail(f"the probe block lacks the sentence {PROBE_SENTENCE!r}")


def require_check_only_sentence(section):
    """The sentence on the mode `--check-only` names an image without the tag check, not the previous image."""
    found = [line for line in sentences(section) if CHECK_ONLY in line]
    if not found:
        fail(f"{PREMIGRATE_HEADING!r} lacks a sentence with {CHECK_ONLY!r}")
    for line in found:
        if IMAGE_WITHOUT_CHECK not in line or PREVIOUS_IMAGE in line.lower():
            fail(f"the sentence with {CHECK_ONLY!r} must name an image {IMAGE_WITHOUT_CHECK!r}, not the previous image: {line!r}")


def bare_sentences(text):
    """Return the sentences of a text without list markers and step numbers."""
    found = (re.sub(r"^(?:[-*]|\d+\.)\s+", "", line) for line in sentences(text))
    return [line for line in found if not re.fullmatch(r"\d+\.", line)]


def require_run(text, run, where):
    """The text holds the sentences of the run, whole and in order. The first one may follow a heading or a lead-in."""
    found = bare_sentences(text)
    size = len(run)
    for start in range(len(found) - size + 1):
        window = found[start:start + size]
        if window[0].endswith(run[0]) and tuple(window[1:]) == run[1:]:
            return
    fail(f"{where} lacks the approved sentences {list(run)!r}")


def reliability_text():
    return RELIABILITY.read_text(encoding="utf-8")


class FailedUpgradeStateTests(unittest.TestCase):
    def premigrate(self):
        return read_section(PREMIGRATE_HEADING, 4)

    def failed(self):
        return read_section(FAILED_HEADING, 4)

    def test_every_state_after_a_failed_upgrade_gives_the_condition_for_compose_file(self):
        require_conditional_states(self.premigrate(), PREMIGRATE_HEADING, 3)
        require_conditional_states(self.failed(), FAILED_HEADING, 1)

    def test_every_state_sentence_of_the_whole_runbook_gives_the_condition_for_compose_file(self):
        require_conditional_states(runbook_prose(), "the runbook", RUNBOOK_STATE_SENTENCES)

    def test_the_check_only_sentence_names_an_image_without_the_tag_check(self):
        require_check_only_sentence(self.premigrate())

    def test_the_probe_block_gives_the_condition_in_its_sentence(self):
        require_probe_sentence(runbook_prose())

    def edit(self, title, *needles, change):
        level = 3 if title == RESTORE_HEADING else 4
        return rewrite_sentence(read_section(title, level), *needles, change=change)

    def old_state(self, title, needle, old):
        text = self.edit(title, needle, change=lambda _: old)
        with self.assertRaisesRegex(AssertionError, "without the condition `no-check`"):
            require_conditional_states(text, title, 1)

    def test_negative_case_1_step_1_state_without_the_condition_fails(self):
        self.old_state(PREMIGRATE_HEADING, "after a failed upgrade, `.env` holds the previous tag", OLD_STEP_1_STATE)

    def test_negative_case_2_failed_check_without_the_condition_fails(self):
        self.old_state(PREMIGRATE_HEADING, "a failed command 1 keeps", OLD_STEP_1_FAILED_CHECK)

    def test_negative_case_3_step_3_state_without_the_condition_fails(self):
        self.old_state(PREMIGRATE_HEADING, "for a failed upgrade, `.env` keeps", OLD_STEP_3_STATE)

    def test_negative_case_4_lead_of_the_failed_restore_without_the_condition_fails(self):
        self.old_state(FAILED_HEADING, "`.env` then holds the previous tag", OLD_FAILED_LEAD)

    def test_negative_case_9_restore_into_production_state_without_the_condition_fails(self):
        text = self.edit(RESTORE_HEADING, "for a failed upgrade, `.env` keeps", change=lambda _: OLD_STEP_3_STATE)
        with self.assertRaisesRegex(AssertionError, "without the condition `no-check`"):
            require_conditional_states(text, RESTORE_HEADING, 1)

    def test_negative_case_5_check_only_sentence_with_the_previous_image_fails(self):
        text = self.edit(PREMIGRATE_HEADING, CHECK_ONLY, change=lambda _: OLD_CHECK_ONLY)
        with self.assertRaisesRegex(AssertionError, "must name an image 'without the tag check'"):
            require_check_only_sentence(text)

    def test_negative_case_6_condition_with_check_instead_of_no_check_fails(self):
        text = self.edit(FAILED_HEADING, "`.env` then holds the previous tag", change=replacing("`no-check`", "`check`"))
        with self.assertRaisesRegex(AssertionError, "without the condition `no-check`"):
            require_conditional_states(text, FAILED_HEADING, 1)

    def test_negative_case_10_negated_probe_result_in_a_state_sentence_fails(self):
        text = self.edit(FAILED_HEADING, "`.env` then holds the previous tag",
                         change=replacing("only when the probe of the previous image printed `no-check`",
                                          "only when the probe of the previous image did not print `no-check`"))
        with self.assertRaisesRegex(AssertionError, "without the condition `no-check`"):
            require_conditional_states(text, FAILED_HEADING, 1)

    def test_negative_case_11_probe_sentence_with_another_result_fails(self):
        for old, new in (("with the result `no-check`", "with the result `check`"),
                         ("with the result `no-check`", "without the result `no-check`"),
                         ("with the result `no-check`, ", "")):
            with self.subTest(new=new):
                text = runbook_prose().replace(old, new)
                with self.assertRaisesRegex(AssertionError, "the probe block lacks the sentence"):
                    require_probe_sentence(text)

    def test_negative_case_7_dropped_state_sentence_fails(self):
        for title, needle, minimum in ((PREMIGRATE_HEADING, "for a failed upgrade, `.env` keeps", 3),
                                       (FAILED_HEADING, "`.env` then holds the previous tag", 1)):
            with self.subTest(section=title):
                text = self.edit(title, needle, change=lambda _: "")
                with self.assertRaisesRegex(AssertionError, "on the state of `.env` after a failed upgrade"):
                    require_conditional_states(text, title, minimum)

    def test_negative_case_8_dropped_check_only_sentence_fails(self):
        text = self.edit(PREMIGRATE_HEADING, CHECK_ONLY, change=lambda _: "")
        with self.assertRaisesRegex(AssertionError, "lacks a sentence with"):
            require_check_only_sentence(text)


class PinnedSentenceTests(unittest.TestCase):
    """Items 1 to 6 of D10.7: a whole block equals its approved text, and one changed line gives one message."""

    def pinned_cases(self):
        upgrade = read_section(UPGRADE_HEADING, 3)
        premigrate = read_section(PREMIGRATE_HEADING, 4)
        leave = read_section(LEAVE_HEADING, 4)
        failed = read_section(FAILED_HEADING, 4)
        reliability = reliability_text()
        yield upgrade, STEP_12_PARTS, "parts 2 and 3 of step 12"
        yield runbook_prose(), STEP_8_OR_9_CASE, 'the case "Step 8 or 9 fails"'
        yield premigrate, PREMIGRATE_STEP_2, "step 2 of the _premigrate rollback"
        yield leave, LEAVE_SENTENCE, "the sentence on `COMPOSE_FILE` of the leave section"
        yield reliability, RELIABILITY_78_STATE, "the state sentences of reliability.md 7.8"
        yield reliability, RELIABILITY_710_STATE, "the state sentences of reliability.md 7.10"
        for run in RELIABILITY_710_SENTENCES:
            yield reliability, run, "the sentences of reliability.md 7.10 step 6"
        yield failed, FAILED_LEAD, "the lead of the failed restore"

    def test_every_pinned_block_equals_its_approved_text(self):
        for text, run, where in self.pinned_cases():
            with self.subTest(where=where, first=run[0][:40]):
                require_run(text, run, where)

    def mutated(self, text, old, new):
        return path_text.replace_once(text, old, new)

    def assert_lacks(self, text, run, where):
        with self.assertRaisesRegex(AssertionError, "lacks the approved sentences"):
            require_run(text, run, where)

    def test_negative_case_12_step_12_part_2_without_the_condition_fails(self):
        text = self.mutated(read_section(UPGRADE_HEADING, 3), "2. " + PROBE_ADD_LINE, "2. Add the line")
        self.assert_lacks(text, STEP_12_PARTS, "step 12")

    def test_negative_case_13_step_12_part_3_without_the_same_result_fails(self):
        text = self.mutated(read_section(UPGRADE_HEADING, 3), "3. For the same probe result, run", "3. Then run")
        self.assert_lacks(text, STEP_12_PARTS, "step 12")

    def test_negative_case_14_step_8_or_9_case_without_the_condition_fails(self):
        text = self.mutated(runbook_prose(), "If the probe printed `no-check`, also do", "Also do")
        self.assert_lacks(text, STEP_8_OR_9_CASE, "the case")

    def test_negative_case_15_premigrate_step_2_without_the_condition_fails(self):
        text = self.mutated(read_section(PREMIGRATE_HEADING, 4), PROBE_ADD_LINE + " " + DELETE_OLD_LINE,
                            "Add the line `COMPOSE_FILE=compose.yaml:compose.previous.yaml` to `.env`. " + DELETE_OLD_LINE)
        self.assert_lacks(text, PREMIGRATE_STEP_2, "step 2")

    def test_negative_case_16_leave_sentence_without_the_condition_fails(self):
        text = self.mutated(read_section(LEAVE_HEADING, 4), LEAVE_SENTENCE[0], "They set `COMPOSE_FILE`.")
        self.assert_lacks(text, LEAVE_SENTENCE, "the leave section")

    def test_negative_case_17_reliability_state_sentences_without_the_condition_fail(self):
        text = reliability_text()
        old_78 = self.mutated(text, " ".join(RELIABILITY_78_STATE),
                              "`deploy/.env` keeps the previous tag and `COMPOSE_FILE` (ADR-0174 (aj)).")
        self.assert_lacks(old_78, RELIABILITY_78_STATE, "7.8")
        old_710 = self.mutated(text, RELIABILITY_710_STATE[1], "It keeps `COMPOSE_FILE` there.")
        self.assert_lacks(old_710, RELIABILITY_710_STATE, "7.10")

    def test_negative_case_18_reliability_step_6_sentence_with_the_previous_image_fails(self):
        text = reliability_text()
        for run in RELIABILITY_710_SENTENCES:
            with self.subTest(first=run[0][:40]):
                self.assert_lacks(self.mutated(text, run[-1], run[-1].replace("An image without the tag check", "The previous image")
                                               .replace("When the probe finds no tag check, the previous", "The previous")),
                                  run, "7.10 step 6")

    def test_negative_case_19_failed_lead_with_another_result_fails(self):
        text = self.mutated(read_section(FAILED_HEADING, 4), FAILED_LEAD[1],
                            FAILED_LEAD[1].replace("printed `no-check`", "printed `no-check` or `check`"))
        self.assert_lacks(text, FAILED_LEAD, "the lead")


if __name__ == "__main__":
    unittest.main()
