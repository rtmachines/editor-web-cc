"""Check which commands and sentences of the runbook name the PLC credential key, without Docker.

Design D12.6 of the change gives the checks of this file.
Each fence line that names `plc_credential_key` equals one line of an allow-list of nine lines.
Each inline code span that names the key equals one of three spans.
No other line or span of the runbook names the key, in any Markdown form (design D13.6).
The runbook holds no recovery of the key from the running `app` and no link to the recovery section.
The table of contents names the section of the new key. The three items of "Installation of step 2" equal their text.
Every negative case changes the runbook text in memory and expects one failure message.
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
upgrade_runbook = load_module("test_upgrade_runbook")

fail = path_text.fail
read_section = path_text.read_section
replace_once = path_text.replace_once
UPGRADE_HEADING = path_text.UPGRADE_HEADING
runbook_fence_lines = upgrade_runbook.runbook_fence_lines
runbook_inline_code_spans = upgrade_runbook.runbook_inline_code_spans

KEY_NAME = "plc_credential_key"
SECRETS_PATH = '"${RECIPE_SECRETS_DIR:?}/plc_credential_key"'
FORM_PROGRAM = (
    r"""my $d = ""; while (1) { my $n = sysread STDIN, $d, 4096, length $d; """
    r"""defined $n or do { print "unreadable\n"; exit 1 }; $n or last } """
    r'print $d =~ /\A[0-9a-f]{64}\n?\z/ ? "valid\n" : "invalid\n"'
)
FENCE_ALLOW_LIST = (
    # "Create the secret files"
    'chown 65532 "$RECIPE_SECRETS_DIR"/{login_hmac_key,csrf_signing_key,plc_credential_key,alerts_webhook_url}',
    'chmod 0400 "$RECIPE_SECRETS_DIR"/{login_hmac_key,csrf_signing_key,plc_credential_key,alerts_webhook_url}',
    # The key check of design D14.2
    ('if ! test -L "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && test -f "${RECIPE_SECRETS_DIR:?}/plc_credential_key" && test -s "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; '
    r"""then printf 'exit 0\n'; else printf 'exit 1\n'; fi"""),
    # The block "Key file of step 6"
    f"chown 65532 {SECRETS_PATH}",
    f"chmod 0400 {SECRETS_PATH}",
    f"perl -e '{FORM_PROGRAM}' < {SECRETS_PATH}",
    f"stat -c '%a %u' {SECRETS_PATH}",
    # Steps 3 and 4 of the section "Create a new PLC credential key"
    ('if test -e "${RECIPE_SECRETS_DIR:?}/plc_credential_key" || test -L "${RECIPE_SECRETS_DIR:?}/plc_credential_key"; '
    'then kept=$(mktemp -d "${RECIPE_SECRETS_DIR:?}/plc_credential_key.kept.XXXXXX") '
    '&& mv -T -- "${RECIPE_SECRETS_DIR:?}/plc_credential_key" "${kept:?}/plc_credential_key" '
    r"""&& printf 'moved %s\n' "$kept"; else printf 'free\n'; fi"""),
    ('new=$(mktemp "${RECIPE_SECRETS_DIR:?}/plc_credential_key.new.XXXXXX") && openssl rand -hex 32 > "${new:?}" '
    f"""&& test "$(perl -e '{FORM_PROGRAM}' < "${{new:?}}")" = valid """
    '&& chown 65532 "${new:?}" && chmod 0400 "${new:?}" '
    f'&& ln -T -- "${{new:?}}" {SECRETS_PATH} && rm -- "${{new:?}}" '
    r"&& printf 'created\n'"),
)
CODE_SPAN = re.compile(r"`([^`\n]*)`")
SPAN_ALLOW_LIST = (KEY_NAME, "plc_credential_key.new.*", "security.plc_credential_key_file")

FORBIDDEN_TEXTS = ("--pid=container", "SYS_PTRACE", "/proc/1/root", "from the running `app`")
RECOVERY_FRAGMENT = "#recover-the-plc-credential-key-from-the-running-app"
TOC_LINE = "  - [Create a new PLC credential key](#create-a-new-plc-credential-key)"

INSTALLATION_LABEL = "Installation of step 2 (ADR-0105 (e), (i)):"
INSTALLATION_END = "Name check of step 2 (ADR-0105 (j)):"
INSTALLATION_ITEMS = (
    "1. Unpack the directory `deploy/` of the new release next to the directory of the running release.",
    "2. Copy `.env` of the running release into the new directory.",
    "3. Change into the new directory. Run every later command of this section there.",
)


def fence_content_lines(text):
    """Return the lines inside the fences of a text."""
    return [line for line, previous, fence in runbook_fence_lines(text.splitlines())
            if previous is not None and fence is not None]


def require_key_fence_allow_list(text):
    """Each fence line with the key name is one of the nine lines of the allow-list, and each of them occurs once."""
    found = [line for line in fence_content_lines(text) if KEY_NAME in line]
    for line in found:
        if line not in FENCE_ALLOW_LIST:
            fail(f"a fence line names the key outside the allow-list: {line!r}")
    for line in FENCE_ALLOW_LIST:
        if found.count(line) != 1:
            fail(f"the allow-list line occurs {found.count(line)} times in the fences, not once: {line!r}")


def require_key_span_allow_list(text):
    """Each inline code span with the key name is one of the three spans of the allow-list."""
    for span in runbook_inline_code_spans(text):
        if KEY_NAME in span and span not in SPAN_ALLOW_LIST:
            fail(f"an inline code span names the key outside the allow-list: {span!r}")


def require_key_name_only_on_allow_list(text):
    """Each line that names the key equals an allow-list line or names it only in a span of the allow-list.

    The check reads lines and not the Markdown structure. So an indented code block, a fence in a block quote,
    a fence in a list item, and a plain sentence get no exception.
    A line after a line that ends with a backslash continues that line, so it gets no exception either (design D14.2).
    """
    previous = ""
    for number, line in enumerate(text.splitlines(), start=1):
        continued = previous.rstrip().endswith("\\")
        previous = line
        if line in FENCE_ALLOW_LIST and not continued:
            continue
        rest = CODE_SPAN.sub(lambda span: "" if span.group(1) in SPAN_ALLOW_LIST else span.group(0), line)
        if KEY_NAME in rest:
            fail(f"line {number} names the key outside the allow-list: {line!r}")


def require_no_forbidden_text(text):
    """The runbook has none of the texts of the old recovery from the running `app`."""
    squashed = " ".join(text.split()).lower()
    for forbidden in FORBIDDEN_TEXTS:
        if forbidden.lower() in squashed:
            fail(f"the runbook holds the forbidden text {forbidden!r}")


def require_toc_line(text):
    """The table of contents holds the line of the section of the new key once."""
    count = text.splitlines().count(TOC_LINE)
    if count != 1:
        fail(f"the table of contents needs the line {TOC_LINE!r} once, found {count}")


def require_no_recovery_link(text):
    """The runbook holds no link to the fragment of the removed recovery section, in any form of link."""
    if RECOVERY_FRAGMENT in text.lower():
        fail(f"the runbook links to the removed fragment {RECOVERY_FRAGMENT!r}")


def require_installation_items(upgrade):
    """The three items between the label "Installation of step 2" and the label of the name check equal their text."""
    lines = [line.rstrip() for line in upgrade.splitlines()]
    if lines.count(INSTALLATION_LABEL) != 1 or lines.count(INSTALLATION_END) != 1:
        fail(f"the section {UPGRADE_HEADING!r} needs the labels {INSTALLATION_LABEL!r} and {INSTALLATION_END!r} once")
    start, end = lines.index(INSTALLATION_LABEL), lines.index(INSTALLATION_END)
    first = next((n for n in range(start, end) if lines[n].startswith("1. ")), None)
    if end < start or first is None:
        fail(f"the installation block has no item 1 between {INSTALLATION_LABEL!r} and {INSTALLATION_END!r}")
    found = [line for line in lines[first:end] if line]
    if tuple(found) != INSTALLATION_ITEMS:
        fail(f"the installation items differ: expected {INSTALLATION_ITEMS!r}, found {found!r}")


class PlcKeyCommandsTextTests(unittest.TestCase):
    def runbook(self):
        return path_text.RUNBOOK.read_text(encoding="utf-8")

    def upgrade(self):
        return read_section(UPGRADE_HEADING, 3)

    def assertFails(self, check, text, message):
        with self.assertRaisesRegex(AssertionError, re.escape(message)):
            check(text)

    def with_fence(self, *lines):
        return f"{self.runbook()}\n\n```bash\n" + "\n".join(lines) + "\n```\n"

    def test_the_fences_name_the_key_only_in_the_allow_list(self):
        require_key_fence_allow_list(self.runbook())

    def test_the_allow_list_holds_nine_lines(self):
        self.assertEqual(len(set(FENCE_ALLOW_LIST)), 9)

    def test_the_inline_spans_name_the_key_only_in_the_allow_list(self):
        require_key_span_allow_list(self.runbook())

    def test_the_runbook_names_the_key_only_on_the_allow_list_in_each_form(self):
        require_key_name_only_on_allow_list(self.runbook())

    def test_the_runbook_holds_no_text_of_the_old_recovery(self):
        require_no_forbidden_text(self.runbook())

    def test_the_table_of_contents_names_the_new_key_section(self):
        require_toc_line(self.runbook())

    def test_the_runbook_has_no_link_to_the_removed_recovery(self):
        require_no_recovery_link(self.runbook())

    def test_the_installation_items_equal_their_text(self):
        require_installation_items(self.upgrade())

    def test_negative_case_a_fence_with_dd_of_the_key_fails(self):
        text = self.with_fence("dd if=/proc/1/root/run/secrets/plc_credential_key of=/dev/stdout")
        self.assertFails(require_key_fence_allow_list, text, "outside the allow-list")

    def test_negative_case_one_more_fence_line_with_the_key_name_fails(self):
        for line in (f"ls {SECRETS_PATH}", "cp plc_credential_key.new.1 /tmp", FENCE_ALLOW_LIST[6] + " # copy"):
            with self.subTest(line=line):
                self.assertFails(require_key_fence_allow_list, self.with_fence(line), "outside the allow-list")

    def test_negative_case_a_repeated_allow_list_line_fails(self):
        for line in FENCE_ALLOW_LIST:
            with self.subTest(line=line):
                self.assertFails(require_key_fence_allow_list, self.with_fence(line), "2 times in the fences")

    def test_negative_case_a_missing_allow_list_line_fails(self):
        for line in FENCE_ALLOW_LIST:
            with self.subTest(line=line):
                self.assertFails(require_key_fence_allow_list, replace_once(self.runbook(), line + "\n"),
                                 "0 times in the fences")

    def test_negative_case_an_openssl_write_into_the_key_name_in_a_span_fails(self):
        old = '   Then do the steps of "Key file of step 6".\n'
        span = f'`openssl rand -hex 32 > {SECRETS_PATH}`'
        text = replace_once(self.runbook(), old, f"{old[:-1]} After `invalid`, run {span}.\n")
        self.assertFails(require_key_span_allow_list, text, "an inline code span names the key outside")

    def test_negative_case_a_span_with_another_key_name_fails(self):
        for span in ("plc_credential_key.recovered.*", "plc_credential_key.kept.*", "/run/secrets/plc_credential_key"):
            with self.subTest(span=span):
                text = f"{self.runbook()}\n\nSee `{span}` now.\n"
                self.assertFails(require_key_span_allow_list, text, "an inline code span names the key outside")

    def test_negative_case_the_key_name_in_each_markdown_form_fails(self):
        command = f"cat copy > {SECRETS_PATH}"
        forms = {
            "indented code block": f"    {command}",
            "tilde fence in a block quote": f"> ~~~sh\n> {command}\n> ~~~",
            "line indented with tabs": f"\t{command}",
            "quoted fence with wc": "> ```sh\n> wc -c plc_credential_key\n> ```",
            "block quote in a list item": f"1. Step.\n\n   > ```sh\n   > {command}\n   > ```",
            "sentence without a code span": "Copy the file plc_credential_key now.",
            "allow-list line with a quote mark": f"> {FENCE_ALLOW_LIST[3]}",
            "allow-list line with an indent": f"  {FENCE_ALLOW_LIST[4]}",
            "span with another key name": "See `plc_credential_key.recovered.*` now.",
        }
        for name, form in forms.items():
            with self.subTest(form=name):
                self.assertFails(require_key_name_only_on_allow_list, f"{self.runbook()}\n\n{form}\n",
                                 "names the key outside the allow-list")

    def test_negative_case_the_key_name_after_a_span_of_the_allow_list_fails(self):
        for line in ("See `plc_credential_key` and plc_credential_key now.", "``plc_credential_key`` is the key."):
            with self.subTest(line=line):
                self.assertFails(require_key_name_only_on_allow_list, f"{self.runbook()}\n\n{line}\n",
                                 "names the key outside the allow-list")

    def test_negative_case_an_allow_list_line_after_a_backslash_line_fails(self):
        chmod_line = FENCE_ALLOW_LIST[4]
        at_end = f'{self.runbook().rstrip()}\n<pre>\ntee \\\n{chmod_line}'
        in_block = replace_once(self.runbook(), chmod_line + "\n", f"tee \\\n{chmod_line}\n")
        for name, text in (("at the end of the runbook without a line feed", at_end), ("in the key file block", in_block)):
            with self.subTest(case=name):
                self.assertFails(require_key_name_only_on_allow_list, text, "names the key outside the allow-list")

    def test_the_allow_list_lines_and_spans_pass_in_a_text_of_their_own(self):
        spans = " ".join(f"`{span}`" for span in SPAN_ALLOW_LIST)
        require_key_name_only_on_allow_list("\n".join((*FENCE_ALLOW_LIST, f"The names are {spans}.")))

    def test_negative_case_a_forbidden_text_fails(self):
        sentence = ("When the key check fails, first copy the key from the running `app` "
                    "with a helper container in its PID namespace.")
        texts = [sentence, *(f"Use {word} for it." for word in FORBIDDEN_TEXTS[:3])]
        texts.append("Copy the key from the running\n`app` now.")
        for added in texts:
            with self.subTest(added=added):
                self.assertFails(require_no_forbidden_text, f"{self.runbook()}\n\n{added}\n", "forbidden text")

    def test_negative_case_a_table_of_contents_without_the_line_fails(self):
        text = replace_once(self.runbook(), TOC_LINE + "\n")
        self.assertFails(require_toc_line, text, "the table of contents needs the line")

    def test_negative_case_a_table_of_contents_with_a_second_line_fails(self):
        text = replace_once(self.runbook(), TOC_LINE + "\n", TOC_LINE + "\n" + TOC_LINE + "\n")
        self.assertFails(require_toc_line, text, "found 2")

    def test_negative_case_a_link_to_the_removed_fragment_in_each_form_fails(self):
        forms = (f"See [the recovery]({RECOVERY_FRAGMENT}).", f"[restore-key]: {RECOVERY_FRAGMENT}",
                 f'<a href="{RECOVERY_FRAGMENT}">recovery</a>', f"<{RECOVERY_FRAGMENT}>",
                 f"See [x](runbook.md{RECOVERY_FRAGMENT}).", f"See [x]({RECOVERY_FRAGMENT.upper()}).")
        for form in forms:
            with self.subTest(form=form):
                self.assertFails(require_no_recovery_link, f"{self.runbook()}\n\n{form}\n", "removed fragment")

    def test_negative_case_installation_item_3_without_the_change_fails(self):
        text = replace_once(self.upgrade(), INSTALLATION_ITEMS[2], "3. Stay in the directory of the running release.")
        self.assertFails(require_installation_items, text, "the installation items differ")

    def test_negative_case_an_installation_item_changed_added_or_removed_fails(self):
        for old, new in ((INSTALLATION_ITEMS[0], INSTALLATION_ITEMS[0].replace("next to", "into")),
                         (INSTALLATION_ITEMS[1], "2. Copy `.env` into the new directory."),
                         (INSTALLATION_ITEMS[2], INSTALLATION_ITEMS[2] + "\n4. Run the name check."),
                         (INSTALLATION_ITEMS[1] + "\n", "")):
            with self.subTest(old=old):
                self.assertFails(require_installation_items, replace_once(self.upgrade(), old, new),
                                 "the installation items differ")


if __name__ == "__main__":
    unittest.main()
