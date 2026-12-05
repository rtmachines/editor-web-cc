"""Check the start release and the adapter step of the upgrade path in the docs without Docker.

The next release changes START_RELEASE, OLDER_RELEASE, OLDER_TARGET, OLDER_TAG, and START_ADR.
ROLLBACK_090_RELEASE, ADAPTER_ADR, and UPGRADE_HEADING stay fixed: the adapter step checks read them.
Helper users: test_failed_upgrade_state_text.py, test_plc_key_recovery_text.py, test_rollback_0_10_1_text.py,
test_rollback_path_text.py, test_start_release_text.py.
No case holds a step number, a release literal, or a copied sentence of the docs.
The checks read the section "Upgrade", the subsection of COUNTS_090_HEADING, and the section "Roll back with the
_premigrate set" of `docs/ops/runbook.md`. The cited steps are in the section "Roll back the code" of `docs/ops/adapter-account.md`.
The release procedure is in the section "Release" of `CONTRIBUTING.md`.
"""
import importlib.util
import pathlib
import re
import unittest
from typing import NoReturn

TEXT_SPEC = importlib.util.spec_from_file_location(
    "test_runbook_text", pathlib.Path(__file__).with_name("test_runbook_text.py"))
if TEXT_SPEC is None or TEXT_SPEC.loader is None:
    raise ImportError("cannot load test_runbook_text.py")
runbook_text = importlib.util.module_from_spec(TEXT_SPEC)
TEXT_SPEC.loader.exec_module(runbook_text)

runbook_heading_section = runbook_text.runbook_heading_section
runbook_numbered_steps = runbook_text.runbook_numbered_steps
runbook_fence_lines = runbook_text.runbook_fence_lines
LOAD_COUNT_LINK = runbook_text.LOAD_COUNT_LINK
COUNTS_090_HEADING = runbook_text.COUNTS_090_HEADING
COUNTS_090_QUERY = runbook_text.COUNTS_090_QUERY
ADAPTER_WORD = runbook_text.ADAPTER_WORD
ROLL_FORWARD_COMMAND = runbook_text.ROLL_FORWARD_COMMAND
RESTORE_LINK = runbook_text.RESTORE_LINK

REPO = pathlib.Path(__file__).resolve().parents[2]
RUNBOOK = REPO / "docs" / "ops" / "runbook.md"
ADAPTER_GUIDE = REPO / "docs" / "ops" / "adapter-account.md"
CONTRIBUTING = REPO / "CONTRIBUTING.md"

RELEASE_HEADING = "Release"
RELEASE_DISPATCH = "upgrade_from=v<previous>"
RELEASE_BRANCH = "on the release branch with"
RELEASE_WAIT = 'Wait for the job "Upgrade an older volume" to pass.'
RELEASE_MERGE = "merge the pull request"
RELEASE_TAG = re.compile(r"^\d+\. tag\b", re.IGNORECASE | re.MULTILINE)
RELEASE_PHRASES = ("head commit", "new dispatch")

START_RELEASE = "0.10.0"
ROLLBACK_090_RELEASE = "0.9.0"
UPGRADE_HEADING = "Upgrade"
OLDER_RELEASE = "0.8.0"
OLDER_TAG = "v0.9.0"
START_ADR = "ADR-0238 (a)"
ADAPTER_ADR = "ADR-0234 (g)"
ROLLBACK_LINK = "#roll-back-on-the-newer-schema"
UPGRADE_FIRST_LABEL = f"Upgrade an older installation to {START_RELEASE} first"
UPGRADE_FIRST = re.compile(rf"\bupgrade\b.*\bto {re.escape(START_RELEASE)} first\b", re.IGNORECASE)
USE_START_LABEL = f"use the directory `deploy/` and the runbook of tag `v{START_RELEASE}`"
USE_START_TAG = re.compile(rf"\buse the directory `deploy/` and the runbook of tag `v{re.escape(START_RELEASE)}`")
OLDER_TARGET = "0.9.0"
OLDER_UPGRADE_LABEL = f"{OLDER_RELEASE} first upgrades to {OLDER_TARGET} with the runbook of tag `{OLDER_TAG}`"
OLDER_UPGRADE = re.compile(
    rf"\bfirst upgrades to {re.escape(OLDER_TARGET)}\b.*\brunbook of tag `{re.escape(OLDER_TAG)}`")
NEGATION = re.compile(r"\b(?:never|not|obsolete|no longer)\b", re.IGNORECASE)
DO_NOT_START = re.compile(r"\bdo not start this upgrade\b", re.IGNORECASE)
PREMIGRATE_HEADING = "Roll back with the _premigrate set"
ADAPTER_GUIDE_HEADING = "Roll back the code"
V1_ROUTE = "v1 connection route"
KEEP_STOPPED_TEXT = "keep each adapter stopped"
KEEP_STOPPED = re.compile(rf"keep (?:each|the) adapter stopped until `app` of {re.escape(ROLLBACK_090_RELEASE)} runs\.")
KEEP_STOPPED_V2 = re.compile(
    r"else keep (?:it|the adapter) stopped until a release with the v2 connection route runs\.")
BOTH_COUNTS_ZERO = "both counts are 0"
STOP_RULES = ((f"keep each adapter stopped until app of {ROLLBACK_090_RELEASE} runs", KEEP_STOPPED),
              ("else keep it stopped until a release with the v2 connection route runs", KEEP_STOPPED_V2))
CITATION = re.compile(
    rf"\b[Ss]tep (\d+)(?: of)? \[Roll back the code\]\({re.escape(LOAD_COUNT_LINK)}\)")

