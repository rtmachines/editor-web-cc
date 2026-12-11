"""Check the path of a rollback in the runbook without Docker (ADR-0238 (f)).

ROLLBACK_ADR, COUNT_RELEASES, and START_COMMAND stay fixed.
START_STEPS_LEAD and WITHOUT_MIGRATION_TEXT follow ADR-0246 (f), (h).
The checks read the section "Rollback" before its first subsection, the leads of "Roll back on the newer schema"
and "Roll back with the _premigrate set", the subsection "Start steps of both rollbacks", and the lead of
"Start app after a rollback" of `docs/ops/runbook.md`.
The check of the failed upgrade reads part 4 of step 12 of "Upgrade" (CO-08, design D8.3).
Every negative case puts one old text back into the real section and keeps the other texts.
A case adds or changes a text that the real runbook must hold. A positive check asserts that text, so no case fails at its setup.
The module imports only helpers of test_upgrade_path_text.py and no test class.
"""

import importlib.util
import pathlib
import re
import unittest


TEXT_SPEC = importlib.util.spec_from_file_location(
    "test_upgrade_path_text", pathlib.Path(__file__).with_name("test_upgrade_path_text.py"))
if TEXT_SPEC is None or TEXT_SPEC.loader is None:
    raise ImportError("cannot load test_upgrade_path_text.py")
path_text = importlib.util.module_from_spec(TEXT_SPEC)
TEXT_SPEC.loader.exec_module(path_text)

NEGATION = path_text.NEGATION
PREMIGRATE_HEADING = path_text.PREMIGRATE_HEADING
RESTORE_LINK = path_text.RESTORE_LINK
ROLLBACK_LINK = path_text.ROLLBACK_LINK
drop = path_text.drop
fail = path_text.fail
read_section = path_text.read_section
replace_once = path_text.replace_once
replacing = path_text.replacing
rewrite_sentence = path_text.rewrite_sentence
section_lead = path_text.section_lead
sentences = path_text.sentences
squash = path_text.squash

ROLLBACK_ADR = "ADR-0238 (f)"
COUNT_RELEASES = ("0.9.0", "0.8.0")

ROLLBACK_SECTION = "Rollback"
NEWER_HEADING = "Roll back on the newer schema"
START_STEPS_HEADING = "Start steps of both rollbacks"
START_APP_HEADING = "Start app after a rollback"
SUBSECTION_START = re.compile(r"^####+ ", re.MULTILINE)
RELEASE_LITERAL = re.compile(r"\b\d+\.\d+\.\d+\b")

NO_MIGRATION = re.compile(r"\brelease adds no migration\b", re.IGNORECASE)
NO_EXPAND = re.compile(r"\ba migration that does not follow the expand pattern\b", re.IGNORECASE)
EVERY_OTHER_CASE = "every other case"
OTHER_CASE = re.compile(r"\b(?:every|each) other case\b", re.IGNORECASE)
WITHOUT_MIGRATION_TEXT = re.compile(r"\b(?:no migration|without a migration|0\.10\.1|0\.10\.2|0\.10\.3)\b", re.IGNORECASE)
NO_COUNT = re.compile(r"\bneeds no count\b", re.IGNORECASE)
COUNT_RULE = re.compile(r"\bneeds 0 for each of its counts\b", re.IGNORECASE)
COUNT_DIRECTION = re.compile(r"\brollback to 0\.9\.0 or to 0\.8\.0\b", re.IGNORECASE)
START_STEPS_LEAD = (
    "Do these steps when your rollback needs no count, as the rollback from 0.10.3 to 0.10.2 does "
    "(ADR-0238 (f), ADR-0246 (f)).",
    "A rollback to 0.9.0 or to 0.8.0 also uses these steps, but it first needs 0 for each of its counts.",
    "These steps apply to each rollback on the newer schema:",
)
BOTH_ROLLBACKS = "both rollbacks"
SCHEMA_STAYS_NEWER = "the schema stays newer"
KEEP_NEW_TAG = "keep the new tag in `.env`"
KEEP_NEW_TAG_SENTENCE = "Keep the new tag in `.env`."
KEEP_SCHEMA_SENTENCE = "The database keeps the schema of the new release."
FOUR_COMMANDS_SENTENCE = "Run the four commands of the upgrade with the tag of `.env`."
START_COMMAND = "RECIPE_VERSION=<previous tag> docker compose up -d --no-deps app"
BASH_BLOCK = re.compile(r"^```bash\n(.*?)\n```$", re.MULTILINE | re.DOTALL)
SET_VERB = re.compile(r"\b(?:set|write|put)\b", re.IGNORECASE)
START_APP_SENTENCE = ("after a rollback on the newer schema", "`.env` keeps the new tag")

