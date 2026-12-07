"""Check the key check text and the new key section of the runbook without Docker.

The checks read the section "Upgrade" and the subsection of NEW_KEY_HEADING of `docs/ops/runbook.md`.
The prepared shell and key check match their approved text line by line.
The new key section matches the approved text line by line. No test runs a command of the runbook.
The runbook has no recovery of the key from the running app (ADR-0238 (o)).
Every negative case changes one item of the key check text, of the new key section, or of the runbook.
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

fail = path_text.fail
read_section = path_text.read_section
replace_once = path_text.replace_once
UPGRADE_HEADING = path_text.UPGRADE_HEADING
runbook_bash_blocks = runbook_text.runbook_bash_blocks
runbook_inline_code_spans = runbook_text.runbook_inline_code_spans


RECOVER_HEADING = "Recover the PLC credential key from the running app"
NEW_KEY_HEADING = "Create a new PLC credential key"
KEY_FILE_TEXT = runbook_text.runbook.KEY_FILE_TEXT
KEY_FENCE = (f"if ! test -L {KEY_FILE_TEXT} && test -f {KEY_FILE_TEXT} && test -s {KEY_FILE_TEXT}; then "
             r"printf 'exit 0\n'; else printf 'exit 1\n'; fi")
KEY_BLOCK = "Key file of step 6"
KEY_CHECK_LEAD = "Before step 1, run the check of the PLC credential key as `root`:"
KEY_TEXT_LAST = "Install Perl from the distribution if the command fails."
SHELL_MOUNT_CHECK = (
    "test \"$(docker inspect --format '{{range .Mounts}}{{if eq .Destination \"/run/secrets/login_hmac_key\"}}"
    "{{.Source}}{{end}}{{end}}' \"$id\")\" = \"$RECIPE_SECRETS_DIR/login_hmac_key\""
)
SHELL_COMMAND = (
    "unset RECIPE_SECRETS_DIR && id=$(docker ps -q --filter label=com.docker.compose.project=recipe-editor "
    "--filter label=com.docker.compose.service=app) && "
    "dir=$(docker inspect --format '{{index .Config.Labels \"com.docker.compose.project.working_dir\"}}' \"$id\") && "
    'test -n "$dir" && cd -- "$dir" && . ./.env && test -n "${RECIPE_SECRETS_DIR:-}" && '
    + SHELL_MOUNT_CHECK + r""" && printf 'loaded %s\n' "$PWD" || printf 'not loaded\n'"""
)
SHELL_TEXT_LINES = (
    "Do each run of the key check and each upgrade with the runbook of an older tag in one shell of `root` (ADR-0242 (a)).",
    "Before each of them, prepare that shell with this command:", "",
    "```bash", SHELL_COMMAND, "```", "",
    "The command prints `loaded` only when that `.env` names the directory of the secret files that the running `app` mounts.",
    "Continue only when the output is `loaded` and the directory of the running `app`.",
    "After `not loaded` or no output, run no key check and no runbook of an older tag.", "",
    "After `not loaded`, the shell can keep a value of `RECIPE_SECRETS_DIR`. Do not use that value.",
    "This stop is not a failed key check. Fix the cause. Then run the command again.",
    "When you cannot fix the cause, stop the upgrade and keep `app` running.",
)
KEY_TEXT_FIRST = SHELL_TEXT_LINES[0]
PREPARE_AGAIN = "Prepare the shell again with the command above."
KEY_TEXT_LINES = (
    *SHELL_TEXT_LINES, "", KEY_CHECK_LEAD, "", "```bash", KEY_FENCE, "```", "",
    "The check passes only when the output is `exit 0`. Stop the upgrade when the check fails.",
    "The check runs before any change of `.env` or of the database.", "",
    "When the output has no line `exit`, the shell did not run the check, "
    "for example without the variable `RECIPE_SECRETS_DIR`.",
    f"{PREPARE_AGAIN} Then run the check again.", "",
    "After a failed check, do not stop, restart, or recreate `app`.",
    "For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site).",
    ("Then do step 1 of [Create a new PLC credential key](#create-a-new-plc-credential-key). "
    "Step 1 restores and checks the key file of each copy."),
    "Do the other steps of that section only when no copy passes step 1.", "",
    ("One operator does this check and that section. "
    "No other person writes to `RECIPE_SECRETS_DIR` during that time (ADR-0238 (s))."), "",
    'After the check passes, do steps 1 to 3 of the text block "Key file of step 6" (ADR-0238 (p)).',
    "Continue only when step 2 prints `valid` and step 3 prints `400 65532`.",
    "After `invalid`, do the steps of a failed check above.",
    "After another output, fix the cause. Then run the check and do steps 1 to 3 again.",
    "When you cannot fix the cause, do the steps of a failed check above.",
    "A regular file that passes also passes the size check, the line count, and the owner check of the runbook of an older tag.", "",
    'Before step 1, do the check of the text block "Manifest key file before step 1" and run the "Probe of the previous image".',
    "Both are after step 24. An upgrade from 0.10.1 creates no secret file (ADR-0242 (e)).", "",
    'Before step 1, also run `perl -v`. The form check of the text block "Key file of step 6" needs it. '
    + KEY_TEXT_LAST,
)

NEW_KEY_KEY_PATH = '"${RECIPE_SECRETS_DIR:?}/plc_credential_key"'
NEW_KEY_APP_ID = (
    '$(docker ps -q --filter label=com.docker.compose.project=recipe-editor '
    '--filter label=com.docker.compose.service=app)'
)
NEW_KEY_MOUNT_CHECK = SHELL_MOUNT_CHECK.replace('"$id"', f'"{NEW_KEY_APP_ID}"')
NEW_KEY_SHELL_COMMAND = (
    'unset RECIPE_SECRETS_DIR && . ./.env && test -n "${RECIPE_SECRETS_DIR:-}" && '
    + NEW_KEY_MOUNT_CHECK + r""" && printf 'loaded %s\n' "$PWD" || printf 'not loaded\n'"""
)
NEW_KEY_SHELL_LEAD = (
    "Run steps 1, 3, and 4 as `root` in one shell. "
    "First prepare that shell for the place where the check failed (ADR-0242 (a)):"
)
NEW_KEY_STOP_ITEM = (
    '- Step 4 of the text block "Key file of step 6" stopped step 6 of [Upgrade](#upgrade).',
    '  Then run the command below in the directory `deploy/` of the new release.',
)
NEW_KEY_STEP_6_FIRST_PREPARE = (
    "     Prepare the shell of `root` with the command before step 1 of [Upgrade](#upgrade). "
    "Continue only after `loaded`."
)
NEW_KEY_STEP_6_NEW_DIRECTORY = "     Change into the directory `deploy/` of the new release."
NEW_KEY_STEP_6_COMMAND = " Run the command at the start of this section there."
NEW_KEY_FREE_COMMAND = (
    f"if test -e {NEW_KEY_KEY_PATH} || test -L {NEW_KEY_KEY_PATH}; "
    'then kept=$(mktemp -d "${RECIPE_SECRETS_DIR:?}/plc_credential_key.kept.XXXXXX") '
    f'&& mv -T -- {NEW_KEY_KEY_PATH} "${{kept:?}}/plc_credential_key" '
    r"&& printf 'moved %s\n' " + '"$kept"; ' + r"else printf 'free\n'; fi"
)
NEW_KEY_FORM_PROGRAM = (
    r"""my $d = ""; while (1) { my $n = sysread STDIN, $d, 4096, length $d; """
    r"""defined $n or do { print "unreadable\n"; exit 1 }; $n or last } """
    r'print $d =~ /\A[0-9a-f]{64}\n?\z/ ? "valid\n" : "invalid\n"'
)
NEW_KEY_CREATE_COMMAND = (
    'new=$(mktemp "${RECIPE_SECRETS_DIR:?}/plc_credential_key.new.XXXXXX") '
    '&& openssl rand -hex 32 > "${new:?}" '
    f"""&& test "$(perl -e '{NEW_KEY_FORM_PROGRAM}' < "${{new:?}}")" = valid """
    '&& chown 65532 "${new:?}" && chmod 0400 "${new:?}" '
    f'&& ln -T -- "${{new:?}}" {NEW_KEY_KEY_PATH} && rm -- "${{new:?}}" '
    r"&& printf 'created\n'"
)
NEW_KEY_QUERY = """docker compose exec -T -u postgres db psql -d recipe -v ON_ERROR_STOP=1 <<'SQL'
SELECT machine.code
FROM plc_connection
JOIN machine ON machine.id = plc_connection.machine_id
WHERE plc_connection.password_sealed IS NOT NULL
  AND machine.archived_at IS NULL
