"""Check the start release of the upgrade to 0.10.1 in the runbook without Docker.

The next release changes NEW_RELEASE, START_RELEASE, START_ADR, and PROBE_ADR.
STOP_ADR, KEY_CHECK_RELEASE, and OLDER_RELEASE stay fixed: they pin the key check of an installation of 0.9.0.
The ADR of the next release decides the fate of that key check and of its checks.
The checks name no step number. A failed check gives the missing or unexpected text.
Every negative case changes one item of the section "Upgrade" or of the S7 record check section.
The checks read the section "Upgrade" and the section of S7_HEADING of `docs/ops/runbook.md`.
"""

import importlib.util
import pathlib
import re
import unittest


PATH_TEXT_SPEC = importlib.util.spec_from_file_location(
    "test_upgrade_path_text", pathlib.Path(__file__).with_name("test_upgrade_path_text.py"))
if PATH_TEXT_SPEC is None or PATH_TEXT_SPEC.loader is None:
    raise ImportError("cannot load test_upgrade_path_text.py")
path_text = importlib.util.module_from_spec(PATH_TEXT_SPEC)
PATH_TEXT_SPEC.loader.exec_module(path_text)

squash = path_text.squash
sentences = path_text.sentences
fail = path_text.fail
section_lead = path_text.section_lead
read_section = path_text.read_section
runbook_numbered_steps = path_text.runbook_numbered_steps
rewrite_sentence = path_text.rewrite_sentence
replacing = path_text.replacing
drop = path_text.drop
UPGRADE_HEADING = path_text.UPGRADE_HEADING
ROLLBACK_LINK = path_text.ROLLBACK_LINK

NEW_RELEASE = "0.10.1"
START_RELEASE = "0.10.0"
START_ADR = "ADR-0238 (a)"
PROBE_ADR = "ADR-0238 (e)"

STOP_ADR = "ADR-0236 (c)"
KEY_CHECK_RELEASE = "0.9.0"
OLDER_RELEASE = "0.8.0"
S7_HEADING = "Check the live S7 machines for a PLC connection record"
KEY_FENCE = 'test -s "$RECIPE_SECRETS_DIR/plc_credential_key"'
KEY_LINKS = ("(#copy-the-backups-off-site)", "(#create-a-new-plc-credential-key)")
KEY_SENTENCE_TEXTS = ("the check of the PLC credential key", "before that upgrade")
RUNNING = re.compile(r"\bthe running release is\b", re.IGNORECASE)
NO_SECRET = "creates no secret file"
MANIFEST_BLOCK = "Manifest key file before step 1"
PROBE_BLOCK = "Probe of the previous image"
BLOCK_HEADER = re.compile(r"^[A-Z][^\n]*\(ADR-[^\n]*\):$", re.MULTILINE)
PREVIOUS_TAG = "Set the previous tag in `.env`"
ADR_CITE = re.compile(r"ADR-\d{4}")
SKIP_WORD = re.compile(r"\bskips?\b", re.IGNORECASE)
FIRST_STEP = re.compile(r"^1\. ", re.MULTILINE)
CHECK_WORD = re.compile(r"\bcheck\b", re.IGNORECASE)
PARAGRAPH_SPLIT = re.compile(r"\n[ \t]*\n")


def release_text(release, before=""):
    """Return a pattern of a release that follows the text `before` and is no part of a longer number."""
    return re.compile(re.escape(before) + r"(?<![\d.])" + re.escape(release) + r"(?!\.?\d)", re.IGNORECASE)


def appending(text):
    """Return a change that appends a text to the sentence."""
    def change(sentence):
        return f"{sentence} {text}"
    return change


def at(items, index):
    """Return the item at the index, or an empty string when there is none."""
    return items[index] if 0 <= index < len(items) else ""


def locate_key_sentences(lead):
    """Return the key check sentence and the stop sentence. They follow the sentence with the tag of the start release."""
    lines = sentences(lead)
    tag = release_text(START_RELEASE, "`v")
    tagged = [index for index, line in enumerate(lines) if tag.search(line)]
    if len(tagged) != 1:
        fail(f"the lead needs one sentence with 'v{START_RELEASE}', found {len(tagged)}: {lead!r}")
    return at(lines, tagged[0] + 1), at(lines, tagged[0] + 2)


