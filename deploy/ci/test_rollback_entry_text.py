"""Check the entry of a rollback in the runbook without Docker (ADR-0238 (f), design D12.5 and D12.6).

The module imports only helpers of test_rollback_path_text.py and no test class.
Three checks read `docs/ops/runbook.md`:
- The three lines from "The old `app` of step 18" to "Choose one of two actions" are one paragraph (R5C-06).
- A tab child under the case "Step 11 fails" belongs to that case. A tab counts up to the next multiple of four (R5C-09).
- The path list of "Rollback", its two items, and the paragraph after it are one block (R5C-10).
Every negative case changes one real text and keeps the other texts.
"""

import importlib.util
import pathlib
import re
import unittest


ROLLBACK_SPEC = importlib.util.spec_from_file_location(
    "test_rollback_path_text", pathlib.Path(__file__).with_name("test_rollback_path_text.py"))
if ROLLBACK_SPEC is None or ROLLBACK_SPEC.loader is None:
    raise ImportError("cannot load test_rollback_path_text.py")
rollback = importlib.util.module_from_spec(ROLLBACK_SPEC)
ROLLBACK_SPEC.loader.exec_module(rollback)

ROLLBACK_LINK = rollback.ROLLBACK_LINK
RESTORE_LINK = rollback.RESTORE_LINK
FAILED_MIGRATE_PARAGRAPH = rollback.FAILED_MIGRATE_PARAGRAPH
STEP_11_PREFIX = rollback.STEP_11_PREFIX
TWO_ACTIONS_LINE = rollback.TWO_ACTIONS_LINE
fail = rollback.fail
indent_columns = rollback.indent_columns
read_section = rollback.read_section
replace_once = rollback.replace_once
require_step_11_case = rollback.require_step_11_case
rollback_intro = rollback.rollback_intro
squash = rollback.squash

OLD_APP_START = "The old `app` of step 18"
OLD_APP_LINES = (
    f"{OLD_APP_START} keeps running on the old schema only when the migration follows the expand pattern.",
    "A release with two or more migration files can fail after the first file. Then no image matches the schema.",
    TWO_ACTIONS_LINE,
)
OLD_APP_PARAGRAPH = " ".join(OLD_APP_LINES)
OLD_APP_MESSAGE = "does not equal its text of design D12.6"

PATHS_LEAD = "This section has two paths:"
PATH_LINKS = (ROLLBACK_LINK, RESTORE_LINK)
PATH_BLOCK_MESSAGE = "the path block of Rollback"
BLOCK_BREAK = re.compile(r"\n[ \t]*\n")
LIST_START = re.compile(r"^- \[")
THIRD_ITEM = "- A `migrate` that fails without a schema change uses [Roll back with the _premigrate set](#roll-back-with-the-_premigrate-set)."
TAB_CHILD = "Also for 0.10.1, restore the `_premigrate` set."


def require_old_app_paragraph(upgrade):
    """The three lines on the old `app` of step 18 are one paragraph that equals its text and exists once."""
    blocks = [squash(block) for block in BLOCK_BREAK.split(upgrade) if block.lstrip().startswith(OLD_APP_START)]
    if blocks != [OLD_APP_PARAGRAPH]:
        fail(f"the paragraph on the old `app` of step 18 {OLD_APP_MESSAGE} {OLD_APP_PARAGRAPH!r}: {blocks!r}")


def path_list_lines(lines, start):
    """Return the lines of the path list that start at the index start. The list ends at the first blank line."""
    found = []
    for line in lines[start:]:
        if not line.strip():
            break
        if not LIST_START.match(line) and indent_columns(line) == 0:
            fail(f"{PATH_BLOCK_MESSAGE} holds a line that is not a list line: {line!r}")
        if indent_columns(line) > 0 and line.lstrip().startswith("- "):
            fail(f"{PATH_BLOCK_MESSAGE} holds a nested item: {line!r}")
        found.append(line)
    return found


def require_path_block(intro):
    """The lead, the two items, and the paragraph of design D12.5 are one block, in this order."""
    lines = intro.splitlines()
    leads = [index for index, line in enumerate(lines) if PATHS_LEAD in line]
    if len(leads) != 1:
        fail(f"{PATH_BLOCK_MESSAGE} needs one line with {PATHS_LEAD!r}, found {len(leads)}")
    start = leads[0] + 1
    if lines[start:start + 1] != [""]:
        fail(f"{PATH_BLOCK_MESSAGE} needs one blank line after its lead: {lines[start:start + 1]!r}")
    items = path_list_lines(lines, start + 1)
    starts = [line for line in items if LIST_START.match(line)]
    if len(starts) != len(PATH_LINKS) or not all(
            f"]({link})" in line for line, link in zip(starts, PATH_LINKS)):
        fail(f"{PATH_BLOCK_MESSAGE} needs two items, one for each of {PATH_LINKS!r}: {starts!r}")
    after = "\n".join(lines[start + 1 + len(items):])
    paragraph = squash(BLOCK_BREAK.split(after.strip())[0])
    if not after.startswith("\n") or after.startswith("\n\n") or paragraph != FAILED_MIGRATE_PARAGRAPH:
        fail(f"{PATH_BLOCK_MESSAGE} needs one blank line and then the paragraph "
             f"{FAILED_MIGRATE_PARAGRAPH!r}: {paragraph!r}")