OLD_EVERY_OTHER_CASE = "Use it in every other case."
OLD_EXPAND_ONLY = "Use this path only when the migration follows the expand pattern."
OLD_NOT_EXPAND = "Use this path when the migration does not follow the expand pattern."
OLD_EVERY_COUNT = "Do these steps when every count of your rollback is 0."
OLD_BOTH_ROLLBACKS = "They apply to both rollbacks:"
OLD_SCHEMA_STAYS_NEWER = "The schema stays newer."
OLD_SET_PREVIOUS_TAG = "Set the previous tag in `.env`."
OLD_APPLY_ONLY = "They apply only to a rollback to 0.9.0:"
OLD_EACH_OTHER_CASE = "Use it in each other case."
OLD_RESTORE_NO_MIGRATION = "Use it also when the release has no migration."
OLD_RESTORE_0_10_1 = "Use this restore for 0.10.1 as well."
OLD_NEWER_NEVER_0_10_1 = "Never use it for a rollback from 0.10.1 to 0.10.0."
OLD_RESTORE_ALL_RELEASES = "Use this restore for all releases."
RESTORE_NO_EXPAND = "does not follow the expand pattern"
RESTORE_EXPAND = "follows the expand pattern"
RESTORE_COUNT = "is not 0"
RESTORE_FIXED_MESSAGE = "does not equal its two conditions"
RESTORE_LINK_TEXT = f"[{PREMIGRATE_HEADING}]({RESTORE_LINK})"
NEWER_LINK_TEXT = f"[{NEWER_HEADING}]({ROLLBACK_LINK})"
RESTORE_SENTENCES = (
    f"- {RESTORE_LINK_TEXT} restores the `_premigrate` dump into a new volume.",
    f"Use it when the release has a migration that {RESTORE_NO_EXPAND}.",
    f"Use it also when a count of {NEWER_LINK_TEXT} {RESTORE_COUNT} (ADR-0229 (j)).",
)
OLD_START_APP = "After a rollback with the expand pattern, `.env` keeps the new tag."

UPGRADE_HEADING = "Upgrade"
FAILED_UPGRADE_STEP = "12. If `backup-premigrate` or `migrate` fails, stop."
PART_4 = re.compile(r"^[ \t]+4\. (.*)\Z", re.MULTILINE | re.DOTALL)
PART_4_PARAGRAPHS = (
    "Skip this part after a failed `backup-premigrate`. "
    'Then the case "Step 8 or 9 fails" of the text block "Recovery after a failure between two steps" applies.',
    "After a failed `migrate` of a release without a migration, skip the restore of this part. "
    "No migration changes the schema, and the running `app` keeps serving (ADR-0238 (f)). "
    "Find the cause of the failure in the output of `migrate`.",
    "Then prepare the shell of `root` with the command before step 1 (ADR-0242 (a)). Continue only after `loaded`. "
    "In that shell, do the index steps of step 11, because `migrate` can drop an INVALID index before it fails (ADR-0233, ADR-0242 (f)). "
    "Then start the upgrade again at step 1.",
    "After a failed `migrate` of a release with a migration, a `_premigrate` restore uses "
    f"{RESTORE_LINK_TEXT}. "
    "`<stamp>` there is the `_premigrate` set that step 8 of this upgrade wrote. "
    '`<new tag>` there is the tag that step 1 of "Upgrade" noted.',
)
PART_4_BREAK = "\n\n       "
STEP_11_PREFIX = "- Step 11 fails:"
STEP_11_CASE = (
    "- Step 11 fails: after exit code 0 of `migrate`, an error of an index step is not a failure of `migrate`. "
    "Then do sub-step 5 of the index steps and do not follow step 12 (ADR-0242 (f)). "
    "After a failed `migrate`, follow step 12. The guard function stays old. "
    "A release without a migration needs no restore (part 4 of step 12, ADR-0238 (f)). "
    f"For a release with a migration, choose a forward fix or a restore with {RESTORE_LINK_TEXT} (ADR-0083)."
)
FAILED_MIGRATE_PARAGRAPH = (
    "After a failed `backup-premigrate` or `migrate`, use step 12 of [Upgrade](#upgrade). "
    f"Step 12 names the rollback that applies, if any ({ROLLBACK_ADR})."
)
TWO_ACTIONS_LINE = (
    "Choose one of two actions (ADR-0083). The first is a forward fix. "
    f"The second is a restore of the `_premigrate` dump with {RESTORE_LINK_TEXT}."
)
PREMIGRATE_LEAD_THIRD = "Use it also for a `_premigrate` restore after a failed upgrade of a release with a migration."


def rollback_intro(section):
    """Return the text of the section 'Rollback' before its first subsection."""
    found = SUBSECTION_START.search(section)
    return section[:found.start()] if found else section


def path_bullet(intro, link):
    """Return the raw bullet of the path selector that starts with the link."""
    start = re.compile(rf"^- \[[^\]]+\]\({re.escape(link)}\)")
    lines = intro.splitlines()
    first = [index for index, line in enumerate(lines) if start.match(line)]
    if len(first) != 1:
        fail(f"the path selector needs one bullet that starts with the link {link!r}, found {len(first)}")
    bullet = [lines[first[0]]]
    for line in lines[first[0] + 1:]:
        if not line.strip() or not line[0].isspace():
            break
        bullet.append(line)
    return "\n".join(bullet)


def reject_without_migration(text, where):
    """Reject sentences that name a release without a migration, including 0.10.1, 0.10.2, and 0.10.3."""
    for line in sentences(text):
        if WITHOUT_MIGRATION_TEXT.search(line):
            fail(f"{where} has a sentence that names a release without a migration or 0.10.1 or 0.10.2 or 0.10.3: {line!r}")


def permit_sentences(text, where):
    """Return the sentences that permit a release without a migration and cite the ADR. Fail when none exists."""
    found = [line for line in sentences(text) if NO_MIGRATION.search(line) and ROLLBACK_ADR in line]
    if not found:
        fail(f"{where} lacks a sentence for a release that adds no migration with {ROLLBACK_ADR!r}: {squash(text)!r}")
    for line in found:
        if NEGATION.search(line):
            fail(f"{where} has a negated sentence for a release that adds no migration: {line!r}")
    return found