def require_lead_target(upgrade):
    """The 'only from' sentence of the lead names the new release as the target."""
    lead = section_lead(upgrade)
    only_from = [line for line in sentences(lead) if release_text(START_RELEASE, "only from ").search(line)]
    if not only_from:
        fail(f"the lead of {UPGRADE_HEADING!r} has no sentence 'only from {START_RELEASE}': {lead!r}")
    if not any(release_text(NEW_RELEASE, "to ").search(line) for line in only_from):
        fail(f"the sentence 'only from {START_RELEASE}' of the lead lacks 'to {NEW_RELEASE}': {only_from!r}")


def require_key_check_sentences(upgrade):
    """Two sentences before the fence of the key check tell an installation of 0.9.0 to check the key and to stop.

    The sentences hold no second tag and no second ADR of the start release, so a removal in the lead shows.
    """
    lead = section_lead(upgrade)
    key, stop = locate_key_sentences(lead)
    for text in (KEY_CHECK_RELEASE, *KEY_SENTENCE_TEXTS):
        if text.lower() not in key.lower():
            fail(f"the sentence after the one with 'v{START_RELEASE}' lacks {text!r}: {key!r}")
    if "stop" not in stop.lower():
        fail(f"the sentence after the key check sentence does not stop the operator: {stop!r}")
    if STOP_ADR not in stop:
        fail(f"the stop sentence lacks {STOP_ADR!r}: {stop!r}")
    if START_ADR in key or START_ADR in stop:
        fail(f"the key check sentences hold a second {START_ADR!r}: {key!r} {stop!r}")
    fence = lead.find(KEY_FENCE)
    if fence < 0:
        fail(f"the lead lacks the fence with {KEY_FENCE!r}: {lead!r}")
    if not 0 <= lead.find(key) < lead.find(stop) < fence:
        fail(f"the key check sentence and the stop sentence do not come before the fence {KEY_FENCE!r}: {lead!r}")
    for link in KEY_LINKS:
        if lead.find(link, fence) < 0:
            fail(f"the lead lacks {link!r} after the fence {KEY_FENCE!r}")


def running_release_step(upgrade):
    """Return the one numbered step that checks the running release."""
    steps = [step for step in runbook_numbered_steps(upgrade) if RUNNING.search(squash(step))]
    if len(steps) != 1:
        fail(f"{UPGRADE_HEADING!r} needs one step 'the running release is', found {len(steps)}")
    return steps[0]


def require_running_release(upgrade):
    """The first paragraph of the running release step holds the start release."""
    first = squash(PARAGRAPH_SPLIT.split(running_release_step(upgrade), maxsplit=1)[0])
    if not release_text(START_RELEASE, "the running release is ").search(first):
        fail(f"the first paragraph of the running release step lacks 'the running release is {START_RELEASE}': {first!r}")


def require_roll_forward_release(upgrade):
    """The roll forward paragraph of the running release step says that `app` runs the start release."""
    step = running_release_step(upgrade)
    paragraphs = [squash(text) for text in PARAGRAPH_SPLIT.split(step) if ROLLBACK_LINK in text]
    if not paragraphs:
        fail(f"no paragraph of the running release step holds {ROLLBACK_LINK!r}: {squash(step)!r}")
    if not release_text(START_RELEASE, "`app` runs ").search(paragraphs[0]):
        fail(f"the roll forward paragraph lacks '`app` runs {START_RELEASE}': {paragraphs[0]!r}")


def require_skip_sentence(lines, where):
    """A sentence holds 'from' and the start release, the word skip, and an ADR citation."""
    found = [line for line in lines if release_text(START_RELEASE, "from ").search(line)]
    if not found:
        fail(f"{where} has no sentence with 'from {START_RELEASE}': {lines!r}")
    if not any(SKIP_WORD.search(line) and ADR_CITE.search(line) for line in found):
        fail(f"{where} has no sentence 'from {START_RELEASE}' with a skip and an ADR citation: {found!r}")


def require_s7_skip(upgrade, s7_section):
    """Step 2 and the lead of the S7 record check section say that the upgrade from the start release skips that section."""
    step = squash(running_release_step(upgrade))
    lines = [line for line in sentences(step) if S7_HEADING in line]
    if not lines:
        fail(f"the running release step has no sentence with the section {S7_HEADING!r}: {step!r}")
    require_skip_sentence(lines, "the running release step")
    require_skip_sentence(sentences(section_lead(s7_section)), f"the lead of {S7_HEADING!r}")


