"""Check the examples of a release tag in the runbook and in CONTRIBUTING.md (ADR-0238 (j)).

The next release changes only `NEW_RELEASE`. No other constant of this file names a release.
The check uses the instruction text to find each example in its section or step.
A missing example or a wrong value fails the check.
"""

import importlib.util
import pathlib
import re
import unittest


TEXT_SPEC = importlib.util.spec_from_file_location(
    "test_runbook_text", pathlib.Path(__file__).with_name("test_runbook_text.py"))
if TEXT_SPEC is None or TEXT_SPEC.loader is None:
    raise ImportError("cannot load test_runbook_text.py")
runbook_text = importlib.util.module_from_spec(TEXT_SPEC)
TEXT_SPEC.loader.exec_module(runbook_text)

runbook_heading_section = runbook_text.runbook_heading_section
runbook_numbered_steps = runbook_text.runbook_numbered_steps

# The next release changes this constant.
NEW_RELEASE = "0.10.3"

ROOT = pathlib.Path(__file__).resolve().parents[2]
CONTRIBUTING = ROOT / "CONTRIBUTING.md"
LOAD_HEADING = "Load the images"
UPGRADE_HEADING = "Upgrade"
RELEASE_HEADING = "Release"
RUNBOOK_PATH = "docs/ops/runbook.md"
RELEASE_EXAMPLES_TEXT = "release examples"
EXAMPLE_MARKER = "for example"
CODE_SPAN = re.compile(r"`([^`]+)`")
LIST_PREFIX = re.compile(r"^\s*(?:\d+\.\s+)?")

IMAGE_TAG = NEW_RELEASE
GIT_TAG = f"v{NEW_RELEASE}"
NEVER_GIT_TAG = f"Never write the Git tag `{GIT_TAG}`."

# Each entry gives the label, heading, step number or None, instruction prefix,
# code spans after "for example", and any required sentence.
EXAMPLES = (
    ("Git tag sentence", LOAD_HEADING, None, "The Git tag of a release has the form", (GIT_TAG,), ""),
    ("image tag sentence", LOAD_HEADING, None,
     "The image tag and the value of `RECIPE_VERSION` have the form", (IMAGE_TAG,), ""),
    ("release tag sentence", LOAD_HEADING, None,
     "In this runbook, a release tag such as", (IMAGE_TAG,), ""),
    ("load step, RECIPE_VERSION", LOAD_HEADING, 6,
     "Set `RECIPE_VERSION` in `.env` to the image tag", (IMAGE_TAG, GIT_TAG), NEVER_GIT_TAG),
    ("upgrade step 1, new release tag", UPGRADE_HEADING, 1,
     "Note the new release tag.", (IMAGE_TAG, GIT_TAG), ""),
    ("upgrade step 5, RECIPE_VERSION", UPGRADE_HEADING, 5,
     "Set `RECIPE_VERSION` in `.env` to the new release tag", (IMAGE_TAG, GIT_TAG), NEVER_GIT_TAG),
)

UPGRADE_TAG_NOTE = (
    "   Note the new release tag. It is the image tag without `v`, "
    f"for example `{IMAGE_TAG}` for the Git tag `{GIT_TAG}` (section \"Load the images\").\n")
UPGRADE_STEP_THREE = "3. Run the restore test of the previous image.\n"

SYNTHETIC_SECTIONS = {
    LOAD_HEADING: (
        f"The Git tag of a release has the form `vX.Y.Z`, for example `{GIT_TAG}`.\n"
        "The image tag and the value of `RECIPE_VERSION` have the form `X.Y.Z` without `v`, "
        f"for example `{IMAGE_TAG}`.\n"
        "In this runbook, a release tag such as `<new tag>` or `<previous tag>` is the image tag, "
        f"for example `{IMAGE_TAG}`.\n"
        "6. Set `RECIPE_VERSION` in `.env` to the image tag, "
        f"for example `{IMAGE_TAG}`. {NEVER_GIT_TAG}\n"),
    UPGRADE_HEADING: (
        "1. Read the release notes.\n"
        f"{UPGRADE_TAG_NOTE}{UPGRADE_STEP_THREE}"
        "5. Set `RECIPE_VERSION` in `.env` to the new release tag, "
        f"for example `{IMAGE_TAG}`. {NEVER_GIT_TAG}\n"),
}

