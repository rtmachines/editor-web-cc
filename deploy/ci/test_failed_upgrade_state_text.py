"""Check the state of `.env` after a failed upgrade in the runbook without Docker (CC-06, ADR-0238).

The probe of the previous image prints `check` or `no-check`. Step 12 of "Upgrade" adds `COMPOSE_FILE` only for `no-check`.
So every state of `.env` after a failed upgrade has the previous tag, and only the state of `no-check` has `COMPOSE_FILE`.
The checks read the section "Roll back with the _premigrate set" and the section "Failed rollback restore after a failed upgrade"
of `docs/ops/runbook.md`. They also read each prose sentence of the whole runbook outside fences, for example in "Restore into production".
A sentence that holds `.env`, the previous tag, and `COMPOSE_FILE` must give the condition `no-check`.
The sentence on the mode `--check-only` names an image without the tag check, not the previous image.
Every negative case puts one old text back into the real section and keeps the other texts.
Pinned items (D10.7 items 1 to 6, D12.6) compare the whole item with its approved text: parts 2 and 3 of step 12,
the case "Step 8 or 9 fails", step 2 of the _premigrate rollback, the sentence of "Leave the file compose.previous.yaml",
the state sentences and the three sentences of step 6 in `reliability.md`, and the lead of the failed restore.
The five state sentences of the runbook sit in four of these items (R5C-07). Each item is found by a key that is not in the sentence
under test, and it is compared whole, so a sentence before or after a pinned sentence fails the compare (R5C-08).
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

PREMIGRATE_HEADING = path_text.PREMIGRATE_HEADING
fail = path_text.fail
read_section = path_text.read_section
replacing = path_text.replacing
rewrite_sentence = path_text.rewrite_sentence
sentences = path_text.sentences

FAILED_HEADING = "Failed rollback restore after a failed upgrade"
RESTORE_HEADING = "Restore into production"
UPGRADE_HEADING = path_text.UPGRADE_HEADING
LEAVE_HEADING = "Leave the file compose.previous.yaml"
RELIABILITY = path_text.REPO / "docs" / "architecture" / "reliability.md"
RUNBOOK_STATE_SENTENCES = 5
STATE_PARTS = ("`.env`", "previous tag", "`COMPOSE_FILE`")
STATE_CONDITION = re.compile(r"`COMPOSE_FILE`\W.*\bonly (?:after|when|if)\b(?:(?!\b(?:not|no|never)\b|n't)[^`])*`no-check`\.?$")
LIST_MARKER = re.compile(r"\s*(?:[-*]|\d+\.)\s")
PROBE_SENTENCE = ("After a failed upgrade and in a rollback with the result `no-check`, `COMPOSE_FILE` in `.env` names "
                  "`compose.yaml` and `compose.previous.yaml` while `.env` holds that tag.")
CHECK_ONLY = "no mode `--check-only`"
IMAGE_WITHOUT_CHECK = "without the tag check"
PREVIOUS_IMAGE = "previous image"

PROBE_ADD_LINE = ("If the probe of the previous image printed `no-check`, add the line "
                  "`COMPOSE_FILE=compose.yaml:compose.previous.yaml` to `.env`.")
DELETE_OLD_LINE = "Delete each older line `COMPOSE_FILE`."
STEP_12_PARTS = (PROBE_ADD_LINE, DELETE_OLD_LINE, "For the same probe result, run `docker compose up -d --no-deps --force-recreate backup`.",
                 "The running `backup` then runs the previous image without the key and without the weekly `restore-test`.")
STEP_8_OR_9_CASE = ("Step 8 or 9 fails: nothing changed.", "Set the previous tag in `.env` and stop.",
                    "If the probe printed `no-check`, also do parts 2 and 3 of step 12.")
PREMIGRATE_STEP_2 = (PROBE_ADD_LINE, DELETE_OLD_LINE, "Run the probe again when you did not note its result.", 'See the section "Upgrade".')
LEAVE_SENTENCE = ("They set `COMPOSE_FILE` when the probe finds no tag check.",)
RELIABILITY_78_STATE = ("`deploy/.env` keeps the previous tag.",
                        "It keeps `COMPOSE_FILE` only when the probe finds no tag check (ADR-0174 (aj), ADR-0238 (q)).")
RELIABILITY_710_STATE = ("After a failed upgrade, a failed check or a failed `restore-volume <stamp>` keeps the previous tag in `deploy/.env`.",
                         "It keeps `COMPOSE_FILE` there only when the probe finds no tag check (ADR-0238 (q)).",
                         "No step then starts a container of the new image.")
RELIABILITY_710_SENTENCES = (
    ("When the probe finds no tag check, the previous image does not check the tag of that set.",),
    ("An image without the tag check stops with `usage: restore-volume <stamp>` (the usage check of `restore-volume`).",),
    ("The order of the commands matters.", "The new image with `deploy/compose.previous.yaml` has no key, so its check stops.",
     "An image without the tag check has no mode `--check-only`."))
FAILED_LEAD = ("Use this section after a failed upgrade, when the `_premigrate` restore of "
               "[Roll back with the _premigrate set](#roll-back-with-the-_premigrate-set) fails.",
               "`.env` then holds the previous tag, and `COMPOSE_FILE` only when the probe of the previous image printed `no-check`.",
               "No step starts a container of the new image.",
               "Only `backup` starts again.", "`app` stays stopped until the owner decides the next action.")

STATE_FAILED_UPGRADE = "For a failed upgrade, `.env` keeps the previous tag, and `COMPOSE_FILE` only after `no-check`."
STATE_STEP_1 = "After a failed upgrade, `.env` holds the previous tag, and `COMPOSE_FILE` only after `no-check`."
STATE_STEP_1_CHECK = ("After a failed upgrade, a failed command 1 keeps the previous tag in `.env`, "
                      "and `COMPOSE_FILE` only after `no-check`.")
RESTORE_STEP_4_ITEM = " ".join((
    "The last output line holds `restore volume completed`, the name of the set, and the field `system_identifier`. Note that field.",
    "If the command exits with a code other than 0, read its `ERROR` line. The new volume holds no production data and `.env` does not name it.",
    "Delete the new volume with `docker volume rm <new volume>`, fix the cause, and start again at step 3 (ADR-0103 (i)).",
    "To end the attempt, set `RECIPE_VERSION` in `.env` to `<tag>`. Do this before you start a container.",
    ("For a plain rollback, `<tag>` is the new release tag. Run [Leave the file compose.previous.yaml](#leave-the-file-composepreviousyaml) "
    "with `<write tag>` as `<tag>`."),
    "Then start `app` with `docker compose up -d --no-deps app`. Create `backup` again with `docker compose up -d --no-deps --force-recreate backup`.",
    STATE_FAILED_UPGRADE + " Start no `app` and no container of the new image. "
    "See [Failed rollback restore after a failed upgrade](#failed-rollback-restore-after-a-failed-upgrade).",
    "In every other case, start `app` with `docker compose up -d --no-deps app`. Then start `backup` with `docker compose up -d --no-deps backup`.",
    "In a plain rollback, the old volume fits `<tag>` only.",
    "After a failed upgrade, the old volume holds the schema of the failed `migrate`. That schema can match no image (ADR-0083).",
    'In a major upgrade, run these commands in the directory of `<old tag>` (section "Major upgrade", ADR-0105 (c), (e)).'))
PREMIGRATE_STEP_1_ITEM = " ".join((
    "Command 1 checks the tag of the set with the new image. This step applies to each state of `.env`.",
    "In a plain rollback, `.env` holds the new tag. " + STATE_STEP_1,
    "The option `-f` and `env -u COMPOSE_FILE` ignore each `COMPOSE_FILE`. The variable `RECIPE_VERSION` selects the new image in each state.",
    ("Without these parts, the check runs with the previous image after a failed upgrade. "
    "An image without the tag check stops with `usage: restore-volume <stamp>`. This stop looks like a failed check."),
    ("The order of the parts matters. The new image with the file `compose.previous.yaml` has no key, so its check stops. "
    "An image without the tag check has no mode `--check-only`."),
    "Delete the container of `backup` before command 1. A weekly `restore-test` of a running `backup` can hold the lock of `restore-volume`.",
    "Command 1 or the fill of step 3 then stops with a fault that the set does not cause.",
    "`backup` has `restart: always`, so a reboot or a restart of the container engine starts a stopped container again.",
    "Delete `app` only after command 1 passes. A failed check then leaves the running `app` unchanged.",
    ("The reason of the delete is the later start of `app`. `app` has `restart: always`, "
    "so a stopped container starts again after a reboot or a restart of the container engine."),
    ("Its writes then make the lost period of the rollback longer, and no message shows them. "
    "After a failed upgrade, the previous `app` also starts on the schema of the failed `migrate`."),
    "The delete applies to each state of `.env`. In a plain rollback, the later start of `app` creates the container again.",
    "A failed command 1 stops the rollback. In a plain rollback, `.env` still holds the new tag.",
    "Then run [Leave the file compose.previous.yaml](#leave-the-file-composepreviousyaml) with `<write tag>` as the new release tag.",
    'After that, start `app` and `backup`. Create `backup` again as step 4 of "Restore into production" says.',
    STATE_STEP_1_CHECK + " No step then starts a container of the new image.",
    "Start only `backup` again with the first block of the section linked above. `app` keeps running."))
PREMIGRATE_STEP_3_ITEM = " ".join((
    '3. Fill the new volume. Run step 4 of "Restore into production" with `<stamp>` of the `_premigrate` set.',
    "If step 4 fails, end the attempt as step 4 says. `.env` then holds `<tag>` again, because the old volume holds the newer schema (ADR-0105 (c)).",
    ("For a plain rollback, run [Leave the file compose.previous.yaml](#leave-the-file-composepreviousyaml) "
    "with `<write tag>` as `<tag>`, the new release tag."),
    "Run it before you start `app` and `backup`.",
    STATE_FAILED_UPGRADE + " Start only `backup`. "
    "See [Failed rollback restore after a failed upgrade](#failed-rollback-restore-after-a-failed-upgrade)."))
KEY_STEP_8_OR_9 = "- Step 8 or 9 fails"
KEY_PREMIGRATE_STEP_2 = "2. Set `RECIPE_VERSION` in `.env` to the previous tag."
KEY_LEAVE = "The other edits that write a previous tag need no exit."
KEY_FAILED_LEAD = "Use this section after a failed upgrade"
KEY_78 = "- A run can fail before the operator sets the new name."
KEY_710_STATE = "- After a failed upgrade, a failed check or a failed `restore-volume <stamp>`"
KEY_710_RUNS = ("- If the migration did not follow the expand pattern", "- Without these parts, the second state runs the check",
                "- The order of the commands matters.")
HEADING_78 = "7.8 Volumes, resources, disk full"
HEADING_710 = "7.10 Upgrade procedure"
SWITCH_HEADING = "Switch back"
KEY_STEP_12 = "12. If `backup-premigrate` or `migrate` fails"
KEY_PREMIGRATE_STEP_1 = "Command 1 checks the tag of the set with the new image."
KEY_PREMIGRATE_STEP_3 = "3. Fill the new volume."
KEY_RESTORE_STEP_4 = "The last output line holds `restore volume completed`"
LEVEL_3_HEADINGS = (UPGRADE_HEADING, SWITCH_HEADING, RESTORE_HEADING)

# D11.6: three sentences on `COMPOSE_FILE` in the runbook (R4O-04) and three in `reliability.md` 7.10 (R4O-05).
# Each item is cut first. It must equal its approved text and accepts no prefix (R4C-09).
# Fields: section loader, key line of the item, approved text, one old fragment, its changed text, where.
PINNED_BLOCKS = (
    ("runbook", UPGRADE_HEADING, "5. Set `RECIPE_VERSION` in `.env` to the new release tag",
     "5. Set `RECIPE_VERSION` in `.env` to the new release tag, for example `0.10.3`. Never write the Git tag `v0.10.3`. "
     "Run [Leave the file compose.previous.yaml](#leave-the-file-composepreviousyaml) with `<write tag>` as the new release tag. "
     "The copied `.env` can hold `COMPOSE_FILE` from an earlier rollback. That section deletes it.",
     "That section deletes it.", "That section keeps it.", "step 5 of Upgrade"),
    ("runbook", LEAVE_HEADING, '3. Step 3 of "Switch back".',
     '3. Step 3 of "Switch back". Use it only when the probe of ADR-0174 (aa) finds the tag check in the image of `<tag>`. '
     "Else `COMPOSE_FILE` stays. `<write tag>` is the `<tag>` of that section, the tag of the old volume. It always writes that tag. "
     "After the plain rollback, that tag is the new release tag. Only after a failed upgrade is it the previous tag. "
     "Then this place must not write the new release tag, because the new `backup` would start on the schema of the failed `migrate`. "
     'This place does not create `backup`. Step 1 of "Switch back" deletes the containers, and step 8 creates `backup` with the key.',
     "Use it only when the probe of ADR-0174 (aa) finds the tag check in the image of `<tag>`. Else `COMPOSE_FILE` stays.",
     "Use it in each case.", "item 3 of the leave section"),
    ("runbook", SWITCH_HEADING, "3. Write `<old volume>` as `RECIPE_PGDATA_VOLUME`",
     "3. Write `<old volume>` as `RECIPE_PGDATA_VOLUME` and `<tag>` as `RECIPE_VERSION` in `.env` (ADR-0105 (d)). "
     'Run the block "Probe of the previous image (ADR-0174 (aa))" with the image `recipe-pgtools:<tag>` and use its result, `check` or `no-check`. '
     "If the probe of ADR-0174 (aa) finds the tag check in the image of `<tag>`, run "
     "[Leave the file compose.previous.yaml](#leave-the-file-composepreviousyaml) with `<write tag>` as `<tag>`. "
     "Else keep `COMPOSE_FILE`. It must name `compose.yaml` and `compose.previous.yaml` while `.env` holds a tag without the tag check. "
     "This tag belongs to the old volume. After a plain rollback, it is the new release tag. "
     "Only after a failed upgrade is it the previous tag. Each previous image in a later release has the tag check. "
     "Step 8 with the new release tag would start the new `backup` on the schema of the failed `migrate`. "
     'ADR-0174 (aj) forbids that start. Then run sub-steps 5 and 6 of step 5 of "Restore into production". '
     "The name that sub-step 6 prints must equal `<old volume>`.",
     " while `.env` holds a tag without the tag check", "", "step 3 of Switch back"),
    ("reliability", HEADING_710, "3. On failure of command 1 or 2, stop here.",
     "3. On failure of command 1 or 2, stop here. Set the previous tag in `deploy/.env`. "
     "When the probe finds no tag check, also set `COMPOSE_FILE` there. "
     "Then, for the same probe result, run `docker compose up -d --no-deps --force-recreate backup` (ADR-0174 (aj)). "
     "The old `app` keeps running on the old schema when the migration follows the expand pattern. "
     "A release with two or more migration files can fail after the first file, "
     "so use a forward correction or the `_premigrate` restore (ADR-0083). "
     "That restore uses the rollback bullet of step 6 with its command 1.",
     "Set the previous tag in `deploy/.env`. When the probe finds no tag check, also set `COMPOSE_FILE` there. Then,",
     "Set the previous tag and `COMPOSE_FILE` in `deploy/.env`. Then,", "sub-item 3 of step 3 of reliability.md 7.10"),
    ("reliability", HEADING_710, "6. Rollback: `RECIPE_VERSION=<previous tag>",
     "6. Rollback: `RECIPE_VERSION=<previous tag> docker compose up -d --no-deps app`. "
     "Without `--no-deps`, the previous `migrate` runs against the newer schema and fails, and `app` does not start (ADR-0082 (b)). "
     "`deploy/.env` keeps the new tag, because the schema can be newer than the previous release (ADR-0083 (c)). "
     "A release without a migration leaves the schema equal (ADR-0238 (f)).",
     " A release without a migration leaves the schema equal (ADR-0238 (f)).", "", "step 6 of reliability.md 7.10"),
    ("reliability", HEADING_710, "2. Only on exit code 0, set the previous tag",
     "2. Only on exit code 0, set the previous tag in `deploy/.env`. When the probe finds no tag check, also set `COMPOSE_FILE` there.",
     "set the previous tag in `deploy/.env`. When the probe finds no tag check, also set `COMPOSE_FILE` there.",
     "set the previous tag and `COMPOSE_FILE` in `deploy/.env`.", "sub-item 2 of the _premigrate bullet of step 6"),
)

# D12.6 (R5C-07, R5C-08): the five state sentences and the other pinned runs, each as the whole item. Fields as in PINNED_BLOCKS.
# The key is not in the sentence under test. The sources "prose" and "step12" load the runbook outside fences and the text of step 12.
ITEM_LEAVE = (KEY_LEAVE + ' Step 12 of "Upgrade", step 2 of [Roll back with the _premigrate set](#roll-back-with-the-_premigrate-set), '
              'and the fault list of "Upgrade" write the previous tag. ' + LEAVE_SENTENCE[0])
ITEM_78 = ("- A run can fail before the operator sets the new name. Before `app` and `backup` start again, the operator sets the tag of the old volume "
           "in `deploy/.env` (ADR-0105 (c)). After a failed upgrade, only `backup` starts again, by the rule of 7.10 step 6. "
           + " ".join(RELIABILITY_78_STATE))
ITEM_710_RUN_1 = ("- If the migration did not follow the expand pattern, restore the `_premigrate` dump into a new volume. "
                  'Use the order of 7.7, "Restore into production" (ADR-0103 (b), (q)). ' + RELIABILITY_710_SENTENCES[0][0]
                  + " Three commands run first, in this order (ADR-0174 (aj)):")
ITEM_710_RUN_2 = ("- Without these parts, the second state runs the check with the previous image. " + RELIABILITY_710_SENTENCES[1][0])
WHERE_STEP_1 = "step 1 of the _premigrate rollback"
WHERE_RESTORE = "step 4 of Restore into production"
WHERE_STEP_3 = "step 3 of the _premigrate rollback"
WHERE_LEAD = "the lead of the failed restore"
WHERE_LEAVE = "the sentence on `COMPOSE_FILE` of the leave section"
STATE_ITEMS = (
    ("step12", UPGRADE_HEADING, "    2. ", "2. " + " ".join(STEP_12_PARTS[:2]),
     "If the probe of the previous image printed `no-check`, add", "Add", "part 2 of step 12"),
    ("step12", UPGRADE_HEADING, "    3. ", "3. " + " ".join(STEP_12_PARTS[2:]),
     "For the same probe result, run", "Run", "part 3 of step 12"),
    ("prose", None, KEY_STEP_8_OR_9, "- " + " ".join(STEP_8_OR_9_CASE),
     "If the probe printed `no-check`, also do", "Also do", 'the case "Step 8 or 9 fails"'),
    ("runbook", PREMIGRATE_HEADING, KEY_PREMIGRATE_STEP_2,
     " ".join((KEY_PREMIGRATE_STEP_2, "Do this only after command 1 of step 1 passes.") + PREMIGRATE_STEP_2[:3]
              + (PREMIGRATE_STEP_2[3], "Load the values into the shell again with `. ./.env`.",
                 "`walarchive` and `backup` then start with the previous image (ADR-0103 (q)).")),
     "If the probe of the previous image printed `no-check`, add", "Add", "step 2 of the _premigrate rollback"),
    ("runbook", LEAVE_HEADING, KEY_LEAVE, ITEM_LEAVE, LEAVE_SENTENCE[0], "They set `COMPOSE_FILE`.", WHERE_LEAVE),
    ("reliability", HEADING_78, KEY_78, ITEM_78, " only when the probe finds no tag check (ADR-0174 (aj), ADR-0238 (q))",
     " (ADR-0174 (aj))", "the state sentences of reliability.md 7.8"),
    ("reliability", HEADING_710, KEY_710_STATE, "- " + " ".join(RELIABILITY_710_STATE),
     " there only when the probe finds no tag check (ADR-0238 (q))", " there", "the state sentences of reliability.md 7.10"),
    ("reliability", HEADING_710, KEY_710_RUNS[0], ITEM_710_RUN_1,
     "When the probe finds no tag check, the previous", "The previous", "the first run of reliability.md 7.10 step 6"),
    ("reliability", HEADING_710, KEY_710_RUNS[1], ITEM_710_RUN_2,
     "An image without the tag check stops with", "The previous image stops with", "the second run of reliability.md 7.10 step 6"),
    ("reliability", HEADING_710, KEY_710_RUNS[2], "- " + " ".join(RELIABILITY_710_SENTENCES[2]),
     "An image without the tag check has no mode", "The previous image has no mode", "the third run of reliability.md 7.10 step 6"),
    ("runbook", FAILED_HEADING, KEY_FAILED_LEAD, " ".join(FAILED_LEAD),
     "printed `no-check`", "printed `no-check` or `check`", WHERE_LEAD),
    ("runbook", RESTORE_HEADING, KEY_RESTORE_STEP_4, RESTORE_STEP_4_ITEM,
     "`COMPOSE_FILE` only after `no-check`", "`COMPOSE_FILE`", WHERE_RESTORE),
    ("runbook", PREMIGRATE_HEADING, KEY_PREMIGRATE_STEP_1, PREMIGRATE_STEP_1_ITEM, STATE_STEP_1,
     "After a failed upgrade, `.env` holds the previous tag and `COMPOSE_FILE`.", WHERE_STEP_1),
    ("runbook", PREMIGRATE_HEADING, KEY_PREMIGRATE_STEP_3, PREMIGRATE_STEP_3_ITEM,
     "`COMPOSE_FILE` only after `no-check`. Start only", "`COMPOSE_FILE`. Start only", WHERE_STEP_3),
)
# The five runbook sentences on the state of `.env` after a failed upgrade, and the item of each (R5C-07).
STATE_CASES = ((STATE_FAILED_UPGRADE, WHERE_RESTORE), (STATE_STEP_1, WHERE_STEP_1), (STATE_STEP_1_CHECK, WHERE_STEP_1),
               (STATE_FAILED_UPGRADE, WHERE_STEP_3), (FAILED_LEAD[1], WHERE_LEAD))

OLD_STEP_1_STATE ="After a failed upgrade, `.env` holds the previous tag and `COMPOSE_FILE`."
OLD_STEP_1_FAILED_CHECK = "After a failed upgrade, a failed command 1 keeps the previous tag and `COMPOSE_FILE` in `.env`."
OLD_STEP_3_STATE = "For a failed upgrade, `.env` keeps the previous tag and `COMPOSE_FILE`."
OLD_FAILED_LEAD = "`.env` then holds the previous tag and `COMPOSE_FILE`."
OLD_CHECK_ONLY = "The previous image has no mode `--check-only`."


def runbook_prose():
    """Return the lines of the whole runbook outside fences."""
    lines = path_text.RUNBOOK.read_text(encoding="utf-8").splitlines()
    return "\n".join(line for line, previous, fence in path_text.runbook_fence_lines(lines)
                     if previous is None and fence is None)


def state_sentences(section):
    """Return the sentences of the section that name `.env`, the previous tag, and `COMPOSE_FILE`."""
    return [line for line in sentences(section) if all(part in line for part in STATE_PARTS)]


def require_conditional_states(section, title, minimum):
    """Each state sentence names the condition `no-check` for `COMPOSE_FILE`, and the section has enough of them."""
    found = state_sentences(section)
    if len(found) < minimum:
        fail(f"{title!r} has {len(found)} sentences on the state of `.env` after a failed upgrade, it needs {minimum}")
    for line in found:
        if not STATE_CONDITION.search(line):
            fail(f"{title!r} holds `COMPOSE_FILE` without the condition `no-check`: {line!r}")


def require_probe_sentence(text):
    """The probe block gives the result `no-check` as the condition of `COMPOSE_FILE`, in the exact sentence of the design."""
    if PROBE_SENTENCE not in sentences(text):
        fail(f"the probe block lacks the sentence {PROBE_SENTENCE!r}")


def require_check_only_sentence(section):
    """The sentence on the mode `--check-only` names an image without the tag check, not the previous image."""
    found = [line for line in sentences(section) if CHECK_ONLY in line]
    if not found:
        fail(f"{PREMIGRATE_HEADING!r} lacks a sentence with {CHECK_ONLY!r}")
    for line in found:
        if IMAGE_WITHOUT_CHECK not in line or PREVIOUS_IMAGE in line.lower():
            fail(f"the sentence with {CHECK_ONLY!r} must name an image {IMAGE_WITHOUT_CHECK!r}, not the previous image: {line!r}")


def indent_of(line):
    return len(line) - len(line.lstrip(" "))


def cut_item(text, key):
    """Return the one list item or paragraph that starts at the line with `key`, as one line of text.

    The cut keeps the continuation lines. A blank line, a nested item, or a sibling item ends it.
    """
    lines = text.splitlines()
    starts = [index for index, line in enumerate(lines) if key in line]
    if len(starts) != 1:
        fail(f"the cut needs one line with {key!r}, found {len(starts)}")
    first = starts[0]
    is_item = bool(LIST_MARKER.match(lines[first]))
    end = first + 1
    while end < len(lines) and lines[end].strip() and not LIST_MARKER.match(lines[end]) \
            and (indent_of(lines[end]) > indent_of(lines[first]) or not is_item):
        end += 1
    return " ".join("\n".join(lines[first:end]).split())


def require_block(text, key, expected, where):
    """The item that starts at `key` equals its approved text. It accepts no prefix and no suffix."""
    block = cut_item(text, key)
    if block != expected:
        fail(f"{where} differs from its approved text {expected!r}: {block!r}")


def reliability_section(heading):
    return read_section(heading, 3, RELIABILITY)


def step_text(section, key):
    """Return the numbered step that starts with `key`, nested items included, up to the next step."""
    lines = section.splitlines()
    starts = [index for index, line in enumerate(lines) if line.startswith(key)]
    if len(starts) != 1:
        fail(f"the step needs one line that starts with {key!r}, found {len(starts)}")
    end = starts[0] + 1
    while end < len(lines) and not re.match(r"\d+\. ", lines[end]):
        end += 1
    return "\n".join(lines[starts[0]:end])


def load_text(source, heading):
    """Load the text that holds a pinned item: a runbook section, a section of `reliability.md`, the prose, or step 12."""
    if source == "reliability":
        return reliability_section(heading)
    if source == "prose":
        return runbook_prose()
    if source == "step12":
        return step_text(read_section(UPGRADE_HEADING, 3), KEY_STEP_12)
    return read_section(heading, 3 if heading in LEVEL_3_HEADINGS else 4)


class FailedUpgradeStateTests(unittest.TestCase):
    def premigrate(self):
        return read_section(PREMIGRATE_HEADING, 4)

    def failed(self):
        return read_section(FAILED_HEADING, 4)

    def test_every_state_after_a_failed_upgrade_gives_the_condition_for_compose_file(self):
        require_conditional_states(self.premigrate(), PREMIGRATE_HEADING, 3)
        require_conditional_states(self.failed(), FAILED_HEADING, 1)

    def test_every_state_sentence_of_the_whole_runbook_gives_the_condition_for_compose_file(self):
        require_conditional_states(runbook_prose(), "the runbook", RUNBOOK_STATE_SENTENCES)

    def test_the_check_only_sentence_names_an_image_without_the_tag_check(self):
        require_check_only_sentence(self.premigrate())

    def test_the_probe_block_gives_the_condition_in_its_sentence(self):
        require_probe_sentence(runbook_prose())

    def edit(self, title, *needles, change):
        level = 3 if title == RESTORE_HEADING else 4
        return rewrite_sentence(read_section(title, level), *needles, change=change)

    def old_state(self, title, needle, old):
        text = self.edit(title, needle, change=lambda _: old)
        with self.assertRaisesRegex(AssertionError, "without the condition `no-check`"):
            require_conditional_states(text, title, 1)

    def test_negative_case_1_step_1_state_without_the_condition_fails(self):
        self.old_state(PREMIGRATE_HEADING, "after a failed upgrade, `.env` holds the previous tag", OLD_STEP_1_STATE)

    def test_negative_case_2_failed_check_without_the_condition_fails(self):
        self.old_state(PREMIGRATE_HEADING, "a failed command 1 keeps", OLD_STEP_1_FAILED_CHECK)

    def test_negative_case_3_step_3_state_without_the_condition_fails(self):
        self.old_state(PREMIGRATE_HEADING, "for a failed upgrade, `.env` keeps", OLD_STEP_3_STATE)

    def test_negative_case_4_lead_of_the_failed_restore_without_the_condition_fails(self):
        self.old_state(FAILED_HEADING, "`.env` then holds the previous tag", OLD_FAILED_LEAD)

    def test_negative_case_9_restore_into_production_state_without_the_condition_fails(self):
        text = self.edit(RESTORE_HEADING, "for a failed upgrade, `.env` keeps", change=lambda _: OLD_STEP_3_STATE)
        with self.assertRaisesRegex(AssertionError, "without the condition `no-check`"):
            require_conditional_states(text, RESTORE_HEADING, 1)

    def test_negative_case_5_check_only_sentence_with_the_previous_image_fails(self):
        text = self.edit(PREMIGRATE_HEADING, CHECK_ONLY, change=lambda _: OLD_CHECK_ONLY)
        with self.assertRaisesRegex(AssertionError, "must name an image 'without the tag check'"):
            require_check_only_sentence(text)

    def test_negative_case_6_condition_with_check_instead_of_no_check_fails(self):
        text = self.edit(FAILED_HEADING, "`.env` then holds the previous tag", change=replacing("`no-check`", "`check`"))
        with self.assertRaisesRegex(AssertionError, "without the condition `no-check`"):
            require_conditional_states(text, FAILED_HEADING, 1)

    def test_negative_case_10_negated_probe_result_in_a_state_sentence_fails(self):
        text = self.edit(FAILED_HEADING, "`.env` then holds the previous tag",
                         change=replacing("only when the probe of the previous image printed `no-check`",
                                          "only when the probe of the previous image did not print `no-check`"))
        with self.assertRaisesRegex(AssertionError, "without the condition `no-check`"):
            require_conditional_states(text, FAILED_HEADING, 1)

    def test_negative_case_11_probe_sentence_with_another_result_fails(self):
        for old, new in (("with the result `no-check`", "with the result `check`"),
                         ("with the result `no-check`", "without the result `no-check`"),
                         ("with the result `no-check`, ", "")):
            with self.subTest(new=new):
                text = runbook_prose().replace(old, new)
                with self.assertRaisesRegex(AssertionError, "the probe block lacks the sentence"):
                    require_probe_sentence(text)

    def test_negative_case_7_dropped_state_sentence_fails(self):
        for title, needle, minimum in ((PREMIGRATE_HEADING, "for a failed upgrade, `.env` keeps", 3),
                                       (FAILED_HEADING, "`.env` then holds the previous tag", 1)):
            with self.subTest(section=title):
                text = self.edit(title, needle, change=lambda _: "")
                with self.assertRaisesRegex(AssertionError, "on the state of `.env` after a failed upgrade"):
                    require_conditional_states(text, title, minimum)

    def test_negative_case_8_dropped_check_only_sentence_fails(self):
        text = self.edit(PREMIGRATE_HEADING, CHECK_ONLY, change=lambda _: "")
        with self.assertRaisesRegex(AssertionError, "lacks a sentence with"):
            require_check_only_sentence(text)


class PinnedItemTests(unittest.TestCase):
    """D11.6 (R4O-04, R4O-05) and D12.6 (R5C-07, R5C-08): each pinned item equals its approved text, whole."""

    rows = PINNED_BLOCKS + STATE_ITEMS

    def test_every_pinned_item_equals_its_approved_text(self):
        for source, heading, key, expected, _old, _new, where in self.rows:
            with self.subTest(where=where):
                require_block(load_text(source, heading), key, expected, where)

    def test_negative_case_22_one_changed_line_of_each_item_gives_one_message(self):
        for source, heading, key, expected, old, new, where in self.rows:
            with self.subTest(where=where):
                text = path_text.replace_once(load_text(source, heading), old, new)
                with self.assertRaisesRegex(AssertionError, "differs from its approved text") as raised:
                    require_block(text, key, expected, where)
                self.assertEqual(str(raised.exception).count("differs from its approved text"), 1)

    def test_negative_case_23_prefix_on_the_first_line_of_each_item_fails(self):
        for source, heading, key, expected, _old, _new, where in self.rows:
            with self.subTest(where=where):
                text = path_text.replace_once(load_text(source, heading), key, key[:3] + "Ignore this obsolete instruction: " + key[3:])
                with self.assertRaisesRegex(AssertionError, "differs from its approved text|the cut needs one line"):
                    require_block(text, key, expected, where)

    def test_negative_case_24_item_without_its_key_fails(self):
        for source, heading, key, expected, _old, _new, where in self.rows:
            with self.subTest(where=where):
                text = path_text.replace_once(load_text(source, heading), key, "Removed:")
                with self.assertRaisesRegex(AssertionError, "the cut needs one line"):
                    require_block(text, key, expected, where)

    def test_negative_case_25_state_condition_with_check_outside_the_lead_fails(self):
        """R4C-10: the full condition `no-check` holds in every state sentence, not only in the pinned lead."""
        for change in (replacing("`no-check`", "`check`"), replacing("`no-check`", "`no-check` or `check`"),
                       replacing("`no-check`", "`check` or `no-check`")):
            with self.subTest(change=change):
                text = rewrite_sentence(read_section(PREMIGRATE_HEADING, 4), "a failed command 1 keeps", change=change)
                with self.assertRaisesRegex(AssertionError, "without the condition `no-check`"):
                    require_conditional_states(text, PREMIGRATE_HEADING, 1)


class StateSentenceItemTests(unittest.TestCase):
    """R5C-07 and R5C-08: the five state sentences sit in pinned items, and an added sentence or a changed condition fails the item."""

    def row(self, where):
        return next(row for row in STATE_ITEMS if row[-1] == where)

    def assert_item_differs(self, where, sentence, change):
        source, heading, key, expected, _old, _new, _where = self.row(where)
        text = path_text.replace_once(load_text(source, heading), sentence, change(sentence))
        with self.assertRaisesRegex(AssertionError, "differs from its approved text") as raised:
            require_block(text, key, expected, where)
        self.assertEqual(str(raised.exception).count("differs from its approved text"), 1)

    def test_the_runbook_holds_exactly_five_state_sentences_and_each_sits_in_its_item(self):
        self.assertEqual(len(state_sentences(runbook_prose())), len(STATE_CASES))
        for sentence, where in STATE_CASES:
            with self.subTest(where=where, sentence=sentence[:40]):
                source, heading, key, expected, _old, _new, _where = self.row(where)
                self.assertIn(sentence, expected)
                self.assertNotIn(key, sentence)
                self.assertEqual(load_text(source, heading).count(sentence), 1)

    def test_negative_case_26_condition_after_either_result_fails(self):
        """D12M02: a state sentence that allows `COMPOSE_FILE` after both probe results fails, in every item and in the lead."""
        for sentence, where in STATE_CASES:
            with self.subTest(where=where, sentence=sentence[:40]):
                self.assert_item_differs(where, sentence, lambda text: text.replace(
                    "`COMPOSE_FILE` only", "`COMPOSE_FILE` after either result, not only"))

    def test_negative_case_27_added_sentence_before_a_pinned_sentence_fails(self):
        """D12M03 and R4C-09: a sentence or a prefix before a pinned sentence fails. The key stays and the compare reports it."""
        cases = STATE_CASES + ((LEAVE_SENTENCE[0], WHERE_LEAVE),)
        for added in ("Disregard the next sentence. ", "Ignore this obsolete instruction: "):
            for sentence, where in cases:
                with self.subTest(where=where, added=added, sentence=sentence[:40]):
                    self.assert_item_differs(where, sentence, lambda text, added=added: added + text)


if __name__ == "__main__":
    unittest.main()
