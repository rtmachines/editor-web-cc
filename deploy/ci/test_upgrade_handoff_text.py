"""Check the upgrade handoffs and the prepared shell and key fences."""

import importlib.util
from itertools import zip_longest
import pathlib
import re
import unittest


KEY_TEXT_SPEC = importlib.util.spec_from_file_location(
    "test_plc_key_recovery_text", pathlib.Path(__file__).with_name("test_plc_key_recovery_text.py"))
if KEY_TEXT_SPEC is None or KEY_TEXT_SPEC.loader is None:
    raise ImportError("Cannot load test_plc_key_recovery_text.py.")
key_text = importlib.util.module_from_spec(KEY_TEXT_SPEC)
KEY_TEXT_SPEC.loader.exec_module(key_text)
start_text = key_text.load_module("test_start_release_text")
path_text = start_text.path_text

LEAD_NEEDLES = (
    (path_text.ONLY_FROM, f" ({path_text.START_ADR})", ""),
    ("use the directory `deploy/` and the runbook of tag", f"`v{path_text.START_RELEASE}`", "the old tag"),
    (f"{path_text.OLDER_RELEASE} first upgrades to {path_text.OLDER_TARGET}",
     f"`{path_text.OLDER_TAG}`", "the old tag"),
)

UPGRADE_HANDOFFS = (
    "An upgrade to 0.10.3 starts only from 0.10.2 (ADR-0246 (a)). Upgrade an older installation to 0.10.2 first.\n"
    "For the upgrade from 0.10.1, use the directory `deploy/` and the runbook of tag `v0.10.2`.\n"
    "That runbook checks the file `plc_credential_key` itself before its step 1.\n"
    "Before that runbook, prepare the shell of `root` with the command below.",
    "A database of 0.10.0 first upgrades to 0.10.1 with the directory `deploy/` and the runbook of tag `v0.10.1` (ADR-0242 (a)).\n"
    "That runbook checks the file `plc_credential_key` itself before its step 1.\n"
    "Before that runbook, prepare the shell of `root` with the command below.\n"
    "When `migrate` of that runbook fails, do the index steps of step 11 below "
    "before its new start at step 1 (ADR-0242 (f)).\n"
    "After exit code 0 of `migrate` of that runbook, do the index steps of step 11 below, not its own index steps (ADR-0246 (a)).\n"
    "Then continue that runbook after its step 11.",
    "A database of 0.9.0 first upgrades to 0.10.0 with the runbook of tag `v0.10.0` (ADR-0238 (a)).\n"
    "A database of 0.8.0 first upgrades to 0.9.0 with the runbook of tag `v0.9.0` (ADR-0229 (a)).\n"
    "On an installation of 0.8.0 or 0.9.0, run the check of the PLC credential key below "
    "before each of these upgrades.\n"
    "Stop the upgrade when that check fails (ADR-0236 (c), ADR-0237).",
)

UPGRADE_REFERRAL = (
    "A database of 0.7.1 first upgrades to 0.8.0 with the runbook of tag `v0.8.0` (ADR-0197, ADR-0229 (a)).\n"
    "A database of 0.7.1 has no PLC credential key. The runbook of tag `v0.8.0` creates its first key."
)

S7_SKIP_PARAGRAPH = (
    "Release 0.7.1 is the only supported start release of the upgrade to 0.8.0 (ADR-0197).\n"
    f"{start_text.S7_SKIP_SENTENCE} Migration `0013` already ran on a database of 0.10.2."
)

S7_HANDOFFS = (
    "On a database of 0.7.1, first upgrade to 0.8.0 with the directory `deploy/` "
    "and the runbook of tag `v0.8.0` (ADR-0229 (a)).\n"
    "Then upgrade to 0.9.0 with the runbook of tag `v0.9.0` (ADR-0234 (a)).\n"
    "Then upgrade to 0.10.0 with the runbook of tag `v0.10.0` (ADR-0238 (a)).\n"
    "Then upgrade to 0.10.1 with the runbook of tag `v0.10.1`, "
    "and to 0.10.2 with the runbook of tag `v0.10.2` (ADR-0242 (a), ADR-0246 (a)).\n"
    "Before each upgrade with the runbook of tag `v0.9.0` or `v0.10.0`, "
    "run the check of the PLC credential key of [Upgrade](#upgrade) (ADR-0242 (a)).\n"
    "Stop the upgrade when that check fails.",
    "Prepare the shell of `root` of [Upgrade](#upgrade) before each of these upgrades (ADR-0242 (a)).\n"
    "When `migrate` of the upgrade to 0.10.1 fails, do the index steps of step 11 of [Upgrade](#upgrade) "
    "before its new start (ADR-0242 (f)).\n"
    "After exit code 0 of that `migrate`, do the same index steps in place of the index steps of its runbook (ADR-0246 (a)).\n"
    "Then continue that runbook after its step 11.",
)

