"""Check the rollback of 0.10.3 and the reference of 0.10.2 against design D4."""

import importlib.util
import pathlib
import re
import unittest


ROLLBACK_SPEC = importlib.util.spec_from_file_location(
    "test_rollback_0_10_1_text", pathlib.Path(__file__).with_name("test_rollback_0_10_1_text.py")
)
if ROLLBACK_SPEC is None or ROLLBACK_SPEC.loader is None:
    raise ImportError("Cannot load test_rollback_0_10_1_text.py.")
prior = importlib.util.module_from_spec(ROLLBACK_SPEC)
ROLLBACK_SPEC.loader.exec_module(prior)

RELEASE = "0.10.2"
LATEST_RELEASE = "0.10.3"
ROLLBACK_LABEL = f"rollback paragraph of {RELEASE}"
ROLLBACK_PATTERN = prior.rollback_pattern(prior.NEW_RELEASE, RELEASE)
LATEST_ROLLBACK_LABEL = f"rollback paragraph of {LATEST_RELEASE}"
LATEST_ROLLBACK_PATTERN = prior.rollback_pattern(RELEASE, LATEST_RELEASE)
LATEST_REFERENCE_LABEL = f"reference paragraph of {RELEASE}"
LATEST_REFERENCE_ADR = "ADR-0246 (h)"
FAILED_UPGRADE_PARAGRAPH = (
    "After a failed `backup-premigrate` or `migrate`, use step 12 of [Upgrade](#upgrade). "
    "Step 12 names the rollback that applies, if any (ADR-0238 (f))."
)
LATEST_ROLLBACK_PARAGRAPHS = (
    (
        "The previous release of 0.10.3 is 0.10.2 (ADR-0246 (a)).",
        "Release 0.10.3 adds no migration.",
        "A rollback from 0.10.3 to 0.10.2 skips every count and every adapter step (ADR-0246 (f), (g)).",
        "Check that the images of 0.10.2 exist, as above.",
        f"Then do the steps of {prior.START_LINK} (ADR-0246 (f)).",
    ),
    (
        "The rules of a rollback from 0.10.2 to 0.10.1 stay below as the reference of ADR-0242.",
        f"They do not apply to a rollback from 0.10.3 ({LATEST_REFERENCE_ADR}).",
    ),
)
RELOAD_FORM = (
    "When the address of the new unit form or of the type form holds `machine_id`, "
    "0.10.1 can refuse a reload of that form."
)
ROLLBACK_PARAGRAPHS = (
    (
        "The previous release of 0.10.2 is 0.10.1 (ADR-0242 (a)).",
        "Release 0.10.2 adds no migration.",
        "A rollback from 0.10.2 to 0.10.1 skips every count and every adapter step (ADR-0242 (f), (g)).",
        "Check that the images of 0.10.1 exist, as above.",
        f"Then do the steps of {prior.START_LINK} (ADR-0242 (f)).",
    ),
    (
        "Release 0.10.1 can refuse a save or a form link of 0.10.2 with the field or the query value `machine_id` "
        "(ADR-0242 (f)).",
        "The pages are the machine page, the unit tree page, the unit page, and the new unit form.",
        "They are also the type list, the type page, the type form, and the new recipe page.",
        "Tell each person with one of these pages open to load that page again (ADR-0242 (f)).",
        RELOAD_FORM,
        "A person with one of these two forms open loads the page with the form link again and opens the form from there.",
    ),
    (
        "The rules of a rollback from 0.10.1 to 0.10.0 stay below as the reference of ADR-0238.",
        f"They do not apply to a rollback from 0.10.2 or from 0.10.3 (ADR-0242 (h), {LATEST_REFERENCE_ADR}).",
    ),
)
LEAD_SENTENCES = (
    "For a rollback from 0.10.2, skip steps 1 to 9 and every count (ADR-0242 (f)).",
    f"After that, do the [start steps]({prior.START_STEPS_LINK}) of the rollback from 0.10.2 (ADR-0242 (f)).",
)
LATEST_LEAD_SENTENCES = (
    "For a rollback from 0.10.3, skip steps 1 to 9 and every count (ADR-0246 (f)).",
    f"After that, do the [start steps]({prior.START_STEPS_LINK}) of the rollback from 0.10.3 (ADR-0246 (f)).",
)
GUIDE_SENTENCES = (
    "A rollback from 0.10.2 uses no step of this section (ADR-0242 (g)).",
    prior.ROUTE_SENTENCE,
)
LATEST_GUIDE_SENTENCES = (
    "A rollback from 0.10.3 uses no step of this section (ADR-0246 (g)).",
    prior.ROUTE_SENTENCE,
)
RELATED_HEADING = "Related"
RELATED_LINK = "../adr/0242-upgrade-path-from-0-10-1-to-0-10-2.md"
RELATED_ITEM = (
    f"- [ADR-0242]({RELATED_LINK}): Upgrade path from release 0.10.1, "
    "item (g) says that a rollback to 0.10.1 has no adapter step"
)
LATEST_RELATED_LINK = "../adr/0246-upgrade-path-from-0-10-2-to-0-10-3.md"
LATEST_RELATED_ITEM = (
    f"- [ADR-0246]({LATEST_RELATED_LINK}): Upgrade path from release 0.10.2, "
    "item (g) says that a rollback to 0.10.2 has no adapter step"
)
ROLLBACK_ORDER_ERROR = "The three paragraphs of 0.10.2 must stand directly before the rollback paragraph of 0.10.1."
LATEST_ROLLBACK_ORDER_ERROR = "The two paragraphs of 0.10.3 must stand directly before the rollback paragraph of 0.10.2."
FAILED_UPGRADE_ORDER_ERROR = "The 0.10.3 rollback paragraph must directly follow the fixed paragraph for a failed upgrade."
RELATED_ERROR = "The adapter guide needs the fixed item of ADR-0242 directly after the item of ADR-0238."
LATEST_RELATED_ERROR = "The adapter guide needs the fixed item of ADR-0246 directly after the item of ADR-0242."
LEAD_LABEL = "lead of 'Roll back on the newer schema'"
GUIDE_LABEL = "section 'Roll back the code' of the adapter guide"


