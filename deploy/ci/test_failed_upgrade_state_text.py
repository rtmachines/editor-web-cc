"""Check the state of `.env` after a failed upgrade in the runbook without Docker (CC-06, ADR-0238).

The probe of the previous image prints `check` or `no-check`. Step 12 of "Upgrade" adds `COMPOSE_FILE` only for `no-check`.
So every state of `.env` after a failed upgrade has the previous tag, and only the state of `no-check` has `COMPOSE_FILE`.
The checks read the section "Roll back with the _premigrate set" and the section "Failed rollback restore after a failed upgrade"
of `docs/ops/runbook.md`. They also read each prose sentence of the whole runbook outside fences, for example in "Restore into production".
A sentence that holds `.env`, the previous tag, and `COMPOSE_FILE` must give the condition `no-check`.
The sentence on the mode `--check-only` names an image without the tag check, not the previous image.
Every negative case puts one old text back into the real section and keeps the other texts.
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
RUNBOOK_STATE_SENTENCES = 5
STATE_PARTS = ("`.env`", "previous tag", "`COMPOSE_FILE`")
STATE_CONDITION = re.compile(r"`COMPOSE_FILE`\W.*\bonly (?:after|when|if)\b(?:(?!\b(?:not|no|never)\b|n't)[^`])*`no-check`")
PROBE_SENTENCE = ("After a failed upgrade and in a rollback with the result `no-check`, `COMPOSE_FILE` in `.env` names "
                  "`compose.yaml` and `compose.previous.yaml` while `.env` holds that tag.")
CHECK_ONLY = "no mode `--check-only`"
IMAGE_WITHOUT_CHECK = "without the tag check"
PREVIOUS_IMAGE = "previous image"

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


if __name__ == "__main__":
    unittest.main()