ROUTE_STEP_SCOPE = "both rollback paths"
ROUTE_STEP_CONDITION = re.compile(
    r"\bonly (?:after|if|when)\b|\bunless\b|\bskip (?:this|the) step\b|\b(?:if|when|after) both counts\b"
    r"|\bstart the image\b")
PARAGRAPH_BREAK = re.compile(r"(\n[ \t]*\n)")
SENTENCE_BREAK = re.compile(r"(?<=[.!?])\s+|\n[ \t]*\n")
NOT_TRUE = "This is not true: "
ONLY_FROM = re.compile(rf"\bonly from {re.escape(START_RELEASE)}\b")
STOP_UPGRADE = "stop the upgrade"
STOP_TEXT = (f"Keep each adapter stopped until `app` of {ROLLBACK_090_RELEASE} runs. "
             "Else keep it stopped until a release with the v2 connection route runs.")


def squash(text):
    """Return the text with one space between words."""
    return " ".join(text.split())


def sentences(text):
    """Return the sentences of a text."""
    return re.split(r"(?<=[.!?])\s+", squash(text))


def fail(message: str) -> NoReturn:
    raise AssertionError(message)


def section_lead(section):
    """Return the text of a section before its first numbered step."""
    lead = []
    for line in section.splitlines()[1:]:
        if re.match(r"^\d+\. ", line):
            break
        lead.append(line)
    return squash("\n".join(lead))


def require_start_release_lead(section):
    """The text before the first step names the start release, the tags, and the ADR."""
    lead = section_lead(section)
    where = f"the text before the first step of {UPGRADE_HEADING!r}"
    only_from = [line for line in sentences(lead) if re.search(rf"\bonly from {re.escape(START_RELEASE)}\b", line)]
    if not only_from:
        fail(f"{where} lacks 'only from {START_RELEASE}': {lead!r}")
    reject_negated(only_from, where)
    for text in (START_ADR, f"v{START_RELEASE}"):
        if text not in lead:
            fail(f"{where} lacks {text!r}: {lead!r}")
    if not any(OLDER_RELEASE in line and OLDER_TAG in line for line in sentences(lead)):
        fail(f"{where} has no sentence with {OLDER_RELEASE!r} and {OLDER_TAG!r}: {lead!r}")
    require_upgrade_first_sentences(lead, where)


def require_upgrade_first_sentences(lead, where):
    """The lead sends an older site to the start release first, and an even older site to its target first, each with its tag."""
    lines = sentences(lead)
    first = [index for index, line in enumerate(lines) if UPGRADE_FIRST.search(line)]
    if len(first) != 1:
        fail(f"{where} needs one sentence '{UPGRADE_FIRST_LABEL}', found {len(first)}: {lead!r}")
    # The sentence of the directory and the tag is the one of "start release first" or the next one.
    use = [line for line in lines[first[0]:first[0] + 2] if USE_START_TAG.search(line)]
    if len(use) != 1:
        fail(f"{where} lacks the sentence '{USE_START_LABEL}' at or after '{UPGRADE_FIRST_LABEL}': {lead!r}")
    older = [line for line in lines if OLDER_RELEASE in line and OLDER_TAG in line]
    if not any(OLDER_UPGRADE.search(line) for line in older):
        fail(f"{where} lacks the sentence '{OLDER_UPGRADE_LABEL}': {older!r}")
    reject_negated((lines[first[0]], *use, *older), where)


def reject_negated(lines, where):
    """Fail when a sentence that a start release check matched holds a negation."""
    for line in lines:
        if NEGATION.search(line):
            fail(f"{where} has a negated or obsolete upgrade sentence: {line!r}")


def find_start_step(section):
    """Return the first numbered step that holds the image and the env value of the start release."""
    image, env = f"recipe-server:{START_RELEASE}", f"RECIPE_VERSION={START_RELEASE}"
    steps = [step for step in runbook_numbered_steps(section) if image in step and env in step]
    if not steps:
        fail(f"no numbered step of {UPGRADE_HEADING!r} holds {image!r} and {env!r}")
    return steps[0]


def require_start_release_step(section):
    """One step checks the running release, stops the upgrade, and rolls forward."""
    step = find_start_step(section)
    first = squash(re.split(r"\n[ \t]*\n", step, maxsplit=1)[0])
    where = "the start release step"
    for text in (STOP_UPGRADE, START_ADR):
        if text.lower() not in first.lower():
            fail(f"the first paragraph of the start release step lacks {text!r}: {first!r}")
    reject_negated([line for line in sentences(first) if STOP_UPGRADE in line.lower()], where)
    require_roll_forward(step)


def require_roll_forward(step):
    """One paragraph links the newer schema, says do not start the upgrade, and gives the roll forward command."""
    paragraphs = [squash(text) for text in re.split(r"\n[ \t]*\n", step) if ROLLBACK_LINK in text]
    if not paragraphs:
        fail(f"no paragraph of the start release step holds {ROLLBACK_LINK!r}: {squash(step)!r}")
    lines = sentences(paragraphs[0])
    where = "the roll forward paragraph of the start release step"
    stops = [index for index, line in enumerate(lines) if DO_NOT_START.search(line)]
    if len(stops) != 1:
        fail(f"{where} needs one sentence 'do not start this upgrade', found {len(stops)}: {paragraphs[0]!r}")
    stop = stops[0]
    links = [index for index, line in enumerate(lines) if ROLLBACK_LINK in line]
    if not any(abs(index - stop) <= 1 for index in links):
        fail(f"{where} has {ROLLBACK_LINK!r} away from 'do not start this upgrade': {paragraphs[0]!r}")
    commands = [index for index, line in enumerate(lines) if ROLL_FORWARD_COMMAND in line]
    if not any(index in (stop, stop + 1) for index in commands):
        fail(f"{where} lacks {ROLL_FORWARD_COMMAND!r} at or after 'do not start this upgrade': {paragraphs[0]!r}")
    reject_negated([DO_NOT_START.sub("", lines[stop]), *(lines[index] for index in commands)], where)