SYNTHETIC_RELEASE_STEP = (
    "1. Update the release files as commit `7f102d1` does.\n"
    "   - `CHANGELOG.md`: Update the section \"Known gaps\" for `X.Y.Z`.\n"
    f"   - `{RUNBOOK_PATH}`: Set the {RELEASE_EXAMPLES_TEXT} to `X.Y.Z` and `vX.Y.Z`.\n"
    "   - `deploy/.env.example`: Set `RECIPE_VERSION` to `X.Y.Z`.")


def first_list_step(text, step_number):
    """Return the step from the first numbered list or an empty string."""
    previous_number = 0
    for step in runbook_numbered_steps(text):
        number = int(step.partition(".")[0])
        if number <= previous_number or number > step_number:
            break
        if number == step_number:
            return step
        previous_number = number
    return ""


def example_problems(label, section, step_number, start, expected, sentence, text):
    """Return the problems of one example in its section or step."""
    location = f"the section {section!r}"
    if step_number is not None:
        location = f"step {step_number} of {section!r}"
        text = first_list_step(text, step_number)
    lines = [LIST_PREFIX.sub("", line, count=1) for line in text.splitlines()]
    found = [line for line in lines if line.startswith(start)]
    if len(found) != 1:
        return [f"{label}: {location} must hold the instruction {start!r} once. Found {len(found)}."]
    _, marker, rest = found[0].partition(EXAMPLE_MARKER)
    if not marker:
        return [f"{label}: the line {found[0]!r} holds no {EXAMPLE_MARKER!r}"]
    spans = tuple(CODE_SPAN.findall(rest))
    if spans != expected:
        return [f"{label}: the example holds {list(spans)}, expected {list(expected)}"]
    if sentence and sentence not in rest:
        return [f"{label}: the line {found[0]!r} must hold the sentence {sentence!r}"]
    return []


def release_example_problems(sections):
    """Return the problems of the six examples. `sections` maps a heading to its text."""
    problems = []
    for label, section, step_number, start, expected, sentence in EXAMPLES:
        problems.extend(example_problems(label, section, step_number, start, expected, sentence, sections[section]))
    return problems


def contributing_problems(release_section):
    """Return the problems of step 1 of the section "Release" of CONTRIBUTING.md."""
    steps = [step for step in runbook_numbered_steps(release_section) if step.startswith("1. ")]
    if len(steps) != 1:
        return [f"the section 'Release' must hold one step 1, found {len(steps)}"]
    items = [line for line in steps[0].splitlines()
             if RUNBOOK_PATH in line and RELEASE_EXAMPLES_TEXT in line]
    if len(items) != 1:
        return [f"step 1 of 'Release' must hold one item with {RUNBOOK_PATH!r} and "
                f"{RELEASE_EXAMPLES_TEXT!r}, found {len(items)}"]
    return []


def runbook_sections():
    return {heading: runbook_heading_section(heading, 3) for heading in (LOAD_HEADING, UPGRADE_HEADING)}


class ReleaseExamplesRunbookTests(unittest.TestCase):
    """Check the six examples of `docs/ops/runbook.md` and the item of CONTRIBUTING.md."""

    def test_release_constant_is_a_version(self):
        self.assertRegex(NEW_RELEASE, r"^\d+\.\d+\.\d+$")

    def test_runbook_examples_name_the_new_release(self):
        problems = release_example_problems(runbook_sections())
        self.assertEqual([], problems, "\n".join(problems))

    def test_contributing_names_the_runbook_examples(self):
        section = runbook_heading_section(RELEASE_HEADING, 2, path=CONTRIBUTING)
        problems = contributing_problems(section)
        self.assertEqual([], problems, "\n".join(problems))


