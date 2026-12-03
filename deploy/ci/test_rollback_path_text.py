"""Check the path of a rollback in the runbook without Docker (ADR-0238 (f)).

ROLLBACK_ADR and COUNT_RELEASES stay fixed. The next release changes no constant of this file.
The checks read the section "Rollback" before its first subsection, the leads of "Roll back on the newer schema"
and "Roll back with the _premigrate set", the subsection "Start steps of both rollbacks", and the lead of
"Start app after a rollback" of `docs/ops/runbook.md`.
Every negative case puts one old text back into the real section and keeps the other texts.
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
holds = path_text.holds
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
NO_COUNT = re.compile(r"\bneeds no count\b", re.IGNORECASE)
COUNT_RULE = re.compile(r"\bneeds 0 for each of its counts\b", re.IGNORECASE)
BOTH_ROLLBACKS = "both rollbacks"
SCHEMA_STAYS_NEWER = "the schema stays newer"
KEEP_NEW_TAG = "keep the new tag in `.env`"
KEEP_NEW_TAG_SENTENCE = "Keep the new tag in `.env`."
SET_VERB = re.compile(r"\b(?:set|write|put)\b", re.IGNORECASE)
START_APP_SENTENCE = ("after a rollback on the newer schema", "`.env` keeps the new tag")

OLD_EVERY_OTHER_CASE = "Use it in every other case."
OLD_EXPAND_ONLY = "Use this path only when the migration follows the expand pattern."
OLD_NOT_EXPAND = "Use this path when the migration does not follow the expand pattern."
OLD_EVERY_COUNT = "Do these steps when every count of your rollback is 0."
OLD_BOTH_ROLLBACKS = "They apply to both rollbacks:"
OLD_SCHEMA_STAYS_NEWER = "The schema stays newer."
OLD_SET_PREVIOUS_TAG = "Set the previous tag in `.env`."
OLD_START_APP = "After a rollback with the expand pattern, `.env` keeps the new tag."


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
    if EVERY_OTHER_CASE in restore.lower():
        fail(f"the path selector bullet of {PREMIGRATE_HEADING!r} holds {EVERY_OTHER_CASE!r}: {restore!r}")


def require_newer_schema_lead(section):
    """The lead of the newer schema section permits a release without a migration."""
    permit_sentences(section_lead(section), f"the text before the first step of {NEWER_HEADING!r}")


def require_premigrate_lead(section):
    """The lead of the restore section names a migration that does not follow the expand pattern."""
    lead = section_lead(section)
    if not any(NO_EXPAND.search(line) for line in sentences(lead)):
        fail(f"the text of {PREMIGRATE_HEADING!r} before its first step lacks a sentence with "
             f"'a migration that does not follow the expand pattern': {lead!r}")


def require_start_steps_lead(section):
    """The first sentence names a rollback without a count. One sentence limits the counts to two rollbacks."""
    lead = section_lead(section)
    where = f"the text of {START_STEPS_HEADING!r} before its first step"
    if not any(NO_COUNT.search(line) and ROLLBACK_ADR in line for line in sentences(lead)):
        fail(f"{where} lacks a sentence with 'needs no count' and {ROLLBACK_ADR!r}: {lead!r}")
    rules = [line for line in sentences(lead) if COUNT_RULE.search(line)]
    if not rules:
        fail(f"{where} lacks the count rule 'needs 0 for each of its counts': {lead!r}")
    for line in rules:
        if sorted(RELEASE_LITERAL.findall(line)) != sorted(COUNT_RELEASES):
            fail(f"{where} has a count rule that does not name only the rollbacks {COUNT_RELEASES!r}: {line!r}")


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
    if KEEP_NEW_TAG not in body:
        fail(f"{where} lacks {KEEP_NEW_TAG_SENTENCE!r}: {body!r}")


def require_start_app_lead(section):
    """The lead of the section names a rollback on the newer schema and the new tag in `.env`."""
    lead = section_lead(section)
    if not any(all(part in line.lower() for part in START_APP_SENTENCE) for line in sentences(lead)):
        fail(f"the text of {START_APP_HEADING!r} lacks a sentence with {START_APP_SENTENCE[0]!r} "
             f"and {START_APP_SENTENCE[1]!r}: {lead!r}")


class RollbackPathRunbookTests(unittest.TestCase):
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

    def test_start_app_names_a_rollback_on_the_newer_schema(self):
        require_start_app_lead(self.start_app())

    def edit_bullet(self, link, *needles, change):
        intro = self.intro()
        bullet = path_bullet(intro, link)
        return replace_once(intro, bullet, rewrite_sentence(bullet, *needles, change=change))

    def test_negative_case_1_restore_bullet_with_every_other_case_fails(self):
        text = self.edit_bullet(RESTORE_LINK, NO_EXPAND, change=lambda _: OLD_EVERY_OTHER_CASE)
        with self.assertRaisesRegex(AssertionError, re.escape(f"holds {EVERY_OTHER_CASE!r}")):
            require_path_selector(text)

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

    def test_negative_case_4_restore_lead_without_a_migration_that_breaks_the_pattern_fails(self):
        text = rewrite_sentence(self.premigrate(), NO_EXPAND, change=lambda _: OLD_NOT_EXPAND)
        with self.assertRaisesRegex(AssertionError, "lacks a sentence with 'a migration that does not follow"):
            require_premigrate_lead(text)

    def test_negative_case_5_start_steps_with_every_count_rule_fail(self):
        text = rewrite_sentence(self.start_steps(), NO_COUNT, change=lambda _: OLD_EVERY_COUNT)
        with self.assertRaisesRegex(AssertionError, "lacks a sentence with 'needs no count'"):
            require_start_steps_lead(text)

    def test_negative_case_5_start_steps_with_a_wrong_count_rule_fail(self):
        steps = self.start_steps()
        cases = (("no count rule", drop, "lacks the count rule"),
                 ("only one release", replacing(COUNT_RELEASES[1], COUNT_RELEASES[0]), "does not name only"),
                 ("another release", replacing(COUNT_RELEASES[1], "0.10.0"), "does not name only"),
                 ("one more release", lambda line: line.replace("counts", "counts of 0.10.0"), "does not name only"))
        for name, change, expected in cases:
            with self.subTest(case=name):
                text = rewrite_sentence(steps, COUNT_RULE, change=change)
                with self.assertRaisesRegex(AssertionError, expected):
                    require_start_steps_lead(text)

    def test_negative_case_6_start_steps_for_both_rollbacks_fail(self):
        text = rewrite_sentence(self.start_steps(), "they apply to", change=lambda _: OLD_BOTH_ROLLBACKS)
        with self.assertRaisesRegex(AssertionError, re.escape(f"holds {BOTH_ROLLBACKS!r}")):
            require_start_steps_body(text)

    def test_negative_case_7_start_steps_with_the_schema_stays_newer_fail(self):
        text = rewrite_sentence(self.start_steps(), "the database keeps the schema", change=lambda _: OLD_SCHEMA_STAYS_NEWER)
        with self.assertRaisesRegex(AssertionError, re.escape(f"holds {SCHEMA_STAYS_NEWER!r}")):
            require_start_steps_body(text)

    def test_negative_case_8_start_steps_that_set_the_previous_tag_fail(self):
        text = rewrite_sentence(self.start_steps(), KEEP_NEW_TAG, change=lambda _: OLD_SET_PREVIOUS_TAG)
        with self.assertRaisesRegex(AssertionError, "sets the previous tag in `.env`"):
            require_start_steps_body(text)

    def test_negative_case_8_start_steps_without_keeping_the_new_tag_fail(self):
        text = rewrite_sentence(self.start_steps(), KEEP_NEW_TAG, change=drop)
        with self.assertRaisesRegex(AssertionError, re.escape(f"lacks {KEEP_NEW_TAG_SENTENCE!r}")):
            require_start_steps_body(text)

    def test_negative_case_9_start_app_with_the_expand_pattern_fails(self):
        text = rewrite_sentence(self.start_app(), *START_APP_SENTENCE, change=lambda _: OLD_START_APP)
        with self.assertRaisesRegex(AssertionError, "lacks a sentence with 'after a rollback on the newer schema'"):
            require_start_app_lead(text)


if __name__ == "__main__":
    unittest.main()