def route_steps(counts_section):
    """Return the numbered steps that name the v1 connection route."""
    return [step for step in runbook_numbered_steps(counts_section)
            if V1_ROUTE in squash(step).lower()]


def require_stop_rules(step, where):
    """A step keeps each adapter stopped until app of ROLLBACK_090_RELEASE runs, else until the v2 route runs."""
    text = squash(step).lower()
    for label, rule in STOP_RULES:
        if not rule.search(text):
            fail(f"{where} lacks the rule '{label}': {text!r}")


def require_unconditional_route_step(step):
    """The route step covers both rollback paths and is no condition of the rollback."""
    text = squash(step).lower()
    if ROUTE_STEP_SCOPE not in text:
        fail(f"the step with the {V1_ROUTE} lacks {ROUTE_STEP_SCOPE!r}: {text!r}")
    condition = ROUTE_STEP_CONDITION.search(text)
    if condition:
        fail(f"the step with the {V1_ROUTE} has a condition {condition.group()!r}: {text!r}")


def require_route_step(counts_section):
    steps = route_steps(counts_section)
    if not steps:
        fail(f"no step of {COUNTS_090_HEADING!r} names the {V1_ROUTE}")
    for step in steps:
        if LOAD_COUNT_LINK not in step:
            fail(f"the step with the {V1_ROUTE} lacks the link {LOAD_COUNT_LINK!r}: {squash(step)!r}")
        require_stop_rules(step, f"the step with the {V1_ROUTE}")
        require_unconditional_route_step(step)
    return [squash(step) for step in steps]


def require_premigrate_sentences(counts_section):
    """One sentence holds `_premigrate` outside its link and the link to the adapter step."""
    found = []
    for step in runbook_numbered_steps(counts_section):
        for sentence in sentences(step):
            own_text = re.sub(rf"\[[^\]]*\]\({re.escape(RESTORE_LINK)}\)", "", sentence)
            if "_premigrate" in own_text and LOAD_COUNT_LINK in sentence:
                found.append(sentence)
    if not found:
        fail(f"no sentence of {COUNTS_090_HEADING!r} holds '_premigrate' and {LOAD_COUNT_LINK!r}")
    return found


def require_unconditional_adapter_step(counts_section):
    """The step with both counts at 0 has no adapter condition."""
    steps = [step for step in runbook_numbered_steps(counts_section)
             if BOTH_COUNTS_ZERO in squash(step)]
    if not steps:
        fail(f"no step of {COUNTS_090_HEADING!r} holds {BOTH_COUNTS_ZERO!r}")
    for step in steps:
        if ADAPTER_WORD.search(step):
            fail(f"the step with {BOTH_COUNTS_ZERO!r} has an adapter condition: {squash(step)!r}")


def require_route_step_after_query(counts_section):
    steps = runbook_numbered_steps(counts_section)
    queries = [index for index, step in enumerate(steps) if COUNTS_090_QUERY.search(step)]
    if not queries:
        fail("no step runs the count query")
    routes = [index for index, step in enumerate(steps) if V1_ROUTE in squash(step).lower()]
    if not routes:
        fail(f"no step names the {V1_ROUTE}")
    if min(routes) <= queries[0]:
        fail(f"the step with the {V1_ROUTE} does not come after the step that runs the count query")


def require_premigrate_paragraph(section):
    """Return the paragraph after the first command that starts `app`, read outside fences."""
    started = False
    paragraph = []
    for line, previous, fence in runbook_fence_lines(section.splitlines()):
        if previous is not None or fence is not None:
            started = started or line.strip().endswith(ROLL_FORWARD_COMMAND)
            continue
        if not started:
            continue
        if line.strip():
            paragraph.append(line)
        elif paragraph:
            break
    if not started:
        fail(f"the section {PREMIGRATE_HEADING!r} has no command {ROLL_FORWARD_COMMAND!r}")
    text = squash("\n".join(paragraph))
    for needed in (f"restore to {ROLLBACK_090_RELEASE}", KEEP_STOPPED_TEXT, LOAD_COUNT_LINK, ADAPTER_ADR):
        if needed not in text:
            fail(f"the paragraph after the start of app in {PREMIGRATE_HEADING!r} lacks {needed!r}: {text!r}")
    return text


def require_adapter_citations(adapter_text, roll_back_section):
    """Each cited step of the adapter guide exists by its own number and names the route."""
    text = squash(adapter_text)
    numbers = CITATION.findall(text)
    if not numbers:
        fail(f"the text cites no step of {ADAPTER_GUIDE_HEADING!r}: {text!r}")
    by_number = {}
    for step in runbook_numbered_steps(roll_back_section):
        number = re.match(r"(\d+)\. ", step)
        if number:
            by_number.setdefault(int(number.group(1)), []).append(squash(step).lower())
    for number in numbers:
        cited = by_number.get(int(number), [])
        if not cited:
            fail(f"no step {number} in {ADAPTER_GUIDE_HEADING!r} for the citation in {text!r}")
        for needed in (ROLLBACK_090_RELEASE, V1_ROUTE):
            if not any(needed in step for step in cited):
                fail(f"step {number} of {ADAPTER_GUIDE_HEADING!r} lacks {needed!r}: {cited[0]!r}")
        for step in cited:
            require_stop_rules(step, f"step {number} of {ADAPTER_GUIDE_HEADING!r}")


