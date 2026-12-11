"""Check the text of the rollback from 0.10.1 to 0.10.0 in the docs without Docker.

ADR-0242 (h) keeps the rollback from 0.10.1 to 0.10.0 as a reference.
The reference texts for the rollbacks to 0.9.0 and 0.8.0 also exclude rollbacks from 0.10.2 and 0.10.3.
The checks read the section "Rollback" of `docs/ops/runbook.md` and the section "Roll back the code" of
`docs/ops/adapter-account.md`. They name no step number.
Each negative case changes one item in a copy of valid text.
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
runbook_text = path_text.runbook_text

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


def path_lead_paragraphs(section):
    """Return the paragraphs of the path on the newer schema before its first numbered step."""
    _, found, rest = section.partition(f"\n#### {PATH_HEADING}\n")
    if not found:
        fail(f"the section {ROLLBACK_HEADING!r} lacks the heading {PATH_HEADING!r}")
    lead = []
    for line in rest.splitlines():
        if re.match(r"^(?:\d+\. |#{1,6} )", line):
            break
        lead.append(line)
    return [squash(block) for block in re.split(r"\n\s*\n", "\n".join(lead)) if block.strip()]


def locate(blocks, pattern, label, skip=()):
    """Return the index of the first paragraph that matches the pattern and is not in `skip`."""
    for index, (text, _) in enumerate(blocks):
        if index not in skip and pattern.search(text):
            return index
    return fail(f"no paragraph of the section {ROLLBACK_HEADING!r} is the {label}")


def locate_new(blocks):
    """Return the index of the paragraph of 0.10.1. Skip the reference texts of ADR-0238 (h) and ADR-0242 (h)."""
    for index, (text, _) in enumerate(blocks):
        if NEW_PATTERN.search(text) and REFERENCE_ADR not in text and "ADR-0242 (h)" not in text:
            return index
    return fail(f"no paragraph of the section {ROLLBACK_HEADING!r} is the {NEW_LABEL}")


def require_exact_sentences(text, expected, where, ordered=False):
    """Each sentence of the text is one of the expected sentences, and each expected sentence stands once.

    When `ordered` is true, the sentences also stand in the order of `expected` (RC-14).
    """
    found = sentences(text)
    for sentence in found:
        if sentence not in expected:
            fail(f"the {where} holds the sentence {sentence!r}, which is none of the {len(expected)} fixed sentences")
    for sentence in expected:
        count = found.count(sentence)
        if count != 1:
            fail(f"the {where} holds the sentence {sentence!r} {count} times, not once: {text!r}")
    if ordered and found != list(expected):
        fail(f"the {where} holds its fixed sentences in another order than {list(expected)!r}: {found!r}")


def require_rollback_paragraph(section):
    """The paragraph of 0.10.1 holds exactly the six fixed sentences, in order, and no fence."""
    blocks = prose_blocks(rollback_intro(section))
    text, fenced = blocks[locate_new(blocks)]
    require_exact_sentences(text, NEW_SENTENCES, NEW_LABEL, ordered=True)
    if fenced:
        fail(f"the {NEW_LABEL} has a fence: {text!r}")


def require_paragraph_order(section):
    """The paragraph of 0.10.1 comes before the paragraph of the rollback to 0.9.0."""
    blocks = prose_blocks(rollback_intro(section))
    new = locate_new(blocks)
    older = locate(blocks, OLDER_PATTERN, OLDER_LABEL, skip=(new,))
    if new > older:
        fail(f"the {NEW_LABEL} comes after the paragraph of the rollback to {OLDER_RELEASE}")


def require_reference_text(blocks, index, label, sentence):
    """Require the fixed exclusion. Reject other sentences that name an excluded release."""
    text = blocks[index][0]
    found = sentences(text)
    if sentence not in found:
        fail(f"the {label} lacks the sentence {sentence!r}: {text!r}")
    excluded_releases = re.findall(r"\b\d+\.\d+\.\d+\b", sentence)
    for line in found:
        if line == sentence:
            continue
        for release in excluded_releases:
            if names_release(line, release):
                fail(f"the {label} has another sentence that names {release}: {line!r}")


def require_reference_texts(section):
    """Check the release exclusions in the rollback references for 0.9.0 and 0.8.0."""
    blocks = prose_blocks(rollback_intro(section))
    new = locate_new(blocks)
    older = locate(blocks, OLDER_PATTERN, OLDER_LABEL, skip=(new,))
    oldest = locate(blocks, OLDEST_PATTERN, OLDEST_LABEL, skip=(new, older))
    require_reference_text(blocks, older, OLDER_LABEL, OLDER_SENTENCE)
    require_reference_text(blocks, oldest, OLDEST_LABEL, OLDEST_SENTENCE)


def require_path_lead(section):
    """One paragraph of the path lead names 0.10.1. It holds exactly the two fixed sentences, in order."""
    paragraphs = path_lead_paragraphs(section)
    where = f"text of {PATH_HEADING!r} before its first step"
    named = [paragraph for paragraph in paragraphs if names_release(paragraph, NEW_RELEASE)]
    if not named:
        fail(f"the {where} has no sentence for the rollback from {NEW_RELEASE}: {paragraphs!r}")
    if len(named) > 1:
        fail(f"the {where} names {NEW_RELEASE} in more than one paragraph: {named!r}")
    found = sentences(named[0])
    if found != list(LEAD_SENTENCES):
        fail(f"the {where} holds {found!r} for {NEW_RELEASE} instead of {list(LEAD_SENTENCES)!r}")


def require_adapter_guide(guide_section):
    """The 0.10.1 paragraph holds exactly its two sentences. No other sentence names 0.10.1."""
    where = f"section {ADAPTER_GUIDE_HEADING!r} of the adapter guide"
    found = sentences(guide_section)
    named = [line for line in found if names_release(line, NEW_RELEASE)]
    if named != [GUIDE_SENTENCE]:
        fail(f"the {where} lacks the exact sentence {GUIDE_SENTENCE!r}. Its sentences with {NEW_RELEASE!r}: {named!r}")
    expected = f"{GUIDE_SENTENCE} {ROUTE_SENTENCE}"
    if expected not in (text for text, _ in prose_blocks(guide_section)):
        fail(f"The {NEW_RELEASE} rollback paragraph must match this text.\n{expected}")


# Good text for the negative cases. Each case changes one item of it.
INTRO_ITEMS = ("Check first that the images of the previous tag exist.",
               "- [Roll back on the newer schema](#roll-back-on-the-newer-schema) starts the previous `app`.")
FIRST_SENTENCE = f"The previous release of {NEW_RELEASE} is {PREVIOUS_RELEASE} ({START_ADR})."
SKIP_SENTENCE = f"A rollback from {NEW_RELEASE} to {PREVIOUS_RELEASE} skips every count and every adapter step ({ROLLBACK_ADR}, (g))."
CONNECTION_SENTENCE = f"Tell each person with an open connection page to load that page again ({ROLLBACK_ADR})."
START_LINK = f"[Start steps of both rollbacks]({START_STEPS_LINK})"
NEW_SENTENCES = (
    FIRST_SENTENCE,
    f"Release {NEW_RELEASE} adds no migration.",
    SKIP_SENTENCE,
    f"Check that the images of {PREVIOUS_RELEASE} exist, as above.",
    f"Then do the steps of {START_LINK} ({ROLLBACK_ADR}).",
    CONNECTION_SENTENCE)
NEW_PARAGRAPH = "\n".join(NEW_SENTENCES)
IMAGES_SENTENCE = NEW_SENTENCES[3]
START_SENTENCE = NEW_SENTENCES[4]
OLDER_SENTENCE = (f"This text does not apply to a rollback from {NEW_RELEASE}, 0.10.2, or 0.10.3 "
                  f"({REFERENCE_ADR}, ADR-0242 (h), ADR-0246 (h)).")
OLDER_PARAGRAPH = "\n".join((
    f"The previous release of {PREVIOUS_RELEASE} is {OLDER_RELEASE} (ADR-0234 (a)).",
    f"A rollback from {PREVIOUS_RELEASE} to {OLDER_RELEASE} needs 0 for both counts.",
    OLDER_SENTENCE))
OLDEST_SENTENCE = (f"They do not apply to a rollback from {PREVIOUS_RELEASE}, {NEW_RELEASE}, 0.10.2, or 0.10.3 "
                   f"(ADR-0234 (h), {REFERENCE_ADR}, ADR-0242 (h), ADR-0246 (h)).")
OLDEST_PARAGRAPH = "\n".join((
    f"The rules of a rollback from {OLDER_RELEASE} to {OLDEST_RELEASE} stay below as a reference.",
    OLDEST_SENTENCE,
    f"The previous release of {OLDER_RELEASE} is {OLDEST_RELEASE} (ADR-0229 (a))."))
LEAD_SENTENCES = (
    f"For a rollback from {NEW_RELEASE} to {PREVIOUS_RELEASE}, skip steps 1 to 9 and every count ({ROLLBACK_ADR}).",
    f"After that, do the [start steps]({START_STEPS_LINK}) of the rollback from {NEW_RELEASE} ({ROLLBACK_ADR}).")
LEAD_PARAGRAPH = "\n".join(LEAD_SENTENCES)
OLDER_LEAD_SENTENCE = (f"For a rollback from {PREVIOUS_RELEASE} to {OLDER_RELEASE}, do the steps of "
                       f"[Counts of a rollback to {OLDER_RELEASE}]({COUNTS_LINK}) (ADR-0234 (f)).")
GUIDE_SENTENCE = f"A rollback from {NEW_RELEASE} to {PREVIOUS_RELEASE} uses no step of this section ({ADAPTER_GUIDE_ADR})."
ROUTE_SENTENCE = "Each adapter keeps its route."


def build_rollback(new: str | None = NEW_PARAGRAPH, older: str | None = OLDER_PARAGRAPH,
                   oldest: str | None = OLDEST_PARAGRAPH, lead: str | None = LEAD_PARAGRAPH,
                   new_after_older: bool = False):
    """Return a good section "Rollback". An argument of None leaves its part out."""
    parts = [new, older] if not new_after_older else [older, new]
    parts = [part for part in (*parts, oldest) if part is not None]
    lead_parts = [item for item in ("Use this path with care.", OLDER_LEAD_SENTENCE, lead) if item is not None]
    return "\n\n".join((f"### {ROLLBACK_HEADING}", *INTRO_ITEMS, *parts,
                        f"#### {PATH_HEADING}", *lead_parts,
                        "1. Run the first step.", f"##### Counts of a rollback to {OLDER_RELEASE}", "Two counts."))


def build_guide(sentence: str | None = GUIDE_SENTENCE, route: str = ROUTE_SENTENCE):
    """Return a good section of the adapter guide. A sentence of None leaves it out."""
    body = ["This section gives the steps of two rollbacks of the image only:",
            f"- A rollback from {PREVIOUS_RELEASE} to {OLDER_RELEASE} uses step 1 and step 11."]
    body.append(route if sentence is None else f"{sentence} {route}")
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
RESTORE_LINK = "[Roll back with the _premigrate set](#roll-back-with-the-_premigrate-set)"


class RollbackCase(TypedDict, total=False):
    """The keyword arguments of `build_rollback` that one case changes."""

    new: str | None
    older: str | None
    oldest: str | None
    lead: str | None
    new_after_older: bool


def moved_after(sentence, anchor) -> RollbackCase:
    """Return a case that moves one sentence of the paragraph of 0.10.1 to stand after another one."""
    rest = [item for item in NEW_SENTENCES if item != sentence]
    rest.insert(rest.index(anchor) + 1, sentence)
    return {"new": "\n".join(rest)}


def moved_before(sentence, anchor) -> RollbackCase:
    """Return a case that moves one sentence of the paragraph of 0.10.1 to stand before another one."""
    rest = [item for item in NEW_SENTENCES if item != sentence]
    rest.insert(rest.index(anchor), sentence)
    return {"new": "\n".join(rest)}


def added(sentence) -> RollbackCase:
    """Return a case that adds one sentence to the paragraph of 0.10.1."""
    return {"new": f"{NEW_PARAGRAPH} {sentence}"}


ROLLBACK_CASES: tuple[tuple[str, RollbackCase, str], ...] = (
    ("paragraph removed", {"new": None}, NEW_LABEL),
    ("no migration text removed",
     {"new": without(NEW_PARAGRAPH, NEW_SENTENCES[1])}, NEW_SENTENCES[1]),
    ("start steps link removed",
     {"new": replaced(NEW_PARAGRAPH, START_LINK, "the start steps")}, "Then do the steps of the start steps"),
    ("start ADR removed", {"new": replaced(NEW_PARAGRAPH, START_ADR, "ADR-0000")}, "ADR-0000"),
    ("rollback ADR removed", {"new": replaced(NEW_PARAGRAPH, ROLLBACK_ADR, "ADR-0000")}, "ADR-0000"),
    ("skip sentence removed", {"new": without(NEW_PARAGRAPH, SKIP_SENTENCE)}, SKIP_SENTENCE),
    ("connection page sentence removed", {"new": without(NEW_PARAGRAPH, CONNECTION_SENTENCE)}, CONNECTION_SENTENCE),
    ("counts link added", added(f"See [Counts]({COUNTS_LINK})."), COUNTS_LINK),
    ("adapter guide link added",
     added(f"See [Roll back the code]({ADAPTER_GUIDE_LINK}#roll-back-the-code)."), ADAPTER_GUIDE_LINK),
    ("fence added", {"new": f"{NEW_PARAGRAPH}\n\n{FENCE}"}, "has a fence"),
    ("stop sentence added", added("Stop each adapter."), "Stop each adapter."),
    ("zero counts sentence added", added("Check that both counts are 0."), "Check that both counts are 0."),
    ("restore link added", added(f"Then restore the set with {RESTORE_LINK}."), "Then restore the set with"),
    ("restore need added to the skip sentence",
     {"new": replaced(NEW_PARAGRAPH, SKIP_SENTENCE, f"{SKIP_SENTENCE[:-1]} but needs the _premigrate restore.")},
     "but needs the _premigrate restore"),
    ("adapter and count steps added in prose",
     added("Stop every adapter and run the two counts first."), "Stop every adapter and run the two counts first."),
    ("env step added", added("Set the previous tag in `.env` first."), "Set the previous tag in `.env` first."),
    ("container delete added",
     added("Delete the container of `app` first."), "Delete the container of `app` first."),
    ("wrong previous release",
     {"new": replaced(NEW_PARAGRAPH, FIRST_SENTENCE, f"The previous release of {NEW_RELEASE} is {OLDER_RELEASE}.")},
     f"The previous release of {NEW_RELEASE} is {OLDER_RELEASE}."),
    ("image check moved after the start steps", moved_after(IMAGES_SENTENCE, START_SENTENCE), "in another order"),
    ("connection page sentence moved before the start steps",
     moved_before(CONNECTION_SENTENCE, START_SENTENCE), "in another order"),
    ("paragraph moved after the paragraph of 0.9.0", {"new_after_older": True}, "comes after"),
    ("0.9.0 reference sentence removed", {"older": without(OLDER_PARAGRAPH, OLDER_SENTENCE)}, OLDER_LABEL),
    ("0.9.0 reference omits 0.10.2",
     {"older": replaced(OLDER_PARAGRAPH, "0.10.1, 0.10.2, or 0.10.3", "0.10.1 or 0.10.3")}, OLDER_LABEL),
    ("0.9.0 reference omits 0.10.3",
     {"older": replaced(OLDER_PARAGRAPH, "0.10.1, 0.10.2, or 0.10.3", "0.10.1 or 0.10.2")}, OLDER_LABEL),
    ("0.9.0 reference sentence not negated",
     {"older": replaced(OLDER_PARAGRAPH, "does not apply", "does apply")},
     OLDER_LABEL),
    ("0.9.0 reference excludes 0.10.0 and includes 0.10.1",
     {"older": replaced(OLDER_PARAGRAPH, OLDER_SENTENCE,
                        f"This text does not apply to a rollback from {PREVIOUS_RELEASE}, "
                        f"but it applies to a rollback from {NEW_RELEASE} ({REFERENCE_ADR}).")},
     OLDER_LABEL),
    ("0.9.0 reference names 0.10.1 in a second sentence",
     {"older": f"{OLDER_PARAGRAPH} Use it for a rollback from {NEW_RELEASE} too."}, "another sentence"),
    ("0.8.0 reference sentence removed", {"oldest": without(OLDEST_PARAGRAPH, OLDEST_SENTENCE)}, OLDEST_LABEL),
    ("0.8.0 reference excludes 0.10.0 and includes 0.10.1",
     {"oldest": replaced(OLDEST_PARAGRAPH, OLDEST_SENTENCE,
                         f"They do not apply to a rollback from {PREVIOUS_RELEASE}, "
                         f"but they apply to a rollback from {NEW_RELEASE} (ADR-0234 (h), {REFERENCE_ADR}).")},
     OLDEST_LABEL),
    ("path lead sentence removed", {"lead": None}, "no sentence for the rollback"),
    ("path lead counts link added", {"lead": f"{LEAD_PARAGRAPH} See [Counts]({COUNTS_LINK})."}, COUNTS_LINK),
    ("path lead says run steps 1 to 9",
     {"lead": replaced(LEAD_PARAGRAPH, "skip steps 1 to 9", "run steps 1 to 9")}, "run steps 1 to 9"),
    ("path lead adds a restore",
     {"lead": replaced(LEAD_PARAGRAPH, "every count", "every count after a restore of the _premigrate set")},
     "after a restore of the _premigrate set"),
    ("path lead names 0.10.1 in a second paragraph",
     {"lead": f"{LEAD_PARAGRAPH}\n\nFor a rollback from {NEW_RELEASE} to {OLDER_RELEASE}, restore the set."},
     "more than one paragraph"),
)


class GuideCase(TypedDict, total=False):
    """The keyword arguments of `build_guide` that one case changes."""

    sentence: str | None
    route: str


GUIDE_CASES: tuple[tuple[str, GuideCase, str], ...] = (
    ("no step 11", {"sentence": f"A rollback from {NEW_RELEASE} to {PREVIOUS_RELEASE} uses step 1 and no step 11 "
                               f"of this section ({ADAPTER_GUIDE_ADR})."}, "no step 11"),
    ("target 0.8.0", {"sentence": f"A rollback from {NEW_RELEASE} to {OLDEST_RELEASE} uses no step of this section "
                                  f"({ADAPTER_GUIDE_ADR})."}, f"to {OLDEST_RELEASE}"),
    ("sentence removed", {"sentence": None}, "uses no step of this section"),
    ("v1 route", {"route": "Use the v1 route."}, ROUTE_SENTENCE),
    ("route removed", {"route": ""}, ROUTE_SENTENCE),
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

    def test_each_change_of_the_adapter_guide_fails(self):
        for name, arguments, fragment in GUIDE_CASES:
            with self.subTest(name):
                with self.assertRaises(AssertionError) as caught:
                    require_adapter_guide(build_guide(**arguments))
                self.assertIn(fragment, str(caught.exception))

    def test_real_adapter_guide_rejects_route_changes(self):
        section = runbook_heading_section(ADAPTER_GUIDE_HEADING, 2, path=ADAPTER_GUIDE)
        paragraph = f"{GUIDE_SENTENCE} {ROUTE_SENTENCE}"
        self.assertEqual(section.count(paragraph), 1)
        for name, route in (("v1 route", " Use the v1 route."), ("route removed", "")):
            with self.subTest(name):
                mutant = section.replace(paragraph, f"{GUIDE_SENTENCE}{route}", 1)
                with self.assertRaisesRegex(AssertionError, re.escape(ROUTE_SENTENCE)):
                    require_adapter_guide(mutant)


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

    def test_0_8_0_reference_requires_0_10_2(self):
        section = self.rollback()
        original = "They do not apply to a rollback from 0.10.0, 0.10.1, 0.10.2, or 0.10.3"
        shortened = "They do not apply to a rollback from 0.10.0, 0.10.1, or 0.10.3"
        self.assertEqual(section.count(original), 1)
        mutant = section.replace(original, shortened, 1)
        with self.assertRaisesRegex(AssertionError, re.escape(f"the {OLDEST_LABEL} lacks the sentence")):
            require_reference_texts(mutant)

    def test_0_8_0_reference_requires_0_10_3(self):
        section = self.rollback()
        original = "They do not apply to a rollback from 0.10.0, 0.10.1, 0.10.2, or 0.10.3"
        shortened = "They do not apply to a rollback from 0.10.0, 0.10.1, or 0.10.2"
        self.assertEqual(section.count(original), 1)
        mutant = section.replace(original, shortened, 1)
        with self.assertRaisesRegex(AssertionError, re.escape(f"the {OLDEST_LABEL} lacks the sentence")):
            require_reference_texts(mutant)

    def test_reference_texts_reject_0_10_2_in_a_second_sentence(self):
        section = self.rollback()
        cases = (
            ("0.9.0 reference names 0.10.2 in a second sentence", OLDER_SENTENCE,
             "Use this restore for a rollback from 0.10.2 as well."),
            ("0.8.0 reference names 0.10.2 in a second sentence", OLDEST_SENTENCE,
             "Use these rules for a rollback from 0.10.2 as well."),
        )
        for name, anchor, sentence in cases:
            with self.subTest(name):
                self.assertEqual(section.count(anchor), 1)
                mutant = section.replace(anchor, f"{anchor} {sentence}", 1)
                with self.assertRaisesRegex(AssertionError, r"another sentence that names 0\.10\.2"):
                    require_reference_texts(mutant)

    def test_path_lead(self):
        require_path_lead(self.rollback())

    def test_adapter_guide(self):
        require_adapter_guide(runbook_heading_section(ADAPTER_GUIDE_HEADING, 2, path=ADAPTER_GUIDE))


if __name__ == "__main__":
    unittest.main()