def require_path_selector(intro):
    """The bullet of the newer schema permits a release without a migration. The bullet of the restore has no 'every other case'."""
    permit_sentences(path_bullet(intro, ROLLBACK_LINK), f"the path selector bullet of {NEWER_HEADING!r}")
    restore = squash(path_bullet(intro, RESTORE_LINK))
    if OTHER_CASE.search(restore):
        fail(f"the path selector bullet of {PREMIGRATE_HEADING!r} holds {EVERY_OTHER_CASE!r}: {restore!r}")
    reject_without_migration(restore, f"the path selector bullet of {PREMIGRATE_HEADING!r}")
    require_restore_conditions(intro)


def require_restore_conditions(intro):
    """The bullet of the restore holds its link sentence and its two conditions, and no other sentence."""
    restore = path_bullet(intro, RESTORE_LINK)
    if tuple(sentences(restore)) != RESTORE_SENTENCES:
        fail(f"the path selector bullet of {PREMIGRATE_HEADING!r} does not equal its two conditions {RESTORE_SENTENCES!r}: "
             f"{sentences(restore)!r}")


def require_newer_schema_lead(section):
    """The lead of the newer schema section permits a release without a migration."""
    lead = section_lead(section)
    where = f"the text before the first step of {NEWER_HEADING!r}"
    permit_sentences(lead, where)
    for line in sentences(lead):
        if NEGATION.search(line) and WITHOUT_MIGRATION_TEXT.search(line):
            fail(f"{where} has a negated sentence that names a release without a migration or 0.10.1 or 0.10.2 or 0.10.3: {line!r}")


def require_premigrate_lead(section):
    """The lead of the restore section names a migration that does not follow the expand pattern."""
    lead = section_lead(section)
    if not any(NO_EXPAND.search(line) for line in sentences(lead)):
        fail(f"the text of {PREMIGRATE_HEADING!r} before its first step lacks a sentence with "
             f"'a migration that does not follow the expand pattern': {lead!r}")
    reject_without_migration(lead, f"the text of {PREMIGRATE_HEADING!r} before its first step")


def require_start_steps_lead(section):
    """The lead names a rollback without a count, limits the counts to two rollbacks, and equals the three sentences."""
    lead = section_lead(section)
    where = f"the text of {START_STEPS_HEADING!r} before its first step"
    no_count = [line for line in sentences(lead) if NO_COUNT.search(line) and ROLLBACK_ADR in line]
    if not no_count:
        fail(f"{where} lacks a sentence with 'needs no count' and {ROLLBACK_ADR!r}: {lead!r}")
    for line in no_count:
        if NEGATION.search(line):
            fail(f"{where} has a negated sentence with 'needs no count': {line!r}")
    rules = [line for line in sentences(lead) if COUNT_RULE.search(line)]
    if not rules:
        fail(f"{where} lacks the count rule 'needs 0 for each of its counts': {lead!r}")
    for line in rules:
        if sorted(RELEASE_LITERAL.findall(line)) != sorted(COUNT_RELEASES):
            fail(f"{where} has a count rule that does not name only the rollbacks {COUNT_RELEASES!r}: {line!r}")
        if not COUNT_DIRECTION.search(line) or NEGATION.search(line):
            fail(f"{where} has a count rule without 'rollback to 0.9.0 or to 0.8.0' or with a negation: {line!r}")
    if tuple(sentences(lead)) != START_STEPS_LEAD:
        fail(f"{where} does not equal the three sentences of design D8.3 {START_STEPS_LEAD!r}: {sentences(lead)!r}")


def require_start_steps_body(section):
    """The subsection keeps the new tag in `.env`. It holds no old rule on the schema or on both rollbacks."""
    body = squash("\n".join(section.splitlines()[1:])).lower()
    where = f"the subsection {START_STEPS_HEADING!r}"
    for old in (BOTH_ROLLBACKS, SCHEMA_STAYS_NEWER):
        if old in body:
            fail(f"{where} holds {old!r} outside its heading: {body!r}")
    for line in sentences(section):
        if SET_VERB.search(line) and "previous tag" in line.lower() and "`.env`" in line:
            fail(f"{where} has a sentence that sets the previous tag in `.env`: {line!r}")
        if KEEP_NEW_TAG in line.lower() and NEGATION.search(line):
            fail(f"{where} has a negated sentence that keeps the new tag in `.env`: {line!r}")
    for required in (KEEP_NEW_TAG_SENTENCE, KEEP_SCHEMA_SENTENCE, FOUR_COMMANDS_SENTENCE):
        if required not in sentences(section):
            fail(f"{where} lacks the sentence {required!r}: {body!r}")


def require_start_command(section):
    """The subsection holds one bash block with the start command of the previous `app` and no other service."""
    blocks = BASH_BLOCK.findall(section)
    if blocks != [START_COMMAND]:
        fail(f"the subsection {START_STEPS_HEADING!r} needs one bash block with exactly {START_COMMAND!r}, found {blocks!r}")