def block_span(upgrade, title):
    """Return the start and the end of a text block. It ends at the next text block header or at the section end."""
    starts = [match.start() for match in re.finditer(rf"^{re.escape(title)}\b", upgrade, re.MULTILINE)]
    if len(starts) != 1:
        fail(f"{UPGRADE_HEADING!r} needs one text block {title!r}, found {len(starts)}")
    following = BLOCK_HEADER.search(upgrade, starts[0] + 1)
    return starts[0], following.start() if following else len(upgrade)


def block_text(upgrade, title):
    start, end = block_span(upgrade, title)
    return upgrade[start:end]


def edit_block(upgrade, title, old, new):
    """Return the section with a text of one block replaced."""
    start, end = block_span(upgrade, title)
    block = upgrade[start:end]
    if old not in block:
        fail(f"the case needs {old!r} in the block {title!r}")
    return upgrade[:start] + block.replace(old, new) + upgrade[end:]


def require_start_cited(texts):
    """Each text holds 'from' and the start release, and the ADR of the probe and of the key file."""
    for where, text in texts:
        flat = squash(text)
        if not release_text(START_RELEASE, "from ").search(flat):
            fail(f"{where} lacks 'from {START_RELEASE}': {flat!r}")
        if PROBE_ADR not in flat:
            fail(f"{where} lacks {PROBE_ADR!r}: {flat!r}")


def require_no_secret_texts(upgrade):
    """The sentence 'creates no secret file' and the two blocks of the key files name the start release and the ADR."""
    lines = [line for line in sentences(section_lead(upgrade)) if NO_SECRET in line]
    if len(lines) != 1:
        fail(f"the lead needs one sentence {NO_SECRET!r}, found {len(lines)}")
    require_start_cited([(f"the sentence {NO_SECRET!r}", lines[0]),
                         (f"the block {MANIFEST_BLOCK!r}", block_text(upgrade, MANIFEST_BLOCK)),
                         (f"the block {PROBE_BLOCK!r}", block_text(upgrade, PROBE_BLOCK))])


def require_probe_sentence(upgrade):
    """One sentence of the probe block names the image of the start release and the result check."""
    image = release_text(START_RELEASE, "recipe-pgtools:")
    lines = sentences(block_text(upgrade, PROBE_BLOCK))
    if not any(image.search(line) and CHECK_WORD.search(line) for line in lines):
        fail(f"no sentence of the block {PROBE_BLOCK!r} holds 'recipe-pgtools:{START_RELEASE}' and 'check'")


def require_step_12_images(upgrade):
    """One sentence of the failed upgrade part shows the images of the start release."""
    steps = [step for step in runbook_numbered_steps(upgrade) if PREVIOUS_TAG in step]
    if len(steps) != 1:
        fail(f"{UPGRADE_HEADING!r} needs one step {PREVIOUS_TAG!r}, found {len(steps)}")
    part = re.search(re.escape(PREVIOUS_TAG) + r"(.*?)(?=\n\s*2\. |\Z)", steps[0], re.DOTALL)
    server = release_text(START_RELEASE, "recipe-server:")
    pgtools = release_text(START_RELEASE, "recipe-pgtools:")
    lines = sentences(part.group(1) if part else "")
    if not any(server.search(line) and pgtools.search(line) for line in lines):
        fail(f"no sentence of the failed upgrade part holds 'recipe-server:{START_RELEASE}' "
             f"and 'recipe-pgtools:{START_RELEASE}': {lines!r}")


def require_no_stale_release(upgrade):
    """No text from step 1 holds the release of the key check. The lead holds it in two sentences only."""
    stale = release_text(KEY_CHECK_RELEASE)
    lead = section_lead(upgrade)
    key, _ = locate_key_sentences(lead)
    others = [line for line in sentences(lead) if stale.search(line) and line != key]
    if len(others) != 1 or OLDER_RELEASE not in others[0]:
        fail(f"the lead needs 0.9.0 in the key check sentence and in one sentence with {OLDER_RELEASE!r}: {others!r}")
    first = FIRST_STEP.search(upgrade)
    if first is None:
        raise AssertionError(f"{UPGRADE_HEADING!r} has no numbered step")
    found = stale.search(upgrade, first.start())
    if found:
        fail(f"the text from step 1 holds {KEY_CHECK_RELEASE!r}: {upgrade[max(0, found.start() - 60):found.end() + 20]!r}")