def locate_reference_rollback(blocks: list[tuple[str, bool]]) -> int:
    """Find the 0.10.2 rollback paragraph after the reference notice."""
    reference = prior.squash(LATEST_REFERENCE_PARAGRAPH)
    skip = [index for index, (text, _) in enumerate(blocks) if text == reference]
    return prior.locate(blocks, ROLLBACK_PATTERN, ROLLBACK_LABEL, skip=skip)


def require_latest_rollback_paragraphs(section: str) -> None:
    """Check the two fixed paragraphs before the reference rollback of 0.10.2."""
    blocks = prior.prose_blocks(prior.rollback_intro(section))
    first = prior.locate(blocks, LATEST_ROLLBACK_PATTERN, LATEST_ROLLBACK_LABEL)
    previous = locate_reference_rollback(blocks)
    # A changed reference notice can match the rollback locator.
    if previous == first + 1:
        text, _ = blocks[previous]
        reference = LATEST_ROLLBACK_PARAGRAPHS[1]
        if text.startswith(reference[0]):
            prior.require_exact_sentences(text, reference, LATEST_REFERENCE_LABEL, ordered=True)
    if previous - first != len(LATEST_ROLLBACK_PARAGRAPHS):
        prior.fail(LATEST_ROLLBACK_ORDER_ERROR)
    if first == 0 or blocks[first - 1] != (FAILED_UPGRADE_PARAGRAPH, False):
        prior.fail(FAILED_UPGRADE_ORDER_ERROR)
    labels = (LATEST_ROLLBACK_LABEL, LATEST_REFERENCE_LABEL)
    for (text, fenced), expected, label in zip(blocks[first:previous], LATEST_ROLLBACK_PARAGRAPHS, labels):
        prior.require_exact_sentences(text, expected, label, ordered=True)
        if fenced:
            prior.fail(f"The {label} has a fence.")


def require_rollback_paragraphs(section: str) -> None:
    """Check the three fixed paragraphs before the reference rollback of 0.10.1."""
    blocks = prior.prose_blocks(prior.rollback_intro(section))
    first = locate_reference_rollback(blocks)
    previous = prior.locate_new(blocks)
    if previous - first != len(ROLLBACK_PARAGRAPHS):
        prior.fail(ROLLBACK_ORDER_ERROR)
    for (text, fenced), expected in zip(blocks[first:previous], ROLLBACK_PARAGRAPHS):
        prior.require_exact_sentences(text, expected, ROLLBACK_LABEL, ordered=True)
        if fenced:
            prior.fail(f"The {ROLLBACK_LABEL} has a fence.")