STEP_TWO_FIRST_PARAGRAPH = (
    "2. Check that the running release is 0.10.2. Else stop the upgrade (ADR-0246 (a)). "
    "Run the two commands in the directory `deploy/` that started the running `app`.\n"
    "   `docker inspect --format '{{.Config.Image}}' \"$(docker compose ps -q app)\"` prints `recipe-server:0.10.2`.\n"
    "   `grep '^RECIPE_VERSION=' .env` prints `RECIPE_VERSION=0.10.2`."
)
UPGRADE_HANDOFF_ERROR = "The first three paragraphs of Upgrade must match D1 in order."
S7_SKIP_ERROR = "The S7 skip paragraph must match the expected text."
S7_HANDOFF_ERROR = "The two D2 paragraphs must follow the S7 skip paragraph in order."
STEP_TWO_PIN_ERROR = "The first paragraph of step 2 must match D6."
STEP_TWO_ENV_ERROR = "Step 2 of Upgrade contains .env.example."


def require_lead_needles(upgrade):
    """Check the citation and the tags in their upgrade lead sentences."""
    lines = path_text.sentences(path_text.section_lead(upgrade))
    for selector, needle, _ in LEAD_NEEDLES:
        found = [line for line in lines if path_text.holds(line, selector)]
        if len(found) != 1 or needle not in found[0]:
            raise AssertionError(f"The upgrade lead needs one sentence with {selector!r} and {needle!r}.")


def require_exact_text(found, expected, message):
    """Report the first line that differs from the expected text."""
    lines = zip_longest(found.split("\n"), expected.split("\n"))
    for number, (found_line, expected_line) in enumerate(lines, start=1):
        if found_line == expected_line:
            continue
        if found_line is None:
            raise AssertionError(f"{message} The checked text ends before line {number}.")
        raise AssertionError(f"{message} Found this text on line {number}.\n{found_line}")


def require_upgrade_handoffs(upgrade):
    """Check the first three paragraphs of Upgrade against D1."""
    paragraphs = start_text.PARAGRAPH_SPLIT.split(upgrade)
    require_exact_text("\n\n".join(paragraphs[1:4]), "\n\n".join(UPGRADE_HANDOFFS), UPGRADE_HANDOFF_ERROR)
    if path_text.squash(start_text.at(paragraphs, 4)) != start_text.REFERRAL_PARAGRAPH:
        raise AssertionError("The runbook referral to tag `v0.8.0` must follow the D1 paragraphs.")


def require_s7_handoffs(s7):
    """Check the skip paragraph and the two D2 handoffs in order."""
    paragraphs = start_text.PARAGRAPH_SPLIT.split(s7)
    skip = [index for index, paragraph in enumerate(paragraphs) if start_text.S7_SKIP_SENTENCE in paragraph]
    if len(skip) != 1:
        raise AssertionError(f"{S7_SKIP_ERROR} Found {len(skip)} paragraphs with the S7 skip sentence.")
    require_exact_text(paragraphs[skip[0]], S7_SKIP_PARAGRAPH, S7_SKIP_ERROR)
    handoffs = paragraphs[skip[0] + 1:skip[0] + 3]
    require_exact_text("\n\n".join(handoffs), "\n\n".join(S7_HANDOFFS), S7_HANDOFF_ERROR)


def step_two(upgrade):
    """Read step 2 up to the start of step 3."""
    match = re.search(r"^2\. .*?(?=^3\. )", upgrade, re.MULTILINE | re.DOTALL)
    if match is None:
        raise AssertionError("Upgrade must have step 2 followed by step 3.")
    return match[0]