def read_section(title, level, path=None):
    """Read a section from the runbook, or from the given file."""
    return runbook_heading_section(title, level, path)


def require_release_upgrade_check(section):
    """Check the dispatch, job success, merge, and tag of a release."""
    steps = "\n".join(squash(step) for step in runbook_numbered_steps(section))
    command = f"Dispatch `ci.yml` {RELEASE_BRANCH} `{RELEASE_DISPATCH}`."
    dispatch = re.search(rf"(?<!\S)\d+\. {re.escape(command)}", steps)
    if dispatch is None:
        fail(f"dispatch ci.yml on the release branch with {RELEASE_DISPATCH}")
    merge = steps.lower().find(RELEASE_MERGE)
    if merge == -1 or dispatch.start() >= merge:
        fail("the release dispatch must come before the merge")
    wait = re.search(rf"(?<!\S)\d+\. {re.escape(RELEASE_WAIT)}", steps)
    if wait is None or not dispatch.end() <= wait.start() < merge:
        fail("wait for the upgrade job before the merge and after the dispatch")
    tag = RELEASE_TAG.search(steps)
    if tag is None or merge >= tag.start():
        fail("the release merge must come before the tag")
    for phrase in RELEASE_PHRASES:
        if phrase not in steps:
            fail(f"the {RELEASE_HEADING!r} steps lack {phrase!r}")


def replace_once(text, old, new=""):
    if text.count(old) != 1:
        fail(f"the case needs the text {old!r} exactly once, found {text.count(old)}")
    return text.replace(old, new)


def sentence_spans(text):
    """Return the (start, end) offsets of the sentences of a text, cut like `sentences` cuts them and at blank lines."""
    spans, start = [], 0
    for cut in SENTENCE_BREAK.finditer(text):
        spans.append((start, cut.start()))
        start = cut.end()
    spans.append((start, len(text)))
    return spans


def holds(sentence, needle):
    """Return whether a sentence holds a needle, as a lower case string or as a regex of lower case text."""
    flat = squash(sentence).lower()
    return needle.lower() in flat if isinstance(needle, str) else bool(needle.search(flat))


def rewrite_sentence(text, *needles, change):
    """Replace the one sentence that holds every needle with change(sentence)."""
    found = [(start, end) for start, end in sentence_spans(text)
             if all(holds(text[start:end], needle) for needle in needles)]
    if len(found) != 1:
        fail(f"the case needs one sentence with {[getattr(n, 'pattern', n) for n in needles]!r}, found {len(found)}")
    start, end = found[0]
    return text[:start] + change(text[start:end]) + text[end:]


def drop(_):
    return ""


def replacing(old, new):
    """Return a change that replaces a text of the sentence, and fails when the sentence lacks it."""
    def change(sentence):
        if old not in sentence:
            fail(f"the case needs {old!r} in the sentence {sentence!r}")
        return sentence.replace(old, new)
    return change


def lower_first(sentence):
    return sentence[:1].lower() + sentence[1:]


def swap_step(section, step, new_step):
    """Return the section with the one step replaced."""
    return replace_once(section, step, new_step)


def append_to_step(step, text):
    """Return the step with the text after its last non-blank character."""
    body = step.rstrip()
    return body + text + step[len(body):]


def route_step(counts):
    """Return the one step of the counts subsection that names the v1 connection route."""
    steps = route_steps(counts)
    if len(steps) != 1:
        fail(f"the case needs one step with the {V1_ROUTE}, found {len(steps)}")
    return steps[0]


def edit_start_step(upgrade, *needles, change, marker=None):
    """Return the section 'Upgrade' with one sentence of the start release step rewritten.

    The sentence is in the first paragraph of the step, or in the first paragraph that holds the marker.
    """
    step = find_start_step(upgrade)
    parts = PARAGRAPH_BREAK.split(step)
    index = next((i for i, part in enumerate(parts) if marker is None or marker in part), None)
    if index is None:
        raise AssertionError(f"the case needs a paragraph of the start release step with {marker!r}")
    parts[index] = rewrite_sentence(parts[index], *needles, change=change)
    return swap_step(upgrade, step, "".join(parts))


