"""Check the prepared shell and key fences of the upgrade lead."""

import importlib.util
import pathlib
import unittest


KEY_TEXT_SPEC = importlib.util.spec_from_file_location(
    "test_plc_key_recovery_text", pathlib.Path(__file__).with_name("test_plc_key_recovery_text.py"))
if KEY_TEXT_SPEC is None or KEY_TEXT_SPEC.loader is None:
    raise ImportError("Cannot load test_plc_key_recovery_text.py.")
key_text = importlib.util.module_from_spec(KEY_TEXT_SPEC)
KEY_TEXT_SPEC.loader.exec_module(key_text)
start_text = key_text.load_module("test_start_release_text")


class UpgradeHandoffTextTests(unittest.TestCase):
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