ORDER BY machine.code;
SQL"""
NEW_KEY_STEP_6_RETURN = '   - Step 4 of the text block "Key file of step 6" stopped step 6 of "Upgrade".'
NEW_KEY_STEP_1_PASS = (
    "   4. When step 2 prints `valid` and step 3 prints `400 65532`, the copy passes. "
    "Go back to the place that step 6 names. Do not do steps 2 to 7 of this section."
)
NEW_KEY_STEP_1_FAIL = (
    "   5. When step 2 prints `invalid`, or step 3 prints an output that starts with `777`, the copy fails. "
    "Try the next copy from sub-step 1. Do not restore a copy a second time."
)
NEW_KEY_STEP_1_RESTORE_ERROR = (
    "      After an error of the restore in sub-step 2, fix the cause. "
    "Then do sub-steps 1 and 2 again for the same copy."
)
NEW_KEY_ITEMS = (
    f"### {NEW_KEY_HEADING}", "",
    "A new key cannot open a stored PLC password of the old key. A person must enter each live machine's stored password again.",
    "One operator does this section. No other person writes to `RECIPE_SECRETS_DIR` during this section (ADR-0238 (s)).", "",
    NEW_KEY_SHELL_LEAD, "",
    "- The check before step 1 of [Upgrade](#upgrade) or before the runbook of an older tag failed.",
    "  Then prepare the shell of `root` with the command before step 1 of [Upgrade](#upgrade).",
    *NEW_KEY_STOP_ITEM, "",
    "```bash", NEW_KEY_SHELL_COMMAND, "```", "",
    "Continue only when the output is `loaded` and the right directory.",
    ("For the first item, it is the directory of the running `app`. "
     "For the second item, it is the directory `deploy/` of the new release."),
    ("After `not loaded` or no output, run no step of this section. "
     "Do not use a value of `RECIPE_SECRETS_DIR` that the shell keeps."),
    "Fix the cause. Then prepare the shell again. When you cannot fix the cause, keep `app` running and tell the owner.", "",
    "1. Search each copy of the secret files for the key file `plc_credential_key`.",
    "   For a copy of the key file, see [Copy the backups off site](#copy-the-backups-off-site).",
    "   When `plc_credential_key` is a symbolic link, write down the file that the link names.",
    "   That file is also a copy of the key file.",
    "   Try the key file of each copy once. For each copy, do these sub-steps:",
    "   1. Run the command of step 3 until it prints `free`.",
    ("   2. Restore only the key file of that copy to `RECIPE_SECRETS_DIR`, as a regular file "
    "with the name `plc_credential_key`. Restore no other file."),
    f'   3. Do steps 1 to 3 of the text block "{KEY_BLOCK}" on that file. Do not do its step 4.',
    NEW_KEY_STEP_1_PASS,
    NEW_KEY_STEP_1_FAIL,
    ("   6. After `unreadable`, another output, or an error of a command of sub-step 3, fix the cause. "
    "Then do sub-step 3 again on the same file."),
    NEW_KEY_STEP_1_RESTORE_ERROR,
    "      A restore that gave an error does not count as the one try of that copy.",
    "      When you cannot fix the cause, the copy fails. Try the next copy from sub-step 1.", "",
    "   Continue at step 2 only when each copy failed or no copy exists (ADR-0236 (c)).",
    "2. Tell the persons with the permission `MachineManage` to enter no PLC password until the upgrade ends.",
    "3. Free the name `plc_credential_key`. The command never deletes or overwrites a file or a directory.",
    "   The output is `free`, or `moved` and the name of a new directory:", "",
    "```bash", NEW_KEY_FREE_COMMAND, "```", "",
    "After `moved`, the moved file can hold the real key, for example a key with CRLF line ends.",
    "Keep that directory. Give the owner its name. Then run the command again.", "",
    "After the output `free` in sub-step 1 of step 1, go back to sub-step 2 of step 1.",
    "After the output `free` in step 3, give the owner the name of each copy that failed in step 1.",
    "Also give the owner the output that made each of those copies fail.",
    "Continue at step 4 only when the output is `free` and the owner agrees to a new key.", "",
    "When the command prints no word, it failed. Keep every file. Fix the cause. Then run the command again.",
    "When you cannot fix the cause, stop the upgrade. Keep `app` running, and tell the owner.", "",
    "4. Create the new key on purpose, in the form of step 2 of [Create the secret files](#create-the-secret-files).",
    "   The command writes the key into a new private file and checks its form.",
    '   It sets the owner `65532` and the mode `0400`, as in step 7 of "Create the secret files".',
    "   Then `ln -T` gives the file the name `plc_credential_key`. The output is `created`:", "",
    "```bash", NEW_KEY_CREATE_COMMAND, "```", "",
    "When the command prints no word, it failed. Keep every file. Fix the cause. Then do steps 3 and 4 again.",
    "A failed try can leave a file `plc_credential_key.new.*`. Keep it until the owner decides.", "",
    "5. Run the query below. Keep the list.", "",
    "```bash", *NEW_KEY_QUERY.splitlines(), "```", "",
    "The list holds only live machines with stored passwords, and no route opens any unreadable password "
    "that an archived machine keeps (ADR-0237).", "",
    "6. Run the check of the PLC credential key again, at the place where it failed. Do the one item that applies:",
    "   - The check failed before step 1 of [Upgrade](#upgrade) or before the runbook of an older tag.",
    NEW_KEY_STEP_6_FIRST_PREPARE,
    f'     Run the check in that shell. Then do steps 1 to 3 of the text block "{KEY_BLOCK}".',
    NEW_KEY_STEP_6_RETURN,
    NEW_KEY_STEP_6_NEW_DIRECTORY + NEW_KEY_STEP_6_COMMAND + " Continue only after `loaded`.",
    "     Then go back to step 1 of that block. Do not run the check of the PLC credential key.",
    '     Steps 1 to 5 of "Upgrade" are done, and that `.env` holds the new tag.', "",
    "   The new `app` reads the new key at its start (ADR-0236 (d)).",
    "   After the last step of the upgrade, go back to step 7 of this section.",
    "   On an installation before 0.10.1, that last step is step 24 of the upgrade to 0.10.2.",
    "7. Tell the persons with the permission `MachineManage` that the stop in step 2 ends now.",
    "   After the upgrade, a person with `MachineManage` enters the PLC password again in the connection form of each listed machine.",
    "",
    "Until a person enters the password again, the connection document of a listed machine gives `500 E-WEB-014` (ADR-0236 (da)).",
)

KEY_WORDS = re.compile(r"(?<![\w-])(?:cat|tee|echo)(?![\w-])")
KEY_NAMES = re.compile(r"plc_credential_key|\$\{?new\b")
RECOVERY_TEXTS = (RECOVER_HEADING, "plc_credential_key.recovered.", "plc_credential_key.empty.")


def slug(heading):
    """Return the anchor of a heading as the Markdown renderer makes it."""
    return re.sub(r"[^a-z0-9 -]", "", heading.lower()).replace(" ", "-")


RECOVER_LINK = f"(#{slug(RECOVER_HEADING)})"
NEW_KEY_LINK = f"[{NEW_KEY_HEADING}](#{slug(NEW_KEY_HEADING)})"
KEY_BLOCK_LABEL = "Key file of step 6 (ADR-0236):"
KEY_BLOCK_LEAD_LINES = (
    KEY_BLOCK_LABEL,
    "The new `app` refuses to start when the file `plc_credential_key` is missing or has a wrong form.",
    "This block checks the existing file and creates no key. Run the steps before step 8, so `docker compose up` "
    "finds the file. The form check runs `perl` on the Docker host.",
    "Never replace an existing file. A new key makes every stored PLC password unreadable.", "",
)


def compare_items(where, expected, found):
    """Fail at the first item of a list of lines that differs from the expected list."""
    if len(found) != len(expected):
        fail(f"{where} needs {len(expected)} items, found {len(found)}: {found!r}")
    for index, (want, have) in enumerate(zip(expected, found), 1):
        if want != have:
            fail(f"{where} differs at item {index}: expected {want!r}, found {have!r}")


def bash_lines(text):
    """Return the command lines of the Bash blocks of a text. A line that ends with a backslash joins the next line."""
    return [line for block in runbook_bash_blocks(text) for line in block.replace("\\\n", "").splitlines()]


def require_no_key_output(text, where):
    """No command shows or writes the key: `cat`, `tee`, and `echo` never name the key file or the new file."""
    spans = runbook_inline_code_spans(text)
    for line in [*bash_lines(text), *spans]:
        if KEY_WORDS.search(line) and KEY_NAMES.search(line):
            fail(f"{where} shows or writes the key: {line!r}")


def require_no_recovery(text):
    """The runbook has no recovery section, no anchor of it, and no file name that the recovery left."""
    for found in (*RECOVERY_TEXTS, RECOVER_LINK):
        if found in text:
            fail(f"the runbook still names the recovery of the key: {found!r}")


def require_key_check_text(upgrade):
    """Check the approved text from the prepared shell to the paragraph on `perl -v`."""
    lines = upgrade.splitlines()
    first = next((n for n, line in enumerate(lines) if line == KEY_TEXT_FIRST), None)
    last = next((n for n, line in enumerate(lines) if line.startswith("1. ")), None)
    if first is None or last is None or last < first:
        fail(f"the section {UPGRADE_HEADING!r} lacks the line {KEY_TEXT_FIRST!r} before step 1")
    found = lines[first:last]
    while found and not found[-1]:
        found.pop()
    compare_items("the key check text", KEY_TEXT_LINES, found)


def require_key_block_lead(upgrade):
    """The lines from the label of the block "Key file of step 6" up to its step 1 equal design D11.3 and one blank line."""
    lines = upgrade.splitlines()
    first = next((n for n, line in enumerate(lines) if line == KEY_BLOCK_LABEL), None)
    last = next((n for n, line in enumerate(lines) if first is not None and n > first and line.startswith("1. ")), None)
    if first is None or last is None:
        fail(f"the section {UPGRADE_HEADING!r} lacks the label {KEY_BLOCK_LABEL!r} before a step 1")
    compare_items("the lead of the key file block", KEY_BLOCK_LEAD_LINES, lines[first:last])


def require_new_key_section(section):
    """Compare the new key section with the approved text. Run no command of that section."""
    found = section.splitlines()
    while found and not found[-1]:
        found.pop()
    compare_items(f"the section {NEW_KEY_HEADING!r}", NEW_KEY_ITEMS, found)


class PlcKeyRecoveryTextTests(unittest.TestCase):
    def upgrade(self):
        return read_section(UPGRADE_HEADING, 3)

    def new_key(self):
        return read_section(NEW_KEY_HEADING, 3)

    def runbook(self):
        return path_text.RUNBOOK.read_text(encoding="utf-8")

    def assertFails(self, check, text, message, *args):
        with self.assertRaisesRegex(AssertionError, re.escape(message)):
            check(text, *args)

    def test_no_command_of_the_runbook_shows_or_writes_the_key(self):
        require_no_key_output(self.runbook(), "the runbook")

    def test_runbook_has_no_recovery_of_the_key(self):
        require_no_recovery(self.runbook())

    def test_key_check_text_equals_the_approved_text(self):
        require_key_check_text(self.upgrade())

    def test_negative_case_missing_or_misplaced_shell_text_fails(self):
        upgrade = self.upgrade()
        require_key_check_text(upgrade)
        shell_text = "\n".join((*SHELL_TEXT_LINES, "", ""))
        without_shell = replace_once(upgrade, shell_text)
        self.assertFails(require_key_check_text, without_shell, "lacks the line")
        key_fence = f"```bash\n{KEY_FENCE}\n```\n\n"
        misplaced = replace_once(without_shell, key_fence, key_fence + shell_text)
        self.assertFails(require_key_check_text, misplaced, "the key check text needs")

    def test_negative_case_changed_shell_text_or_command_fails(self):
        upgrade = self.upgrade()
        require_key_check_text(upgrade)
        for old, new in (
                ("unset RECIPE_SECRETS_DIR && ", ""),
                ('index .Config.Labels "com.docker.compose.project.working_dir"', ".Config.WorkingDir"),
                ('test -n "${RECIPE_SECRETS_DIR:-}" && ', ""),
                (SHELL_MOUNT_CHECK + " && ", ""),
                (SHELL_MOUNT_CHECK, SHELL_MOUNT_CHECK.replace("login_hmac_key", "plc_credential_key")),
                (" Do not use that value.", ""),
                ("Do not use that value.", "The command unsets `RECIPE_SECRETS_DIR`."),
                ('cd -- "$dir"', 'cd -- "$new_release/deploy"')):
            with self.subTest(old=old, new=new):
                self.assertFails(require_key_check_text, replace_once(upgrade, old, new),
                                 "the key check text differs at item")
        no_older_tag = replace_once(upgrade, " and each upgrade with the runbook of an older tag", "")
        self.assertFails(require_key_check_text, no_older_tag, "lacks the line")

    def test_key_block_lead_equals_the_text_of_the_design(self):
        require_key_block_lead(self.upgrade())

    def test_negative_case_key_block_lead_with_one_changed_line_fails(self):
        for old, new in ((KEY_BLOCK_LEAD_LINES[1], "The new `app` creates the file `plc_credential_key` when it is missing."),
                         ("checks the existing file and creates", "checks the existing file. It creates"),
                         ("Run the steps before step 8", "Run the steps before step 9"),
                         ("The form check runs `perl`", "The form check runs `openssl`"),
                         (KEY_BLOCK_LEAD_LINES[3] + "\n", "")):
            with self.subTest(old=old):
                self.assertFails(require_key_block_lead, replace_once(self.upgrade(), old, new),
                                 "the lead of the key file block")

    def test_negative_case_key_block_lead_with_an_added_line_fails(self):
        for old, new in ((KEY_BLOCK_LEAD_LINES[3] + "\n\n1. ", KEY_BLOCK_LEAD_LINES[3] + "\nContinue after `invalid`.\n\n1. "),
                         (KEY_BLOCK_LEAD_LINES[3] + "\n\n1. ", KEY_BLOCK_LEAD_LINES[3] + "\n\n\n1. "),
                         (KEY_BLOCK_LEAD_LINES[3] + "\n\n1. ", KEY_BLOCK_LEAD_LINES[3] + "\n1. ")):
            with self.subTest(new=new):
                self.assertFails(require_key_block_lead, replace_once(self.upgrade(), old, new),
                                 "the lead of the key file block needs")

    def test_negative_case_key_block_step_4_without_the_link_to_the_new_key_section_fails(self):
        block = runbook_text.UpgradeStepSixKeyFileRunbookTests()
        link_line = runbook_text.runbook.KEY_BLOCK_STEPS[-2]
        self.assertIn(NEW_KEY_LINK, link_line)
        for new in (link_line.replace(NEW_KEY_LINK, "the new-key section") + "\n",
                    link_line.replace(" Keep `app` running.", "") + "\n", ""):
            with self.subTest(new=new):
                with self.assertRaisesRegex(AssertionError, "differs from the approved text"):
                    block.require_existing_key_file_checks(replace_once(self.runbook(), link_line + "\n", new))

    def test_new_key_section_equals_the_text_of_the_design(self):
        require_new_key_section(self.new_key())

    def test_negative_case_cat_tee_echo_of_the_key_in_the_runbook_fail(self):
        key_file = '"$RECIPE_SECRETS_DIR/plc_credential_key"'
        for command in (f"cat {key_file}", f"echo $(< {key_file})", f"printf x | tee {key_file}",
                        "docker compose exec app cat /run/secrets/plc_credential_key", 'cat "${new:?}"'):
            with self.subTest(command=command):
                text = f"{self.runbook()}\n\n```bash\n{command}\n```\n"
                self.assertFails(require_no_key_output, text, "the runbook shows or writes the key", "the runbook")
        span = f"{self.runbook()}\n\nRun `cat {key_file}` now.\n"
        self.assertFails(require_no_key_output, span, "the runbook shows or writes the key", "the runbook")

    def test_negative_case_runbook_with_the_recovery_heading_fails(self):
        text = f"{self.runbook()}\n### {RECOVER_HEADING}\n"
        self.assertFails(require_no_recovery, text, f"still names the recovery of the key: {RECOVER_HEADING!r}")

    def test_negative_case_runbook_with_the_recovery_anchor_fails(self):
        text = f"{self.runbook()}\nSee [Recover]{RECOVER_LINK}.\n"
        self.assertFails(require_no_recovery, text, f"still names the recovery of the key: {RECOVER_LINK!r}")

    def test_negative_case_runbook_with_a_file_of_the_recovery_fails(self):
        for name in ("plc_credential_key.recovered.", "plc_credential_key.empty."):
            with self.subTest(name=name):
                text = f'{self.runbook()}\n\n```bash\nrm -f "${{RECIPE_SECRETS_DIR:?}}"/{name}*\n```\n'
                self.assertFails(require_no_recovery, text, f"still names the recovery of the key: {name!r}")

    def test_negative_case_key_check_text_with_one_changed_line_fails(self):
        for old, new in (("The check runs before", "The check may run before"),
                         (PREPARE_AGAIN, "Load `.env` again with `. ./.env`."),
                         ("Then do step 1 of", "Then do step 2 of"),
                         ("Do the other steps of that section only", "Do the other steps of that section also"),
                         ("this check and that section", "this check and these sections"),
                         ("do steps 1 to 3 of the text block", "do step 2 of the text block"),
                         ("Continue only when step 2 prints `valid` and step 3 prints `400 65532`.",
                          ("Continue only when step 2 prints `valid`. "
                          "A valid file also passes the size check and the line count of the older runbook.")),
                         ("Continue only when step 2 prints", "Continue when step 2 prints"),
                         ("After `invalid`, do the steps", "After `invalid`, ignore the steps"),
                         ("fix the cause. Then run the check and do steps 1 to 3 again.", "fix the cause and do steps 1 to 3 again."),
                         ("if ! test -L " + KEY_FILE_TEXT + " && test -f", "if test -f"),
                         ("Step 1 restores and checks the key file of each copy.", "Step 1 restores and checks each copy."),
                         ("No other person writes", "Another person writes"),
                         ("For a copy of the key file, see", "For a copy of the file, see"),
                         ("Install Perl from", "Install Python from"),
                         (KEY_FENCE, KEY_FENCE.split("; ")[0])):
            with self.subTest(old=old):
                self.assertFails(require_key_check_text, replace_once(self.upgrade(), old, new),
                                 "the key check text differs at item")

    def test_negative_case_key_check_text_with_a_changed_number_of_lines_fails(self):
        link_line = "When `plc_credential_key` is a symbolic link, the output of step 3 starts with `777`.\n"
        for name, old, new in (
                ("no exit after another output", "When you cannot fix the cause, do the steps of a failed check above.\n", ""),
                ("link reaches step 3", "After `invalid`, do the steps of a failed check above.\n",
                 link_line + "After `invalid`, or an output of step 3 that starts with `777`, "
                 "do the steps of a failed check above.\n")):
            with self.subTest(name=name):
                self.assertFails(require_key_check_text, replace_once(self.upgrade(), old, new),
                                 "the key check text needs")

    def test_negative_case_key_check_text_with_the_fence_of_design_d11_2_fails(self):
        old_fence = (f"test -f {KEY_FILE_TEXT} && test -s {KEY_FILE_TEXT}; " + r"printf 'exit %s\n' " + '"$?"')
        self.assertIn(KEY_FENCE, self.upgrade())
        self.assertFails(require_key_check_text, replace_once(self.upgrade(), KEY_FENCE, old_fence),
                         "the key check text differs at item")

    def test_negative_case_key_check_text_with_a_line_of_the_recovery_fails(self):
        link = f"[{RECOVER_HEADING}]{RECOVER_LINK}"
        text = replace_once(self.upgrade(), "After a failed check,", f"First, do {link}. After a failed check,")
        self.assertFails(require_key_check_text, text, "the key check text differs at item")

    def test_negative_case_key_check_text_with_an_added_line_fails(self):
        text = replace_once(self.upgrade(), "Then do step 1 of", "One more line.\nThen do step 1 of")
        self.assertFails(require_key_check_text, text, "the key check text needs")

    def test_negative_case_new_key_section_with_one_changed_line_fails(self):
        for old, new in (("Search each copy", "Search a copy"),
                         ("Do steps 1 to 3 of the text block", "Do the text block"),
                         ("Restore only the key file of that copy to", "Restore the copy to"),
                         ('&& ln -T -- "${new:?}" "${RECIPE_SECRETS_DIR:?}', '&& ln -T -- "${new:?}" "$RECIPE_SECRETS_DIR'),
                         ("chmod 0400", "chmod 0440"), ("IS NOT NULL", "IS NULL"),
                         ("or before the runbook of an older tag.\n", "or before an older tag.\n"),
                         ("that last step is step 24", "that last step is step 23"),
                         ("again in the connection form", "again in the form"), ("(ADR-0236 (da))", "(ADR-0236)"),
                         ("Run the command of step 3 until", "Run the command of step 3 once"),
                         ("ln -T --", "ln --"), ("mv -T --", "mv --"), ("&& rm -- ", "&& rm -f -- "),
                         ("mktemp -d", "mktemp"), ("chown 65532", "chown 65534"),
                         ("(ADR-0238 (s))", "(ADR-0238)"), ("Run steps 1, 3, and 4 as `root`", "Run steps 1, 3, and 4"),
                         ("go back to step 1 of that block", "go back to step 1 of Upgrade"),
                         ("Try the key file of each copy once. ", ""), ("Do not restore a copy a second time.", "Restore a copy again."),
                         ("and the owner agrees to a new key", "and the owner is told")):
            with self.subTest(old=old):
                self.assertFails(require_new_key_section, replace_once(self.new_key(), old, new),
                                 f"the section {NEW_KEY_HEADING!r} differs at item")

    def test_negative_case_step_1_with_a_wrong_restore_or_check_fails(self):
        """The mutations D13M01, D13M02, D13M03, and D13M07 of the narrow verification of round 5."""
        section = self.new_key()
        for old, new in ((("   2. Restore only the key file of that copy to `RECIPE_SECRETS_DIR`, "
                          "as a regular file with the name `plc_credential_key`. Restore no other file.\n"),
                          "   2. Restore the copy to `RECIPE_SECRETS_DIR`.\n"),
                         (f' of the text block "{KEY_BLOCK}" on that file. Do not do its step 4.\n',
                          f' of the text block "{KEY_BLOCK}" on that file.\n'),
                         ("      When you cannot fix the cause, the copy fails. Try the next copy from sub-step 1.\n", ""),
                         ("   That file is also a copy of the key file.\n", ""),
                         ("   6. After `unreadable`, another output, or an error of a command of sub-step 3, fix the cause.",
                          "   6. After `unreadable`, fix the cause.")):
            with self.subTest(old=old):
                self.assertFails(require_new_key_section, replace_once(section, old, new),
                                 f"the section {NEW_KEY_HEADING!r}")

    def test_negative_case_step_1_restore_without_a_regular_file_or_a_route_for_a_restore_error_fails(self):
        """The mutations D14M04 and D14M07 of the route-table check of round 6."""
        section = self.new_key()
        restore = "as a regular file with the name `plc_credential_key`."
        for old, new in ((restore, "with the name `plc_credential_key`."),
                         (NEW_KEY_STEP_1_RESTORE_ERROR + "\n      A restore that gave an error does not count as the one try of that copy.\n", "")):
            with self.subTest(old=old):
                self.assertFails(require_new_key_section, replace_once(section, old, new),
                                 f"the section {NEW_KEY_HEADING!r}")

    def test_negative_case_step_3_with_a_wrong_route_or_notice_fails(self):
        """The mutations D13M04 and D13M05, and the lines L4 and L5 of design D13.2."""
        section = self.new_key()
        for old, new in (("go back to sub-step 2 of step 1.\n", "go back to step 1.\n"),
                         ("Keep that directory. Give the owner its name. Then", "Keep that directory. Then"),
                         ("Also give the owner the output that made each of those copies fail.\n", ""),
                         ("When you cannot fix the cause, stop the upgrade. Keep `app` running, and tell the owner.\n", "")):
            with self.subTest(old=old):
                self.assertFails(require_new_key_section, replace_once(section, old, new),
                                 f"the section {NEW_KEY_HEADING!r}")

    def test_negative_case_step_6_with_the_long_return_line_fails(self):
        """The mutation D13M10: one item of step 6 holds two lines in one."""
        old = NEW_KEY_STEP_6_RETURN + "\n     Change into the directory `deploy/` of the new release."
        new = '   - After a stop in the text block "Key file of step 6", change into the directory `deploy/` of the new release.'
        self.assertFails(require_new_key_section, replace_once(self.new_key(), old, new),
                         f"the section {NEW_KEY_HEADING!r}")

    def test_negative_case_step_4_with_a_redirect_into_the_key_name_fails(self):
        text = replace_once(self.new_key(), '> "${new:?}"', f"> {NEW_KEY_KEY_PATH}")
        self.assertFails(require_new_key_section, text, f"the section {NEW_KEY_HEADING!r} differs at item")

    def test_negative_case_step_6_without_the_return_to_the_key_block_fails(self):
        text = replace_once(self.new_key(), NEW_KEY_STEP_6_RETURN + "\n", "")
        self.assertFails(require_new_key_section, text, f"the section {NEW_KEY_HEADING!r} needs")

    def test_negative_case_step_1_without_the_return_to_the_place_of_step_6_fails(self):
        text = replace_once(self.new_key(), NEW_KEY_STEP_1_PASS + "\n", "")
        self.assertFails(require_new_key_section, text, f"the section {NEW_KEY_HEADING!r} needs")

    def test_negative_case_step_6_without_the_directory_of_the_new_release_fails(self):
        section = self.new_key()
        for old, new in (("Change into the directory `deploy/` of the new release.", "Stay in the directory of the check."),
                         (NEW_KEY_STEP_6_COMMAND, ""),
                         ("Then go back to step 1 of that block.", "Then run the check there.")):
            with self.subTest(old=old):
                self.assertFails(require_new_key_section, replace_once(section, old, new),
                                 f"the section {NEW_KEY_HEADING!r} differs at item")

    def test_negative_case_new_key_entries_with_an_unprepared_shell_fail(self):
        section = "\n".join(NEW_KEY_ITEMS)
        differs = f"the section {NEW_KEY_HEADING!r} differs at item"
        needs = f"the section {NEW_KEY_HEADING!r} needs"
        for name, old, new, message in (
                ("old lead load", NEW_KEY_SHELL_LEAD,
                 "First load the values of its `.env` with `. ./.env`.", differs),
                ("no unset", "unset RECIPE_SECRETS_DIR && ", "", differs),
                ("no mount compare", NEW_KEY_MOUNT_CHECK + " && ", "", differs),
                ("old first item of step 6", NEW_KEY_STEP_6_FIRST_PREPARE,
                 "     Change into the directory `deploy/` that started the running `app`. "
                 "Load the values of its `.env` with `. ./.env`.", differs),
                ("old second item of step 6", NEW_KEY_STEP_6_COMMAND,
                 " Load the values of its `.env` with `. ./.env`.", differs),
                ("no route from the key block", "\n".join((*NEW_KEY_STOP_ITEM, "")), "", needs)):
            with self.subTest(name=name):
                self.assertFails(require_new_key_section, replace_once(section, old, new), message)

    def test_negative_case_step_1_without_one_attempt_per_copy_fails(self):
        for old, new in (("Try the key file of each copy once. For each copy, do these sub-steps:", "For each copy, do these sub-steps:"),
                         (NEW_KEY_STEP_1_FAIL + "\n", "")):
            with self.subTest(old=old):
                self.assertFails(require_new_key_section, replace_once(self.new_key(), old, new),
                                 f"the section {NEW_KEY_HEADING!r}")

    def test_negative_case_a_trailing_space_fails_in_every_compared_text(self):
        new_key, upgrade = self.new_key(), self.upgrade()
        for check, text, old, message in (
                (require_new_key_section, new_key, "\nSQL\n", f"the section {NEW_KEY_HEADING!r} differs at item"),
                (require_key_block_lead, upgrade, KEY_BLOCK_LABEL + "\n", "lacks the label"),
                (require_key_block_lead, upgrade, KEY_BLOCK_LEAD_LINES[3] + "\n", "the lead of the key file block differs at item"),
                (require_key_check_text, upgrade, KEY_TEXT_FIRST + "\n", "lacks the line"),
                (require_key_check_text, upgrade, KEY_FENCE + "\n", "the key check text differs at item")):
            with self.subTest(old=old):
                self.assertFails(check, replace_once(text, old, old[:-1] + " \n"), message)

    def test_step_4_command_is_a_checked_command_that_prints_no_key(self):
        lines = bash_lines(self.new_key())
        self.assertIn(NEW_KEY_CREATE_COMMAND, lines)
        self.assertTrue(KEY_NAMES.search(NEW_KEY_CREATE_COMMAND))
        self.assertIsNone(KEY_WORDS.search(NEW_KEY_CREATE_COMMAND))
        self.assertFails(require_no_key_output, f"```bash\n{NEW_KEY_CREATE_COMMAND} && cat \"${{new:?}}\"\n```\n",
                         "shows or writes the key", "the section")

    def test_negative_case_new_key_section_with_a_line_that_names_the_recovery_fails(self):
        line = f"Before step 1, do [{RECOVER_HEADING}]{RECOVER_LINK}."
        text = replace_once(self.new_key(), "\n1. Search", f"\n{line}\n\n1. Search")
        self.assertFails(require_new_key_section, text, f"the section {NEW_KEY_HEADING!r} needs")

    def test_negative_case_new_key_section_with_a_dropped_or_added_line_fails(self):
        section = self.new_key()
        self.assertFails(require_new_key_section, section.replace("2. Tell", "Tell", 1) + "\nOne more line.\n",
                         f"the section {NEW_KEY_HEADING!r} needs")
        self.assertFails(require_new_key_section, section.replace("  AND machine.archived_at IS NULL\n", "", 1),
                         f"the section {NEW_KEY_HEADING!r} needs")
        self.assertFails(require_new_key_section, section.replace("\n6. Run", "\n\n6. Run", 1),
                         f"the section {NEW_KEY_HEADING!r} needs")


if __name__ == "__main__":
    unittest.main()