def require_release_paragraph(
    paragraphs: list[str], release: str, expected: tuple[str, ...], following: tuple[str, str], where: str
) -> None:
    """Check the rollback paragraph directly before the specified release paragraph."""
    indexes = [index for index, paragraph in enumerate(paragraphs) if prior.names_release(paragraph, release)]
    if len(indexes) != 1:
        prior.fail(f"The {where} needs one paragraph for the rollback from {release}. Found {len(indexes)}.")
    index = indexes[0]
    prior.require_exact_sentences(paragraphs[index], expected, where, ordered=True)
    next_release, next_sentence = following
    if index + 1 == len(paragraphs) or not paragraphs[index + 1].startswith(next_sentence):
        prior.fail(f"The paragraph of {release} in the {where} must stand before the paragraph of {next_release}.")


def require_path_lead(section: str) -> None:
    """Check the fixed lead of the path on the newer schema."""
    paragraphs = prior.path_lead_paragraphs(section)
    require_release_paragraph(paragraphs, RELEASE, LEAD_SENTENCES, (prior.NEW_RELEASE, prior.LEAD_SENTENCES[0]), LEAD_LABEL)
    require_release_paragraph(paragraphs, LATEST_RELEASE, LATEST_LEAD_SENTENCES, (RELEASE, LEAD_SENTENCES[0]), LEAD_LABEL)


def require_adapter_guide(section: str) -> None:
    """Check the two rollback paragraphs in the adapter guide."""
    paragraphs = [prior.squash(block) for block in re.split(r"\n\s*\n", section)]
    require_release_paragraph(paragraphs, RELEASE, GUIDE_SENTENCES, (prior.NEW_RELEASE, prior.GUIDE_SENTENCE), GUIDE_LABEL)
    require_release_paragraph(paragraphs, LATEST_RELEASE, LATEST_GUIDE_SENTENCES, (RELEASE, GUIDE_SENTENCES[0]), GUIDE_LABEL)


def require_related_item(lines: list[str], adr: str, previous_adr: str, expected: str, error: str) -> None:
    """Check the text, link, and position of a related ADR item."""
    items = [index for index, line in enumerate(lines) if line.startswith(f"- [{adr}]")]
    if len(items) != 1:
        prior.fail(error)
    index = items[0]
    if lines[index] != expected or index == 0 or not lines[index - 1].startswith(f"- [{previous_adr}]("):
        prior.fail(error)


def require_related_adr(section: str) -> None:
    """Check the related items of ADR-0242 and ADR-0246."""
    lines = section.splitlines()
    require_related_item(lines, "ADR-0242", "ADR-0238", RELATED_ITEM, RELATED_ERROR)
    require_related_item(lines, "ADR-0246", "ADR-0242", LATEST_RELATED_ITEM, LATEST_RELATED_ERROR)


MAIN_PARAGRAPH, PAGE_PARAGRAPH, REFERENCE_PARAGRAPH = ("\n".join(block) for block in ROLLBACK_PARAGRAPHS)
ROLLBACK_TEXT = "\n\n".join((MAIN_PARAGRAPH, PAGE_PARAGRAPH, REFERENCE_PARAGRAPH))
LATEST_MAIN_PARAGRAPH, LATEST_REFERENCE_PARAGRAPH = ("\n".join(block) for block in LATEST_ROLLBACK_PARAGRAPHS)
LEAD_PARAGRAPH = "\n".join(LEAD_SENTENCES)
LATEST_LEAD_PARAGRAPH = "\n".join(LATEST_LEAD_SENTENCES)
GUIDE_PARAGRAPH = " ".join(GUIDE_SENTENCES)
LATEST_GUIDE_PARAGRAPH = " ".join(LATEST_GUIDE_SENTENCES)
ROLLBACK_FIXTURE = prior.replaced(
    prior.replaced(
        prior.build_rollback(), prior.NEW_PARAGRAPH,
        f"{FAILED_UPGRADE_PARAGRAPH}\n\n"
        f"{LATEST_MAIN_PARAGRAPH}\n\n{LATEST_REFERENCE_PARAGRAPH}\n\n{ROLLBACK_TEXT}\n\n{prior.NEW_PARAGRAPH}",
    ),
    prior.LEAD_PARAGRAPH, f"{LATEST_LEAD_PARAGRAPH}\n\n{LEAD_PARAGRAPH}\n\n{prior.LEAD_PARAGRAPH}",
)
GUIDE_FIXTURE = prior.replaced(
    prior.build_guide(), prior.GUIDE_SENTENCE,
    f"{LATEST_GUIDE_PARAGRAPH}\n\n{GUIDE_PARAGRAPH}\n\n{prior.GUIDE_SENTENCE}",
)
RELATED_FIXTURE = (
    f"## {RELATED_HEADING}\n\n"
    "- [ADR-0238](../adr/0238-upgrade-path-from-0-10-0-to-0-10-1.md): Upgrade path from release 0.10.0\n"
    f"{RELATED_ITEM}\n"
    f"{LATEST_RELATED_ITEM}\n"
)

