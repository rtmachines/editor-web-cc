"""Check the restore lead (ADR-0242 (f), (h), design D4a)."""

import importlib.util
import pathlib
import unittest


ROLLBACK_SPEC = importlib.util.spec_from_file_location(
    "test_rollback_path_text", pathlib.Path(__file__).with_name("test_rollback_path_text.py"))
if ROLLBACK_SPEC is None or ROLLBACK_SPEC.loader is None:
    raise ImportError("Cannot load test_rollback_path_text.py.")
rollback = importlib.util.module_from_spec(ROLLBACK_SPEC)
ROLLBACK_SPEC.loader.exec_module(rollback)

PREMIGRATE_LEAD = """#### Roll back with the _premigrate set

Use this path when the release has a migration that does not follow the expand pattern.
Use it also when a count of [Roll back on the newer schema](#roll-back-on-the-newer-schema) is not 0 (ADR-0229 (j)).
Use it also for a `_premigrate` restore after a failed upgrade of a release with a migration.

Warning: this restore loses every change and audit entry after the `_premigrate` dump.
The lost period runs from the `_premigrate` dump to the stop of `app`.
No test checks the `_premigrate` set. The test before the upgrade checks a set of the same schema (ADR-0083).

The restore goes into a new `db` volume and never into the volume of the running `db` (ADR-0103 (a), (q)).
It runs `restore-volume` with the previous tag, which is the tag of the schema of the set.
A rollback restore to the schema of 0.1.0 has no procedure, because the image of 0.1.0 has no `restore-volume` (ADR-0103 (q)).

Use these placeholders in addition to the placeholders of [Restore into production](#restore-into-production):

- `<tag>` is the tag that the old volume runs. It is the value of `RECIPE_VERSION` in `.env` now.
  In the plain rollback, `<tag>` is the new tag. After a failed upgrade, `<tag>` is the previous tag.
- `<new tag>` is the new release tag that step 1 of the section "Upgrade" notes. Only command 1 of step 1 uses it. In the plain rollback, it equals `<tag>`.
- `<stamp>` is the name of the `_premigrate` set, for example `<YYYYMMDD_HHMM>_premigrate`.
"""
FIRST_STEP = "\n1. "
LEAD_ERROR = "The restore lead differs from design D4a."
UNCONDITIONAL_RESTORE = "Use this restore after every failed upgrade."
PLACEHOLDER_INTRO = "Use these placeholders in addition"


def require_premigrate_lead(section):
    rollback.require_premigrate_lead(section)
    lead, step, _ = section.partition(FIRST_STEP)
    if not step or lead != PREMIGRATE_LEAD:
        rollback.fail(LEAD_ERROR)


class PremigrateLeadTextTests(unittest.TestCase):
    def setUp(self):
        self.section = rollback.read_section(rollback.PREMIGRATE_HEADING, 4)

    def test_lead_matches_runbook_text_before_step_one(self):
        require_premigrate_lead(self.section)

    def test_lead_rejects_restore_for_0_10_2(self):
        third = rollback.PREMIGRATE_LEAD_THIRD
        mutant = rollback.replace_once(
            self.section, third, third + "\nUse this restore for 0.10.2 as well.")
        with self.assertRaisesRegex(AssertionError, "names a release without a migration"):
            require_premigrate_lead(mutant)

    def test_lead_rejects_restore_for_0_10_3(self):
        third = rollback.PREMIGRATE_LEAD_THIRD
        mutant = rollback.replace_once(
            self.section, third, third + "\nUse this restore for 0.10.3 as well.")
        with self.assertRaisesRegex(AssertionError, "names a release without a migration"):
            require_premigrate_lead(mutant)

    def test_lead_rejects_fourth_restore_condition(self):
        third = rollback.PREMIGRATE_LEAD_THIRD
        mutant = rollback.replace_once(
            self.section, third, third + "\nUse it also when the guard check fails.")
        with self.assertRaisesRegex(AssertionError, "restore lead differs from design D4a"):
            require_premigrate_lead(mutant)

    def test_lead_rejects_paragraph_before_placeholders(self):
        mutant = rollback.replace_once(
            self.section, PLACEHOLDER_INTRO, f"{UNCONDITIONAL_RESTORE}\n\n{PLACEHOLDER_INTRO}")
        with self.assertRaisesRegex(AssertionError, "restore lead differs from design D4a"):
            require_premigrate_lead(mutant)

    def test_lead_rejects_paragraph_after_placeholders(self):
        mutant = rollback.replace_once(
            self.section, FIRST_STEP, f"\n{UNCONDITIONAL_RESTORE}\n{FIRST_STEP}")
        with self.assertRaisesRegex(AssertionError, "restore lead differs from design D4a"):
            require_premigrate_lead(mutant)


if __name__ == "__main__":
    unittest.main()
