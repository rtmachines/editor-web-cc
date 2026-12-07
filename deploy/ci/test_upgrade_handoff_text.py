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


def require_lead_needles(upgrade):
    """Check the citation and the tags in their upgrade lead sentences."""
    lines = path_text.sentences(path_text.section_lead(upgrade))
    for selector, needle, _ in LEAD_NEEDLES:
        found = [line for line in lines if path_text.holds(line, selector)]
        if len(found) != 1 or needle not in found[0]:
            raise AssertionError(f"The upgrade lead needs one sentence with {selector!r} and {needle!r}.")


class UpgradeHandoffTextTests(unittest.TestCase):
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

    def test_key_fence_passes_after_the_prepared_shell_fence(self):
        upgrade = start_text.read_section(start_text.UPGRADE_HEADING, 3)
        shell_text = "\n".join((*key_text.SHELL_TEXT_LINES, "", ""))
        key_lead = start_text.KEY_FENCE_LINE
        if shell_text not in upgrade:
            upgrade = key_text.replace_once(upgrade, key_lead, shell_text + key_lead)
        lead = upgrade.split("\n1. ", 1)[0]
        self.assertEqual(list(key_text.runbook_bash_blocks(lead)), [key_text.SHELL_COMMAND, start_text.KEY_FENCE])
        start_text.require_key_fence(upgrade)


if __name__ == "__main__":
    unittest.main()