class RollbackEntryRunbookTests(unittest.TestCase):
    def upgrade(self):
        return read_section("Upgrade", 3)

    def intro(self):
        return rollback_intro(read_section("Rollback", 3))

    def step_11_item(self):
        return next(line for line in self.upgrade().splitlines() if line.startswith(STEP_11_PREFIX))

    def test_old_app_paragraph_equals_its_text(self):
        require_old_app_paragraph(self.upgrade())

    def test_step_11_case_has_no_child_in_any_indent(self):
        require_step_11_case(self.upgrade())

    def test_path_block_equals_its_structure(self):
        require_path_block(self.intro())

    def test_tab_counts_up_to_the_next_multiple_of_four(self):
        cases = (("x", 0), (" x", 1), ("\tx", 4), (" \tx", 4), ("   \tx", 4), ("    \tx", 8), ("\t\tx", 8), ("", 0))
        for line, columns in cases:
            with self.subTest(line=line):
                self.assertEqual(indent_columns(line), columns)

    def test_negative_case_1_old_app_paragraph_with_a_changed_line_fails(self):
        upgrade = self.upgrade()
        for line in OLD_APP_LINES:
            with self.subTest(line=line):
                with self.assertRaisesRegex(AssertionError, OLD_APP_MESSAGE):
                    require_old_app_paragraph(replace_once(upgrade, line, line.replace("a", "the", 1)))

    def test_negative_case_1_old_app_paragraph_with_a_changed_condition_fails(self):
        old = "A release with two or more migration files can fail after the first file. Then no image matches the schema."
        new = "A failed `migrate` of any release requires one of the following actions."
        with self.assertRaisesRegex(AssertionError, OLD_APP_MESSAGE):
            require_old_app_paragraph(replace_once(self.upgrade(), f"{old}\n", f"{new}\n"))

    def test_negative_case_1_old_app_paragraph_split_or_extended_fails(self):
        upgrade = self.upgrade()
        second = OLD_APP_LINES[1]
        cases = (("blank line before the second line", second, f"\n{second}"),
                 ("blank line after the second line", second, f"{second}\n"),
                 ("added line", second, f"{second}\nStop the upgrade."),
                 ("dropped line", f"{second}\n", ""))
        for name, old, new in cases:
            with self.subTest(case=name):
                with self.assertRaisesRegex(AssertionError, OLD_APP_MESSAGE):
                    require_old_app_paragraph(replace_once(upgrade, old, new))

    def test_negative_case_1_old_app_paragraph_twice_or_missing_fails(self):
        upgrade = self.upgrade()
        with self.assertRaisesRegex(AssertionError, OLD_APP_MESSAGE):
            require_old_app_paragraph(replace_once(upgrade, OLD_APP_LINES[0], f"{OLD_APP_PARAGRAPH}\n\n{OLD_APP_LINES[0]}"))
        with self.assertRaisesRegex(AssertionError, OLD_APP_MESSAGE):
            require_old_app_paragraph(replace_once(upgrade, OLD_APP_START, "The previous `app` of step 18"))

    def test_negative_case_2_step_11_case_with_a_tab_child_fails(self):
        upgrade = self.upgrade()
        item = self.step_11_item()
        cases = (("tab after a blank line", f"\n\n\t- {TAB_CHILD}"), ("tab", f"\n\t- {TAB_CHILD}"),
                 ("space and tab", f"\n \t- {TAB_CHILD}"), ("two tabs", f"\n\n\t\t{TAB_CHILD}"),
                 ("three spaces and tab", f"\n\n   \t{TAB_CHILD}"))
        for name, extra in cases:
            with self.subTest(case=name):
                with self.assertRaisesRegex(AssertionError, "does not equal its text of design D9.3"):
                    require_step_11_case(replace_once(upgrade, item, item + extra))

    def test_negative_case_3_path_block_with_a_third_item_fails(self):
        intro = self.intro()
        second = rollback.path_bullet(intro, RESTORE_LINK)
        for name, extra in (("item", f"\n{THIRD_ITEM}"), ("tab item", f"\n\t{THIRD_ITEM}"),
                            ("item after a blank line", f"\n\n{THIRD_ITEM}")):
            with self.subTest(case=name):
                with self.assertRaisesRegex(AssertionError, PATH_BLOCK_MESSAGE):
                    require_path_block(replace_once(intro, second, second + extra))

    def test_negative_case_3_path_block_with_a_missing_or_changed_item_fails(self):
        intro = self.intro()
        first = rollback.path_bullet(intro, ROLLBACK_LINK)
        second = rollback.path_bullet(intro, RESTORE_LINK)
        cases = (("first item dropped", first + "\n", ""), ("second item dropped", "\n" + second, ""),
                 ("items swapped", f"{first}\n{second}", f"{second}\n{first}"),
                 ("lead dropped", PATHS_LEAD, "The paths are:"))
        for name, old, new in cases:
            with self.subTest(case=name):
                with self.assertRaisesRegex(AssertionError, PATH_BLOCK_MESSAGE):
                    require_path_block(replace_once(intro, old, new))

    def test_negative_case_3_path_block_with_a_changed_paragraph_fails(self):
        intro = self.intro()
        cases = (("changed line", "if any", "if one exists"), ("dropped", FAILED_MIGRATE_PARAGRAPH, ""),
                 ("no blank line", f"\n\n{FAILED_MIGRATE_PARAGRAPH}", f"\n{FAILED_MIGRATE_PARAGRAPH}"),
                 ("extra text before", f"\n\n{FAILED_MIGRATE_PARAGRAPH}", f"\n\nStop.\n\n{FAILED_MIGRATE_PARAGRAPH}"))
        for name, old, new in cases:
            with self.subTest(case=name):
                with self.assertRaisesRegex(AssertionError, PATH_BLOCK_MESSAGE):
                    require_path_block(replace_once(intro, old, new))


if __name__ == "__main__":
    unittest.main()
