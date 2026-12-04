"""Check the recovery of the PLC credential key from the running app in the runbook without Docker.

The checks read the section "Upgrade", the subsection of RECOVER_HEADING, and the subsection of NEW_KEY_HEADING of `docs/ops/runbook.md`.
The recovery copies the key out of the running `app` with a helper container (ADR-0238 (o)).
The lead, the nine steps, and the last line of the recovery equal the text of design D9.2 of the change line by line.
A step has its first line, its command lines, and its other lines. A failed check gives the first line that differs.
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
fail = path_text.fail
section_lead = path_text.section_lead
read_section = path_text.read_section
replace_once = path_text.replace_once
rewrite_sentence = path_text.rewrite_sentence
drop = path_text.drop
UPGRADE_HEADING = path_text.UPGRADE_HEADING
runbook_numbered_steps = runbook_text.runbook_numbered_steps
runbook_bash_blocks = runbook_text.runbook_bash_blocks
runbook_fence_lines = runbook_text.runbook_fence_lines
runbook_inline_code_spans = runbook_text.runbook_inline_code_spans

RECOVER_HEADING = "Recover the PLC credential key from the running app"
NEW_KEY_HEADING = "Create a new PLC credential key"
RECOVER_ADR = "ADR-0238 (o)"
KEY_FILE_TEXT = runbook_text.runbook.KEY_FILE_TEXT
KEY_FENCE = (f"test -f {KEY_FILE_TEXT} && test -s {KEY_FILE_TEXT}; " + r"printf 'exit %s\n' " + '"$?"')
STOP_APP = "Do not stop, restart, or recreate `app`"
RECOVER_LINK_TEXT = f"[{RECOVER_HEADING}]"
NEW_KEY_LINK_TEXT = f"[{NEW_KEY_HEADING}]"
STEP_COUNT = 9
CMD = "$ "
KEY_BLOCK = "Key file of step 6"
KEY_NO_COPY = "and no copy holds the key"
KEY_STOP_APP = "do not stop, restart, or recreate `app`"
KEY_TEXT_FIRST = "Before step 1, run the check of the PLC credential key as `root`:"
KEY_TEXT_LAST = 'Install Perl from the distribution if the command fails.'
KEY_CLEANUP = ("if test \"$(perl -e '" + runbook_text.runbook.KEY_FORM_PROGRAM + f"' < {KEY_FILE_TEXT})\" = valid; "
               f"then rm -f -- \"${{RECIPE_SECRETS_DIR:?}}\"/plc_credential_key.recovered.* && "
               f"find \"${{RECIPE_SECRETS_DIR:?}}\" -maxdepth 1 -type f -name 'plc_credential_key.empty.*' -empty -delete "
               r"&& printf 'deleted\n'; else printf 'skipped\n'; fi")
KEY_TEXT_LINES = (
    KEY_TEXT_FIRST, "", "```bash", KEY_FENCE, "```", "",
    "The check passes only when the output is `exit 0`. Stop the upgrade when the check fails.",
    "The check runs before any change of `.env` or of the database.", "",
    f"After a failed check, {KEY_STOP_APP}.",
    f"First, do {RECOVER_LINK_TEXT}(#recover-the-plc-credential-key-from-the-running-app) ({RECOVER_ADR}).",
    "For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site).",
    f"When the recovery cannot recover the key {KEY_NO_COPY}, "
    f"see {NEW_KEY_LINK_TEXT}(#create-a-new-plc-credential-key).", "",
    "When the check passes after a recovery, run the cleanup command below. "
    "It deletes the files that the recovery left only when the key file has a valid form.",
    "It deletes no file `plc_credential_key`. The output is `deleted` or `skipped`:", "",
    "```bash", KEY_CLEANUP, "```", "",
    "When the output is `skipped`, the form check did not print `valid`. Stop the upgrade. Keep `app` and every file.",
    "Ask the owner which file holds the key of the running `app`.",
    "Do not delete the files of the tries with another command. A file of a try can hold the only copy of the key.", "",
    'Before step 1, do the check of the text block "Manifest key file before step 1" and run the "Probe of the previous image".',
    "Both are after step 24. An upgrade from 0.10.0 creates no secret file (ADR-0238 (e)).", "",
    'Before step 1, also run `perl -v`. The form check of the text block "Key file of step 6" needs it. '
    + KEY_TEXT_LAST,
)
KEY_COMMAND = "openssl rand"
NEW_KEY_LEAD_TEXT = "while `app` still runs"
STEP_24_SENTENCE = "On an installation before 0.10.0, that last step is step 24 of the upgrade to 0.10.1."
RESTART_STEP = "Run the check of the PLC credential key again"
RETURN_FIRST = f"{RESTART_STEP}, at the place where it failed."
RETURN_TEXT = ("On an installation of 0.8.0 or 0.9.0, that place is before the runbook of the older tag (ADR-0238 (a)). "
               "On an installation of 0.10.0, it is before step 1 of [Upgrade](#upgrade).")
NEW_KEY_LEAD_SENTENCE = "Continue only when that section sends you to the copies of the secret files (ADR-0238 (o))."

REC = '"${recovered:?}"'
EXIT_PRINT = r"""printf 'exit %s\n' """ + '"$?"'
SHELL_CHECK = r""". ./.env && test "$(id -u)" = 0 && test -d "${RECIPE_SECRETS_DIR:?}" && printf 'ok\n'"""
PS_RUNNING = "docker compose ps --status running -q app; " + EXIT_PRINT
IMAGE_COMMAND = "docker inspect --format '{{.Config.Image}}' \"$(docker compose ps -q app)\""
MKTEMP_COMMAND = (r"""recovered=$(mktemp "$RECIPE_SECRETS_DIR/plc_credential_key.recovered.XXXXXX") && printf '%s\n' """
                  + '"$recovered"')
PID_TEXT = '--pid=container:"$(docker compose ps -q app)"'
COPY_FLAGS = ("--rm", "--log-driver none", "--network none", "--security-opt no-new-privileges:true")
COPY_COMMAND = (
    "docker run --rm --log-driver none --network none --security-opt no-new-privileges:true "
    f"{PID_TEXT} --cap-add SYS_PTRACE --user 0 --entrypoint cat recipe-pgtools:<running tag> "
    f"/proc/1/root/run/secrets/plc_credential_key > {REC}; {EXIT_PRINT}")
FORM_CHECK = f"perl -e '{runbook_text.runbook.KEY_FORM_PROGRAM}' < {REC}"
KEY_FILE = '"$RECIPE_SECRETS_DIR/plc_credential_key"'
OWNER_COMMAND = f"chown 65532 {REC} && chmod 0400 {REC} && stat -c '%a %u' {REC}"
MOVE_COMMAND = ("if test -s " + KEY_FILE + r"""; then printf 'refused\n'; else mv -f -- """
                + f"{REC} {KEY_FILE}" + r""" && printf 'moved\n'; fi""")
DELETE_COMMAND = 'rm -f -- "$RECIPE_SECRETS_DIR"/plc_credential_key.recovered.*'
FAIL_STEP = "Continue with the copies of the secret files."

LEAD_ITEMS = (
    ("Use this section when the check of the PLC credential key fails (ADR-0238 (o)).",
     "The running `app` can still read the original key file when a person deletes or replaces the host file.",
     "When you stop, restart, or recreate `app`, the key is lost. "
     "Do not stop, restart, or recreate `app` before step 9."),
    ("The operator does each step of this section as `root`, in one shell. "
     "The shell variable `recovered` holds the name of the new file.",
     "No command of this section shows the key on the terminal or writes it into a log.",
     "When a command fails, keep `app` running. Fix the cause and do the step again. "
     "A failed command never means that the key is lost."),
    ("Before you leave this section without a key, "
     "check each earlier file `plc_credential_key.recovered.*` with the command of step 6.",
     "When a file gives `valid`, set `recovered` to its name and continue at step 7. "
     "In a new shell, set `recovered` the same way."),
)
STEP_ITEMS = (
    ("1. Go to the directory `deploy/` that started the running `app`. "
     "Load `.env` and check the shell. The output is `ok`:",
     CMD + SHELL_CHECK,
     "Then run the check of the PLC credential key again in this shell. "
     "When it passes now, leave this section and continue at the place where the check failed."),
    ("2. Find the running container of `app`. The output is its id and the line `exit 0`:",
     CMD + PS_RUNNING,
     "When the output is `exit 0` without an id, no `app` runs. Check the earlier files as the lead says.",
     f"When no file gives `valid`, this section cannot recover the key. {FAIL_STEP}"),
    ("3. Read the image of `app`. The output is `recipe-server:<running tag>`:",
     CMD + IMAGE_COMMAND),
    ("4. Create a new private file for this try. The command prints its name:",
     CMD + MKTEMP_COMMAND,
     "`mktemp` creates the file with the mode `0600`. "
     "Each try gets a new file, so no try overwrites an earlier copy."),
    ("5. Copy the key into the new file. The helper container writes no log and has no network. "
     "The output is `exit 0`:",
     CMD + COPY_COMMAND,
     "When the output is not `exit 0`, keep `app` running and keep the file. "
     "Fix the cause. Then do steps 4 and 5 again."),
    ("6. Check the form of the new file. The output is `valid` or `invalid`:",
     CMD + FORM_CHECK,
     "When step 5 printed `exit 0` and the output is `invalid`, "
     "the copy read an empty or a bad key file from `app`. Check the earlier files as the lead says.",
     "When no file gives `valid`, the key is lost. "
     f"Delete each file `plc_credential_key.recovered.*` with the command of step 8. {FAIL_STEP}",
     "When the command prints no word, keep `app` running. Fix the cause and do this step again."),
    ("7. Set the owner and the mode of the new file. The output is `400 65532`:",
     CMD + OWNER_COMMAND),
    ("8. Move the new file to the name `plc_credential_key`. The command refuses a non-empty file with that name:",
     CMD + MOVE_COMMAND,
     "When the output is `refused`, a person or a step wrote a key file during this section. "
     "Keep `app` and both files. Ask the owner which file holds the key of the running `app`.",
     "When the output is `moved`, delete the files of the earlier tries:",
     CMD + DELETE_COMMAND),
    ("9. Run the check of the PLC credential key again, at the place where it failed. "
     "The recovered key is the old key, so no person enters a PLC password again.",
     RETURN_TEXT),
)
TAIL_ITEMS = ("A truncated host file is lost. The copy works only while the old container of `app` runs (ADR-0238 (o)).",)
SECTION_ITEMS = (LEAD_ITEMS, STEP_ITEMS, TAIL_ITEMS)
KEY_WORDS = re.compile(r"(?<![\w-])(?:cat|tee|echo)(?![\w-])")
KEY_NAMES = re.compile(r"plc_credential_key|\$\{?recovered\b")
APP_CHANGE = re.compile(r"\bdocker (?:compose )?(?:stop|start|restart|up|down|rm|kill|pause|create)\b")


def slug(heading):
    """Return the anchor of a heading as the Markdown renderer makes it."""
    return re.sub(r"[^a-z0-9 -]", "", heading.lower()).replace(" ", "-")


RECOVER_LINK = f"(#{slug(RECOVER_HEADING)})"
NEW_KEY_LINK = f"(#{slug(NEW_KEY_HEADING)})"


def compare_items(where, expected, found):
    """Fail at the first item of a list of lines that differs from the expected list."""
    if len(found) != len(expected):
        fail(f"{where} needs {len(expected)} items, found {len(found)}: {found!r}")
    for index, (want, have) in enumerate(zip(expected, found), 1):
        if want != have:
            fail(f"{where} differs at item {index}: expected {want!r}, found {have!r}")


def recover_steps(section):
    """Return the numbered steps of the recovery. The list holds STEP_COUNT steps."""
    steps = runbook_numbered_steps(section)
    if len(steps) != STEP_COUNT:
        fail(f"the section {RECOVER_HEADING!r} needs {STEP_COUNT} numbered steps, found {len(steps)}")
    return steps


def step_items(step):
    """Return the lines of a step: each prose line, and each line of a fence with the mark CMD."""
    items = []
    for line, previous, fence in runbook_fence_lines(step.splitlines()):
        text = line.strip()
        if previous is not None and fence is not None and text:
            items.append(f"{CMD}{text}")
        elif previous is None and fence is None and text:
            items.append(text)
    return items


def lead_paragraphs(section):
    """Return the lines of the lead of the recovery, as one tuple of lines for each paragraph."""
    paragraphs, current = [], []
    for line in section.splitlines()[1:]:
        if re.match(r"^\d+\. ", line):
            break
        if line.strip():
            current.append(line.strip())
        elif current:
            paragraphs.append(tuple(current))
            current = []
    return tuple(paragraphs + ([tuple(current)] if current else []))


def tail_items(section):
    """Return the lines of the recovery after its last step."""
    steps = recover_steps(section)
    after = section.split(steps[-1], 1)[1]
    return [line.strip() for line in after.splitlines() if line.strip()]


def require_anchor(section, upgrade, new_key):
    """The anchor of the heading matches the link of the key check text and the link of the new key section."""
    heading = section.splitlines()[0]
    if heading != f"### {RECOVER_HEADING}" or RECOVER_LINK != f"(#{slug(heading.lstrip('# '))})":
        fail(f"the heading of the recovery is not '### {RECOVER_HEADING}': {heading!r}")
    for where, text in ((f"the section {UPGRADE_HEADING!r}", upgrade), (f"the section {NEW_KEY_HEADING!r}", new_key)):
        if f"{RECOVER_LINK_TEXT}{RECOVER_LINK}" not in squash(text):
            fail(f"{where} lacks the link {RECOVER_LINK_TEXT}{RECOVER_LINK}")


def require_lead(section):
    """The lead has the three paragraphs of design D9.2, line by line."""
    found = lead_paragraphs(section)
    if len(found) != len(LEAD_ITEMS):
        fail(f"the lead of {RECOVER_HEADING!r} needs {len(LEAD_ITEMS)} paragraphs, found {len(found)}: {found!r}")
    for number, (want, have) in enumerate(zip(LEAD_ITEMS, found), 1):
        compare_items(f"paragraph {number} of the lead of {RECOVER_HEADING!r}", want, have)


def require_step(section, number):
    """One step has its first line, its command lines, and its other lines of design D9.2."""
    step = recover_steps(section)[number - 1]
    compare_items(f"step {number} of {RECOVER_HEADING!r}", STEP_ITEMS[number - 1], step_items(step))


def require_tail(section):
    """The line after the steps gives the limit of the copy."""
    compare_items(f"the text after the steps of {RECOVER_HEADING!r}", TAIL_ITEMS, tail_items(section))


def bash_lines(text):
    """Return the command lines of the Bash blocks of a text. A line that ends with a backslash joins the next line."""
    return [line for block in runbook_bash_blocks(text) for line in block.replace("\\\n", "").splitlines()]


def require_copy_command(section):
    """The section has one `docker run`. It reads the pid of `app`, writes no log, and has no network."""
    lines = [line for line in bash_lines(section) if "docker run" in line]
    if len(lines) != 1:
        fail(f"the section {RECOVER_HEADING!r} needs one command with 'docker run', found {len(lines)}")
    for text in (*COPY_FLAGS, PID_TEXT, f"> {REC}; "):
        if text not in lines[0]:
            fail(f"the copy command of {RECOVER_HEADING!r} lacks {text!r}: {lines[0]!r}")


def require_no_key_output(text, where):
    """No command shows or writes the key: `cat`, `tee`, and `echo` never name the key file or the new file.

    The one copy command is the exception. It names `cat` as its entry point.
    """
    spans = runbook_inline_code_spans(text)
    for line in [*bash_lines(text), *spans]:
        if line != COPY_COMMAND and KEY_WORDS.search(line) and KEY_NAMES.search(line):
            fail(f"{where} shows or writes the key: {line!r}")


def require_no_app_change(section):
    """No command of the recovery stops, restarts, or recreates `app`."""
    for line in [*bash_lines(section), *runbook_inline_code_spans(section)]:
        if APP_CHANGE.search(line):
            fail(f"the section {RECOVER_HEADING!r} changes `app` before step {STEP_COUNT}: {line!r}")


def key_block_form_check(upgrade):
    """Return the form check command of the block KEY_BLOCK. The block holds one."""
    match = re.search(rf"^{KEY_BLOCK}\b.*?(?=^[A-Z][^\n]*\(ADR-[^\n]*\):$|\Z)", upgrade, re.MULTILINE | re.DOTALL)
    if match is None:
        fail(f"the section {UPGRADE_HEADING!r} lacks the text block {KEY_BLOCK!r}")
        raise AssertionError(f"the text block {KEY_BLOCK!r} is missing")
    checks = [block for block in runbook_bash_blocks(match.group()) if block.startswith("perl ")]
    if len(checks) != 1:
        fail(f"the text block {KEY_BLOCK!r} needs one form check with 'perl', found {len(checks)}")
    return checks[0]


def require_form_check(section, upgrade):
    """The form check of step 6 equals the form check of the block KEY_BLOCK except the file name. Both give the same outputs."""
    expected = key_block_form_check(upgrade)
    commands = [item[len(CMD):] for item in step_items(recover_steps(section)[5]) if item.startswith(f"{CMD}perl ")]
    if len(commands) != 1 or REC not in commands[0]:
        fail(f"step 6 of {RECOVER_HEADING!r} needs one form check with {REC!r}: {commands!r}")
    command = commands[0].replace(REC, runbook_text.runbook.KEY_FILE_TEXT)
    if command != expected:
        fail(f"the form check of step 6 of {RECOVER_HEADING!r} differs from the block {KEY_BLOCK!r}: {command!r}")
    wrong = runbook_text.runbook.key_form_check_wrong_samples(command, "plc_credential_key")
    if wrong:
        fail(f"the form check of step 6 of {RECOVER_HEADING!r} gives a wrong output for {wrong!r}")


def key_paragraph(upgrade):
    """Return the raw paragraph that follows a failed key check."""
    for paragraph in upgrade.split("\n\n"):
        if "After a failed check" in paragraph:
            return paragraph
    return fail(f"the section {UPGRADE_HEADING!r} lacks the paragraph with 'After a failed check'")


def require_key_check_text(upgrade):
    """The text from the line before the fence of the key check to the paragraph on `perl -v` equals design D10.3."""
    lines = upgrade.splitlines()
    first = next((n for n, line in enumerate(lines) if line.strip() == KEY_TEXT_FIRST), None)
    last = next((n for n, line in enumerate(lines) if line.startswith("1. ")), None)
    if first is None or last is None or last < first:
        fail(f"the section {UPGRADE_HEADING!r} lacks the line {KEY_TEXT_FIRST!r} before step 1")
    found = [line.rstrip() for line in lines[first:last]]
    while found and not found[-1]:
        found.pop()
    compare_items("the key check text", KEY_TEXT_LINES, found)


def require_key_paragraph(upgrade):
    """The paragraph after a failed check keeps `app`, and names the recovery before a new key."""
    flat = squash(key_paragraph(upgrade))
    for text in (KEY_STOP_APP, RECOVER_ADR):
        if text not in flat:
            fail(f"the paragraph after a failed key check lacks {text!r}: {flat!r}")
    recover, new_key = flat.find(RECOVER_LINK), flat.find(NEW_KEY_LINK)
    if recover < 0 or new_key < 0:
        fail(f"the paragraph after a failed key check lacks {RECOVER_LINK!r} or {NEW_KEY_LINK!r}: {flat!r}")
    if recover > new_key:
        fail(f"the link to the recovery does not come before the link to the new key section: {flat!r}")
    if KEY_NO_COPY not in flat:
        fail(f"the paragraph after a failed key check lacks {KEY_NO_COPY!r}: {flat!r}")


def require_new_key_lead(section):
    """The new key section links the recovery before its command that creates a key."""
    link, command = section.find(RECOVER_LINK), section.find(KEY_COMMAND)
    if command < 0:
        fail(f"the section {NEW_KEY_HEADING!r} lacks the command {KEY_COMMAND!r}")
    if not 0 <= link < command:
        fail(f"the link to the recovery does not come before the command that creates a key in {NEW_KEY_HEADING!r}")
    lead = section_lead(section)
    for text in (RECOVER_LINK, NEW_KEY_LEAD_TEXT, RECOVER_ADR, NEW_KEY_LEAD_SENTENCE):
        if text not in lead:
            fail(f"the lead of {NEW_KEY_HEADING!r} lacks {text!r}: {lead!r}")


def require_new_key_return(section):
    """The step that returns to the key check has the first sentence, the two return sentences, and the step 24 sentence."""
    steps = [squash(step) for step in runbook_numbered_steps(section) if RESTART_STEP in step]
    if len(steps) != 1:
        fail(f"the section {NEW_KEY_HEADING!r} needs one step {RESTART_STEP!r}, found {len(steps)}")
    for text in (f"6. {RETURN_FIRST} {RETURN_TEXT}", STEP_24_SENTENCE):
        if text not in steps[0]:
            fail(f"the step {RESTART_STEP!r} of {NEW_KEY_HEADING!r} lacks {text!r}: {steps[0]!r}")


def step_prefix(number, index):
    """Return the start of the message of a step that differs at an item."""
    return f"step {number} of {RECOVER_HEADING!r} differs at item {index}:"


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

    def assertStepFails(self, text, number, message):
        self.assertFails(require_step, text, message, number)

    def change(self, old, new, text=None):
        """Return the section of the recovery with one text replaced, which must occur once."""
        return replace_once(self.recover() if text is None else text, old, new)

    def test_anchor_of_the_recovery_matches_both_links(self):
        require_anchor(self.recover(), self.upgrade(), self.new_key())

    def test_lead_of_the_recovery_equals_the_text_of_the_design(self):
        require_lead(self.recover())

    def test_each_step_of_the_recovery_equals_the_text_of_the_design(self):
        for number in range(1, STEP_COUNT + 1):
            with self.subTest(step=number):
                require_step(self.recover(), number)

    def test_line_after_the_steps_gives_the_limit_of_the_copy(self):
        require_tail(self.recover())

    def test_copy_command_is_the_helper_container_without_log_and_network(self):
        require_copy_command(self.recover())

    def test_form_check_of_step_6_equals_the_form_check_of_the_key_file_block(self):
        require_form_check(self.recover(), self.upgrade())

    def test_no_command_of_the_runbook_shows_or_writes_the_key(self):
        require_no_key_output(path_text.RUNBOOK.read_text(encoding="utf-8"), "the runbook")

    def test_no_command_of_the_recovery_changes_app(self):
        require_no_app_change(self.recover())

    def test_paragraph_after_the_fence_of_the_key_check_names_the_recovery_first(self):
        require_key_paragraph(self.upgrade())

    def test_key_check_text_equals_the_approved_text(self):
        require_key_check_text(self.upgrade())

    def test_new_key_section_links_the_recovery_before_it_creates_a_key(self):
        require_new_key_lead(self.new_key())

    def test_new_key_section_returns_to_the_key_check_and_names_step_24(self):
        require_new_key_return(self.new_key())

    def test_negative_case_wrong_heading_fails(self):
        text = self.recover().replace(f"### {RECOVER_HEADING}", f"### {RECOVER_HEADING} now", 1)
        self.assertFails(require_anchor, text, f"the heading of the recovery is not '### {RECOVER_HEADING}'",
                         self.upgrade(), self.new_key())

    def test_negative_case_missing_step_fails(self):
        text = self.change("9. Run the check", "Run the check")
        self.assertFails(recover_steps, text, f"the section {RECOVER_HEADING!r} needs {STEP_COUNT} numbered steps")

    def test_negative_case_1_copy_command_without_a_flag_fails(self):
        for flag in COPY_FLAGS:
            with self.subTest(flag=flag):
                text = self.change(f" {flag}", "")
                self.assertFails(require_copy_command, text, f"the copy command of {RECOVER_HEADING!r} lacks {flag!r}")

    def test_negative_case_2_copy_command_names_the_backup_service_fails(self):
        text = self.change(PID_TEXT, PID_TEXT.replace("-q app", "-q backup"))
        self.assertFails(require_copy_command, text, f"the copy command of {RECOVER_HEADING!r} lacks {PID_TEXT!r}")

    def test_negative_case_2_copy_command_writes_into_a_fixed_file_fails(self):
        text = self.change(f"> {REC}; ", '> "$RECIPE_SECRETS_DIR/plc_credential_key.recovered"; ')
        self.assertFails(require_copy_command, text, f"the copy command of {RECOVER_HEADING!r} lacks {f'> {REC}; '!r}")

    def test_negative_case_2_step_5_with_another_pid_or_file_fails(self):
        text = self.change(PID_TEXT, PID_TEXT.replace("-q app", "-q backup"))
        self.assertStepFails(text, 5, step_prefix(5, 2))

    def test_negative_case_3_copy_command_ends_with_cat_fails(self):
        text = self.change(COPY_COMMAND, f"{COPY_COMMAND} && cat {REC}")
        self.assertFails(require_no_key_output, text, "shows or writes the key", "the recovery")

    def test_negative_case_3_move_ends_with_cat_fails(self):
        text = self.change(r"""&& printf 'moved\n'; fi""", r"""&& printf 'moved\n' && cat """ + f"{KEY_FILE}; fi")
        self.assertFails(require_no_key_output, text, "shows or writes the key", "the recovery")

    def test_negative_case_3_cat_tee_echo_of_the_key_in_the_runbook_fail(self):
        for command in (f"cat {KEY_FILE}", f"echo $(< {KEY_FILE})", f"printf x | tee {KEY_FILE}",
                        "docker compose exec app cat /run/secrets/plc_credential_key", f"cat {REC}"):
            with self.subTest(command=command):
                text = f"{path_text.RUNBOOK.read_text(encoding='utf-8')}\n\n```bash\n{command}\n```\n"
                self.assertFails(require_no_key_output, text, "the runbook shows or writes the key", "the runbook")
        span = f"{path_text.RUNBOOK.read_text(encoding='utf-8')}\n\nRun `cat {KEY_FILE}` now.\n"
        self.assertFails(require_no_key_output, span, "the runbook shows or writes the key", "the runbook")

    def test_negative_case_4_step_1_without_the_check_of_root_or_the_directory_fails(self):
        for old in ('test "$(id -u)" = 0 && ', 'test -d "${RECIPE_SECRETS_DIR:?}" && '):
            with self.subTest(old=old):
                self.assertStepFails(self.change(old, ""), 1, step_prefix(1, 2))

    def test_negative_case_5_step_5_says_that_the_key_is_lost_fails(self):
        text = self.change("keep `app` running and keep the file. Fix the cause. Then do steps 4 and 5 again.",
                           "the key is lost.")
        self.assertStepFails(text, 5, step_prefix(5, 3))

    def test_negative_case_6_step_6_keeps_the_file_after_invalid_fails(self):
        text = self.change("the copy read an empty or a bad key file from `app`. Check the earlier files as the lead says.",
                           "keep the file and continue.")
        self.assertStepFails(text, 6, step_prefix(6, 3))

    def test_negative_case_7_step_7_names_the_old_file_name_fails(self):
        text = self.change(OWNER_COMMAND, OWNER_COMMAND.replace(REC, '"$RECIPE_SECRETS_DIR/plc_credential_key.recovered"'))
        self.assertStepFails(text, 7, step_prefix(7, 2))

    def test_negative_case_7_step_8_swaps_the_names_of_the_move_fails(self):
        text = self.change(f"mv -f -- {REC} {KEY_FILE}", f"mv -f -- {KEY_FILE} {REC}")
        self.assertStepFails(text, 8, step_prefix(8, 2))

    def test_negative_case_7_step_8_without_the_guard_fails(self):
        move = f"mv -f -- {REC} {KEY_FILE} " + r"""&& printf 'moved\n'"""
        self.assertStepFails(self.change(MOVE_COMMAND, move), 8, step_prefix(8, 2))

    def test_negative_case_8_stop_of_app_before_step_1_fails(self):
        text = self.change("1. Go to the directory", "Run `docker compose stop app`.\n\n1. Go to the directory")
        self.assertFails(require_no_app_change, text, "changes `app` before step 9")

    def test_negative_case_8_restart_of_app_before_step_9_fails(self):
        text = self.change(DELETE_COMMAND, f"{DELETE_COMMAND}\n   docker compose restart app")
        self.assertFails(require_no_app_change, text, "changes `app` before step 9")

    def test_negative_case_9_lead_says_to_continue_with_a_valid_key_fails(self):
        text = self.change("When a file gives `valid`, set `recovered` to its name and continue at step 7.",
                           "Continue also when it gives a valid key.")
        self.assertFails(require_lead, text, f"paragraph 3 of the lead of {RECOVER_HEADING!r} differs at item 2")

    def test_negative_case_9_key_paragraph_without_no_copy_holds_the_key_fails(self):
        text = replace_once(self.upgrade(), f"recover the key {KEY_NO_COPY},", "recover the key,")
        self.assertFails(require_key_paragraph, text, f"lacks {KEY_NO_COPY!r}")

    def test_negative_case_9_key_paragraph_differs_fails(self):
        text = replace_once(self.upgrade(), "For a copy of the key file, see", "For a copy of the file, see")
        self.assertFails(require_key_check_text, text, "the key check text differs at item 12")

    def test_negative_case_key_check_text_with_one_changed_line_fails(self):
        for old, new in (("The check runs before", "The check may run before"), (" = valid;", " = invalid;"),
                         ("Ask the owner", "Ask an owner"), ("Install Perl from", "Install Python from"),
                         (KEY_FENCE, KEY_FENCE.split("; ")[0])):
            with self.subTest(old=old):
                self.assertFails(require_key_check_text, replace_once(self.upgrade(), old, new),
                                 "the key check text differs at item")

    def test_negative_case_10_step_1_without_the_second_check_fails(self):
        sub = STEP_ITEMS[0][2]
        self.assertStepFails(self.change(sub, ""), 1, f"step 1 of {RECOVER_HEADING!r} needs 3 items, found 2")

    def test_negative_case_10_step_1_goes_on_to_step_2_after_a_pass_fails(self):
        text = self.change("leave this section and continue at the place where the check failed.", "continue at step 2.")
        self.assertStepFails(text, 1, step_prefix(1, 3))

    def test_negative_case_11_step_2_without_the_check_of_the_earlier_files_fails(self):
        text = self.change("no `app` runs. Check the earlier files as the lead says.", "no `app` runs.")
        self.assertStepFails(text, 2, step_prefix(2, 3))

    def test_negative_case_11_step_6_without_the_check_of_the_earlier_files_fails(self):
        text = self.change("from `app`. Check the earlier files as the lead says.", "from `app`.")
        self.assertStepFails(text, 6, step_prefix(6, 3))

    def test_negative_case_11_lead_without_the_check_of_the_earlier_files_fails(self):
        text = self.change("Before you leave this section without a key, check", "Check")
        self.assertFails(require_lead, text, f"paragraph 3 of the lead of {RECOVER_HEADING!r} differs at item 1")

    def test_negative_case_12_lead_without_the_sentence_for_a_new_shell_fails(self):
        text = self.change(" In a new shell, set `recovered` the same way.", "")
        self.assertFails(require_lead, text, f"paragraph 3 of the lead of {RECOVER_HEADING!r} differs at item 2")

    def test_negative_case_lead_without_the_keep_app_rule_fails(self):
        text = self.change(f"{STOP_APP} before step 9.", "Stop `app` before step 9.")
        self.assertFails(require_lead, text, f"paragraph 1 of the lead of {RECOVER_HEADING!r} differs at item 3")

    def test_negative_case_step_9_names_the_wrong_installation_fails(self):
        text = self.change("On an installation of 0.10.0", "On an installation of 0.9.0")
        self.assertStepFails(text, 9, step_prefix(9, 2))

    def test_negative_case_text_after_the_steps_is_dropped_fails(self):
        text = self.change(TAIL_ITEMS[0], "")
        self.assertFails(require_tail, text, f"the text after the steps of {RECOVER_HEADING!r} needs 1 items, found 0")

    def test_negative_case_form_check_of_step_6_differs_from_the_key_file_block_fails(self):
        text = self.change(r"\n?\z/", r"\n?$/")
        self.assertFails(require_form_check, text, f"the form check of step 6 of {RECOVER_HEADING!r} differs from the block",
                         self.upgrade())

    def test_negative_case_form_check_of_the_key_file_block_gives_a_wrong_output_fails(self):
        command = f"perl -e '{runbook_text.runbook.KEY_FORM_PROGRAM}' < {KEY_FILE_TEXT}"
        upgrade = replace_once(self.upgrade(), f"\n{command}\n", f"\n{command.replace(chr(92) + 'n?' + chr(92) + 'z/', chr(92) + 'n?$/')}\n")
        text = self.change(r"\n?\z/", r"\n?$/")
        self.assertFails(require_form_check, text, "gives a wrong output", upgrade)

    def test_negative_case_key_check_text_without_the_keep_app_rule_fails(self):
        text = replace_once(self.upgrade(), f"After a failed check, {KEY_STOP_APP}.", "After a failed check, stop `app`.")
        self.assertFails(require_key_paragraph, text, f"lacks {KEY_STOP_APP!r}")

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
        self.assertFails(require_new_key_return, text, f"lacks {STEP_24_SENTENCE!r}")

    def test_negative_case_wrong_return_text_in_step_6_or_step_9_fails(self):
        for old, new in (("On an installation of 0.8.0 or 0.9.0", "On an installation of 0.9.0"),
                         ("it is before step 1 of [Upgrade](#upgrade)", "it is before step 5 of [Upgrade](#upgrade)")):
            with self.subTest(old=old):
                self.assertFails(require_new_key_return, self.change(old, new, self.new_key()), "lacks")
                self.assertStepFails(self.change(old, new), 9, step_prefix(9, 2))

    def test_negative_case_old_return_text_of_step_6_fails(self):
        text = self.change(RETURN_FIRST, "Start the upgrade again at the check before step 1 of [Upgrade](#upgrade).",
                           self.new_key())
        self.assertFails(require_new_key_return, text, f"needs one step {RESTART_STEP!r}, found 0")

    def test_negative_case_new_key_lead_with_the_old_sentence_fails(self):
        text = self.new_key().replace(NEW_KEY_LEAD_SENTENCE, "Continue only when it gives no valid key (ADR-0238 (o)).", 1)
        self.assertFails(require_new_key_lead, text, f"the lead of {NEW_KEY_HEADING!r} lacks {NEW_KEY_LEAD_SENTENCE!r}")


if __name__ == "__main__":
    unittest.main()