class StartReleaseTextTests(unittest.TestCase):
    def upgrade(self):
        return read_section(UPGRADE_HEADING, 3)

    def s7(self):
        return read_section(S7_HEADING, 2)

    def assertFails(self, check, text, message, *args):
        with self.assertRaisesRegex(AssertionError, re.escape(message)):
            check(text, *args)

    def test_lead_names_the_new_release_as_the_target(self):
        require_lead_target(self.upgrade())

    def test_key_check_sentence_of_0_9_0_follows_the_tag_sentence_and_a_stop_sentence_follows_it(self):
        require_key_check_sentences(self.upgrade())

    def test_first_paragraph_of_the_running_release_step_names_the_start_release(self):
        require_running_release(self.upgrade())

    def test_roll_forward_paragraph_says_that_app_runs_the_start_release(self):
        require_roll_forward_release(self.upgrade())

    def test_upgrade_and_s7_section_skip_the_record_check_from_the_start_release(self):
        require_s7_skip(self.upgrade(), self.s7())

    def test_three_texts_name_the_start_release_and_the_probe_adr(self):
        require_no_secret_texts(self.upgrade())

    def test_probe_block_names_the_image_of_the_start_release_and_check(self):
        require_probe_sentence(self.upgrade())

    def test_failed_upgrade_part_shows_the_images_of_the_start_release(self):
        require_step_12_images(self.upgrade())

    def test_no_text_from_step_1_holds_the_release_of_the_key_check(self):
        require_no_stale_release(self.upgrade())

    def test_negative_case_target_of_the_lead_is_the_start_release_fails(self):
        text = rewrite_sentence(self.upgrade(), release_text(START_RELEASE, "only from "),
                                change=replacing(f"to {NEW_RELEASE}", f"to {START_RELEASE}"))
        self.assertFails(require_lead_target, text, f"lacks 'to {NEW_RELEASE}'")

    def test_negative_case_missing_key_check_sentence_fails(self):
        text = rewrite_sentence(self.upgrade(), KEY_CHECK_RELEASE, KEY_SENTENCE_TEXTS[1], change=drop)
        self.assertFails(require_key_check_sentences, text, f"lacks {KEY_CHECK_RELEASE!r}")

    def test_negative_case_missing_stop_sentence_fails(self):
        text = rewrite_sentence(self.upgrade(), "stop", STOP_ADR, change=drop)
        self.assertFails(require_key_check_sentences, text, "does not stop the operator")

    def test_negative_case_key_check_sentence_after_the_fence_fails(self):
        text = rewrite_sentence(self.upgrade(), KEY_CHECK_RELEASE, KEY_SENTENCE_TEXTS[1],
                                change=lambda sentence: f"{KEY_FENCE} {sentence}")
        self.assertFails(require_key_check_sentences, text, "do not come before the fence")

    def test_negative_case_second_adr_in_the_key_check_sentence_fails(self):
        text = rewrite_sentence(self.upgrade(), KEY_CHECK_RELEASE, KEY_SENTENCE_TEXTS[1],
                                change=lambda sentence: f"{sentence[:-1]} ({START_ADR}).")
        self.assertFails(require_key_check_sentences, text, f"a second {START_ADR!r}")

    def test_negative_case_second_tag_in_the_key_check_sentence_fails(self):
        text = rewrite_sentence(self.upgrade(), KEY_CHECK_RELEASE, KEY_SENTENCE_TEXTS[1],
                                change=appending(f"Use the runbook of tag `v{START_RELEASE}`."))
        self.assertFails(require_key_check_sentences, text, f"needs one sentence with 'v{START_RELEASE}', found 2")

    def test_negative_case_running_release_of_step_2_is_old_fails(self):
        text = rewrite_sentence(self.upgrade(), RUNNING, change=replacing(
            f"the running release is {START_RELEASE}", f"the running release is {KEY_CHECK_RELEASE}"))
        self.assertFails(require_running_release, text, f"'the running release is {START_RELEASE}'")

    def test_negative_case_app_runs_an_old_release_fails(self):
        text = rewrite_sentence(self.upgrade(), "`app` runs", ROLLBACK_LINK, change=replacing(
            f"`app` runs {START_RELEASE}", f"`app` runs {KEY_CHECK_RELEASE}"))
        self.assertFails(require_roll_forward_release, text, f"'`app` runs {START_RELEASE}'")

    def test_negative_case_old_release_in_the_skip_of_step_2_fails(self):
        text = rewrite_sentence(self.upgrade(), S7_HEADING, change=replacing(
            f"from {START_RELEASE}", f"from {KEY_CHECK_RELEASE}"))
        self.assertFails(require_s7_skip, text, f"no sentence with 'from {START_RELEASE}'", self.s7())

    def test_negative_case_old_release_in_the_lead_of_the_s7_section_fails(self):
        s7 = rewrite_sentence(self.s7(), release_text(START_RELEASE, "from "), change=replacing(
            f"from {START_RELEASE}", f"from {KEY_CHECK_RELEASE}"))
        self.assertFails(require_s7_skip, self.upgrade(), f"no sentence with 'from {START_RELEASE}'", s7)

    def test_negative_case_skip_sentence_without_an_adr_citation_fails(self):
        adr = ADR_CITE.pattern
        text = rewrite_sentence(self.upgrade(), S7_HEADING, change=lambda sentence: re.sub(adr, "ADR", sentence))
        self.assertFails(require_s7_skip, text, "with a skip and an ADR citation", self.s7())

    def test_negative_case_old_release_in_one_of_three_texts_fails(self):
        upgrade = self.upgrade()
        old = f"from {START_RELEASE}"
        cases = (
            rewrite_sentence(upgrade, NO_SECRET, change=replacing(old, f"from {KEY_CHECK_RELEASE}")),
            edit_block(upgrade, MANIFEST_BLOCK, old, f"from {KEY_CHECK_RELEASE}"),
            edit_block(upgrade, PROBE_BLOCK, old, f"from {KEY_CHECK_RELEASE}"))
        for index, text in enumerate(cases):
            with self.subTest(case=index):
                self.assertFails(require_no_secret_texts, text, f"lacks 'from {START_RELEASE}'")

    def test_negative_case_other_adr_in_one_of_three_texts_fails(self):
        upgrade = self.upgrade()
        cases = (
            rewrite_sentence(upgrade, NO_SECRET, change=replacing(PROBE_ADR, "ADR-0234 (e)")),
            edit_block(upgrade, MANIFEST_BLOCK, PROBE_ADR, "ADR-0234 (e)"),
            edit_block(upgrade, PROBE_BLOCK, PROBE_ADR, "ADR-0234 (e)"))
        for index, text in enumerate(cases):
            with self.subTest(case=index):
                self.assertFails(require_no_secret_texts, text, f"lacks {PROBE_ADR!r}")

    def test_negative_case_missing_check_sentence_of_the_probe_block_fails(self):
        text = rewrite_sentence(self.upgrade(), f"recipe-pgtools:{START_RELEASE}", "probe prints", change=drop)
        self.assertFails(require_probe_sentence, text, f"holds 'recipe-pgtools:{START_RELEASE}' and 'check'")

    def test_negative_case_old_image_in_the_failed_upgrade_part_fails(self):
        text = rewrite_sentence(self.upgrade(), f"recipe-server:{START_RELEASE}", f"recipe-pgtools:{START_RELEASE}",
                                change=replacing(f"recipe-server:{START_RELEASE}", f"recipe-server:{KEY_CHECK_RELEASE}"))
        self.assertFails(require_step_12_images, text, "no sentence of the failed upgrade part")

    def test_negative_case_old_release_in_the_text_from_step_1_fails(self):
        text = f"{self.upgrade().rstrip()}\nAn upgrade from {KEY_CHECK_RELEASE} is old.\n"
        self.assertFails(require_no_stale_release, text, f"the text from step 1 holds {KEY_CHECK_RELEASE!r}")

    def test_negative_case_old_release_in_a_third_sentence_of_the_lead_fails(self):
        text = rewrite_sentence(self.upgrade(), "stop", STOP_ADR,
                                change=appending(f"Release {KEY_CHECK_RELEASE} is old."))
        self.assertFails(require_no_stale_release, text, "the lead needs 0.9.0 in the key check sentence")


if __name__ == "__main__":
    unittest.main()
