"""Check the upgrade handoffs and the prepared shell and key fences."""

import importlib.util
import pathlib
import re
import unittest


KEY_TEXT_SPEC = importlib.util.spec_from_file_location(
    "test_plc_key_recovery_text", pathlib.Path(__file__).with_name("test_plc_key_recovery_text.py"))
if KEY_TEXT_SPEC is None or KEY_TEXT_SPEC.loader is None:
    raise ImportError("Cannot load test_plc_key_recovery_text.py.")
key_text = importlib.util.module_from_spec(KEY_TEXT_SPEC)
KEY_TEXT_SPEC.loader.exec_module(key_text)
start_text = key_text.load_module("test_start_release_text")
path_text = start_text.path_text

LEAD_NEEDLES = (
    (path_text.ONLY_FROM, f" ({path_text.START_ADR})", ""),
    ("use the directory `deploy/` and the runbook of tag", f"`v{path_text.START_RELEASE}`", "the old tag"),
    (f"{path_text.OLDER_RELEASE} first upgrades to {path_text.OLDER_TARGET}",
     f"`{path_text.OLDER_TAG}`", "the old tag"),
)

UPGRADE_HANDOFFS = (
    "An upgrade to 0.10.2 starts only from 0.10.1 (ADR-0242 (a)). Upgrade an older installation to 0.10.1 first.\n"
    "For the upgrade from 0.10.0, use the directory `deploy/` and the runbook of tag `v0.10.1`.\n"
    "That runbook checks the file `plc_credential_key` itself before its step 1.\n"
    "Before that runbook, prepare the shell of `root` with the command below.\n"
    "When `migrate` of that runbook fails, do the index steps of step 11 below "
    "before its new start at step 1 (ADR-0242 (f)).",
    "A database of 0.9.0 first upgrades to 0.10.0 with the runbook of tag `v0.10.0` (ADR-0238 (a)).\n"
    "A database of 0.8.0 first upgrades to 0.9.0 with the runbook of tag `v0.9.0` (ADR-0229 (a)).\n"
    "On an installation of 0.8.0 or 0.9.0, run the check of the PLC credential key below "
    "before each of these upgrades.\n"
    "Stop the upgrade when that check fails (ADR-0236 (c), ADR-0237).",
)

UPGRADE_REFERRAL = (
    "A database of 0.7.1 first upgrades to 0.8.0 with the runbook of tag `v0.8.0` (ADR-0197, ADR-0229 (a)).\n"
    "A database of 0.7.1 has no PLC credential key. The runbook of tag `v0.8.0` creates its first key."
)

S7_HANDOFFS = (
    "On a database of 0.7.1, first upgrade to 0.8.0 with the directory `deploy/` "
    "and the runbook of tag `v0.8.0` (ADR-0229 (a)).\n"
    "Then upgrade to 0.9.0 with the runbook of tag `v0.9.0` (ADR-0234 (a)).\n"
    "Then upgrade to 0.10.0 with the runbook of tag `v0.10.0` (ADR-0238 (a)).\n"
    "Then upgrade to 0.10.1 with the runbook of tag `v0.10.1` (ADR-0242 (a)).\n"
    "Before each upgrade with the runbook of tag `v0.9.0` or `v0.10.0`, "
    "run the check of the PLC credential key of [Upgrade](#upgrade) (ADR-0242 (a)).\n"
    "Stop the upgrade when that check fails.",
    "Prepare the shell of `root` of [Upgrade](#upgrade) before each of these upgrades (ADR-0242 (a)).\n"
    "When `migrate` of the upgrade to 0.10.1 fails, do the index steps of step 11 of [Upgrade](#upgrade) "
    "before its new start (ADR-0242 (f)).",
)


def require_lead_needles(upgrade):
    """Check the citation and the tags in their upgrade lead sentences."""
    lines = path_text.sentences(path_text.section_lead(upgrade))
    for selector, needle, _ in LEAD_NEEDLES:
        found = [line for line in lines if path_text.holds(line, selector)]
        if len(found) != 1 or needle not in found[0]:
            raise AssertionError(f"The upgrade lead needs one sentence with {selector!r} and {needle!r}.")


def require_upgrade_handoffs(upgrade):
    """Check the first two paragraphs of Upgrade against D1."""
    paragraphs = start_text.PARAGRAPH_SPLIT.split(upgrade)
    if tuple(paragraphs[1:3]) != UPGRADE_HANDOFFS:
        raise AssertionError("The first two paragraphs of Upgrade must match D1 in order.")
    if path_text.squash(start_text.at(paragraphs, 3)) != start_text.REFERRAL_PARAGRAPH:
        raise AssertionError("The runbook referral to tag `v0.8.0` must follow the D1 paragraphs.")


def require_s7_handoffs(s7):
    """Check the chain and the paragraph after it against D3."""
    paragraphs = start_text.PARAGRAPH_SPLIT.split(s7)
    skip = [index for index, paragraph in enumerate(paragraphs) if start_text.S7_SKIP_SENTENCE in paragraph]
    if len(skip) != 1 or tuple(paragraphs[skip[0] + 1:skip[0] + 3]) != S7_HANDOFFS:
        raise AssertionError("The two D3 paragraphs must follow the S7 skip paragraph in order.")


def require_upgrade_fences(upgrade):
    """Check the approved lead through step 1, including both fences."""
    lead, step_one, _ = upgrade.partition("\n1. ")
    expected = "\n\n".join((
        f"### {path_text.UPGRADE_HEADING}",
        *UPGRADE_HANDOFFS,
        UPGRADE_REFERRAL,
        "\n".join(key_text.KEY_TEXT_LINES),
    ))
    if not step_one or lead != expected + "\n":
        raise AssertionError("The prepared shell and key check fences must follow the upgrade handoffs in order.")
    start_text.require_key_fence(upgrade)