ROLLBACK_CASES = (
    ("missing rollback text", f"{ROLLBACK_TEXT}\n\n", "", ROLLBACK_LABEL),
    ("count added", MAIN_PARAGRAPH, f"{MAIN_PARAGRAPH}\nRun both counts.", "Run both counts."),
    ("SQL fence added", MAIN_PARAGRAPH, f"{MAIN_PARAGRAPH}\n\n{prior.FENCE}", "has a fence"),
    ("extra sentence", MAIN_PARAGRAPH, f"{MAIN_PARAGRAPH}\nRead the release notes.", "Read the release notes."),
    ("missing page", "the unit tree page, ", "", "The pages are"),
    ("missing form reload sentence", f"{RELOAD_FORM}\n", "", RELOAD_FORM),
    ("missing reference paragraph", f"{REFERENCE_PARAGRAPH}\n\n", "", ROLLBACK_ORDER_ERROR),
    ("paragraph after reference", REFERENCE_PARAGRAPH,
     f"{REFERENCE_PARAGRAPH}\n\nRead the release notes.", ROLLBACK_ORDER_ERROR),
    ("reference and page paragraphs swapped", f"{PAGE_PARAGRAPH}\n\n{REFERENCE_PARAGRAPH}",
     f"{REFERENCE_PARAGRAPH}\n\n{PAGE_PARAGRAPH}", "The rules of a rollback from 0.10.1"),
)
LATEST_ROLLBACK_CASES = (
    ("0.10.3 restore paragraph without an ADR citation", LATEST_MAIN_PARAGRAPH,
     f"For a rollback from 0.10.3, restore the `_premigrate` set.\n\n{LATEST_MAIN_PARAGRAPH}",
     FAILED_UPGRADE_ORDER_ERROR),
    ("0.10.3 restore paragraph with an ADR citation", LATEST_MAIN_PARAGRAPH,
     (f"For a rollback from 0.10.3, restore the `_premigrate` set ({LATEST_REFERENCE_ADR}).\n\n"
      f"{LATEST_MAIN_PARAGRAPH}"), FAILED_UPGRADE_ORDER_ERROR),
    ("restore paragraph before the 0.10.3 rollback", LATEST_MAIN_PARAGRAPH,
     f"A rollback from 0.10.2 to 0.10.1 restores the `_premigrate` set ({LATEST_REFERENCE_ADR}).\n\n"
     f"{LATEST_MAIN_PARAGRAPH}", LATEST_ROLLBACK_ORDER_ERROR),
    ("missing rollback text", f"{LATEST_MAIN_PARAGRAPH}\n\n", "", LATEST_ROLLBACK_LABEL),
    ("count added", LATEST_MAIN_PARAGRAPH, f"{LATEST_MAIN_PARAGRAPH}\nRun both counts.", "Run both counts."),
    ("SQL fence added", LATEST_MAIN_PARAGRAPH, f"{LATEST_MAIN_PARAGRAPH}\n\n{prior.FENCE}", "has a fence"),
    ("extra sentence", LATEST_MAIN_PARAGRAPH, f"{LATEST_MAIN_PARAGRAPH}\nRead the release notes.", "Read the release notes."),
    ("wrong release in the reference notice", f"from 0.10.3 ({LATEST_REFERENCE_ADR}).",
     f"from 0.10.2 ({LATEST_REFERENCE_ADR}).", "the reference paragraph of 0.10.2 holds the sentence"),
    ("missing reference paragraph", f"{LATEST_REFERENCE_PARAGRAPH}\n\n", "", LATEST_ROLLBACK_ORDER_ERROR),
    ("paragraph after reference", LATEST_REFERENCE_PARAGRAPH,
     f"{LATEST_REFERENCE_PARAGRAPH}\n\nRead the release notes.", LATEST_ROLLBACK_ORDER_ERROR),
)