def require_start_app_lead(section):
    """The lead of the section names a rollback on the newer schema and the new tag in `.env`."""
    lead = section_lead(section)
    if not any(all(part in line.lower() for part in START_APP_SENTENCE) for line in sentences(lead)):
        fail(f"the text of {START_APP_HEADING!r} lacks a sentence with {START_APP_SENTENCE[0]!r} "
             f"and {START_APP_SENTENCE[1]!r}: {lead!r}")


def failed_upgrade_part_4(upgrade):
    """Return the paragraphs of part 4 of step 12 of 'Upgrade'. Fail unless one step and one part 4 exist."""
    steps = [step for step in path_text.runbook_numbered_steps(upgrade) if step.startswith(FAILED_UPGRADE_STEP)]
    if len(steps) != 1:
        fail(f"{UPGRADE_HEADING!r} needs one step that starts with {FAILED_UPGRADE_STEP!r}, found {len(steps)}")
    part = PART_4.search(steps[0])
    if part is None:
        fail(f"step 12 of {UPGRADE_HEADING!r} has no part 4: {squash(steps[0])!r}")
        raise AssertionError(f"step 12 of {UPGRADE_HEADING!r} has no part 4")
    return tuple(squash(paragraph) for paragraph in re.split(r"\n[ \t]*\n", part.group(1).strip()))


def require_failed_migrate_hint(upgrade):
    """Part 4 of step 12 equals the four paragraphs of design D4b, in this order."""
    paragraphs = failed_upgrade_part_4(upgrade)
    if paragraphs != PART_4_PARAGRAPHS:
        fail(f"part 4 of step 12 does not equal the four paragraphs of design D4b: {paragraphs!r}")


TAB_WIDTH = 4


def indent_columns(line):
    """Return the indent of a line in columns. A tab counts up to the next multiple of four (R5C-09)."""
    columns = 0
    for char in line:
        if char == " ":
            columns += 1
        elif char == "\t":
            columns += TAB_WIDTH - columns % TAB_WIDTH
        else:
            break
    return columns


def list_items_with_prefix(text, prefix):
    """Return each whole list item that starts with prefix, with its continuation lines, as one string.

    A continuation line is any line after the item start that does not start a new bullet or heading at column 0.
    An indented nested bullet continues the item. A blank line ends the item unless an indented line follows it.
    The indent counts in columns, so a tab child continues the item too.
    """
    lines = text.splitlines()
    items = []
    for start, line in enumerate(lines):
        if not line.startswith(prefix):
            continue
        item = [line]
        for index in range(start + 1, len(lines)):
            current = lines[index]
            if current.startswith(("- ", "#")):
                break
            if not current.strip():
                following = lines[index + 1] if index + 1 < len(lines) else ""
                if indent_columns(following) == 0:
                    break
            item.append(current)
        items.append(squash(" ".join(item)))
    return items


def require_step_11_case(upgrade):
    """The whole list item 'Step 11 fails' equals its text of design D9.3 and exists once."""
    cases = list_items_with_prefix(upgrade, STEP_11_PREFIX)
    if cases != [STEP_11_CASE]:
        fail(f"the case 'Step 11 fails' does not equal its text of design D9.3 {STEP_11_CASE!r}: {cases!r}")


def require_failed_migrate_paragraph(intro):
    """The paragraph after the list of the two paths equals its text of design D12.5 and exists once."""
    lines = intro.splitlines()
    last = max((index for index, line in enumerate(lines) if line.startswith("- ") or line.startswith("  ")), default=-1)
    paragraphs = [squash(block) for block in re.split(r"\n[ \t]*\n", "\n".join(lines[last + 1:]).strip())]
    if not paragraphs or paragraphs[0] != FAILED_MIGRATE_PARAGRAPH:
        fail(f"the paragraph after the list of the two paths does not equal its text of design D12.5 "
             f"{FAILED_MIGRATE_PARAGRAPH!r}: {paragraphs[:1]!r}")
    if paragraphs.count(FAILED_MIGRATE_PARAGRAPH) != 1:
        fail(f"the paragraph of design D12.5 must exist once: {paragraphs!r}")


def require_two_actions_line(upgrade):
    """The line on the two actions after a failed migration equals its text of design D11.6 and exists once."""
    found = [squash(line) for line in upgrade.splitlines() if line.startswith("Choose one of two actions")]
    if found != [TWO_ACTIONS_LINE]:
        fail(f"the line on the two actions does not equal its text of design D11.6 {TWO_ACTIONS_LINE!r}: {found!r}")


def require_premigrate_lead_third_sentence(section):
    """The third sentence of the lead of the restore section equals its text of design D9.3."""
    lead = sentences(section_lead(section))
    if lead[2:3] != [PREMIGRATE_LEAD_THIRD]:
        fail(f"the third sentence of the lead of {PREMIGRATE_HEADING!r} does not equal its text of design D9.3 "
             f"{PREMIGRATE_LEAD_THIRD!r}: {lead[2:3]!r}")


