"""Check the start release of the upgrade to 0.10.3 in the runbook without Docker.

The next release changes NEW_RELEASE, START_RELEASE, START_ADR, PROBE_ADR, SKIP_ADR_STEP, SKIP_ADR_S7, and EXEMPT_TAGS.
STOP_ADR, S7_KEY_ADR, KEY_CHECK_RELEASE, and OLDER_RELEASE stay fixed and pin the key check of an installation of 0.8.0 or 0.9.0.
The ADR of the next release decides the fate of that key check and of its checks.
Every paragraph of the runbook with a referral to the runbook of an older tag needs the key check, except the tags of EXEMPT_TAGS.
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

NEW_RELEASE = "0.10.3"
START_RELEASE = "0.10.2"
START_ADR = "ADR-0246 (a)"
PROBE_ADR = "ADR-0246 (e)"
SKIP_ADR_STEP = "ADR-0246 (b)"
SKIP_ADR_S7 = "ADR-0246 (a), (b)"

STOP_ADR = "ADR-0236 (c)"
S7_KEY_ADR = "ADR-0242 (a)"
KEY_CHECK_RELEASE = "0.9.0"
OLDER_RELEASE = "0.8.0"
S7_HEADING = "Check the live S7 machines for a PLC connection record"
KEY_FILE = '"${RECIPE_SECRETS_DIR:?}/plc_credential_key"'
KEY_FENCE = (f"if ! test -L {KEY_FILE} && test -f {KEY_FILE} && test -s {KEY_FILE}; then "
             r"printf 'exit 0\n'; else printf 'exit 1\n'; fi")
KEY_LINKS = ("(#copy-the-backups-off-site)", "(#create-a-new-plc-credential-key)")
KEY_CHECK_TEXT = "run the check of the PLC credential key"
KEY_BEFORE_TEXT = "before each of these upgrades"
KEY_SENTENCE_TEXTS = (OLDER_RELEASE, KEY_CHECK_RELEASE, KEY_CHECK_TEXT, KEY_BEFORE_TEXT)
KEY_FENCE_LEAD = "Before step 1, run"
KEY_FENCE_ROOT = " as `root`:"
KEY_FENCE_LINE = f"Before step 1, run the check of the PLC credential key{KEY_FENCE_ROOT}"
S7_KEY_BEFORE = "Before each upgrade with the runbook of tag `v0.9.0` or `v0.10.0`"
S7_KEY_TEXTS = (KEY_CHECK_TEXT, S7_KEY_BEFORE, "[Upgrade](#upgrade)", S7_KEY_ADR)
STOP_START = "Stop the upgrade when"
STOP_END = "fails"
TAG_REFERRAL = re.compile(r"\brunbook of tag `v(\d+\.\d+\.\d+)`", re.IGNORECASE)
EXEMPT_TAGS = (OLDER_RELEASE, "0.10.1", START_RELEASE)
RUNNING = re.compile(r"\bthe running release is\b", re.IGNORECASE)
NO_SECRET = "creates no secret file"
MANIFEST_BLOCK = "Manifest key file before step 1"
MANIFEST_NEVER = "Never replace an existing file."
PROBE_BLOCK = "Probe of the previous image"
BLOCK_HEADER = re.compile(r"^[A-Z][^\n]*\(ADR-[^\n]*\):$", re.MULTILINE)
PREVIOUS_TAG = "Set the previous tag in `.env`"
ADR_CITE = re.compile(r"ADR-\d{4}")
SKIP_WORD = re.compile(r"\bskips?\b", re.IGNORECASE)
NEGATION = path_text.NEGATION
FIRST_STEP = re.compile(r"^1\. ", re.MULTILINE)
PROBE_PRINTS_CHECK = re.compile(r"\bprints `check`", re.IGNORECASE)
ROLL_FORWARD_ENV = "`.env` holds the new tag"
PARAGRAPH_SPLIT = re.compile(r"\n[ \t]*\n")


def release_text(release, before=""):
    """Return a pattern of a release that follows the text `before` and is no part of a longer number."""
    return re.compile(re.escape(before) + r"(?<![\d.])" + re.escape(release) + r"(?!\.?\d)", re.IGNORECASE)


def appending(text):
    """Return a change that appends a text to the sentence."""
    def change(sentence):
        return f"{sentence} {text}"
    return change


def read_runbook():
    """Return the text of the whole runbook."""
    return path_text.RUNBOOK.read_text(encoding="utf-8")


def at(items, index):
    """Return the item at the index, or an empty string when there is none."""
    return items[index] if 0 <= index < len(items) else ""


def locate_key_sentences(lead):
    """Return the key check sentence and the stop sentence. The key check sentence holds KEY_BEFORE_TEXT. The stop sentence follows it."""
    lines = sentences(lead)
    found = [index for index, line in enumerate(lines) if KEY_BEFORE_TEXT in line.lower()]
    if len(found) != 1:
        fail(f"the lead needs one key check sentence with {KEY_BEFORE_TEXT!r}, found {len(found)}: {lead!r}")
    return lines[found[0]], at(lines, found[0] + 1)


def require_lead_target(upgrade):
    """The 'only from' sentence of the lead names the new release as the target."""
    lead = section_lead(upgrade)
    only_from = [line for line in sentences(lead) if release_text(START_RELEASE, "only from ").search(line)]
    if not only_from:
        fail(f"the lead of {UPGRADE_HEADING!r} has no sentence 'only from {START_RELEASE}': {lead!r}")
    if not any(release_text(NEW_RELEASE, "to ").search(line) for line in only_from):
        fail(f"the sentence 'only from {START_RELEASE}' of the lead lacks 'to {NEW_RELEASE}': {only_from!r}")


def stop_defect(stop):
    """Return the defect of a stop sentence, or an empty string. It has no negation, starts with STOP_START, and ends its condition with STOP_END."""
    if NEGATION.search(stop):
        return "holds a negation"
    if not stop.startswith(STOP_START):
        return f"does not start with {STOP_START!r}"
    if not stop.split(" (")[0].rstrip(".").endswith(STOP_END):
        return f"does not end its condition with {STOP_END!r}"
    return ""


def require_stop_sentence(stop, where):
    defect = stop_defect(stop)
    if defect:
        fail(f"{where} {defect}: {stop!r}")


def require_no_negation(key, where):
    """A key check sentence holds no negation and no skip."""
    if NEGATION.search(key) or SKIP_WORD.search(key):
        fail(f"{where} holds a negation or 'skip': {key!r}")


def require_key_check_sentences(upgrade):
    """The key check sentence and the stop sentence come before the fence of the key check.

    The key check sentence tells an installation of 0.8.0 or 0.9.0 to run the check before each upgrade.
    The sentences hold no second ADR of the start release, so a removal in the lead shows.
    """
    lead = section_lead(upgrade)
    key, stop = locate_key_sentences(lead)
    for text in KEY_SENTENCE_TEXTS:
        if text.lower() not in key.lower():
            fail(f"the key check sentence lacks {text!r}: {key!r}")
    require_no_negation(key, "the key check sentence")
    require_stop_sentence(stop, "the stop sentence")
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


def require_key_fence(upgrade):
    """Find the lead fence that holds the key command. Check the line before it."""
    lines = []
    for line in upgrade.splitlines()[1:]:
        if re.match(r"^\d+\. ", line):
            break
        lines.append(line)
    fences = path_text.runbook_fence_lines(lines)
    marks = [index for index, (_, previous, current) in enumerate(fences) if previous != current]
    if len(marks) < 2:
        fail(f"the lead of {UPGRADE_HEADING!r} has no complete fence")
    matches = [start for start, end in zip(marks[::2], marks[1::2])
               if [line.strip() for line in lines[start + 1:end] if line.strip()] == [KEY_FENCE]]
    if len(matches) != 1:
        fail(f"the fence of the key check must hold exactly {KEY_FENCE!r}. Found {len(matches)} matching fences.")
    before = next((line.strip() for line in reversed(lines[:matches[0]]) if line.strip()), "")
    if not before.startswith(KEY_FENCE_LEAD):
        fail(f"the line before the fence of the key check lacks {KEY_FENCE_LEAD!r}: {before!r}")
    if not before.endswith(KEY_FENCE_ROOT):
        fail(f"the line before the fence of the key check does not name `root`: {before!r}")
    if before != KEY_FENCE_LINE:
        fail(f"the line before the fence of the key check is not {KEY_FENCE_LINE!r}: {before!r}")


def require_s7_key_check(s7):
    """The lead of the S7 section holds a key check sentence and a stop sentence after the sentence with the start release tag."""
    lead = section_lead(s7)
    lines = sentences(lead)
    where = f"the lead of {S7_HEADING!r}"
    chain = [index for index, line in enumerate(lines) if release_text(START_RELEASE, "`v").search(line)]
    if len(chain) != 1:
        fail(f"{where} needs one sentence with 'v{START_RELEASE}', found {len(chain)}: {lead!r}")
    key, stop = at(lines, chain[0] + 1), at(lines, chain[0] + 2)
    for text in S7_KEY_TEXTS:
        if text.lower() not in key.lower():
            fail(f"the sentence after the one with 'v{START_RELEASE}' in {where} lacks {text!r}: {key!r}")
    require_no_negation(key, f"the key check sentence of {where}")
    require_stop_sentence(stop, f"the stop sentence of {where}")


def prose_paragraphs(text):
    """Return the paragraphs of a text outside the fences, with one space between words."""
    paragraphs, current = [], []
    for line, previous, fence in path_text.runbook_fence_lines(text.splitlines()):
        if previous is None and fence is None and line.strip():
            current.append(line)
        elif current:
            paragraphs.append(squash(" ".join(current)))
            current = []
    if current:
        paragraphs.append(squash(" ".join(current)))
    return paragraphs


def has_key_check_and_stop(paragraph):
    """Return whether a key check sentence with 'before' has a stop sentence right after it."""
    lines = sentences(paragraph)
    for index, line in enumerate(lines):
        lower = line.lower()
        if KEY_CHECK_TEXT.lower() in lower and "before" in lower and not NEGATION.search(line) and not SKIP_WORD.search(line):
            if not stop_defect(at(lines, index + 1)):
                return True
    return False


def require_referral_key_checks(runbook):
    """A paragraph with a referral to the runbook of an older tag holds the key check, except the tags of EXEMPT_TAGS."""
    for paragraph in prose_paragraphs(runbook):
        tags = [tag for tag in TAG_REFERRAL.findall(paragraph) if tag not in EXEMPT_TAGS]
        if tags and not has_key_check_and_stop(paragraph):
            fail(f"the paragraph with the runbook of tag `v{tags[0]}` lacks a key check sentence with 'before' "
                 f"and a stop sentence after it: {paragraph!r}")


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


def require_skip_sentence(lines, where, adr):
    """A sentence holds 'from' and the start release, the word skip without a negation, and the ADR citation."""
    found = [line for line in lines if release_text(START_RELEASE, "from ").search(line)]
    if not found:
        fail(f"{where} has no sentence with 'from {START_RELEASE}': {lines!r}")
    if not any(SKIP_WORD.search(line) and not NEGATION.search(line) and adr in line for line in found):
        fail(f"{where} has no sentence 'from {START_RELEASE}' with a skip, no negation, and {adr!r}: {found!r}")


def require_s7_skip(upgrade, s7_section):
    """Step 2 and the lead of the S7 record check section say that the upgrade from the start release skips that section."""
    step = squash(running_release_step(upgrade))
    lines = [line for line in sentences(step) if S7_HEADING in line]
    if not lines:
        fail(f"the running release step has no sentence with the section {S7_HEADING!r}: {step!r}")
    require_skip_sentence(lines, "the running release step", SKIP_ADR_STEP)
    require_skip_sentence(sentences(section_lead(s7_section)), f"the lead of {S7_HEADING!r}", SKIP_ADR_S7)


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


def require_manifest_never_replace(upgrade):
    """The block of the manifest key file keeps an existing key file: it holds one sentence MANIFEST_NEVER."""
    if MANIFEST_NEVER not in sentences(block_text(upgrade, MANIFEST_BLOCK)):
        fail(f"the block {MANIFEST_BLOCK!r} lacks the sentence {MANIFEST_NEVER!r}")


def require_probe_sentence(upgrade):
    """One sentence of the probe block names the image of the start release and says that the probe prints the code span `check`."""
    image = release_text(START_RELEASE, "recipe-pgtools:")
    lines = sentences(block_text(upgrade, PROBE_BLOCK))
    if not any(image.search(line) and PROBE_PRINTS_CHECK.search(line) for line in lines):
        fail(f"no sentence of the block {PROBE_BLOCK!r} holds 'recipe-pgtools:{START_RELEASE}' and 'prints `check`'")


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
    """Only the key check and the two handoff sentences name 0.9.0 in Upgrade."""
    stale = release_text(KEY_CHECK_RELEASE)
    lead = section_lead(upgrade)
    key, _ = locate_key_sentences(lead)
    others = [line for line in sentences(lead) if stale.search(line) and line != key]
    handoffs = {line.split(" first upgrades to ", 1)[0] for line in others}
    if len(others) != 2 or handoffs != {f"A database of {release}" for release in (OLDER_RELEASE, KEY_CHECK_RELEASE)}:
        fail(f"the lead needs 0.9.0 in the key check sentence and in the two handoff sentences: {others!r}")
    first = FIRST_STEP.search(upgrade)
    if first is None:
        raise AssertionError(f"{UPGRADE_HEADING!r} has no numbered step")
    found = stale.search(upgrade, first.start())
    if found:
        fail(f"the text from step 1 holds {KEY_CHECK_RELEASE!r}: {upgrade[max(0, found.start() - 60):found.end() + 20]!r}")


STACK_DIRECTORY = "the directory `deploy/` that started the running `app`"
STACK_SENTENCE = f"Run the two commands in {STACK_DIRECTORY}."
ROLL_FORWARD_SENTENCE = (f"After [Roll back on the newer schema]({ROLLBACK_LINK}), "
                         f"`app` runs {START_RELEASE}, and {ROLL_FORWARD_ENV} (ADR-0083 (c)).")
STEP_SKIP_SENTENCE = f'The upgrade from {START_RELEASE} skips the section "{S7_HEADING}" ({SKIP_ADR_STEP}).'
S7_SKIP_SENTENCE = f"The upgrade to {NEW_RELEASE} starts only from {START_RELEASE}, so it skips this section ({SKIP_ADR_S7})."
PROBE_SENTENCE = (f"The image `recipe-pgtools:{START_RELEASE}` holds the file, "
                  f"so the probe prints `check` in an upgrade from {START_RELEASE} ({PROBE_ADR}).")


def require_roll_forward_env(upgrade):
    """The roll forward sentence and the sentence of the stack directory equal their approved texts."""
    step = running_release_step(upgrade)
    if STACK_SENTENCE not in sentences(squash(step)):
        fail(f"the running release step lacks the sentence {STACK_SENTENCE!r}: {squash(step)!r}")
    paragraphs = [squash(text) for text in PARAGRAPH_SPLIT.split(step) if ROLLBACK_LINK in text]
    runs = [line for line in sentences(paragraphs[0] if paragraphs else "") if ROLLBACK_LINK in line]
    if runs != [ROLL_FORWARD_SENTENCE]:
        fail(f"the roll forward paragraph needs the one sentence {ROLL_FORWARD_SENTENCE!r}: {runs!r}")


def require_s7_skip_object(upgrade, s7_section):
    """Step 2 and the lead of the S7 section hold the approved skip sentences of the whole section."""
    found = [line for line in sentences(squash(running_release_step(upgrade))) if S7_HEADING in line]
    if found != [STEP_SKIP_SENTENCE]:
        fail(f"the running release step needs the one skip sentence {STEP_SKIP_SENTENCE!r}: {found!r}")
    found = [line for line in sentences(section_lead(s7_section)) if SKIP_WORD.search(line)]
    if found != [S7_SKIP_SENTENCE]:
        fail(f"the lead of {S7_HEADING!r} needs the one skip sentence {S7_SKIP_SENTENCE!r}: {found!r}")


def require_probe_bound_to_upgrade(upgrade):
    """The probe sentence of the start release equals its approved text."""
    image = release_text(START_RELEASE, "recipe-pgtools:")
    lines = [line for line in sentences(block_text(upgrade, PROBE_BLOCK)) if image.search(line)]
    if lines != [PROBE_SENTENCE]:
        fail(f"the block {PROBE_BLOCK!r} needs the one sentence {PROBE_SENTENCE!r}: {lines!r}")


LEAD_KEY_SENTENCE = ("On an installation of 0.8.0 or 0.9.0, run the check of the PLC credential key below "
                     "before each of these upgrades.")
LEAD_STOP_SENTENCE = "Stop the upgrade when that check fails (ADR-0236 (c), ADR-0237)."
S7_KEY_SENTENCE = f"{S7_KEY_BEFORE}, {KEY_CHECK_TEXT} of [Upgrade](#upgrade) ({S7_KEY_ADR})."
S7_STOP_SENTENCE = "Stop the upgrade when that check fails."
S7_CHAIN_SENTENCE_LIMIT = 6
KEY_CHECK_OF = re.compile(r"check of the PLC credential key", re.IGNORECASE)
OLDER_TAG = f"`v{OLDER_RELEASE}`"
REFERRAL_START = f"A database of 0.7.1 first upgrades to {OLDER_RELEASE}"
REFERRAL_PARAGRAPH = (f"{REFERRAL_START} with the runbook of tag {OLDER_TAG} (ADR-0197, ADR-0229 (a)). "
                      f"A database of 0.7.1 has no PLC credential key. The runbook of tag {OLDER_TAG} creates its first key.")


def require_exact_lead_sentences(upgrade):
    """The key check sentence and the stop sentence of the lead equal the texts of design D8.1."""
    key, stop = locate_key_sentences(section_lead(upgrade))
    if key != LEAD_KEY_SENTENCE:
        fail(f"the key check sentence of the lead must equal {LEAD_KEY_SENTENCE!r}: {key!r}")
    if stop != LEAD_STOP_SENTENCE:
        fail(f"the stop sentence of the lead must equal {LEAD_STOP_SENTENCE!r}: {stop!r}")


def s7_chain_paragraph(s7):
    """Return the sentences of the one paragraph of the S7 section that holds the tag of the start release."""
    found = [paragraph for paragraph in prose_paragraphs(s7) if release_text(START_RELEASE, "`v").search(paragraph)]
    if len(found) != 1:
        fail(f"the S7 section needs one paragraph with 'v{START_RELEASE}', found {len(found)}")
    return sentences(found[0])


def require_s7_chain_paragraph(s7):
    """The paragraph of the upgrade chain has at most six sentences and holds the two key check sentences of design D8.1."""
    lines = s7_chain_paragraph(s7)
    if len(lines) > S7_CHAIN_SENTENCE_LIMIT:
        fail(f"the paragraph of the upgrade chain holds {len(lines)} sentences, at most {S7_CHAIN_SENTENCE_LIMIT}: {lines!r}")
    keys = [line for line in lines if KEY_CHECK_OF.search(line)]
    if keys != [S7_KEY_SENTENCE]:
        fail(f"the paragraph of the upgrade chain needs the one key check sentence {S7_KEY_SENTENCE!r}: {keys!r}")
    index = lines.index(S7_KEY_SENTENCE)
    stop = at(lines, index + 1)
    if stop != S7_STOP_SENTENCE:
        fail(f"the stop sentence of the upgrade chain must follow the key check sentence and equal {S7_STOP_SENTENCE!r}: {stop!r}")
    if not release_text(START_RELEASE, "`v").search(at(lines, index - 1)):
        fail(f"the key check sentence of the upgrade chain must follow the sentence with 'v{START_RELEASE}': {lines!r}")


def require_no_key_check_at_older_tag(runbook):
    """The paragraph of the referral to the older tag equals its approved text. No other paragraph with the tag holds a key check sentence."""
    paragraphs = prose_paragraphs(runbook)
    found = [paragraph for paragraph in paragraphs if paragraph.startswith(REFERRAL_START)]
    if found != [REFERRAL_PARAGRAPH]:
        fail(f"the paragraph with the referral to tag {OLDER_TAG} must equal {REFERRAL_PARAGRAPH!r}: {found!r}")
    for paragraph in paragraphs:
        if OLDER_TAG not in paragraph or release_text(START_RELEASE, "`v").search(paragraph):
            continue
        keys = [line for line in sentences(paragraph) if KEY_CHECK_OF.search(line)]
        if keys:
            fail(f"the paragraph with the referral to tag {OLDER_TAG} holds a key check sentence, "
                 f"but release 0.7.1 has no key file: {keys!r}")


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

    def test_key_check_sentence_has_its_texts_and_a_stop_sentence_follows_it(self):
        require_key_check_sentences(self.upgrade())

    def test_fence_of_the_key_check_holds_one_command_after_the_line_before_step_1(self):
        require_key_fence(self.upgrade())

    def test_lead_of_the_s7_section_holds_a_key_check_sentence_and_a_stop_sentence(self):
        require_s7_key_check(self.s7())

    def test_every_runbook_paragraph_with_a_referral_to_an_older_tag_holds_the_key_check(self):
        require_referral_key_checks(read_runbook())

    def test_first_paragraph_of_the_running_release_step_names_the_start_release(self):
        require_running_release(self.upgrade())

    def test_upgrade_and_s7_section_skip_the_record_check_from_the_start_release(self):
        require_s7_skip(self.upgrade(), self.s7())

    def test_three_texts_name_the_start_release_and_the_probe_adr(self):
        require_no_secret_texts(self.upgrade())

    def test_probe_block_names_the_image_of_the_start_release_and_check(self):
        require_probe_sentence(self.upgrade())

    def test_manifest_key_block_never_replaces_an_existing_file(self):
        require_manifest_never_replace(self.upgrade())

    def test_failed_upgrade_part_shows_the_images_of_the_start_release(self):
        require_step_12_images(self.upgrade())

    def test_no_text_from_step_1_holds_the_release_of_the_key_check(self):
        require_no_stale_release(self.upgrade())

    def test_negative_case_target_of_the_lead_is_the_start_release_fails(self):
        text = rewrite_sentence(self.upgrade(), release_text(START_RELEASE, "only from "),
                                change=replacing(f"to {NEW_RELEASE}", f"to {START_RELEASE}"))
        self.assertFails(require_lead_target, text, f"lacks 'to {NEW_RELEASE}'")

    def key_sentence(self, change):
        return rewrite_sentence(self.upgrade(), KEY_CHECK_RELEASE, KEY_BEFORE_TEXT, change=change)

    def stop_sentence(self, change):
        return rewrite_sentence(self.upgrade(), "stop", STOP_ADR, change=change)

    def test_negative_case_missing_key_check_sentence_fails(self):
        text = rewrite_sentence(self.upgrade(), KEY_BEFORE_TEXT, change=drop)
        self.assertFails(require_key_check_sentences, text, f"needs one key check sentence with {KEY_BEFORE_TEXT!r}")

    def test_negative_case_key_check_sentence_without_0_8_0_fails(self):
        text = self.key_sentence(replacing(f"{OLDER_RELEASE} or ", ""))
        self.assertFails(require_key_check_sentences, text, f"the key check sentence lacks {OLDER_RELEASE!r}")

    def test_negative_case_key_check_sentence_says_skip_the_check_fails(self):
        text = self.key_sentence(replacing("run the check", "skip the check"))
        self.assertFails(require_key_check_sentences, text, f"the key check sentence lacks {KEY_CHECK_TEXT!r}")

    def test_negative_case_key_check_sentence_with_a_negation_fails(self):
        text = self.key_sentence(replacing("key below before", "key below and do not skip it before"))
        self.assertFails(require_key_check_sentences, text, "the key check sentence holds a negation or 'skip'")

    def test_negative_case_stop_sentence_with_a_negation_fails(self):
        text = self.stop_sentence(replacing("Stop the upgrade", "Do not stop the upgrade"))
        self.assertFails(require_key_check_sentences, text, "the stop sentence holds a negation")

    def test_negative_case_stop_sentence_says_that_the_check_passes_fails(self):
        text = self.stop_sentence(replacing("check fails", "check passes"))
        self.assertFails(require_key_check_sentences, text, f"the stop sentence does not end its condition with {STOP_END!r}")

    def test_negative_case_missing_stop_sentence_fails(self):
        text = self.stop_sentence(drop)
        self.assertFails(require_key_check_sentences, text, f"the stop sentence does not start with {STOP_START!r}")

    def test_negative_case_key_check_sentence_after_the_fence_fails(self):
        text = self.key_sentence(lambda sentence: f"{KEY_FENCE} {sentence}")
        self.assertFails(require_key_check_sentences, text, "do not come before the fence")

    def test_negative_case_second_adr_in_the_key_check_sentence_fails(self):
        text = self.key_sentence(lambda sentence: f"{sentence[:-1]} ({START_ADR}).")
        self.assertFails(require_key_check_sentences, text, f"a second {START_ADR!r}")

    def test_negative_case_sentence_between_the_key_check_and_the_stop_sentence_fails(self):
        text = self.key_sentence(appending(f"Use the runbook of tag `v{START_RELEASE}`."))
        self.assertFails(require_key_check_sentences, text, f"the stop sentence does not start with {STOP_START!r}")

    def test_negative_case_commented_key_command_in_the_fence_fails(self):
        text = self.upgrade().replace(KEY_FENCE, f"# {KEY_FENCE}", 1)
        self.assertFails(require_key_fence, text, f"the fence of the key check must hold exactly {KEY_FENCE!r}")

    def test_negative_case_fence_without_the_exit_print_fails(self):
        text = self.upgrade().replace(KEY_FENCE, KEY_FENCE.split("; ")[0], 1)
        self.assertFails(require_key_fence, text, f"the fence of the key check must hold exactly {KEY_FENCE!r}")

    def test_negative_case_line_before_the_fence_without_before_step_1_fails(self):
        text = rewrite_sentence(self.upgrade(), KEY_FENCE_LINE.lower(), change=replacing(KEY_FENCE_LEAD, "Run"))
        self.assertFails(require_key_fence, text, f"the line before the fence of the key check lacks {KEY_FENCE_LEAD!r}")

    def test_negative_case_line_before_the_fence_without_root_fails(self):
        text = self.upgrade().replace(KEY_FENCE_ROOT, ":", 1)
        self.assertFails(require_key_fence, text, "the line before the fence of the key check does not name `root`")

    def test_negative_case_missing_key_check_sentence_in_the_s7_lead_fails(self):
        text = rewrite_sentence(self.s7(), S7_KEY_TEXTS[1], change=drop)
        self.assertFails(require_s7_key_check, text, f"in the lead of {S7_HEADING!r} lacks {KEY_CHECK_TEXT!r}")

    def test_negative_case_missing_stop_sentence_in_the_s7_lead_fails(self):
        text = rewrite_sentence(self.s7(), STOP_START.lower(), "that check fails", change=drop)
        self.assertFails(require_s7_key_check, text, f"the stop sentence of the lead of {S7_HEADING!r} does not start")

    def test_negative_case_referral_to_an_older_tag_without_a_key_check_fails(self):
        text = f"{read_runbook()}\n\nUse the runbook of tag `v0.10.0` for that upgrade.\n"
        self.assertFails(require_referral_key_checks, text, "the paragraph with the runbook of tag `v0.10.0` lacks a key check")

    def test_negative_case_s7_paragraph_without_the_key_check_fails_the_referral_check(self):
        text = rewrite_sentence(read_runbook(), S7_KEY_TEXTS[1], change=drop)
        self.assertFails(require_referral_key_checks, text, f"the paragraph with the runbook of tag `v{KEY_CHECK_RELEASE}` lacks a key check")

    def test_positive_case_referral_to_the_exempt_tag_without_a_key_check_passes(self):
        require_referral_key_checks(f"{read_runbook()}\n\nUse the runbook of tag `v{OLDER_RELEASE}` for that upgrade.\n")

    def test_negative_case_running_release_of_step_2_is_old_fails(self):
        text = rewrite_sentence(self.upgrade(), RUNNING, change=replacing(
            f"the running release is {START_RELEASE}", f"the running release is {KEY_CHECK_RELEASE}"))
        self.assertFails(require_running_release, text, f"'the running release is {START_RELEASE}'")

    def test_negative_case_app_runs_an_old_release_fails(self):
        text = rewrite_sentence(self.upgrade(), "`app` runs", ROLLBACK_LINK, change=replacing(
            f"`app` runs {START_RELEASE}", f"`app` runs {KEY_CHECK_RELEASE}"))
        self.assertFails(require_roll_forward_env, text, "the roll forward paragraph needs the one sentence")

    def test_negative_case_env_holds_the_previous_tag_in_the_roll_forward_paragraph_fails(self):
        text = rewrite_sentence(self.upgrade(), "`app` runs", ROLLBACK_LINK, change=replacing(
            ROLL_FORWARD_ENV, "`.env` holds the previous tag"))
        self.assertFails(require_roll_forward_env, text, "the roll forward paragraph needs the one sentence")

    def test_negative_case_old_release_in_the_skip_of_step_2_fails(self):
        text = rewrite_sentence(self.upgrade(), S7_HEADING, change=replacing(
            f"from {START_RELEASE}", f"from {KEY_CHECK_RELEASE}"))
        self.assertFails(require_s7_skip, text, f"no sentence with 'from {START_RELEASE}'", self.s7())

    def test_negative_case_old_release_in_the_lead_of_the_s7_section_fails(self):
        s7 = rewrite_sentence(self.s7(), release_text(START_RELEASE, "from "), change=replacing(
            f"from {START_RELEASE}", f"from {KEY_CHECK_RELEASE}"))
        self.assertFails(require_s7_skip, self.upgrade(), f"no sentence with 'from {START_RELEASE}'", s7)

    def test_negative_case_negated_skip_in_step_2_fails(self):
        text = rewrite_sentence(self.upgrade(), S7_HEADING, change=replacing("skips the", "does not skip the"))
        self.assertFails(require_s7_skip, text, "with a skip, no negation", self.s7())

    def test_negative_case_negated_skip_in_the_lead_of_the_s7_section_fails(self):
        s7 = rewrite_sentence(self.s7(), release_text(START_RELEASE, "from "), change=replacing(
            "it skips this section", "it does not skip this section"))
        self.assertFails(require_s7_skip, self.upgrade(), "with a skip, no negation", s7)

    def test_negative_case_other_adr_in_the_skip_of_step_2_fails(self):
        text = rewrite_sentence(self.upgrade(), S7_HEADING, change=replacing(SKIP_ADR_STEP, "ADR-0234 (b)"))
        self.assertFails(require_s7_skip, text, f"no negation, and {SKIP_ADR_STEP!r}", self.s7())

    def test_negative_case_other_adr_in_the_lead_of_the_s7_section_fails(self):
        s7 = rewrite_sentence(self.s7(), release_text(START_RELEASE, "from "), change=replacing(
            SKIP_ADR_S7, "ADR-0234 (a), (b)"))
        self.assertFails(require_s7_skip, self.upgrade(), f"no negation, and {SKIP_ADR_S7!r}", s7)

    def test_negative_case_skip_sentence_without_an_adr_citation_fails(self):
        adr = ADR_CITE.pattern
        text = rewrite_sentence(self.upgrade(), S7_HEADING, change=lambda sentence: re.sub(adr, "ADR", sentence))
        self.assertFails(require_s7_skip, text, f"no negation, and {SKIP_ADR_STEP!r}", self.s7())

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
        self.assertFails(require_probe_sentence, text, f"holds 'recipe-pgtools:{START_RELEASE}' and 'prints `check`'")

    def test_negative_case_probe_of_the_start_image_prints_no_check_fails(self):
        text = rewrite_sentence(self.upgrade(), f"recipe-pgtools:{START_RELEASE}", "probe prints",
                                change=replacing("prints `check`", "prints `no-check`"))
        self.assertFails(require_probe_sentence, text, "and 'prints `check`'")

    def test_negative_case_manifest_key_block_replaces_an_existing_file_fails(self):
        text = edit_block(self.upgrade(), MANIFEST_BLOCK, "Never replace", "Always replace")
        self.assertFails(require_manifest_never_replace, text, f"lacks the sentence {MANIFEST_NEVER!r}")

    def test_negative_case_old_image_in_the_failed_upgrade_part_fails(self):
        text = rewrite_sentence(self.upgrade(), f"recipe-server:{START_RELEASE}", f"recipe-pgtools:{START_RELEASE}",
                                change=replacing(f"recipe-server:{START_RELEASE}", f"recipe-server:{KEY_CHECK_RELEASE}"))
        self.assertFails(require_step_12_images, text, "no sentence of the failed upgrade part")

    def test_negative_case_old_release_in_the_text_from_step_1_fails(self):
        text = f"{self.upgrade().rstrip()}\nAn upgrade from {KEY_CHECK_RELEASE} is old.\n"
        self.assertFails(require_no_stale_release, text, f"the text from step 1 holds {KEY_CHECK_RELEASE!r}")

    def test_negative_case_old_release_in_an_extra_sentence_of_the_lead_fails(self):
        text = rewrite_sentence(self.upgrade(), "stop", STOP_ADR,
                                change=appending(f"Release {KEY_CHECK_RELEASE} is old."))
        self.assertFails(require_no_stale_release, text, "the lead needs 0.9.0 in the key check sentence")

    def test_roll_forward_env_is_the_file_of_the_running_stack(self):
        require_roll_forward_env(self.upgrade())

    def test_negative_case_only_a_copy_of_env_holds_the_new_tag_fails(self):
        text = rewrite_sentence(self.upgrade(), "`app` runs", ROLLBACK_LINK, change=replacing(
            ROLL_FORWARD_ENV, "a copy of `.env` holds the new tag"))
        self.assertFails(require_roll_forward_env, text, "the roll forward paragraph needs the one sentence")

    def test_negative_case_roll_forward_without_the_directory_of_the_running_stack_fails(self):
        step = running_release_step(self.upgrade())
        text = self.upgrade().replace(step, step.replace(STACK_DIRECTORY, "the directory `deploy/`", 1), 1)
        self.assertFails(require_roll_forward_env, text, f"lacks the sentence {STACK_SENTENCE!r}")

    def test_s7_skip_object_is_the_whole_section(self):
        require_s7_skip_object(self.upgrade(), self.s7())

    def test_negative_case_step_2_skips_the_lead_and_does_the_s7_section_fails(self):
        text = rewrite_sentence(self.upgrade(), S7_HEADING, change=replacing(
            "skips the section", "skips the lead of the section"))
        self.assertFails(require_s7_skip_object, text, "the running release step needs the one skip sentence", self.s7())
        require_s7_skip(text, self.s7())

    def test_negative_case_lead_of_the_s7_section_skips_only_its_lead_fails(self):
        s7 = rewrite_sentence(self.s7(), release_text(START_RELEASE, "from "), change=replacing(
            "skips this section", "skips the lead of this section"))
        self.assertFails(require_s7_skip_object, self.upgrade(), f"the lead of {S7_HEADING!r} needs the one skip sentence", s7)
        require_s7_skip(self.upgrade(), s7)

    def test_negative_case_skip_with_an_exception_fails(self):
        s7 = rewrite_sentence(self.s7(), release_text(START_RELEASE, "from "), change=replacing(
            "skips this section", "skips this section but does its steps"))
        self.assertFails(require_s7_skip_object, self.upgrade(), f"the lead of {S7_HEADING!r} needs the one skip sentence", s7)

    def test_probe_result_is_bound_to_the_upgrade_from_the_start_release(self):
        require_probe_bound_to_upgrade(self.upgrade())

    def test_negative_case_probe_prints_check_in_a_test_and_no_check_in_the_upgrade_fails(self):
        text = rewrite_sentence(self.upgrade(), f"recipe-pgtools:{START_RELEASE}", "probe prints", change=replacing(
            f"prints `check` in an upgrade from {START_RELEASE}",
            f"prints `check` in a test and `no-check` in an upgrade from {START_RELEASE}"))
        self.assertFails(require_probe_bound_to_upgrade, text, "prints `check` in an upgrade from")
        require_probe_sentence(text)

    def test_lead_sentences_of_the_key_check_equal_design_d8_1(self):
        require_exact_lead_sentences(self.upgrade())

    def test_s7_chain_paragraph_is_short_and_holds_the_exact_key_check_sentences(self):
        require_s7_chain_paragraph(self.s7())

    def test_paragraph_with_the_referral_to_the_older_tag_holds_no_key_check(self):
        require_no_key_check_at_older_tag(read_runbook())

    def test_negative_case_unsplit_s7_chain_paragraph_fails(self):
        text = re.sub(re.escape(S7_STOP_SENTENCE) + r"\n[ \t]*\n", S7_STOP_SENTENCE + "\n", self.s7(), count=1)
        self.assertFails(require_s7_chain_paragraph, text, "the paragraph of the upgrade chain holds")

    def test_negative_case_s7_key_check_only_for_a_site_with_a_key_file_fails(self):
        text = rewrite_sentence(self.s7(), S7_KEY_BEFORE, change=replacing(
            "run the check", "on a site with a key file, run the check"))
        self.assertFails(require_s7_chain_paragraph, text, "needs the one key check sentence")

    def test_negative_case_s7_stop_sentence_for_the_manifest_check_fails(self):
        text = rewrite_sentence(self.s7(), S7_STOP_SENTENCE, change=replacing("that check", "the manifest check"))
        self.assertFails(require_s7_chain_paragraph, text, "the stop sentence of the upgrade chain must follow")

    def test_negative_case_lead_stop_sentence_for_the_manifest_check_fails(self):
        text = self.stop_sentence(replacing("that check", "the manifest check"))
        self.assertFails(require_exact_lead_sentences, text, "the stop sentence of the lead must equal")

    def test_negative_case_lead_key_check_sentence_for_a_site_with_a_key_file_fails(self):
        text = self.key_sentence(replacing("run the check", "on a site with a key file, run the check"))
        self.assertFails(require_exact_lead_sentences, text, "the key check sentence of the lead must equal")

    def test_negative_case_key_prerequisite_in_the_referral_to_the_older_tag_fails(self):
        cases = (("has no PLC credential key", f"Run the check of the PLC credential key before the runbook of tag {OLDER_TAG} too, "
                                                "and stop when it fails."),
                 ("creates its first key", "Before you open that runbook, check that the PLC credential key file exists."))
        for sentence, added in cases:
            with self.subTest(added=added):
                text = rewrite_sentence(read_runbook(), sentence, change=appending(added))
                self.assertFails(require_no_key_check_at_older_tag, text, f"the paragraph with the referral to tag {OLDER_TAG} must equal")

    def test_negative_case_one_more_clause_in_a_start_release_sentence_fails(self):
        up, s7, test = self.upgrade(), self.s7(), replacing("The upgrade", "A test upgrade")
        env = replacing(ROLL_FORWARD_ENV, f"{ROLL_FORWARD_ENV} in the directory of the next release")
        probe = replacing("so the probe", "so only the test probe")
        step_skip, lead_skip = rewrite_sentence(up, S7_HEADING, change=test), rewrite_sentence(s7, S7_SKIP_SENTENCE, change=test)
        cases = ((require_roll_forward_env, rewrite_sentence(up, "`app` runs", ROLLBACK_LINK, change=env), "the roll forward", ()),
                 (require_s7_skip_object, step_skip, "the running release step needs", (s7,)),
                 (require_s7_skip_object, up, f"the lead of {S7_HEADING!r} needs", (lead_skip,)),
                 (require_probe_bound_to_upgrade, rewrite_sentence(up, "probe prints", change=probe), "the block", ()))
        for check, text, message, extra in cases:
            with self.subTest(message=message):
                self.assertFails(check, text, message, *extra)

    def test_negative_case_key_check_before_the_referral_to_the_older_tag_in_the_s7_chain_fails(self):
        text = rewrite_sentence(self.s7(), "with the directory", OLDER_TAG, change=replacing(
            "(ADR-0229 (a))", "after the check of the PLC credential key (ADR-0229 (a))"))
        self.assertFails(require_s7_chain_paragraph, text, "needs the one key check sentence")


if __name__ == "__main__":
    unittest.main()