class ReleaseExamplesNegativeTests(unittest.TestCase):
    """Each case changes one item of a synthetic text. Its check must fail."""

    def sections(self, heading: str | None = None, old: str | None = None, new: str | None = None):
        sections = dict(SYNTHETIC_SECTIONS)
        if heading is not None:
            self.assertIn(old, sections[heading], "the synthetic text must hold the item to change")
            assert old is not None and new is not None, "a change needs the old and the new text"
            sections[heading] = sections[heading].replace(old, new, 1)
        return sections

    def test_synthetic_text_passes(self):
        self.assertEqual([], release_example_problems(self.sections()))
        self.assertEqual([], contributing_problems(SYNTHETIC_RELEASE_STEP))

    def test_upgrade_step_one_example_moved_to_step_three_fails(self):
        sections = self.sections(UPGRADE_HEADING, UPGRADE_TAG_NOTE + UPGRADE_STEP_THREE,
                                 UPGRADE_STEP_THREE + UPGRADE_TAG_NOTE)
        problems = release_example_problems(sections)
        message = ("upgrade step 1, new release tag: step 1 of 'Upgrade' must hold the "
                   "instruction 'Note the new release tag.' once. Found 0.")
        with self.assertRaisesRegex(AssertionError, re.escape(message) + r"\Z"):
            self.assertFalse(problems, "\n".join(problems))

    def test_removed_example_fails(self):
        for label, section, _, start, _, _ in EXAMPLES:
            with self.subTest(example=label):
                lines = SYNTHETIC_SECTIONS[section].splitlines(keepends=True)
                kept = [line for line in lines
                        if not LIST_PREFIX.sub("", line, count=1).startswith(start)]
                self.assertEqual(len(lines) - 1, len(kept))
                sections = dict(SYNTHETIC_SECTIONS)
                sections[section] = "".join(kept)
                problems = release_example_problems(sections)
                self.assertEqual(1, len(problems), problems)
                self.assertIn(label, problems[0])

    def test_old_release_in_one_example_fails(self):
        for label, section, _, start, expected, _ in EXAMPLES:
            for tag in expected:
                with self.subTest(example=label, tag=tag):
                    old_span = f"`{tag.replace(NEW_RELEASE, '0.10.0')}`"
                    lines = SYNTHETIC_SECTIONS[section].splitlines(keepends=True)
                    changed = [line.replace(f"`{tag}`", old_span, 1)
                               if LIST_PREFIX.sub("", line, count=1).startswith(start) else line
                               for line in lines]
                    sections = dict(SYNTHETIC_SECTIONS)
                    sections[section] = "".join(changed)
                    self.assertNotEqual(SYNTHETIC_SECTIONS[section], sections[section])
                    problems = release_example_problems(sections)
                    self.assertEqual(1, len(problems), problems)
                    self.assertIn(label, problems[0])

    def test_git_tag_as_recipe_version_fails(self):
        sections = self.sections(LOAD_HEADING, f"for example `{IMAGE_TAG}`.\n", f"for example `{GIT_TAG}`.\n")
        problems = release_example_problems(sections)
        self.assertTrue(any("image tag sentence" in problem for problem in problems), problems)
        sections = self.sections(
            UPGRADE_HEADING,
            f"to the new release tag, for example `{IMAGE_TAG}`.", f"to the new release tag, for example `{GIT_TAG}`.")
        problems = release_example_problems(sections)
        self.assertTrue(any("upgrade step 5" in problem for problem in problems), problems)

    def test_missing_second_git_tag_in_step_five_fails(self):
        sections = self.sections(UPGRADE_HEADING, f" Never write the Git tag `{GIT_TAG}`.", "")
        problems = release_example_problems(sections)
        self.assertEqual(1, len(problems), problems)
        self.assertIn("upgrade step 5", problems[0])

    def test_changed_never_sentence_fails(self):
        for heading, label in ((LOAD_HEADING, "load step"), (UPGRADE_HEADING, "upgrade step 5")):
            for changed in (f"Always write the Git tag `{GIT_TAG}`.", ""):
                with self.subTest(section=heading, changed=changed):
                    sections = self.sections(heading, NEVER_GIT_TAG, changed)
                    problems = release_example_problems(sections)
                    self.assertEqual(1, len(problems), problems)
                    self.assertIn(label, problems[0])

    def test_missing_runbook_item_in_release_step_fails(self):
        item = f"   - `{RUNBOOK_PATH}`: Set the {RELEASE_EXAMPLES_TEXT} to `X.Y.Z` and `vX.Y.Z`.\n"
        self.assertIn(item, SYNTHETIC_RELEASE_STEP + "\n")
        step = (SYNTHETIC_RELEASE_STEP + "\n").replace(item, "").rstrip("\n")
        self.assertEqual(1, len(contributing_problems(step)))
        step = SYNTHETIC_RELEASE_STEP.replace(RELEASE_EXAMPLES_TEXT, "files")
        self.assertEqual(1, len(contributing_problems(step)))


if __name__ == "__main__":
    unittest.main()