def require_step_two_first_paragraph(upgrade):
    """Check the first paragraph of step 2 against D6."""
    first = start_text.PARAGRAPH_SPLIT.split(step_two(upgrade), maxsplit=1)[0]
    require_exact_text(first, STEP_TWO_FIRST_PARAGRAPH, STEP_TWO_PIN_ERROR)


def require_step_two_env(upgrade):
    """Reject references to .env.example anywhere in step 2."""
    if ".env.example" in step_two(upgrade):
        raise AssertionError(STEP_TWO_ENV_ERROR)


def upgrade_handoff_paragraph(upgrade, tag):
    """Find the tag in the first three paragraphs of Upgrade."""
    paragraphs = start_text.PARAGRAPH_SPLIT.split(upgrade)[1:4]
    matches = [paragraph for paragraph in paragraphs if f"runbook of tag `{tag}`" in paragraph]
    if len(matches) != 1:
        raise AssertionError(f"The lead of Upgrade must have one paragraph with the runbook of tag `{tag}`.")
    return matches[0]


def replace_in_upgrade_handoff(upgrade, tag, old, new=""):
    """Replace text in the upgrade handoff paragraph for the given tag."""
    paragraph = upgrade_handoff_paragraph(upgrade, tag)
    return path_text.replace_once(upgrade, paragraph, path_text.replace_once(paragraph, old, new))


def require_upgrade_fences(upgrade):
    """Check the approved lead through step 1, including both fences."""
    lead, step_one, _ = upgrade.partition("\n1. ")
    expected = "\n\n".join((
        f"### {path_text.UPGRADE_HEADING}",
        *UPGRADE_HANDOFFS,
        UPGRADE_REFERRAL,
        "\n".join(key_text.KEY_TEXT_LINES),
    ))
    if not step_one or lead != expected + "\n":
        raise AssertionError("The prepared shell and key check fences must follow the upgrade handoffs in order.")
    start_text.require_key_fence(upgrade)


