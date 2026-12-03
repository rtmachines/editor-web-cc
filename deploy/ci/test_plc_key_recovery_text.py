"""Check the recovery of the PLC credential key from the running app in the runbook without Docker.

The checks read the section "Upgrade", the subsection of RECOVER_HEADING, and the subsection of NEW_KEY_HEADING of `docs/ops/runbook.md`.
The recovery copies the key out of the running `app` with a helper container (ADR-0238 (o)).
The checks name no step number of the recovery. They read each step by its position in the numbered list.
A failed check gives the missing or unexpected text.
Every negative case changes one item of the recovery, of the key check text, or of the new key section.
"""

import importlib.util
import pathlib
import re
import unittest


def load_module(name):
    """Return a test module of this directory, loaded by its file name."""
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
section_lead = path_text.section_lead
read_section = path_text.read_section
replace_once = path_text.replace_once
rewrite_sentence = path_text.rewrite_sentence
replacing = path_text.replacing
drop = path_text.drop
UPGRADE_HEADING = path_text.UPGRADE_HEADING
runbook_numbered_steps = runbook_text.runbook_numbered_steps
runbook_bash_blocks = runbook_text.runbook_bash_blocks

RECOVER_HEADING = "Recover the PLC credential key from the running app"
NEW_KEY_HEADING = "Create a new PLC credential key"
RECOVER_ADR = "ADR-0238 (o)"
KEY_FENCE = 'test -s "$RECIPE_SECRETS_DIR/plc_credential_key"'
STOP_APP = "Do not stop, restart, or recreate `app`"
RECOVER_LINK_TEXT = f"[{RECOVER_HEADING}]"
NEW_KEY_LINK_TEXT = f"[{NEW_KEY_HEADING}]"
STEP_COUNT = 6
IMAGE_COMMAND = "docker inspect --format '{{.Config.Image}}'"
PS_COMMAND = 'docker compose ps -q app'
COPY_PARTS = (
    "umask 077",
    "--pid=container:",
    "--cap-add SYS_PTRACE",
    "--user 0",
    "--entrypoint cat",
    "recipe-pgtools:<running tag>",
    "/proc/1/root/run/secrets/plc_credential_key",
    '> "$RECIPE_SECRETS_DIR/plc_credential_key.recovered"',
)
SIZE_TEXT = "`64` or `65`"
FORM_TEXT = "64 lower-case hex characters"
OWNER_COMMAND = "chown 65532"
MODE_COMMAND = "chmod 0400"
MOVE_COMMAND = "mv -f"
RECOVERED_NAME = "plc_credential_key.recovered"
LIMIT_TEXTS = ("A truncated host file is lost.", "only while the old container of `app` runs")
KEY_COMMAND = "openssl rand"
NEW_KEY_LEAD_TEXT = "while `app` still runs"
STEP_24_SENTENCE = "On an installation before 0.10.0, that last step is step 24 of the upgrade to 0.10.1."
RESTART_STEP = "Start the upgrade again"


def slug(heading):
    """Return the anchor of a heading as the Markdown renderer makes it."""
    return re.sub(r"[^a-z0-9 -]", "", heading.lower()).replace(" ", "-")


RECOVER_LINK = f"(#{slug(RECOVER_HEADING)})"
NEW_KEY_LINK = f"(#{slug(NEW_KEY_HEADING)})"


def recover_steps(section):
    """Return the numbered steps of the recovery. The list holds STEP_COUNT steps."""
    steps = runbook_numbered_steps(section)
    if len(steps) != STEP_COUNT:
        fail(f"the section {RECOVER_HEADING!r} needs {STEP_COUNT} numbered steps, found {len(steps)}")
    return steps


def require_anchor(section, upgrade, new_key):
    """The anchor of the heading matches the link of the key check text and the link of the new key section."""
    heading = section.splitlines()[0]
    if heading != f"### {RECOVER_HEADING}" or RECOVER_LINK != f"(#{slug(heading.lstrip('# '))})":
        fail(f"the heading of the recovery is not '### {RECOVER_HEADING}': {heading!r}")
    for where, text in ((f"the section {UPGRADE_HEADING!r}", upgrade), (f"the section {NEW_KEY_HEADING!r}", new_key)):
        if f"{RECOVER_LINK_TEXT}{RECOVER_LINK}" not in squash(text):
            fail(f"{where} lacks the link {RECOVER_LINK_TEXT}{RECOVER_LINK}")