class UpgradeHandoffTextTests(unittest.TestCase):
    SELF_CHECK_LINE = "That runbook checks the file `plc_credential_key` itself before its step 1.\n"

    def test_upgrade_lead_has_the_citation_and_tags_in_their_sentences(self):
        require_lead_needles(path_text.read_section(path_text.UPGRADE_HEADING, 3))

    def test_negative_case_2_lead_without_adr_or_tag_fails(self):
        upgrade = path_text.read_section(path_text.UPGRADE_HEADING, 3)
        for selector, needle, replacement in LEAD_NEEDLES:
            with self.subTest(missing=needle):
                text = path_text.rewrite_sentence(upgrade, selector, change=path_text.replacing(needle, replacement))
                self.assertIn(key_text.KEY_TEXT_FIRST, text)
                with self.assertRaisesRegex(AssertionError, re.escape(repr(needle))):
                    require_lead_needles(text)

    def test_upgrade_handoffs_match_design(self):
        require_upgrade_handoffs(path_text.read_section(path_text.UPGRADE_HEADING, 3))

    def test_s7_handoffs_match_design(self):
        require_s7_handoffs(path_text.read_section(start_text.S7_HEADING, 2))

    def test_removed_self_check_fails(self):
        upgrade = path_text.read_section(path_text.UPGRADE_HEADING, 3)
        mutant = path_text.replace_once(upgrade, self.SELF_CHECK_LINE)
        with self.assertRaises(AssertionError):
            require_upgrade_handoffs(mutant)

    def test_moved_self_check_fails(self):
        upgrade = path_text.read_section(path_text.UPGRADE_HEADING, 3)
        without_self_check = path_text.replace_once(upgrade, self.SELF_CHECK_LINE)
        older_handoff = "with the runbook of tag `v0.9.0` (ADR-0229 (a)).\n"
        mutant = path_text.replace_once(without_self_check, older_handoff, older_handoff + self.SELF_CHECK_LINE)
        with self.assertRaises(AssertionError):
            require_upgrade_handoffs(mutant)

    def test_upgrade_handoff_mutants_fail(self):
        upgrade = path_text.read_section(path_text.UPGRADE_HEADING, 3)
        older_handoff = "with the runbook of tag `v0.9.0` (ADR-0229 (a)).\n"
        newer_handoff = "with the runbook of tag `v0.10.0` (ADR-0238 (a)).\n"
        older_start = "A database of 0.8.0 first upgrades to 0.9.0 "
        cases = (
            ("extra key check", older_handoff,
             older_handoff + "That runbook checks the file `plc_credential_key` itself before its step 1.\n"),
            ("swapped tags", newer_handoff + older_start + older_handoff,
             newer_handoff.replace("v0.10.0", "v0.9.0") + older_start + older_handoff.replace("v0.9.0", "v0.10.0")),
            ("missing shell sentence",
             "Before that runbook, prepare the shell of `root` with the command below.\n", ""),
            ("missing index sentence",
             "When `migrate` of that runbook fails, do the index steps of step 11 below "
             "before its new start at step 1 (ADR-0242 (f)).\n", ""),
            ("missing start release", "For the upgrade from 0.10.0", "For that upgrade"),
        )
        for case, old, new in cases:
            with self.subTest(case=case):
                text = path_text.replace_once(upgrade, old, new)
                with self.assertRaises(AssertionError):
                    require_upgrade_handoffs(text)

    def test_s7_handoff_mutants_fail(self):
        s7 = path_text.read_section(start_text.S7_HEADING, 2)
        second = "Then upgrade to 0.9.0 with the runbook of tag `v0.9.0` (ADR-0234 (a)).\n"
        third = "Then upgrade to 0.10.0 with the runbook of tag `v0.10.0` (ADR-0238 (a)).\n"
        cases = (
            ("swapped sentences", second + third, third + second),
            ("wrong tag", second, second.replace("`v0.9.0`", "`v0.10.0`")),
            ("missing shell sentence",
             "Prepare the shell of `root` of [Upgrade](#upgrade) before each of these upgrades (ADR-0242 (a)).\n", ""),
            ("missing index sentence", "When `migrate` of the upgrade to 0.10.1 fails, do the index steps of step 11 "
             "of [Upgrade](#upgrade) before its new start (ADR-0242 (f)).\n", ""),
        )
        for case, old, new in cases:
            with self.subTest(case=case):
                text = path_text.replace_once(s7, old, new)
                with self.assertRaises(AssertionError):
                    require_s7_handoffs(text)

    def test_key_fence_passes_after_the_prepared_shell_fence(self):
        require_upgrade_fences(path_text.read_section(path_text.UPGRADE_HEADING, 3))

    def test_extra_instruction_before_the_prepared_shell_fails(self):
        upgrade = path_text.read_section(path_text.UPGRADE_HEADING, 3)
        anchor = key_text.KEY_TEXT_FIRST
        for case, command in (
            ("sh fence", "```sh\n. ./.env\n```"),
            ("unlabeled fence", "```\n. ./.env\n```"),
            ("bash fence", "```bash\n. ./.env\n```"),
            ("prose", "Run `. ./.env`."),
        ):
            with self.subTest(case=case):
                instruction = (
                    "Before the runbook of an older tag, load the values of `.env` in the current directory.\n\n"
                    f"{command}\n\n"
                    "Then start the runbook of the older tag.\n\n"
                )
                mutant = path_text.replace_once(upgrade, anchor, instruction + anchor)
                with self.assertRaisesRegex(AssertionError, "must follow the upgrade handoffs in order"):
                    require_upgrade_fences(mutant)


if __name__ == "__main__":
    unittest.main()
