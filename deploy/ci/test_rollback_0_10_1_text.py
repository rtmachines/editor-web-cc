"""Check the text of the rollback from 0.10.1 to 0.10.0 in the docs without Docker.

Every constant of this file stays fixed: NEW_RELEASE, PREVIOUS_RELEASE, START_ADR, ROLLBACK_ADR,
ADAPTER_GUIDE_ADR, REFERENCE_ADR, and the constants of the older rollbacks.
The ADR of the next release decides whether the paragraph of 0.10.1 stays as a reference or leaves the runbook.
The checks read the section "Rollback" of `docs/ops/runbook.md` and the section "Roll back the code" of
`docs/ops/adapter-account.md`. They name no step number.
Each negative case builds a good text from the sentences below and changes one item of it.
The helpers come from `test_upgrade_path_text.py` and `test_runbook_text.py`. This file imports no test class.
"""

import importlib.util
import pathlib
import re
import unittest
from typing import TypedDict


def load_module(name):
    """Load a sibling test file for its helpers."""
    spec = importlib.util.spec_from_file_location(name, pathlib.Path(__file__).with_name(f"{name}.py"))
    if spec is None or spec.loader is None:
        raise ImportError(f"cannot load {name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


path_text = load_module("test_upgrade_path_text")
runbook_text = load_module("test_runbook_text")

squash = path_text.squash
sentences = path_text.sentences
fail = path_text.fail
ADAPTER_GUIDE = path_text.ADAPTER_GUIDE
ADAPTER_GUIDE_HEADING = path_text.ADAPTER_GUIDE_HEADING
runbook_heading_section = runbook_text.runbook_heading_section
runbook_fence_lines = runbook_text.runbook_fence_lines

NEW_RELEASE = "0.10.1"
PREVIOUS_RELEASE = "0.10.0"
OLDER_RELEASE = "0.9.0"
OLDEST_RELEASE = "0.8.0"
START_ADR = "ADR-0238 (a)"
ROLLBACK_ADR = "ADR-0238 (f)"
ADAPTER_GUIDE_ADR = "ADR-0238 (g)"
REFERENCE_ADR = "ADR-0238 (h)"

ROLLBACK_HEADING = "Rollback"
PATH_HEADING = "Roll back on the newer schema"
START_STEPS_LINK = "#start-steps-of-both-rollbacks"
COUNTS_LINK = "#counts-of-a-rollback-to-090"
ADAPTER_GUIDE_LINK = "adapter-account.md"
STOP_ADAPTER_PHRASE = "stop each adapter"
COUNTS_ZERO_PHRASE = "counts are 0"
DELETE_PHRASE = "docker compose rm"
NO_MIGRATION_PHRASE = "adds no migration"

NEGATED_APPLY = re.compile(r"\b(?:do|does) not apply\b", re.IGNORECASE)
SKIP_ALL = re.compile(r"\bskips?\b.*\bevery count\b.*\bevery adapter step\b", re.IGNORECASE)
NEGATION = re.compile(r"\b(?:not|never|no longer)\b", re.IGNORECASE)
CONNECTION_PAGE = re.compile(r"\b(?:each|every) person\b.*\bconnection page\b.*\bagain\b", re.IGNORECASE)


def rollback_pattern(previous, release):
    """Return the pattern of a paragraph that names the rollback from `release` to `previous`."""
    return re.compile(
        rf"rollback from {re.escape(release)} to {re.escape(previous)}\b"
        rf"|previous release of {re.escape(release)} is {re.escape(previous)}\b", re.IGNORECASE)


NEW_PATTERN = rollback_pattern(PREVIOUS_RELEASE, NEW_RELEASE)
OLDER_PATTERN = rollback_pattern(OLDER_RELEASE, PREVIOUS_RELEASE)
OLDEST_PATTERN = rollback_pattern(OLDEST_RELEASE, OLDER_RELEASE)
NEW_LABEL = f"rollback paragraph of {NEW_RELEASE}"
OLDER_LABEL = f"reference text of the rollback to {OLDER_RELEASE}"
OLDEST_LABEL = f"reference text of the rollback to {OLDEST_RELEASE}"


def names_release(text, release):
    """Return True when the text names exactly this release."""
    return re.search(rf"(?<![\d.]){re.escape(release)}(?!\d)", text) is not None


def prose_blocks(text):
    """Return each prose paragraph as a pair of its squashed text and a flag for a fence that follows it."""
    blocks = []
    closed = True
    for line, previous, fence in runbook_fence_lines(text.splitlines()):
        if previous is not None or fence is not None:
            if blocks:
                blocks[-1][1] = True
        elif not line.strip():
            closed = True
        elif closed:
            blocks.append([[line], False])
            closed = False
        else:
            blocks[-1][0].append(line)
    return [(squash(" ".join(lines)), fenced) for lines, fenced in blocks]


def rollback_intro(section):
    """Return the text of the section before the heading of the path on the newer schema."""
    intro, found, _ = section.partition(f"\n#### {PATH_HEADING}\n")
    if not found:
        fail(f"the section {ROLLBACK_HEADING!r} lacks the heading {PATH_HEADING!r}")
    return intro


def path_lead(section):
    """Return the text of the path on the newer schema before its first numbered step."""
    _, found, rest = section.partition(f"\n#### {PATH_HEADING}\n")
    if not found:
        fail(f"the section {ROLLBACK_HEADING!r} lacks the heading {PATH_HEADING!r}")
    lead = []
    for line in rest.splitlines():
        if re.match(r"^(?:\d+\. |#{1,6} )", line):
            break
        lead.append(line)
    return squash("\n".join(lead))


def locate(blocks, pattern, label, skip=()):
    """Return the index of the first paragraph that matches the pattern and is not in `skip`."""
    for index, (text, _) in enumerate(blocks):
        if index not in skip and pattern.search(text):
            return index
    return fail(f"no paragraph of the section {ROLLBACK_HEADING!r} is the {label}")


def locate_new(blocks):
    """Return the index of the paragraph of 0.10.1. A reference text that cites ADR-0238 (h) is not that paragraph."""
    for index, (text, _) in enumerate(blocks):
        if NEW_PATTERN.search(text) and REFERENCE_ADR not in text:
            return index
    return fail(f"no paragraph of the section {ROLLBACK_HEADING!r} is the {NEW_LABEL}")


def require_text(text, needed, where):
    for item in needed:
        if item.lower() not in text.lower():
            fail(f"the {where} lacks {item!r}: {text!r}")


def reject_text(text, unwanted, where):
    for item in unwanted:
        if item.lower() in text.lower():
            fail(f"the {where} holds {item!r}: {text!r}")


def require_sentence(text, pattern, where, what):
    """Return the sentence that matches the pattern. Fail when it is missing or negated."""
    lines = [line for line in sentences(text) if pattern.search(line)]
    if not lines:
        fail(f"the {where} lacks the sentence {what}: {text!r}")
    if NEGATION.search(lines[0]):
        fail(f"the {where} has a negated sentence {what}: {lines[0]!r}")
    return lines[0]


def require_rollback_paragraph(section):
    """The paragraph of 0.10.1 names the rollback, the links, the ADRs, and the two sentences of the rule."""
    blocks = prose_blocks(rollback_intro(section))
    text, fenced = blocks[locate_new(blocks)]
    require_text(text, (NO_MIGRATION_PHRASE, START_STEPS_LINK, START_ADR, ROLLBACK_ADR), NEW_LABEL)
    require_sentence(text, SKIP_ALL, NEW_LABEL, "that skips every count and every adapter step")
    require_sentence(text, CONNECTION_PAGE, NEW_LABEL, "that tells each person to load the connection page again")
    reject_text(text, (COUNTS_LINK, ADAPTER_GUIDE_LINK, STOP_ADAPTER_PHRASE, COUNTS_ZERO_PHRASE, DELETE_PHRASE),
                NEW_LABEL)
    if fenced:
        fail(f"the {NEW_LABEL} has a fence: {text!r}")


def require_paragraph_order(section):
    """The paragraph of 0.10.1 comes before the paragraph of the rollback to 0.9.0."""
    blocks = prose_blocks(rollback_intro(section))
    new = locate_new(blocks)
    older = locate(blocks, OLDER_PATTERN, OLDER_LABEL, skip=(new,))
    if new > older:
        fail(f"the {NEW_LABEL} comes after the paragraph of the rollback to {OLDER_RELEASE}")


def require_reference_text(blocks, index, label):
    """One negated sentence says that the text of an older rollback does not apply to 0.10.1."""
    text = blocks[index][0]
    lines = [line for line in sentences(text)
             if names_release(line, NEW_RELEASE) and REFERENCE_ADR in line and NEGATED_APPLY.search(line)]
    if not lines:
        fail(f"the {label} lacks a sentence with {NEW_RELEASE!r}, {REFERENCE_ADR!r}, and 'does not apply': {text!r}")


def require_reference_texts(section):
    """The paragraphs of the rollbacks to 0.9.0 and to 0.8.0 each say that they do not apply to 0.10.1."""
    blocks = prose_blocks(rollback_intro(section))
    new = locate_new(blocks)
    older = locate(blocks, OLDER_PATTERN, OLDER_LABEL, skip=(new,))
    oldest = locate(blocks, OLDEST_PATTERN, OLDEST_LABEL, skip=(new, older))
    require_reference_text(blocks, older, OLDER_LABEL)
    require_reference_text(blocks, oldest, OLDEST_LABEL)


def require_path_lead(section):
    """The lead of the path on the newer schema has one sentence for 0.10.1 with the link and the ADR."""
    lead = path_lead(section)
    where = f"text of {PATH_HEADING!r} before its first step"
    lines = [line for line in sentences(lead) if names_release(line, NEW_RELEASE)]
    if not lines:
        fail(f"the {where} has no sentence for the rollback from {NEW_RELEASE}: {lead!r}")
    for line in lines:
        reject_text(line, (COUNTS_LINK,), f"{where}, in a sentence for {NEW_RELEASE}")
    if not any(START_STEPS_LINK in line and ROLLBACK_ADR in line for line in lines):
        fail(f"no sentence for {NEW_RELEASE} in the {where} holds {START_STEPS_LINK!r} and {ROLLBACK_ADR!r}: {lines!r}")


def require_adapter_guide(guide_section):
    """The adapter guide says that the rollback from 0.10.1 uses no step of the section."""
    where = f"section {ADAPTER_GUIDE_HEADING!r} of the adapter guide"
    lines = [line for line in sentences(guide_section)
             if names_release(line, NEW_RELEASE) and "no step" in line.lower() and ADAPTER_GUIDE_ADR in line]
    if not lines:
        fail(f"the {where} lacks a sentence with {NEW_RELEASE!r}, 'no step', and {ADAPTER_GUIDE_ADR!r}")


# Good text for the negative cases. Each case changes one item of it.
INTRO_ITEMS = ("Check first that the images of the previous tag exist.",
               "- [Roll back on the newer schema](#roll-back-on-the-newer-schema) starts the previous `app`.")
SKIP_SENTENCE = f"A rollback from {NEW_RELEASE} to {PREVIOUS_RELEASE} skips every count and every adapter step ({ROLLBACK_ADR}, (g))."
CONNECTION_SENTENCE = f"Tell each person with an open connection page to load that page again ({ROLLBACK_ADR})."
START_LINK = f"[Start steps of both rollbacks]({START_STEPS_LINK})"
NEW_PARAGRAPH = "\n".join((
    f"The previous release of {NEW_RELEASE} is {PREVIOUS_RELEASE} ({START_ADR}).",
    f"Release {NEW_RELEASE} adds no migration.",
    SKIP_SENTENCE,
    f"Check that the images of {PREVIOUS_RELEASE} exist, as above.",
    f"Then do the steps of {START_LINK} ({ROLLBACK_ADR}).",
    CONNECTION_SENTENCE))
OLDER_SENTENCE = f"This text does not apply to a rollback from {NEW_RELEASE} ({REFERENCE_ADR})."
OLDER_PARAGRAPH = "\n".join((
    f"The previous release of {PREVIOUS_RELEASE} is {OLDER_RELEASE} (ADR-0234 (a)).",
    f"A rollback from {PREVIOUS_RELEASE} to {OLDER_RELEASE} needs 0 for both counts.",
    OLDER_SENTENCE))
OLDEST_SENTENCE = f"They do not apply to a rollback from {PREVIOUS_RELEASE} or from {NEW_RELEASE} (ADR-0234 (h), {REFERENCE_ADR})."
OLDEST_PARAGRAPH = "\n".join((
    f"The rules of a rollback from {OLDER_RELEASE} to {OLDEST_RELEASE} stay below as a reference.",
    OLDEST_SENTENCE,
    f"The previous release of {OLDER_RELEASE} is {OLDEST_RELEASE} (ADR-0229 (a))."))
LEAD_SENTENCE = (f"For a rollback from {NEW_RELEASE} to {PREVIOUS_RELEASE}, skip steps 1 to 9 and every count, "
                 f"and do the steps of {START_LINK} ({ROLLBACK_ADR}).")
OLDER_LEAD_SENTENCE = (f"For a rollback from {PREVIOUS_RELEASE} to {OLDER_RELEASE}, do the steps of "
                       f"[Counts of a rollback to {OLDER_RELEASE}]({COUNTS_LINK}) (ADR-0234 (f)).")
GUIDE_SENTENCE = f"A rollback from {NEW_RELEASE} to {PREVIOUS_RELEASE} uses no step of this section ({ADAPTER_GUIDE_ADR})."


def build_rollback(new: str | None = NEW_PARAGRAPH, older: str | None = OLDER_PARAGRAPH,
                   oldest: str | None = OLDEST_PARAGRAPH, lead: str | None = LEAD_SENTENCE,
                   new_after_older: bool = False):
    """Return a good section "Rollback". An argument of None leaves its part out."""
    parts = [new, older] if not new_after_older else [older, new]
    parts = [part for part in (*parts, oldest) if part is not None]
    lead_text = " ".join(item for item in (OLDER_LEAD_SENTENCE, lead) if item is not None)
    return "\n\n".join((f"### {ROLLBACK_HEADING}", *INTRO_ITEMS, *parts,
                        f"#### {PATH_HEADING}", f"Use this path with care. {lead_text}",
                        "1. Run the first step.", f"##### Counts of a rollback to {OLDER_RELEASE}", "Two counts."))


def build_guide(sentence: str | None = GUIDE_SENTENCE):
    """Return a good section of the adapter guide. A sentence of None leaves it out."""
    body = ["This section gives the steps of two rollbacks of the image only:",
            f"- A rollback from {PREVIOUS_RELEASE} to {OLDER_RELEASE} uses step 1 and step 11."]
    if sentence is not None:
        body.append(f"{sentence} Each adapter keeps its route.")
    return "\n\n".join((f"## {ADAPTER_GUIDE_HEADING}", *body, "1. Stop every adapter on its host."))


def without(text, part):
    """Return the text without one part and its line break. Fail when the part is missing."""
    for form in (f"{part}\n", f"\n{part}", part):
        if form in text:
            return text.replace(form, "", 1)
    raise AssertionError(f"the case text lacks {part!r}")


def replaced(text, old, new):
    if old not in text:
        raise AssertionError(f"the case text lacks {old!r}")
    return text.replace(old, new)


def all_rollback_checks(section):
    for check in (require_rollback_paragraph, require_paragraph_order, require_reference_texts, require_path_lead):
        check(section)


FENCE = "```sql\nSELECT count(*) FROM audit_log;\n```"
class RollbackCase(TypedDict, total=False):
    """The keyword arguments of `build_rollback` that one case changes."""

    new: str | None
    older: str | None
    oldest: str | None
    lead: str | None
    new_after_older: bool


ROLLBACK_CASES: tuple[tuple[str, RollbackCase, str], ...] = (
    ("paragraph removed", {"new": None}, NEW_LABEL),
    ("no migration text removed",
     {"new": without(NEW_PARAGRAPH, f"Release {NEW_RELEASE} adds no migration.")},
     NO_MIGRATION_PHRASE),
    ("start steps link removed", {"new": replaced(NEW_PARAGRAPH, START_LINK, "the start steps")}, START_STEPS_LINK),
    ("start ADR removed", {"new": replaced(NEW_PARAGRAPH, START_ADR, "ADR-0000")}, START_ADR),
    ("rollback ADR removed", {"new": replaced(NEW_PARAGRAPH, ROLLBACK_ADR, "ADR-0000")}, ROLLBACK_ADR),
    ("skip sentence removed", {"new": without(NEW_PARAGRAPH, SKIP_SENTENCE)}, "skips every count"),
    ("connection page sentence removed", {"new": without(NEW_PARAGRAPH, CONNECTION_SENTENCE)}, "connection page"),
    ("counts link added", {"new": f"{NEW_PARAGRAPH} See [Counts]({COUNTS_LINK})."}, COUNTS_LINK),
    ("adapter guide link added",
     {"new": f"{NEW_PARAGRAPH} See [Roll back the code]({ADAPTER_GUIDE_LINK}#roll-back-the-code)."},
     ADAPTER_GUIDE_LINK),
    ("fence added", {"new": f"{NEW_PARAGRAPH}\n\n{FENCE}"}, "has a fence"),
    ("stop sentence added", {"new": f"{NEW_PARAGRAPH} Stop each adapter."}, STOP_ADAPTER_PHRASE),
    ("zero counts sentence added", {"new": f"{NEW_PARAGRAPH} Check that both counts are 0."}, COUNTS_ZERO_PHRASE),
    ("paragraph moved after the paragraph of 0.9.0", {"new_after_older": True}, "comes after"),
    ("0.9.0 reference sentence removed", {"older": without(OLDER_PARAGRAPH, OLDER_SENTENCE)}, OLDER_LABEL),
    ("0.9.0 reference sentence not negated",
     {"older": replaced(OLDER_PARAGRAPH, "does not apply", "does apply")},
     OLDER_LABEL),
    ("0.8.0 reference sentence removed", {"oldest": without(OLDEST_PARAGRAPH, OLDEST_SENTENCE)}, OLDEST_LABEL),
    ("path lead sentence removed", {"lead": None}, "no sentence for the rollback"),
    ("path lead counts link added", {"lead": f"{LEAD_SENTENCE[:-1]} and [Counts]({COUNTS_LINK})."}, COUNTS_LINK),
)


class RollbackTextNegativeTests(unittest.TestCase):
    """Each check fails on a good text with one change, and passes on the good text."""

    def test_good_rollback_text_passes(self):
        all_rollback_checks(build_rollback())

    def test_good_adapter_guide_passes(self):
        require_adapter_guide(build_guide())

    def test_each_change_of_the_rollback_text_fails(self):
        for name, arguments, fragment in ROLLBACK_CASES:
            with self.subTest(name):
                with self.assertRaises(AssertionError) as caught:
                    all_rollback_checks(build_rollback(**arguments))
                self.assertIn(fragment, str(caught.exception))

    def test_removed_adapter_guide_sentence_fails(self):
        with self.assertRaises(AssertionError) as caught:
            require_adapter_guide(build_guide(sentence=None))
        self.assertIn("no step", str(caught.exception))


class RollbackTextTests(unittest.TestCase):
    """Check the real docs."""

    def rollback(self):
        return runbook_heading_section(ROLLBACK_HEADING, 3)

    def test_rollback_paragraph(self):
        require_rollback_paragraph(self.rollback())

    def test_paragraph_order(self):
        require_paragraph_order(self.rollback())

    def test_reference_texts(self):
        require_reference_texts(self.rollback())

    def test_path_lead(self):
        require_path_lead(self.rollback())

    def test_adapter_guide(self):
        require_adapter_guide(runbook_heading_section(ADAPTER_GUIDE_HEADING, 2, path=ADAPTER_GUIDE))


if __name__ == "__main__":
    unittest.main()