def require_lead(section):
    """The lead cites the ADR and tells the operator to keep `app` running until the key is back."""
    lead = section_lead(section)
    for text in (RECOVER_ADR, STOP_APP):
        if text not in lead:
            fail(f"the lead of {RECOVER_HEADING!r} lacks {text!r}: {lead!r}")


def require_image_step(section):
    """The first step reads the image of the running `app` from the running container."""
    step = squash(recover_steps(section)[0])
    for text in (IMAGE_COMMAND, PS_COMMAND, "recipe-server:<running tag>"):
        if text not in step:
            fail(f"the first step of {RECOVER_HEADING!r} lacks {text!r}: {step!r}")


def require_copy_command(section):
    """The second step has one Bash block with the copy command. It holds each item of COPY_PARTS."""
    blocks = [block for block in runbook_bash_blocks(recover_steps(section)[1]) if "docker run" in block]
    if len(blocks) != 1:
        fail(f"the second step of {RECOVER_HEADING!r} needs one Bash block with 'docker run', found {len(blocks)}")
    for text in COPY_PARTS:
        if text not in blocks[0]:
            fail(f"the copy command of {RECOVER_HEADING!r} lacks {text!r}: {blocks[0]!r}")


def require_check_step(section):
    """The third step checks the size and the form of the new file and removes it when a check fails."""
    step = squash(recover_steps(section)[2])
    for text in (SIZE_TEXT, FORM_TEXT, "`1`", RECOVERED_NAME):
        if text not in step:
            fail(f"the third step of {RECOVER_HEADING!r} lacks {text!r}: {step!r}")


def require_owner_step(section):
    """The fourth step sets the owner 65532 and the mode 0400 of the new file."""
    step = recover_steps(section)[3]
    for text in (OWNER_COMMAND, MODE_COMMAND, RECOVERED_NAME):
        if text not in step:
            fail(f"the fourth step of {RECOVER_HEADING!r} lacks {text!r}: {squash(step)!r}")


def require_move_step(section):
    """The fifth step moves the new file over the old name."""
    step = squash(recover_steps(section)[4])
    for text in (MOVE_COMMAND, RECOVERED_NAME, 'plc_credential_key"'):
        if text not in step:
            fail(f"the fifth step of {RECOVER_HEADING!r} lacks {text!r}: {step!r}")


def require_restart_step(section):
    """The last step starts the upgrade again at the key check."""
    step = squash(recover_steps(section)[5])
    if RESTART_STEP not in step:
        fail(f"the last step of {RECOVER_HEADING!r} lacks {RESTART_STEP!r}: {step!r}")


def require_limits(section):
    """A paragraph after the steps gives the limits of the copy."""
    tail = squash(section.rsplit(recover_steps(section)[-1].splitlines()[0], 1)[-1])
    for text in LIMIT_TEXTS:
        if text not in tail:
            fail(f"the text after the steps of {RECOVER_HEADING!r} lacks {text!r}: {tail!r}")


def key_paragraph(upgrade):
    """Return the raw paragraph after the fence of the key check."""
    start = upgrade.find(KEY_FENCE)
    if start < 0:
        fail(f"the section {UPGRADE_HEADING!r} lacks the fence with {KEY_FENCE!r}")
    close = upgrade.find("```", start)
    if close < 0:
        fail(f"the fence of the key check in {UPGRADE_HEADING!r} has no end")
    after = upgrade[close + 3:].lstrip()
    return after.split("\n\n", 1)[0]


def require_key_paragraph(upgrade):
    """The paragraph after the fence of the key check stops the upgrade, keeps `app`, and names the recovery before a new key."""
    paragraph = key_paragraph(upgrade)
    flat = squash(paragraph)
    for text in (STOP_APP, RECOVER_ADR):
        if text not in flat:
            fail(f"the paragraph after the fence of the key check lacks {text!r}: {flat!r}")
    recover, new_key = flat.find(RECOVER_LINK), flat.find(NEW_KEY_LINK)
    if recover < 0 or new_key < 0:
        fail(f"the paragraph after the fence of the key check lacks {RECOVER_LINK!r} or {NEW_KEY_LINK!r}: {flat!r}")
    if recover > new_key:
        fail(f"the link to the recovery does not come before the link to the new key section: {flat!r}")