class RollbackPathRunbookTests(unittest.TestCase):
    def upgrade(self):
        return read_section(UPGRADE_HEADING, 3)

    def intro(self):
        return rollback_intro(read_section(ROLLBACK_SECTION, 3))

    def newer(self):
        return read_section(NEWER_HEADING, 4)

    def premigrate(self):
        return read_section(PREMIGRATE_HEADING, 4)

    def start_steps(self):
        return read_section(START_STEPS_HEADING, 5)

    def start_app(self):
        return read_section(START_APP_HEADING, 4)

    def test_path_selector_permits_a_release_without_a_migration(self):
        require_path_selector(self.intro())

    def test_section_leads_name_the_release_without_a_migration_and_the_restore_case(self):
        require_newer_schema_lead(self.newer())
        require_premigrate_lead(self.premigrate())

    def test_start_steps_need_no_count_for_a_release_without_a_migration(self):
        require_start_steps_lead(self.start_steps())
        require_start_steps_body(self.start_steps())
        require_start_command(self.start_steps())

    def test_start_app_names_a_rollback_on_the_newer_schema(self):
        require_start_app_lead(self.start_app())

    def edit_bullet(self, link, *needles, change):
        intro = self.intro()
        bullet = path_bullet(intro, link)
        return replace_once(intro, bullet, rewrite_sentence(bullet, *needles, change=change))

    def append_to_bullet(self, link, sentence):
        intro = self.intro()
        bullet = path_bullet(intro, link)
        return replace_once(intro, bullet, f"{bullet} {sentence}")

    def test_negative_case_1_restore_bullet_with_every_other_case_fails(self):
        for old in (OLD_EVERY_OTHER_CASE, OLD_EACH_OTHER_CASE):
            with self.subTest(old=old):
                text = self.append_to_bullet(RESTORE_LINK, old)
                with self.assertRaisesRegex(AssertionError, re.escape(f"holds {EVERY_OTHER_CASE!r}")):
                    require_path_selector(text)

    def test_negative_case_1_restore_bullet_for_a_release_without_a_migration_fails(self):
        for old in (OLD_RESTORE_NO_MIGRATION, OLD_RESTORE_0_10_1):
            with self.subTest(old=old):
                text = self.append_to_bullet(RESTORE_LINK, old)
                with self.assertRaisesRegex(AssertionError, "names a release without a migration or 0.10.1"):
                    require_path_selector(text)

    def test_negative_case_1_restore_bullet_with_an_added_sentence_fails(self):
        text = self.append_to_bullet(RESTORE_LINK, OLD_RESTORE_ALL_RELEASES)
        with self.assertRaisesRegex(AssertionError, RESTORE_FIXED_MESSAGE):
            require_path_selector(text)

    def test_negative_case_1_restore_bullet_with_a_changed_condition_fails(self):
        for old, new in ((RESTORE_NO_EXPAND, RESTORE_EXPAND), (RESTORE_COUNT, "is 0")):
            with self.subTest(old=old):
                intro = self.intro()
                bullet = path_bullet(intro, RESTORE_LINK)
                with self.assertRaisesRegex(AssertionError, RESTORE_FIXED_MESSAGE):
                    require_path_selector(replace_once(intro, bullet, replace_once(bullet, old, new)))

    def test_negative_case_2_newer_bullet_without_the_release_without_a_migration_fails(self):
        text = self.edit_bullet(ROLLBACK_LINK, NO_MIGRATION, change=drop)
        with self.assertRaisesRegex(AssertionError, "lacks a sentence for a release that adds no migration"):
            require_path_selector(text)

    def test_negative_case_2_newer_bullet_without_the_adr_or_with_a_negation_fails(self):
        cases = (("no ADR", replacing(ROLLBACK_ADR, "this ADR"), "lacks a sentence for a release"),
                 ("negated", lambda sentence: "Never " + sentence[:1].lower() + sentence[1:], "negated sentence"))
        for name, change, expected in cases:
            with self.subTest(case=name):
                text = self.edit_bullet(ROLLBACK_LINK, NO_MIGRATION, change=change)
                with self.assertRaisesRegex(AssertionError, expected):
                    require_path_selector(text)

    def test_negative_case_2_path_selector_without_a_bullet_fails(self):
        for link in (ROLLBACK_LINK, RESTORE_LINK):
            with self.subTest(link=link):
                bullet = path_bullet(self.intro(), link)
                with self.assertRaisesRegex(AssertionError, re.escape(f"link {link!r}, found 0")):
                    require_path_selector(replace_once(self.intro(), bullet, ""))

    def test_negative_case_3_newer_lead_with_the_expand_pattern_only_fails(self):
        text = rewrite_sentence(self.newer(), NO_MIGRATION, ROLLBACK_ADR, change=lambda _: OLD_EXPAND_ONLY)
        with self.assertRaisesRegex(AssertionError, "lacks a sentence for a release that adds no migration"):
            require_newer_schema_lead(text)

    def test_negative_case_3_newer_lead_with_a_negated_sentence_on_0_10_1_fails(self):
        text = rewrite_sentence(self.newer(), NO_MIGRATION, ROLLBACK_ADR, change=lambda line: f"{line} {OLD_NEWER_NEVER_0_10_1}")
        with self.assertRaisesRegex(AssertionError, "negated sentence that names a release without a migration or 0.10.1"):
            require_newer_schema_lead(text)

    def test_negative_case_4_restore_lead_without_a_migration_that_breaks_the_pattern_fails(self):
        text = rewrite_sentence(self.premigrate(), NO_EXPAND, change=lambda _: OLD_NOT_EXPAND)
        with self.assertRaisesRegex(AssertionError, "lacks a sentence with 'a migration that does not follow"):
            require_premigrate_lead(text)

    def test_negative_case_4_restore_lead_for_a_release_without_a_migration_fails(self):
        for old in (OLD_RESTORE_NO_MIGRATION, OLD_RESTORE_0_10_1):
            with self.subTest(old=old):
                text = rewrite_sentence(self.premigrate(), NO_EXPAND, change=lambda line: f"{line} {old}")
                with self.assertRaisesRegex(AssertionError, "names a release without a migration or 0.10.1"):
                    require_premigrate_lead(text)

    def test_negative_case_5_start_steps_with_every_count_rule_fail(self):
        text = rewrite_sentence(self.start_steps(), NO_COUNT, change=lambda _: OLD_EVERY_COUNT)
        with self.assertRaisesRegex(AssertionError, "lacks a sentence with 'needs no count'"):
            require_start_steps_lead(text)

    def test_negative_case_5_start_steps_with_a_negated_no_count_sentence_fail(self):
        text = rewrite_sentence(self.start_steps(), NO_COUNT, change=replacing("Do these steps", "Do not do these steps"))
        with self.assertRaisesRegex(AssertionError, "negated sentence with 'needs no count'"):
            require_start_steps_lead(text)

    def test_negative_case_5_start_steps_with_a_wrong_count_rule_fail(self):
        steps = self.start_steps()
        reversed_pair = replacing("to 0.9.0 or to 0.8.0", "from 0.9.0 or from 0.8.0")
        cases = (("no count rule", drop, "lacks the count rule"),
                 ("only one release", replacing(COUNT_RELEASES[1], COUNT_RELEASES[0]), "does not name only"),
                 ("another release", replacing(COUNT_RELEASES[1], "0.10.0"), "does not name only"),
                 ("one more release", lambda line: line.replace("counts", "counts of 0.10.0"), "does not name only"),
                 ("reversed pair", reversed_pair, "without 'rollback to 0.9.0 or to 0.8.0'"),
                 ("negated rule", replacing("needs 0", "never needs 0"), "or with a negation"))
        for name, change, expected in cases:
            with self.subTest(case=name):
                text = rewrite_sentence(steps, COUNT_RULE, change=change)
                with self.assertRaisesRegex(AssertionError, expected):
                    require_start_steps_lead(text)

    def test_negative_case_5_start_steps_with_a_changed_lead_sentence_fail(self):
        steps = self.start_steps()
        equal = "does not equal the three sentences of design D8.3"
        cases = (("old last sentence", ("apply to each rollback",), lambda _: OLD_APPLY_ONLY, equal),
                 ("both rollbacks", ("apply to each rollback",), lambda _: OLD_BOTH_ROLLBACKS, equal),
                 ("no ADR", (NO_COUNT,), replacing(ROLLBACK_ADR, "this ADR"), "lacks a sentence with 'needs no count'"))
        for name, needles, change, expected in cases:
            with self.subTest(case=name):
                text = rewrite_sentence(steps, *needles, change=change)
                with self.assertRaisesRegex(AssertionError, expected):
                    require_start_steps_lead(text)

    def test_negative_case_6_start_steps_for_both_rollbacks_fail(self):
        text = rewrite_sentence(self.start_steps(), "apply to each rollback", change=lambda _: OLD_BOTH_ROLLBACKS)
        with self.assertRaisesRegex(AssertionError, re.escape(f"holds {BOTH_ROLLBACKS!r}")):
            require_start_steps_body(text)

    def test_negative_case_7_start_steps_with_the_schema_stays_newer_fail(self):
        text = replace_once(self.start_steps(), KEEP_SCHEMA_SENTENCE, OLD_SCHEMA_STAYS_NEWER)
        with self.assertRaisesRegex(AssertionError, re.escape(f"holds {SCHEMA_STAYS_NEWER!r}")):
            require_start_steps_body(text)

    def test_negative_case_7_start_steps_without_the_schema_sentence_fail(self):
        text = replace_once(self.start_steps(), KEEP_SCHEMA_SENTENCE, "")
        with self.assertRaisesRegex(AssertionError, re.escape(f"lacks the sentence {KEEP_SCHEMA_SENTENCE!r}")):
            require_start_steps_body(text)

    def test_negative_case_8_start_steps_that_set_the_previous_tag_fail(self):
        text = replace_once(self.start_steps(), KEEP_NEW_TAG_SENTENCE, OLD_SET_PREVIOUS_TAG)
        with self.assertRaisesRegex(AssertionError, "sets the previous tag in `.env`"):
            require_start_steps_body(text)

    def test_negative_case_8_start_steps_without_keeping_the_new_tag_fail(self):
        text = replace_once(self.start_steps(), KEEP_NEW_TAG_SENTENCE, "")
        with self.assertRaisesRegex(AssertionError, re.escape(f"lacks the sentence {KEEP_NEW_TAG_SENTENCE!r}")):
            require_start_steps_body(text)

    def test_negative_case_8_start_steps_that_do_not_keep_the_new_tag_fail(self):
        text = replace_once(self.start_steps(), KEEP_NEW_TAG_SENTENCE, "Do not keep the new tag in `.env`.")
        with self.assertRaisesRegex(AssertionError, "negated sentence that keeps the new tag"):
            require_start_steps_body(text)

    def test_negative_case_8_start_steps_without_the_tag_of_env_for_the_four_commands_fail(self):
        text = replace_once(self.start_steps(), FOUR_COMMANDS_SENTENCE, "Run the four commands of the upgrade with the previous tag.")
        with self.assertRaisesRegex(AssertionError, re.escape(f"lacks the sentence {FOUR_COMMANDS_SENTENCE!r}")):
            require_start_steps_body(text)

    def test_negative_case_8_start_command_with_another_service_or_tag_fails(self):
        steps = self.start_steps()
        cases = (("backup service", "--no-deps app", "--no-deps app backup"),
                 ("new tag", "<previous tag>", "<new tag>"),
                 ("no service", " --no-deps app", ""))
        for name, old, new in cases:
            with self.subTest(case=name):
                with self.assertRaisesRegex(AssertionError, "needs one bash block with exactly"):
                    require_start_command(replace_once(steps, old, new))

    def test_negative_case_9_start_app_with_the_expand_pattern_fails(self):
        text = rewrite_sentence(self.start_app(), *START_APP_SENTENCE, change=lambda _: OLD_START_APP)
        with self.assertRaisesRegex(AssertionError, "lacks a sentence with 'after a rollback on the newer schema'"):
            require_start_app_lead(text)

    def with_part_4(self, upgrade, paragraphs):
        steps = [step for step in path_text.runbook_numbered_steps(upgrade) if step.startswith(FAILED_UPGRADE_STEP)]
        part = PART_4.search(steps[0])
        if part is None:
            raise AssertionError("the case needs a part 4 in step 12")
        return replace_once(upgrade, part.group(1), PART_4_BREAK.join(paragraphs) + "\n")

    def test_part_4_of_step_12_holds_the_four_paragraphs_of_design_d4b(self):
        require_failed_migrate_hint(self.upgrade())

    def test_step_11_case_equals_its_text_of_design_d9_3(self):
        require_step_11_case(self.upgrade())

    def test_premigrate_lead_third_sentence_equals_its_text_of_design_d9_3(self):
        require_premigrate_lead_third_sentence(self.premigrate())

    def test_negative_case_10_part_4_with_a_changed_text_fails(self):
        first, second, third, fourth = PART_4_PARAGRAPHS
        cases = (
            ("restore after the second paragraph", (first, f"{second} Then restore the `_premigrate` set.", third, fourth)),
            ("each failed migrate in the second", (first, second.replace("After a failed", "After each failed"), third, fourth)),
            ("each failed migrate in the fourth", (first, second, third, fourth.replace("After a failed", "After each failed"))),
            ("also without a migration", (first, second.replace("a release without", "each release, also one without"), third, fourth)),
            ("no ADR", (first, second.replace(" (ADR-0238 (f))", ""), third, fourth)),
            ("other ADR", (first, second.replace("0238", "0234"), third, fourth)),
            ("negated skip", (first, second.replace("skip the restore of this part", "do not skip the restore of this part"), third, fourth)),
            ("not serving", (first, second.replace("keeps serving", "does not keep serving"), third, fourth)),
            ("restore for a release without a migration", (first, second, third, fourth.replace("with a migration", "without a migration"))),
            ("old restore sentence", (first, second, third, "For a `_premigrate` restore after a failed `migrate`, use "
                                      f"{RESTORE_LINK_TEXT}.")),
            ("restore in each case", (first, "After each failed `migrate`, restore the `_premigrate` set with "
                                      f"{RESTORE_LINK_TEXT}.", third, fourth)),
        )
        for name, paragraphs in cases:
            with self.subTest(case=name):
                self.assertNotEqual(paragraphs, PART_4_PARAGRAPHS)
                text = self.with_part_4(self.upgrade(), paragraphs)
                with self.assertRaisesRegex(AssertionError, "does not equal the four paragraphs"):
                    require_failed_migrate_hint(text)

    def test_negative_case_10_part_4_with_a_missing_or_moved_paragraph_fails(self):
        first, second, third, fourth = PART_4_PARAGRAPHS
        cases = (("no second", (first, third, fourth)), ("no fourth", (first, second, third)),
                 ("swapped", (second, first, third, fourth)), ("merged", (f"{first} {second}", third, fourth)),
                 ("one more", (first, second, third, fourth, "Stop.")))
        for name, paragraphs in cases:
            with self.subTest(case=name):
                text = self.with_part_4(self.upgrade(), paragraphs)
                with self.assertRaisesRegex(AssertionError, "does not equal the four paragraphs"):
                    require_failed_migrate_hint(text)

    def test_negative_case_10_two_sentences_in_another_part_of_step_12_fail(self):
        first, second, third, fourth = PART_4_PARAGRAPHS
        text = self.with_part_4(self.upgrade(), (first, third, fourth))
        text = replace_once(text, "1. Set the previous tag in `.env`.", f"1. {second} Set the previous tag in `.env`.")
        with self.assertRaisesRegex(AssertionError, "does not equal the four paragraphs"):
            require_failed_migrate_hint(text)

    def test_negative_case_11_step_11_case_with_a_restore_for_each_case_fails(self):
        upgrade = self.upgrade()
        cases = (
            ("restore offered", "A release without a migration needs no restore", "A release without a migration needs a restore"),
            ("restore in each case", "For a release with a migration, choose a forward fix or a restore with",
             "In each case, restore the `_premigrate` set with"),
            ("old text", "For a release with a migration, choose a forward fix or a restore with",
             "For a `_premigrate` restore, use"),
            ("no ADR", "(part 4 of step 12, ADR-0238 (f))", "(part 4 of step 12)"),
            ("no ADR-0083", f"{RESTORE_LINK_TEXT} (ADR-0083)", RESTORE_LINK_TEXT),
            ("guard new", "The guard function stays old.", "The guard function is new."),
        )
        for name, old, new in cases:
            with self.subTest(case=name):
                with self.assertRaisesRegex(AssertionError, "does not equal its text of design D9.3"):
                    require_step_11_case(replace_once(upgrade, old, new))

    def test_negative_case_11_step_11_case_twice_or_missing_fails(self):
        upgrade = self.upgrade()
        with self.assertRaisesRegex(AssertionError, "does not equal its text of design D9.3"):
            require_step_11_case(replace_once(upgrade, "- Step 11 fails:", "- Step 11 fails: x\n- Step 11 fails:"))
        with self.assertRaisesRegex(AssertionError, "does not equal its text of design D9.3"):
            require_step_11_case(replace_once(upgrade, "- Step 11 fails:", "- Step 11 breaks:"))

    def test_negative_case_11_step_11_continuation_line_fails(self):
        upgrade = self.upgrade()
        text = "Also restore the set if 0.10.1 fails."
        item = next(line for line in upgrade.splitlines() if line.startswith(STEP_11_PREFIX))
        for name, extra in (("indented", f"\n  {text}"), ("lazy", f"\n{text}"), ("after blank", f"\n\n  {text}")):
            with self.subTest(case=name):
                with self.assertRaisesRegex(AssertionError, "does not equal its text of design D9.3"):
                    require_step_11_case(replace_once(upgrade, item, item + extra))

    def test_failed_migrate_paragraph_and_two_actions_line_equal_their_texts(self):
        require_failed_migrate_paragraph(self.intro())
        require_two_actions_line(self.upgrade())

    def test_negative_case_13_failed_migrate_paragraph_with_a_changed_line_fails(self):
        intro = self.intro()
        cases = (("restore", "use step 12 of [Upgrade](#upgrade)", "restore the `_premigrate` set"),
                 ("no ADR", "if any (ADR-0238 (f))", "if any"),
                 ("old text", "Step 12 names the rollback that applies, if any", "and not this section"),
                 ("other link", "(#upgrade)", "(#rollback)"),
                 ("each failure", "After a failed", "After each failed"),
                 ("dropped", FAILED_MIGRATE_PARAGRAPH, ""))
        for name, old, new in cases:
            with self.subTest(case=name):
                with self.assertRaisesRegex(AssertionError, "does not equal its text of design D12.5"):
                    require_failed_migrate_paragraph(replace_once(intro, old, new))

    def test_negative_case_13_failed_migrate_paragraph_twice_fails(self):
        intro = self.intro()
        text = intro.rstrip("\n") + f"\n\n{FAILED_MIGRATE_PARAGRAPH}\n"
        with self.assertRaisesRegex(AssertionError, "must exist once"):
            require_failed_migrate_paragraph(text)

    def test_negative_case_14_two_actions_line_with_a_changed_text_fails(self):
        upgrade = self.upgrade()
        cases = (("restore first", "Choose one of two actions (ADR-0083). The first is a forward fix.",
                  "After a failed `migrate`, restore the `_premigrate` set."),
                 ("no ADR", "two actions (ADR-0083)", "two actions"),
                 ("second dropped", " The second is a restore of the `_premigrate` dump with", " Restore with"),
                 ("twice", TWO_ACTIONS_LINE, f"{TWO_ACTIONS_LINE}\n\n{TWO_ACTIONS_LINE}"))
        for name, old, new in cases:
            with self.subTest(case=name):
                with self.assertRaisesRegex(AssertionError, "does not equal its text of design D11.6"):
                    require_two_actions_line(replace_once(upgrade, old, new))

    def test_negative_case_15_step_11_case_with_a_nested_bullet_fails(self):
        upgrade = self.upgrade()
        item = next(line for line in upgrade.splitlines() if line.startswith(STEP_11_PREFIX))
        for name, extra in (("two spaces", "\n  - After a failed `migrate` of 0.10.1, restore the set."),
                            ("four spaces", "\n    - After a failed `migrate` of 0.10.1, restore the set.")):
            with self.subTest(case=name):
                with self.assertRaisesRegex(AssertionError, "does not equal its text of design D9.3"):
                    require_step_11_case(replace_once(upgrade, item, item + extra))

    def test_negative_case_12_premigrate_lead_with_a_changed_third_sentence_fails(self):
        section = self.premigrate()
        cases = (
            ("no migration", " of a release with a migration", ""),
            ("each failed upgrade", "after a failed upgrade of a release with a migration", "after each failed upgrade"),
            ("each failed migrate", "after a failed upgrade of a release with a migration", "after each failed `migrate`"),
            ("also without a migration", "of a release with a migration", "also of a release without a migration"),
        )
        for name, old, new in cases:
            with self.subTest(case=name):
                with self.assertRaisesRegex(AssertionError, "does not equal its text of design D9.3"):
                    require_premigrate_lead_third_sentence(replace_once(section, old, new))

    def test_negative_case_12_premigrate_lead_without_the_third_sentence_fails(self):
        section = replace_once(self.premigrate(), PREMIGRATE_LEAD_THIRD, "")
        with self.assertRaisesRegex(AssertionError, "does not equal its text of design D9.3"):
            require_premigrate_lead_third_sentence(section)


if __name__ == "__main__":
    unittest.main()