class RollbackTextNegativeTests(unittest.TestCase):
    """Check that each rule accepts the fixed text and rejects a changed copy."""

    def test_each_change_of_the_latest_rollback_text_fails(self):
        require_latest_rollback_paragraphs(ROLLBACK_FIXTURE)
        for name, old, new, fragment in LATEST_ROLLBACK_CASES:
            with self.subTest(name):
                mutant = prior.replaced(ROLLBACK_FIXTURE, old, new)
                with self.assertRaisesRegex(AssertionError, re.escape(fragment)):
                    require_latest_rollback_paragraphs(mutant)

    def test_each_change_of_the_rollback_text_fails(self):
        require_rollback_paragraphs(ROLLBACK_FIXTURE)
        for name, old, new, fragment in ROLLBACK_CASES:
            with self.subTest(name):
                mutant = prior.replaced(ROLLBACK_FIXTURE, old, new)
                with self.assertRaises(AssertionError) as caught:
                    require_rollback_paragraphs(mutant)
                self.assertIn(fragment, str(caught.exception))

    def test_missing_path_lead_fails(self):
        require_path_lead(ROLLBACK_FIXTURE)
        mutant = prior.without(ROLLBACK_FIXTURE, LEAD_PARAGRAPH)
        with self.assertRaisesRegex(AssertionError, "needs one paragraph for the rollback"):
            require_path_lead(mutant)

    def test_missing_latest_path_lead_fails(self):
        mutant = prior.without(ROLLBACK_FIXTURE, LATEST_LEAD_PARAGRAPH)
        with self.assertRaisesRegex(AssertionError, r"needs one paragraph for the rollback from 0\.10\.3"):
            require_path_lead(mutant)

    def test_each_change_of_the_adapter_guide_fails(self):
        require_adapter_guide(GUIDE_FIXTURE)
        cases = (
            ("missing sentence", GUIDE_SENTENCES[0], "", "needs one paragraph for the rollback"),
            ("adapter route changed", GUIDE_PARAGRAPH, f"{GUIDE_SENTENCES[0]} Switch each adapter to v1.",
             "Switch each adapter to v1."),
        )
        for name, old, new, fragment in cases:
            with self.subTest(name):
                mutant = prior.replaced(GUIDE_FIXTURE, old, new)
                with self.assertRaises(AssertionError) as caught:
                    require_adapter_guide(mutant)
                self.assertIn(fragment, str(caught.exception))

    def test_missing_latest_adapter_guide_sentence_fails(self):
        mutant = prior.replaced(GUIDE_FIXTURE, LATEST_GUIDE_SENTENCES[0], "")
        with self.assertRaisesRegex(AssertionError, r"needs one paragraph for the rollback from 0\.10\.3"):
            require_adapter_guide(mutant)

    def test_each_change_of_the_related_adr_fails(self):
        require_related_adr(RELATED_FIXTURE)
        cases = (
            ("missing item", RELATED_ITEM, ""),
            ("wrong link", RELATED_LINK, "../adr/0238-upgrade-path-from-0-10-0-to-0-10-1.md"),
        )
        for name, old, new in cases:
            with self.subTest(name):
                mutant = prior.replaced(RELATED_FIXTURE, old, new)
                with self.assertRaises(AssertionError) as caught:
                    require_related_adr(mutant)
                self.assertEqual(RELATED_ERROR, str(caught.exception))

    def test_each_change_of_the_latest_related_adr_fails(self):
        cases = (
            ("missing item", LATEST_RELATED_ITEM, ""),
            ("wrong link", LATEST_RELATED_LINK, RELATED_LINK),
        )
        for name, old, new in cases:
            with self.subTest(name):
                mutant = prior.replaced(RELATED_FIXTURE, old, new)
                with self.assertRaisesRegex(AssertionError, re.escape(LATEST_RELATED_ERROR)):
                    require_related_adr(mutant)


class RollbackTextTests(unittest.TestCase):
    """Check the real docs."""

    def test_latest_rollback_paragraphs(self):
        require_latest_rollback_paragraphs(prior.runbook_heading_section(prior.ROLLBACK_HEADING, 3))

    def test_rollback_paragraphs(self):
        require_rollback_paragraphs(prior.runbook_heading_section(prior.ROLLBACK_HEADING, 3))

    def test_path_lead(self):
        require_path_lead(prior.runbook_heading_section(prior.ROLLBACK_HEADING, 3))

    def test_adapter_guide(self):
        require_adapter_guide(prior.runbook_heading_section(prior.ADAPTER_GUIDE_HEADING, 2, path=prior.ADAPTER_GUIDE))

    def test_related_adr(self):
        require_related_adr(prior.runbook_heading_section(RELATED_HEADING, 2, path=prior.ADAPTER_GUIDE))


if __name__ == "__main__":
    unittest.main()