class UpgradePathRunbookTests(unittest.TestCase):
    def upgrade(self):
        return read_section(UPGRADE_HEADING, 3)

    def counts(self):
        return read_section(COUNTS_090_HEADING, 5)

    def premigrate(self):
        return read_section(PREMIGRATE_HEADING, 4)

    def guide(self):
        return read_section(ADAPTER_GUIDE_HEADING, 2, path=ADAPTER_GUIDE)

    def test_path_argument_reads_another_file_and_the_default_reads_the_runbook(self):
        self.assertTrue(self.guide().startswith(f"## {ADAPTER_GUIDE_HEADING}"))
        self.assertTrue(self.upgrade().startswith(f"### {UPGRADE_HEADING}"))
        with self.assertRaisesRegex(AssertionError, "exactly once, found 0"):
            read_section(ADAPTER_GUIDE_HEADING, 2)

    def test_runbook_names_the_start_release_before_step_1(self):
        require_start_release_lead(self.upgrade())

    def test_runbook_checks_the_start_release_in_a_step(self):
        require_start_release_step(self.upgrade())

    def test_runbook_names_the_v1_route_in_a_step_after_the_counts(self):
        require_route_step(self.counts())
        require_route_step_after_query(self.counts())

    def test_runbook_cites_the_adapter_step_after_a_premigrate_restore(self):
        require_premigrate_sentences(self.counts())

    def test_runbook_has_the_adapter_paragraph_in_the_premigrate_section(self):
        require_premigrate_paragraph(self.premigrate())

    def test_step_with_both_counts_at_0_has_no_adapter_condition(self):
        require_unconditional_adapter_step(self.counts())

    def test_citations_of_the_three_adapter_texts_name_a_step_of_the_adapter_guide(self):
        guide = self.guide()
        texts = (*require_route_step(self.counts()), *require_premigrate_sentences(self.counts()),
                 require_premigrate_paragraph(self.premigrate()))
        self.assertEqual(len(set(texts)), len(texts), "the adapter texts are not distinct texts")
        for text in texts:
            with self.subTest(text=text):
                require_adapter_citations(text, guide)

    def test_negative_case_1_missing_stop_sentence_fails(self):
        text = edit_start_step(self.upgrade(), STOP_UPGRADE, change=drop)
        with self.assertRaisesRegex(AssertionError, re.escape(f"lacks {STOP_UPGRADE!r}")):
            require_start_release_step(text)

    def test_negative_case_2_lead_without_adr_or_tag_fails(self):
        cases = ((START_ADR, ONLY_FROM, START_ADR),
                 (f"v{START_RELEASE}", USE_START_TAG, f"v{START_RELEASE}"),
                 (OLDER_TAG, (OLDER_RELEASE, OLDER_TAG), OLDER_TAG))
        for missing, needles, old in cases:
            with self.subTest(missing=missing):
                needles = needles if isinstance(needles, tuple) else (needles,)
                text = rewrite_sentence(self.upgrade(), *needles, change=replacing(old, "this tag"))
                with self.assertRaisesRegex(AssertionError, re.escape(missing)):
                    require_start_release_lead(text)

    def test_negative_case_3_missing_route_step_fails(self):
        counts = self.counts()
        text = swap_step(counts, route_step(counts), "")
        with self.assertRaisesRegex(AssertionError, f"names the {V1_ROUTE}"):
            require_route_step(text)

    def test_negative_case_4_missing_premigrate_sentence_fails(self):
        text = rewrite_sentence(self.counts(), "_premigrate", LOAD_COUNT_LINK, change=drop)
        with self.assertRaisesRegex(AssertionError, f"_premigrate.*{re.escape(LOAD_COUNT_LINK)}"):
            require_premigrate_sentences(text)

    def test_negative_case_4_link_to_the_premigrate_section_does_not_count(self):
        counts = ("##### Counts\n\n1. After [Roll back with the _premigrate set]"
                  f"({RESTORE_LINK}), read [Roll back the code]({LOAD_COUNT_LINK}).\n")
        with self.assertRaisesRegex(AssertionError, "_premigrate"):
            require_premigrate_sentences(counts)

    def test_negative_case_5_missing_adapter_paragraph_fails(self):
        text = rewrite_sentence(self.premigrate(), KEEP_STOPPED_TEXT, change=drop)
        text = rewrite_sentence(text, LOAD_COUNT_LINK, ADAPTER_ADR, change=drop)
        with self.assertRaisesRegex(AssertionError, f"restore to {re.escape(ROLLBACK_090_RELEASE)}"):
            require_premigrate_paragraph(text)

    def test_negative_case_5_missing_command_fails(self):
        lines = self.premigrate().splitlines(keepends=True)
        kept = [line for line in lines if not line.strip().endswith(ROLL_FORWARD_COMMAND)]
        self.assertLess(len(kept), len(lines), "the case needs a line that ends with the command")
        with self.assertRaisesRegex(AssertionError, "has no command"):
            require_premigrate_paragraph("".join(kept))

    def test_negative_case_6_adapter_condition_in_the_both_counts_step_fails(self):
        text = replace_once(self.counts(), BOTH_COUNTS_ZERO, f"{BOTH_COUNTS_ZERO} and an adapter runs")
        with self.assertRaisesRegex(AssertionError, "adapter condition"):
            require_unconditional_adapter_step(text)

    def test_negative_case_15_condition_or_narrow_scope_in_the_route_step_fails(self):
        counts = self.counts()
        step = route_step(counts)
        cases = (f"Start the image {ROLLBACK_090_RELEASE} only after each adapter is back on the {V1_ROUTE}.",
                 "After both counts at 0, skip this step.",
                 "If both counts are 0, skip the step.",
                 "Do this only when an adapter runs.")
        for line in cases:
            with self.subTest(line=line):
                text = swap_step(counts, step, append_to_step(step, f"\n   {line}"))
                with self.assertRaisesRegex(AssertionError, "has a condition"):
                    require_route_step(text)
        text = replace_once(counts, ROUTE_STEP_SCOPE, "one rollback path")
        with self.assertRaisesRegex(AssertionError, re.escape(f"lacks {ROUTE_STEP_SCOPE!r}")):
            require_route_step(text)

    def test_negative_case_7_route_step_before_the_count_query_fails(self):
        counts = self.counts()
        route = route_step(counts)
        text = swap_step(counts, route, "")
        query = next(step for step in runbook_numbered_steps(text) if COUNTS_090_QUERY.search(step))
        section = swap_step(text, query, route + "\n" + query)
        require_route_step(section)
        with self.assertRaisesRegex(AssertionError, "does not come after"):
            require_route_step_after_query(section)

    def test_negative_case_8_missing_step_number_fails(self):
        guide = self.guide()
        numbers = [int(match.group(1)) for step in runbook_numbered_steps(guide)
                   if (match := re.match(r"(\d+)\. ", step))]
        missing = max(numbers) + 1
        text = f"Do step {missing} of [Roll back the code]({LOAD_COUNT_LINK})."
        with self.assertRaisesRegex(AssertionError, f"no step {missing}"):
            require_adapter_citations(text, guide)

    def test_negative_case_8_step_is_found_by_its_number_not_its_index(self):
        section = f"## {ADAPTER_GUIDE_HEADING}\n\n3. Stop.\n7. Set {ROLLBACK_090_RELEASE} to the {V1_ROUTE}. {STOP_TEXT}\n"
        link = f"[Roll back the code]({LOAD_COUNT_LINK})"
        require_adapter_citations(f"Do step 7 of {link}.", section)
        require_adapter_citations(f"Step 7 {link}.", section)
        for number in (1, 2):
            with self.subTest(number=number):
                with self.assertRaisesRegex(AssertionError, f"no step {number}"):
                    require_adapter_citations(f"Do step {number} of {link}.", section)

    def test_negative_case_9_cited_step_without_the_route_or_release_fails(self):
        link = f"[Roll back the code]({LOAD_COUNT_LINK})"
        no_route = f"## {ADAPTER_GUIDE_HEADING}\n\n1. Stop {ROLLBACK_090_RELEASE}.\n"
        no_release = f"## {ADAPTER_GUIDE_HEADING}\n\n1. Set the {V1_ROUTE}.\n"
        with self.assertRaisesRegex(AssertionError, f"lacks '{V1_ROUTE}'"):
            require_adapter_citations(f"Do step 1 of {link}.", no_route)
        with self.assertRaisesRegex(AssertionError, f"lacks '{re.escape(ROLLBACK_090_RELEASE)}'"):
            require_adapter_citations(f"Do step 1 of {link}.", no_release)

    def test_negative_case_12_route_step_without_a_stop_sentence_fails(self):
        for label, rule in STOP_RULES:
            with self.subTest(removed=label):
                text = rewrite_sentence(self.counts(), rule, change=drop)
                with self.assertRaisesRegex(AssertionError, re.escape(f"lacks the rule '{label}'")):
                    require_route_step(text)

    def test_negative_case_12_route_step_reduced_to_the_route_fails(self):
        text = rewrite_sentence(self.counts(), KEEP_STOPPED, change=lambda _: "Start each adapter at once.")
        with self.assertRaisesRegex(AssertionError, re.escape(f"lacks the rule '{STOP_RULES[0][0]}'")):
            require_route_step(text)

    def test_negative_case_13_premigrate_paragraph_without_stopped_fails(self):
        text = rewrite_sentence(self.premigrate(), KEEP_STOPPED_TEXT,
                                change=lambda _: f"After a restore to {ROLLBACK_090_RELEASE}, start each adapter at once.")
        with self.assertRaisesRegex(AssertionError, re.escape(f"lacks {KEEP_STOPPED_TEXT!r}")):
            require_premigrate_paragraph(text)

    def test_negative_case_14_cited_step_without_a_stop_rule_fails(self):
        link = f"[Roll back the code]({LOAD_COUNT_LINK})"
        base = f"## {ADAPTER_GUIDE_HEADING}\n\n1. Set {ROLLBACK_090_RELEASE} to the {V1_ROUTE}. "
        first, second = STOP_TEXT.split(". ")
        require_adapter_citations(f"Do step 1 of {link}.", base + STOP_TEXT + "\n")
        cases = ((f"{second}\n", STOP_RULES[0][0]),
                 (f"{first}.\n", STOP_RULES[1][0]),
                 ("Start each adapter at once.\n", STOP_RULES[0][0]))
        for tail, label in cases:
            with self.subTest(tail=tail):
                with self.assertRaisesRegex(AssertionError, re.escape(f"lacks the rule '{label}'")):
                    require_adapter_citations(f"Do step 1 of {link}.", base + tail)

    def test_negative_case_14_real_guide_step_without_a_stop_rule_fails(self):
        guide = self.guide()
        number = CITATION.findall(squash(route_step(self.counts())))[0]
        for rule, change, label in ((KEEP_STOPPED, lambda _: "Start each adapter at once.", STOP_RULES[0][0]),
                                    (KEEP_STOPPED_V2, drop, STOP_RULES[1][0])):
            with self.subTest(rule=label):
                changed = rewrite_sentence(guide, rule, change=change)
                with self.assertRaisesRegex(AssertionError, re.escape(f"lacks the rule '{label}'")):
                    require_adapter_citations(f"Do step {number} of [Roll back the code]({LOAD_COUNT_LINK}).", changed)

    def test_negative_case_10_text_without_a_citation_fails(self):
        section = f"## {ADAPTER_GUIDE_HEADING}\n\n1. Set {ROLLBACK_090_RELEASE} to the {V1_ROUTE}.\n"
        for text in ("Do the adapter step.", f"Read [Roll back the code]({LOAD_COUNT_LINK})."):
            with self.subTest(text=text):
                with self.assertRaisesRegex(AssertionError, "cites no step"):
                    require_adapter_citations(text, section)

    def test_negative_case_16_lead_without_the_upgrade_first_path_fails(self):
        older = f"A database of {OLDER_RELEASE} first upgrades to {OLDER_TARGET} with the runbook of tag `{OLDER_TAG}`."
        no_directory = "For that upgrade, " + USE_START_LABEL.replace("the directory `deploy/` and ", "") + "."
        cases = (
            ("obsolete tag", (UPGRADE_FIRST,), f"The runbook of tag `v{START_RELEASE}` is obsolete.", UPGRADE_FIRST_LABEL),
            ("no start release first", (UPGRADE_FIRST,), "Upgrade an older installation first.", UPGRADE_FIRST_LABEL),
            ("no directory", (USE_START_TAG,), no_directory, USE_START_LABEL),
            ("older target first", (UPGRADE_FIRST,), f"Upgrade an older installation to {OLDER_TARGET} first.",
             UPGRADE_FIRST_LABEL),
            ("older release to the start release", (OLDER_RELEASE, OLDER_TAG), older.replace(f"to {OLDER_TARGET}", f"to {START_RELEASE}"),
             OLDER_UPGRADE_LABEL),
            ("older release never uses the tag", (OLDER_RELEASE, OLDER_TAG),
             older.replace(f"to {OLDER_TARGET} with", f"to {START_RELEASE} and never uses"), OLDER_UPGRADE_LABEL),
        )
        for name, needles, new, label in cases:
            with self.subTest(case=name):
                text = rewrite_sentence(self.upgrade(), *needles, change=lambda _, new=new: new)
                if name == "obsolete tag":
                    text = rewrite_sentence(text, USE_START_TAG, change=drop)
                with self.assertRaisesRegex(AssertionError, re.escape(label)):
                    require_start_release_lead(text)

    def test_negative_case_17_negated_upgrade_first_sentence_fails(self):
        text = rewrite_sentence(self.upgrade(), UPGRADE_FIRST, change=lambda s: "Never " + lower_first(s))
        with self.assertRaisesRegex(AssertionError, "negated or obsolete"):
            require_start_release_lead(text)

    def test_negative_case_11_missing_roll_forward_command_fails(self):
        text = edit_start_step(self.upgrade(), ROLL_FORWARD_COMMAND, change=drop, marker=ROLLBACK_LINK)
        with self.assertRaisesRegex(AssertionError, re.escape(f"lacks {ROLL_FORWARD_COMMAND!r}")):
            require_start_release_step(text)

    def test_negative_case_18_negated_only_from_sentence_fails(self):
        text = rewrite_sentence(self.upgrade(), ONLY_FROM, change=lambda s: NOT_TRUE + s)
        with self.assertRaisesRegex(AssertionError, "negated or obsolete"):
            require_start_release_lead(text)

    def test_negative_case_19_negated_stop_sentence_fails(self):
        text = edit_start_step(self.upgrade(), STOP_UPGRADE, change=lambda s: NOT_TRUE + s)
        with self.assertRaisesRegex(AssertionError, "negated or obsolete"):
            require_start_release_step(text)

    def test_negative_case_20_roll_forward_not_tied_to_do_not_start_fails(self):
        missing_command = re.escape(f"lacks {ROLL_FORWARD_COMMAND!r}")
        cases = (
            ("start the upgrade", DO_NOT_START, lambda s: DO_NOT_START.sub("start", s),
             "needs one sentence 'do not start this upgrade'"),
            ("command in another sentence", DO_NOT_START, lambda s: s + " Then wait.", missing_command),
            ("command in another paragraph", ROLL_FORWARD_COMMAND, lambda s: "\n\n   " + s, missing_command),
            ("link away from the sentence", DO_NOT_START, lambda s: "Then wait. " + s,
             re.escape(f"has {ROLLBACK_LINK!r} away")),
            ("negated command", ROLL_FORWARD_COMMAND, lambda s: "Never " + lower_first(s), "negated or obsolete"),
            ("negated stop", DO_NOT_START, lambda s: s.rstrip(".") + ", no longer.", "negated or obsolete"),
        )
        for name, needle, change, expected in cases:
            with self.subTest(case=name):
                text = edit_start_step(self.upgrade(), needle, change=change, marker=ROLLBACK_LINK)
                with self.assertRaisesRegex(AssertionError, expected):
                    require_start_release_step(text)

    def test_negative_case_20_command_moved_to_an_unrelated_sentence_fails(self):
        upgrade = edit_start_step(self.upgrade(), ROLL_FORWARD_COMMAND, change=drop, marker=ROLLBACK_LINK)
        step = find_start_step(upgrade)
        moved = append_to_step(step, f"\n\n   Then roll forward with `{ROLL_FORWARD_COMMAND}`.")
        with self.assertRaisesRegex(AssertionError, re.escape(f"lacks {ROLL_FORWARD_COMMAND!r}")):
            require_start_release_step(swap_step(upgrade, step, moved))

    def test_negative_case_21_lead_without_an_only_from_sentence_fails(self):
        text = rewrite_sentence(self.upgrade(), ONLY_FROM, change=drop)
        with self.assertRaisesRegex(AssertionError, re.escape(f"lacks 'only from {START_RELEASE}'")):
            require_start_release_lead(text)

    def test_negative_case_22_older_release_and_tag_in_two_sentences_fail(self):
        split = lambda s: s.replace(OLDER_TAG, "the old tag") + f" Tag {OLDER_TAG} exists."
        text = rewrite_sentence(self.upgrade(), OLDER_RELEASE, OLDER_TAG, change=split)
        with self.assertRaisesRegex(AssertionError, "has no sentence with"):
            require_start_release_lead(text)

    def test_negative_case_23_start_step_without_the_image_or_the_env_line_fails(self):
        for kept, lost in ((f"recipe-server:{START_RELEASE}", f"RECIPE_VERSION={START_RELEASE}"),
                           (f"RECIPE_VERSION={START_RELEASE}", f"recipe-server:{START_RELEASE}")):
            with self.subTest(lost=lost):
                text = self.upgrade().replace(lost, "other")
                self.assertIn(kept, text)
                with self.assertRaisesRegex(AssertionError, "no numbered step"):
                    require_start_release_step(text)

    def test_negative_case_24_first_paragraph_of_the_start_step_without_the_adr_fails(self):
        text = edit_start_step(self.upgrade(), START_ADR, change=replacing(START_ADR, "this ADR"))
        with self.assertRaisesRegex(AssertionError, re.escape(f"lacks {START_ADR!r}")):
            require_start_release_step(text)

    def test_negative_case_25_start_step_without_the_rollback_link_fails(self):
        upgrade = self.upgrade()
        step = find_start_step(upgrade)
        text = swap_step(upgrade, step, step.replace(ROLLBACK_LINK, "#other"))
        with self.assertRaisesRegex(AssertionError, "no paragraph of the start release step"):
            require_start_release_step(text)

    def test_negative_case_26_route_step_without_the_adapter_guide_link_fails(self):
        counts = self.counts()
        step = route_step(counts)
        text = swap_step(counts, step, step.replace(LOAD_COUNT_LINK, "#other"))
        with self.assertRaisesRegex(AssertionError, "lacks the link"):
            require_route_step(text)

    def test_negative_case_27_missing_both_counts_step_fails(self):
        text = replace_once(self.counts(), BOTH_COUNTS_ZERO, "all counts are 0")
        with self.assertRaisesRegex(AssertionError, re.escape(f"holds {BOTH_COUNTS_ZERO!r}")):
            require_unconditional_adapter_step(text)

    def test_negative_case_28_order_check_without_the_query_or_the_route_fails(self):
        counts = self.counts()
        no_query = counts
        for step in runbook_numbered_steps(counts):
            if COUNTS_090_QUERY.search(step):
                no_query = swap_step(no_query, step, "")
        with self.assertRaisesRegex(AssertionError, "runs the count query"):
            require_route_step_after_query(no_query)
        no_route = swap_step(counts, route_step(counts), "")
        with self.assertRaisesRegex(AssertionError, f"names the {V1_ROUTE}"):
            require_route_step_after_query(no_route)

    def test_negative_case_29_premigrate_paragraph_lacks_each_needed_text_fails(self):
        for needed in (f"restore to {ROLLBACK_090_RELEASE}", KEEP_STOPPED_TEXT, LOAD_COUNT_LINK, ADAPTER_ADR):
            with self.subTest(needed=needed):
                text = rewrite_sentence(self.premigrate(), needed, change=replacing(needed, "this"))
                with self.assertRaisesRegex(AssertionError, re.escape(f"lacks {needed!r}")):
                    require_premigrate_paragraph(text)