def require_new_key_lead(section):
    """The new key section links the recovery before its command that creates a key."""
    link, command = section.find(RECOVER_LINK), section.find(KEY_COMMAND)
    if command < 0:
        fail(f"the section {NEW_KEY_HEADING!r} lacks the command {KEY_COMMAND!r}")
    if not 0 <= link < command:
        fail(f"the link to the recovery does not come before the command that creates a key in {NEW_KEY_HEADING!r}")
    lead = section_lead(section)
    for text in (RECOVER_LINK, NEW_KEY_LEAD_TEXT, RECOVER_ADR):
        if text not in lead:
            fail(f"the lead of {NEW_KEY_HEADING!r} lacks {text!r}: {lead!r}")


def require_step_24_sentence(section):
    """The step that starts the upgrade again names the last step of an upgrade before 0.10.0."""
    steps = [squash(step) for step in runbook_numbered_steps(section) if RESTART_STEP in step]
    if len(steps) != 1:
        fail(f"the section {NEW_KEY_HEADING!r} needs one step {RESTART_STEP!r}, found {len(steps)}")
    if STEP_24_SENTENCE not in steps[0]:
        fail(f"the step {RESTART_STEP!r} of {NEW_KEY_HEADING!r} lacks {STEP_24_SENTENCE!r}: {steps[0]!r}")


