"""Check the index steps and their recovery text (ADR-0242 (f), design D4b)."""

import importlib.util
import pathlib
import re
import unittest


ROLLBACK_SPEC = importlib.util.spec_from_file_location(
    "test_rollback_path_text", pathlib.Path(__file__).with_name("test_rollback_path_text.py"))
if ROLLBACK_SPEC is None or ROLLBACK_SPEC.loader is None:
    raise ImportError("Cannot load test_rollback_path_text.py.")
rollback = importlib.util.module_from_spec(ROLLBACK_SPEC)
ROLLBACK_SPEC.loader.exec_module(rollback)

MIGRATION = pathlib.Path(__file__).resolve().parents[2] / "migrations/0023_parameter_plc_symbol_unique.sql"
PSQL = "docker compose exec -T -u postgres db psql -d recipe"
QUERY = (
    f'{PSQL} -Atc "SELECT coalesce((SELECT indisvalid::text FROM pg_catalog.pg_index '
    "WHERE indexrelid = pg_catalog.to_regclass('public.parameter_plc_symbol_ci_unique')), 'absent')\""
)
CREATE = (
    f'{PSQL} -c "CREATE UNIQUE INDEX CONCURRENTLY parameter_plc_symbol_ci_unique '
    'ON parameter (recipe_version_id, lower(plc_symbol)) WHERE plc_symbol IS NOT NULL"'
)
DROP = f'{PSQL} -c "DROP INDEX CONCURRENTLY IF EXISTS public.parameter_plc_symbol_ci_unique"'


def bash_fence(command):
    return f'\n       ```bash\n       {command}\n       ```\n'


FALSE_STEP = "    4. After `false`, drop the INVALID index. Then do step 1 again:\n" + bash_fence(DROP)
STEP_11_LEAD = (
    "11. Wait for exit code 0 of `migrate` with `docker compose ps -a migrate`.",
    (
        "    If the index `parameter_plc_symbol_ci_unique` is INVALID after `_sqlx_migrations` "
        "records version 23, `migrate` drops it. No migration creates it again."
    ),
    "    A manual catalog change or an interrupted manual drop causes this state (ADR-0233).",
)
INDEX_STEPS = f"""    After exit code 0, do these index steps in each upgrade (ADR-0242 (f)):
    1. Run the query below. It prints `true`, `false`, or `absent`:
{bash_fence(QUERY)}
    2. After `true`, the index steps end.
    3. After `absent`, create the index with the statement of migration `0023`. Then do step 1 again:
{bash_fence(CREATE)}
{FALSE_STEP}
    5. After an error of a command, fix the cause. Then do step 1 again.
       When you cannot fix the cause, stop the upgrade and tell the owner."""
CREATE_SQL = re.compile(
    rf'^    3\. [^\n]+\n\n       ```bash\n       {re.escape(PSQL)} -c "([^"\n]+)"\n       ```$',
    re.MULTILINE,
)
INDEX_TEXT_ERROR = "The index steps of step 11 differ from design D4b."
CREATE_SQL_ERROR = "The create SQL differs from migration 0023."
RECOVERY_INTRO = "Recovery after a failure between two steps (ADR-0097 (h2)):"


def index_steps(upgrade):
    steps = [step for step in rollback.path_text.runbook_numbered_steps(upgrade) if step.startswith("11. ")]
    if len(steps) != 1:
        rollback.fail(f"Upgrade needs one step 11. Found {len(steps)}.")
    lines = steps[0].rstrip("\n").splitlines()
    lead_length = len(STEP_11_LEAD)
    if tuple(lines[:lead_length]) != STEP_11_LEAD:
        rollback.fail("The first three lines of step 11 differ.")
    return "\n".join(lines[lead_length:])


def require_index_steps(steps):
    if steps != INDEX_STEPS:
        rollback.fail(INDEX_TEXT_ERROR)


def require_create_statement(steps):
    commands = CREATE_SQL.findall(steps)
    if len(commands) != 1:
        rollback.fail("Sub-step 3 needs one inline create statement.")
    lines = MIGRATION.read_text(encoding="utf-8").splitlines()
    statement = "\n".join(line for line in lines if not line.lstrip().startswith("--"))
    if commands[0] != statement.strip().removesuffix(";"):
        rollback.fail(CREATE_SQL_ERROR)


def require_step_11_recovery(upgrade):
    _, _, following = upgrade.partition(f"\n{RECOVERY_INTRO}\n\n")
    if not following.startswith("- "):
        rollback.fail("The recovery introduction must precede its list.")
    # A new top-level paragraph ends the list. Blank lines between bullets can stay.
    recovery_list = re.split(r"\n(?:[ \t]*\n)+(?=(?!- )\S)", following, maxsplit=1)[0]
    rollback.require_step_11_case(recovery_list)