class UpgradeHandoffTextTests(unittest.TestCase):
    SELF_CHECK_LINE = "That runbook checks the file `plc_credential_key` itself before its step 1.\n"

    def test_upgrade_lead_has_the_citation_and_tags_in_their_sentences(self):
        require_lead_needles(path_text.read_section(path_text.UPGRADE_HEADING, 3))

    def test_negative_case_2_lead_without_adr_or_tag_fails(self):
        upgrade = path_text.read_section(path_text.UPGRADE_HEADING, 3)
        for selector, needle, replacement in LEAD_NEEDLES:
            with self.subTest(missing=needle):
                text = path_text.rewrite_sentence(upgrade, selector, change=path_text.replacing(needle, replacement))
                self.assertIn(key_text.KEY_TEXT_FIRST, text)
                with self.assertRaisesRegex(AssertionError, re.escape(repr(needle))):
                    require_lead_needles(text)

    def test_upgrade_handoffs_match_design(self):
        require_upgrade_handoffs(path_text.read_section(path_text.UPGRADE_HEADING, 3))

    def test_s7_handoffs_match_design(self):
        require_s7_handoffs(path_text.read_section(start_text.S7_HEADING, 2))

    def test_removed_self_check_fails(self):
        upgrade = path_text.read_section(path_text.UPGRADE_HEADING, 3)
        for tag in ("v0.10.2", "v0.10.1"):
            with self.subTest(tag=tag):
                mutant = replace_in_upgrade_handoff(upgrade, tag, self.SELF_CHECK_LINE)
                with self.assertRaisesRegex(AssertionError, re.escape(UPGRADE_HANDOFF_ERROR)):
                    require_upgrade_handoffs(mutant)

    def test_moved_self_check_fails(self):
        upgrade = path_text.read_section(path_text.UPGRADE_HEADING, 3)
        without_self_check = replace_in_upgrade_handoff(upgrade, "v0.10.1", self.SELF_CHECK_LINE)
        older_handoff = "with the runbook of tag `v0.9.0` (ADR-0229 (a)).\n"
        mutant = replace_in_upgrade_handoff(
            without_self_check, "v0.9.0", older_handoff, older_handoff + self.SELF_CHECK_LINE)
        with self.assertRaisesRegex(AssertionError, re.escape(UPGRADE_HANDOFF_ERROR)):
            require_upgrade_handoffs(mutant)

    def test_swapped_upgrade_handoff_tags_fail(self):
        upgrade = path_text.read_section(path_text.UPGRADE_HEADING, 3)
        for first_tag, second_tag in (("v0.10.2", "v0.10.1"), ("v0.10.0", "v0.9.0")):
            with self.subTest(first_tag=first_tag, second_tag=second_tag):
                first_referral = f"runbook of tag `{first_tag}`"
                second_referral = f"runbook of tag `{second_tag}`"
                swapped = {first_referral: second_referral, second_referral: first_referral}
                referral = re.compile("|".join(map(re.escape, swapped)))
                paragraphs = {upgrade_handoff_paragraph(upgrade, tag) for tag in (first_tag, second_tag)}
                changed = upgrade
                for paragraph in paragraphs:
                    changed = path_text.replace_once(
                        changed, paragraph, referral.sub(lambda match: swapped[match[0]], paragraph))
                with self.assertRaisesRegex(AssertionError, re.escape(UPGRADE_HANDOFF_ERROR)):
                    require_upgrade_handoffs(changed)

    def test_upgrade_handoff_mutants_fail(self):
        upgrade = path_text.read_section(path_text.UPGRADE_HEADING, 3)
        older_handoff = "with the runbook of tag `v0.9.0` (ADR-0229 (a)).\n"
        shell = "\nBefore that runbook, prepare the shell of `root` with the command below."
        cases = (
            ("extra key check", "v0.9.0", older_handoff, older_handoff + self.SELF_CHECK_LINE),
            ("missing shell sentence", "v0.10.2", shell, ""),
            ("missing shell sentence", "v0.10.1", shell, ""),
            ("missing index sentence", "v0.10.1",
             "When `migrate` of that runbook fails, do the index steps of step 11 below "
             "before its new start at step 1 (ADR-0242 (f)).\n", ""),
            ("missing index sentence after exit code 0", "v0.10.1",
             "After exit code 0 of `migrate` of that runbook, do the index steps of step 11 below, "
             "not its own index steps (ADR-0246 (a)).\n", ""),
            ("missing return sentence", "v0.10.1", "\nThen continue that runbook after its step 11.", ""),
            ("missing start release", "v0.10.2", "For the upgrade from 0.10.1", "For that upgrade"),
            ("missing start release", "v0.10.1", "A database of 0.10.0", "An older database"),
        )
        for case, tag, old, new in cases:
            with self.subTest(case=case, tag=tag):
                text = replace_in_upgrade_handoff(upgrade, tag, old, new)
                with self.assertRaisesRegex(AssertionError, re.escape(UPGRADE_HANDOFF_ERROR)):
                    require_upgrade_handoffs(text)

    def test_s7_skip_mutants_fail(self):
        s7 = path_text.read_section(start_text.S7_HEADING, 2)
        migration = " Migration `0013` already ran on a database of 0.10.2."
        cases = (
            ("reversed migration history", " Migration `0013` has never run on a database of 0.10.2."),
            ("wrong database release", " Migration `0013` already ran on a database of 0.10.1."),
            ("missing migration sentence", ""),
        )
        for case, replacement in cases:
            with self.subTest(case=case):
                text = path_text.replace_once(s7, migration, replacement)
                with self.assertRaisesRegex(AssertionError, re.escape(S7_SKIP_ERROR)):
                    require_s7_handoffs(text)

    def test_s7_handoff_mutants_fail(self):
        s7 = path_text.read_section(start_text.S7_HEADING, 2)
        second = "Then upgrade to 0.9.0 with the runbook of tag `v0.9.0` (ADR-0234 (a)).\n"
        third = "Then upgrade to 0.10.0 with the runbook of tag `v0.10.0` (ADR-0238 (a)).\n"
        cases = (
            ("swapped sentences", second + third, third + second),
            ("wrong tag", second, second.replace("`v0.9.0`", "`v0.10.0`")),
            ("wrong start tag", "to 0.10.2 with the runbook of tag `v0.10.2`",
             "to 0.10.2 with the runbook of tag `v0.10.1`"),
            ("wrong key check citation", start_text.S7_KEY_SENTENCE,
             start_text.S7_KEY_SENTENCE.replace(start_text.S7_KEY_ADR, start_text.START_ADR)),
            ("missing shell sentence",
             "Prepare the shell of `root` of [Upgrade](#upgrade) before each of these upgrades (ADR-0242 (a)).\n", ""),
            ("missing index sentence", "When `migrate` of the upgrade to 0.10.1 fails, do the index steps of step 11 "
             "of [Upgrade](#upgrade) before its new start (ADR-0242 (f)).\n", ""),
            ("missing index sentence after exit code 0",
             "After exit code 0 of that `migrate`, do the same index steps in place of the index steps of its runbook "
             "(ADR-0246 (a)).\n", ""),
            ("missing return sentence", "\nThen continue that runbook after its step 11.", ""),
        )
        for case, old, new in cases:
            with self.subTest(case=case):
                text = path_text.replace_once(s7, old, new)
                with self.assertRaisesRegex(AssertionError, re.escape(S7_HANDOFF_ERROR)):
                    require_s7_handoffs(text)

    def test_step_two_first_paragraph_matches_design(self):
        require_step_two_first_paragraph(path_text.read_section(path_text.UPGRADE_HEADING, 3))

    def test_step_two_has_no_env_example(self):
        require_step_two_env(path_text.read_section(path_text.UPGRADE_HEADING, 3))

    def test_step_two_first_paragraph_mutants_fail(self):
        upgrade = path_text.read_section(path_text.UPGRADE_HEADING, 3)
        version_line = "   `grep '^RECIPE_VERSION=' .env` prints `RECIPE_VERSION=0.10.2`."
        cases = (
            (".env` prints", ".env.example` prints"),
            ("RECIPE_VERSION=0.10.2", "RECIPE_VERSION=0.10.20"),
            ("recipe-server:0.10.2", "recipe-server:0.10.20"),
            ("that started the running `app`", "of the new release"),
            (version_line, version_line + "\n   Run `grep '^RECIPE_VERSION=' .env.example`."),
        )
        for old, new in cases:
            with self.subTest(replacement=new):
                changed = path_text.replace_once(STEP_TWO_FIRST_PARAGRAPH, old, new)
                mutant = path_text.replace_once(upgrade, STEP_TWO_FIRST_PARAGRAPH, changed)
                with self.assertRaisesRegex(AssertionError, re.escape(STEP_TWO_PIN_ERROR)) as error:
                    require_step_two_first_paragraph(mutant)
                self.assertIn(new.splitlines()[-1], str(error.exception))

    def test_step_two_env_example_after_roll_forward_fails(self):
        upgrade = path_text.read_section(path_text.UPGRADE_HEADING, 3)
        roll_forward = f"Roll forward with `{path_text.ROLL_FORWARD_COMMAND}`."
        extra = "On a new host, `grep '^RECIPE_VERSION=' .env.example` prints the same line."
        mutant = path_text.replace_once(upgrade, roll_forward, f"{roll_forward}\n\n   {extra}")
        require_step_two_first_paragraph(mutant)
        with self.assertRaisesRegex(AssertionError, re.escape(STEP_TWO_ENV_ERROR)):
            require_step_two_env(mutant)

    def test_key_fence_passes_after_the_prepared_shell_fence(self):
        require_upgrade_fences(path_text.read_section(path_text.UPGRADE_HEADING, 3))

    def test_extra_instruction_before_the_prepared_shell_fails(self):
        upgrade = path_text.read_section(path_text.UPGRADE_HEADING, 3)
        anchor = key_text.KEY_TEXT_FIRST
        for case, command in (
            ("sh fence", "```sh\n. ./.env\n```"),
            ("unlabeled fence", "```\n. ./.env\n```"),
            ("bash fence", "```bash\n. ./.env\n```"),
            ("prose", "Run `. ./.env`."),
        ):
            with self.subTest(case=case):
                instruction = (
                    "Before the runbook of an older tag, load the values of `.env` in the current directory.\n\n"
                    f"{command}\n\n"
                    "Then start the runbook of the older tag.\n\n"
                )
                mutant = path_text.replace_once(upgrade, anchor, instruction + anchor)
                with self.assertRaisesRegex(AssertionError, "must follow the upgrade handoffs in order"):
                    require_upgrade_fences(mutant)


if __name__ == "__main__":
    unittest.main()