class ReleaseUpgradeCheckTests(unittest.TestCase):
    def release(self):
        return read_section(RELEASE_HEADING, 2, path=CONTRIBUTING)

    def move_after_merge(self, instruction):
        section = self.release()
        line = next(line for line in section.splitlines() if holds(line, instruction))
        merge = next(line for line in section.splitlines() if holds(line, RELEASE_MERGE))
        return replace_once(replace_once(section, line + "\n"), merge, f"{merge}\n{line}")

    def test_release_dispatches_the_upgrade_check_before_merge_and_tag(self):
        require_release_upgrade_check(self.release())

    def test_release_dispatch_on_main_fails(self):
        text = replace_once(self.release(), RELEASE_BRANCH, "on `main` with")
        with self.assertRaisesRegex(AssertionError, "dispatch ci.yml on the release branch"):
            require_release_upgrade_check(text)

    def test_release_dispatch_or_wait_after_merge_fails(self):
        cases = ((RELEASE_DISPATCH, "dispatch must come before the merge"),
                 (RELEASE_WAIT, "wait for the upgrade job before the merge"))
        for instruction, message in cases:
            text = self.move_after_merge(instruction)
            with self.subTest(instruction=instruction), self.assertRaisesRegex(AssertionError, message):
                require_release_upgrade_check(text)

    def test_release_tag_before_merge_fails(self):
        section = self.release()
        steps = runbook_numbered_steps(section)
        tag = next(step for step in steps if RELEASE_TAG.match(step))
        merge = next(step for step in steps if holds(step, RELEASE_MERGE))
        text = swap_step(swap_step(section, tag, ""), merge, tag.rstrip() + "\n" + merge)
        with self.assertRaisesRegex(AssertionError, "merge must come before the tag"):
            require_release_upgrade_check(text)

    def test_release_without_each_required_text_fails(self):
        section = self.release()
        cases = [(phrase, f"lack {phrase!r}") for phrase in RELEASE_PHRASES]
        cases.extend(((RELEASE_DISPATCH, "dispatch ci.yml on the release branch"),
                      (RELEASE_WAIT, "wait for the upgrade job before the merge")))
        for phrase, message in cases:
            with self.subTest(phrase=phrase):
                text = replace_once(section, phrase, "the release check")
                with self.assertRaisesRegex(AssertionError, re.escape(message)):
                    require_release_upgrade_check(text)


if __name__ == "__main__":
    unittest.main()