class IndexStepsTextTests(unittest.TestCase):
    def test_step_11_has_exact_index_steps(self):
        upgrade = rollback.read_section(rollback.UPGRADE_HEADING, 3)
        require_index_steps(index_steps(upgrade))

    def test_step_11_rejects_wait_for_backup_premigrate(self):
        upgrade = rollback.read_section(rollback.UPGRADE_HEADING, 3)
        mutant = rollback.replace_once(
            upgrade, "`docker compose ps -a migrate`", "`docker compose ps -a backup-premigrate`"
        )
        with self.assertRaisesRegex(AssertionError, r"The first three lines of step 11 differ\."):
            require_index_steps(index_steps(mutant))

    def test_step_11_rejects_migrate_keeps_invalid_index(self):
        upgrade = rollback.read_section(rollback.UPGRADE_HEADING, 3)
        mutant = rollback.replace_once(upgrade, "`migrate` drops it", "`migrate` keeps it")
        with self.assertRaisesRegex(AssertionError, r"The first three lines of step 11 differ\."):
            require_index_steps(index_steps(mutant))

    def test_step_11_create_statement_matches_migration(self):
        upgrade = rollback.read_section(rollback.UPGRADE_HEADING, 3)
        require_create_statement(index_steps(upgrade))

    def test_index_steps_reject_missing_text(self):
        upgrade = rollback.read_section(rollback.UPGRADE_HEADING, 3)
        steps = index_steps(upgrade)
        require_index_steps(steps)
        cases = (
            ("query", bash_fence(QUERY), ""),
            ("absent output", ", or `absent`", ""),
            ("false sub-step", FALSE_STEP, ""),
            ("drop command", bash_fence(DROP), ""),
        )
        for name, old, new in cases:
            with self.subTest(case=name):
                mutant = rollback.replace_once(steps, old, new)
                with self.assertRaisesRegex(AssertionError, re.escape(INDEX_TEXT_ERROR)):
                    require_index_steps(mutant)

    def test_create_statement_rejects_sql_changes(self):
        upgrade = rollback.read_section(rollback.UPGRADE_HEADING, 3)
        steps = index_steps(upgrade)
        require_create_statement(steps)
        cases = (
            ("qualified table", "ON parameter (", "ON public.parameter ("),
            ("case-sensitive index", "(recipe_version_id, lower(plc_symbol))", "(recipe_version_id, plc_symbol)"),
            ("no predicate", " WHERE plc_symbol IS NOT NULL", ""),
            ("no unique constraint", "CREATE UNIQUE INDEX", "CREATE INDEX"),
        )
        for name, old, new in cases:
            with self.subTest(case=name):
                mutant = rollback.replace_once(steps, old, new)
                with self.assertRaisesRegex(AssertionError, re.escape(CREATE_SQL_ERROR)):
                    require_create_statement(mutant)

    def test_part_4_rejects_old_text_or_a_changed_index_steps_order(self):
        first, second, third, fourth = rollback.PART_4_PARAGRAPHS
        part = rollback.PART_4_BREAK.join((first, second, third, fourth))
        upgrade = f"{rollback.FAILED_UPGRADE_STEP}\n    4. {part}\n"
        rollback.require_failed_migrate_hint(upgrade)
        prepare, loaded, repair, restart = rollback.sentences(third)
        cases = (
            ("old schema text", "No migration changes the schema", "The schema stays unchanged"),
            ("old skip text", "skip the restore of this part", "skip this part too"),
            ("no third paragraph", rollback.PART_4_BREAK + third, ""),
            ("restart before the index steps", third, f"{prepare} {loaded} {restart} {repair}"),
            ("no loaded rule", f"{prepare} {loaded} ", f"{prepare} "),
        )
        for name, old, new in cases:
            with self.subTest(case=name):
                mutant = rollback.replace_once(upgrade, old, new)
                with self.assertRaisesRegex(AssertionError, "does not equal the four paragraphs"):
                    rollback.require_failed_migrate_hint(mutant)
        rollback.require_failed_migrate_hint(rollback.read_section(rollback.UPGRADE_HEADING, 3))

    def test_step_11_failure_case_rejects_a_missing_or_wrong_recovery(self):
        case = rollback.STEP_11_CASE
        rollback.require_step_11_case(case)
        recovery = case[len(rollback.STEP_11_PREFIX):case.index(" After a failed `migrate`")]
        cases = (
            ("no index recovery", recovery, ""),
            ("wrong recovery step", "do not follow step 12", "follow step 12"),
        )
        for name, old, new in cases:
            with self.subTest(case=name):
                mutant = rollback.replace_once(case, old, new)
                with self.assertRaisesRegex(AssertionError, "does not equal its text"):
                    rollback.require_step_11_case(mutant)
        require_step_11_recovery(rollback.read_section(rollback.UPGRADE_HEADING, 3))

    def test_step_11_rejects_recovery_in_historical_example(self):
        upgrade = rollback.read_section(rollback.UPGRADE_HEADING, 3)
        case = rollback.STEP_11_CASE
        without_case = rollback.replace_once(upgrade, f"{case}\n")
        mutant = (
            f"{without_case.rstrip()}\n\n"
            f"Example of the recovery list of an older release:\n\n{case}\n"
        )
        with self.assertRaisesRegex(AssertionError, "does not equal its text"):
            require_step_11_recovery(mutant)


if __name__ == "__main__":
    unittest.main()