class PlcKeyRecoveryTextTests(unittest.TestCase):
    def upgrade(self):
        return read_section(UPGRADE_HEADING, 3)

    def recover(self):
        return read_section(RECOVER_HEADING, 3)

    def new_key(self):
        return read_section(NEW_KEY_HEADING, 3)

    def assertFails(self, check, text, message, *args):
        with self.assertRaisesRegex(AssertionError, re.escape(message)):
            check(text, *args)

    def test_anchor_of_the_recovery_matches_both_links(self):
        require_anchor(self.recover(), self.upgrade(), self.new_key())

    def test_lead_of_the_recovery_cites_the_adr_and_keeps_app(self):
        require_lead(self.recover())

    def test_first_step_reads_the_image_of_the_running_app(self):
        require_image_step(self.recover())

    def test_second_step_copies_the_key_out_of_the_running_app(self):
        require_copy_command(self.recover())

    def test_third_step_checks_the_size_and_the_form(self):
        require_check_step(self.recover())

    def test_fourth_step_sets_the_owner_and_the_mode(self):
        require_owner_step(self.recover())

    def test_fifth_step_moves_the_new_file(self):
        require_move_step(self.recover())

    def test_last_step_starts_the_upgrade_again(self):
        require_restart_step(self.recover())

    def test_text_after_the_steps_gives_the_limits(self):
        require_limits(self.recover())

    def test_paragraph_after_the_fence_of_the_key_check_names_the_recovery_first(self):
        require_key_paragraph(self.upgrade())

    def test_new_key_section_links_the_recovery_before_it_creates_a_key(self):
        require_new_key_lead(self.new_key())

    def test_new_key_section_names_step_24_of_the_upgrade(self):
        require_step_24_sentence(self.new_key())

    def test_negative_case_wrong_heading_fails(self):
        text = self.recover().replace(f"### {RECOVER_HEADING}", f"### {RECOVER_HEADING} now", 1)
        self.assertFails(require_anchor, text, f"the heading of the recovery is not '### {RECOVER_HEADING}'",
                         self.upgrade(), self.new_key())

    def test_negative_case_missing_link_in_the_key_check_text_or_new_key_section_fails(self):
        link = f"{RECOVER_LINK_TEXT}{RECOVER_LINK}"
        cases = (("the section 'Upgrade'", self.upgrade().replace(link, RECOVER_HEADING), self.new_key()),
                 ("the section 'Create a new PLC credential key'", self.upgrade(), self.new_key().replace(link, RECOVER_HEADING)))
        for where, upgrade, new_key in cases:
            with self.subTest(where=where):
                self.assertFails(require_anchor, self.recover(), f"{where} lacks the link", upgrade, new_key)

    def test_negative_case_missing_item_of_the_copy_command_fails(self):
        for text in COPY_PARTS:
            with self.subTest(item=text):
                section = self.recover().replace(text, "")
                self.assertFails(require_copy_command, section, f"the copy command of {RECOVER_HEADING!r} lacks {text!r}")

    def test_negative_case_wrong_path_in_proc_fails(self):
        old = "/proc/1/root/run/secrets/plc_credential_key"
        section = self.recover().replace(old, "/proc/1/root/run/secret/plc_credential_key")
        self.assertFails(require_copy_command, section, f"lacks {old!r}")

    def test_negative_case_copy_command_that_writes_the_final_name_fails(self):
        old = f'> "$RECIPE_SECRETS_DIR/{RECOVERED_NAME}"'
        section = self.recover().replace(old, '> "$RECIPE_SECRETS_DIR/plc_credential_key"')
        self.assertFails(require_copy_command, section, f"lacks {old!r}")

    def test_negative_case_missing_image_command_fails(self):
        section = self.recover().replace(IMAGE_COMMAND, "docker inspect", 1)
        self.assertFails(require_image_step, section, f"lacks {IMAGE_COMMAND!r}")

    def test_negative_case_missing_size_check_fails(self):
        section = rewrite_sentence(self.recover(), SIZE_TEXT, change=drop)
        self.assertFails(require_check_step, section, f"lacks {SIZE_TEXT!r}")

    def test_negative_case_missing_form_check_fails(self):
        section = rewrite_sentence(self.recover(), FORM_TEXT, change=drop)
        self.assertFails(require_check_step, section, f"lacks {FORM_TEXT!r}")

    def test_negative_case_missing_chown_fails(self):
        section = self.recover().replace(OWNER_COMMAND, "chown 0", 1)
        self.assertFails(require_owner_step, section, f"lacks {OWNER_COMMAND!r}")

    def test_negative_case_missing_chmod_fails(self):
        section = self.recover().replace(MODE_COMMAND, "chmod 0600", 1)
        self.assertFails(require_owner_step, section, f"lacks {MODE_COMMAND!r}")

    def test_negative_case_missing_move_fails(self):
        section = self.recover().replace(MOVE_COMMAND, "cp", 1)
        self.assertFails(require_move_step, section, f"lacks {MOVE_COMMAND!r}")

    def test_negative_case_missing_limits_fail(self):
        for text in LIMIT_TEXTS:
            with self.subTest(text=text):
                section = self.recover().replace(text, "")
                self.assertFails(require_limits, section, f"lacks {text!r}")

    def test_negative_case_lead_without_the_keep_app_rule_fails(self):
        section = self.recover().replace(STOP_APP, "Stop `app`", 1)
        self.assertFails(require_lead, section, f"the lead of {RECOVER_HEADING!r} lacks {STOP_APP!r}")

    def test_negative_case_key_check_text_without_the_keep_app_rule_fails(self):
        text = replace_once(self.upgrade(), f"{STOP_APP} then.", "Stop `app` then.")
        self.assertFails(require_key_paragraph, text, f"lacks {STOP_APP!r}")

    def test_negative_case_key_check_text_without_the_link_to_the_recovery_fails(self):
        text = self.upgrade().replace(f"{RECOVER_LINK_TEXT}{RECOVER_LINK}", RECOVER_HEADING)
        self.assertFails(require_key_paragraph, text, f"lacks {RECOVER_LINK!r} or {NEW_KEY_LINK!r}")

    def test_negative_case_key_check_text_with_the_new_key_link_first_fails(self):
        paragraph = key_paragraph(self.upgrade())
        reordered = " ".join(reversed(re.split(r"(?<=\.)\s+", paragraph.strip())))
        text = replace_once(self.upgrade(), paragraph, reordered)
        self.assertFails(require_key_paragraph, text, "does not come before the link to the new key section")

    def test_negative_case_new_key_section_creates_a_key_before_the_link_fails(self):
        lead = rewrite_sentence(self.new_key(), RECOVER_LINK, change=drop)
        text = f"{lead.rstrip()}\n\nDo {RECOVER_LINK_TEXT}{RECOVER_LINK}.\n"
        self.assertFails(require_new_key_lead, text, "does not come before the command that creates a key")

    def test_negative_case_new_key_section_without_the_link_fails(self):
        text = rewrite_sentence(self.new_key(), RECOVER_LINK, change=drop)
        self.assertFails(require_new_key_lead, text, "does not come before the command that creates a key")

    def test_negative_case_new_key_lead_without_the_running_app_fails(self):
        text = self.new_key().replace(NEW_KEY_LEAD_TEXT, "later", 1)
        self.assertFails(require_new_key_lead, text, f"the lead of {NEW_KEY_HEADING!r} lacks {NEW_KEY_LEAD_TEXT!r}")

    def test_negative_case_missing_step_24_sentence_fails(self):
        text = rewrite_sentence(self.new_key(), STEP_24_SENTENCE, change=drop)
        self.assertFails(require_step_24_sentence, text, f"lacks {STEP_24_SENTENCE!r}")


if __name__ == "__main__":
    unittest.main()
