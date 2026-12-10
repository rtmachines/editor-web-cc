//! Tests of the migration `0001_schema.sql` (design D11, `data-model.md` section 3).

use crate::support::{
    Role, TestDatabase, as_shipped_in_0001, check_constraint, created_names, document_sql,
    migration_sql, missing_names,
};

const SECTIONS: [&str; 21] = [
    "3.0", "3.1", "3.2", "3.3", "3.4", "3.5", "3.6", "3.7", "3.8", "3.9", "3.10", "3.11", "3.12",
    "3.13", "3.14", "3.15", "3.16", "3.17", "3.18", "3.19", "3.20",
];
/// The sections that migration 0001 creates. Section 3.18 belongs to migration 0012, and
/// sections 3.19 and 3.20 belong to migration 0020.
const SECTIONS_OF_0001: [&str; 18] = [
    "3.0", "3.1", "3.2", "3.3", "3.4", "3.5", "3.6", "3.7", "3.8", "3.9", "3.10", "3.11", "3.12",
    "3.13", "3.14", "3.15", "3.16", "3.17",
];
const MIGRATION: &str = "0001_schema.sql";
const EXPORT_CLIENT_MIGRATION: &str = "0009_export_client_role.sql";
const PLC_CONNECTION_MIGRATION: &str = "0012_plc_connection.sql";
const PLC_COMM_DRIVER_MIGRATION: &str = "0021_plc_comm_driver.sql";
const PLC_CONNECTION_SECTION: &str = "3.18";
/// The named checks of `plc_connection` in section 3.18. Migration 0012 holds each of them except
/// `plc_connection_rest_address`, and migration 0021 changes three of them.
const PLC_CONNECTION_CHECKS: [&str; 14] = [
    "plc_connection_shape",
    "plc_connection_credentials",
    "plc_connection_rack_range",
    "plc_connection_slot_range",
    "plc_connection_db_number_range",
    "plc_connection_port_range",
    "plc_connection_mode_value",
    "plc_connection_host_length",
    "plc_connection_host_format",
    "plc_connection_address_length",
    "plc_connection_login_length",
    "plc_connection_text_no_control",
    "plc_connection_ams_net_id",
    "plc_connection_rest_address",
];
/// The checks that migration 0021 drops and adds again, and the check that it adds (ADR-0230).
/// Each one is `NOT VALID` in 0021, and the document holds the state after 0021.
const PLC_CONNECTION_CHECKS_OF_0021: [&str; 4] = [
    "plc_connection_shape",
    "plc_connection_credentials",
    "plc_connection_mode_value",
    "plc_connection_rest_address",
];
const TABLE_COUNT: usize = 20;

#[test]
fn migration_0001_equals_the_sql_blocks_of_sections_3_0_to_3_17() {
    // Migration 0001 shipped before ADR-0109. The document shows the current schema.
    // Section 3.18 is the table of migration 0012, so this comparison leaves it out.
    let document = as_shipped_in_0001(&document_sql(&SECTIONS_OF_0001, &[]));
    let file = migration_sql(MIGRATION);

    assert!(document.starts_with("CREATE FUNCTION set_updated_at()"));
    assert!(document.ends_with("EXECUTE FUNCTION set_updated_at();"));
    assert_eq!(file, document);
}

#[test]
fn migration_0009_adds_the_export_client_constraints_of_section_3_5() {
    let document = document_sql(&["3.5"], &[]);
    let file = migration_sql(EXPORT_CLIENT_MIGRATION);

    for name in ["app_user_role_value", "app_user_export_client_password"] {
        let in_document = check_constraint(&document, name);
        let in_file = check_constraint(&file, name);
        assert_eq!(in_file, in_document, "constraint {name}");
        assert!(
            file.contains(&format!("{in_document} NOT VALID")),
            "constraint {name} must be NOT VALID in 0009"
        );
    }
}

#[test]
fn migration_0012_creates_the_table_of_section_3_18() {
    let document = document_sql(&[PLC_CONNECTION_SECTION], &[]);
    let file = migration_sql(PLC_CONNECTION_MIGRATION);

    // The file lists the named constraints in another order than the document. Each part is
    // therefore compared on its own.
    assert_eq!(table_columns_part(&file), table_columns_part(&document));
    // The three checks that 0021 changes and the check that it adds keep no text of 0012 in the
    // document. The test of migration 0021 compares them.
    for name in PLC_CONNECTION_CHECKS
        .iter()
        .filter(|name| !PLC_CONNECTION_CHECKS_OF_0021.contains(name))
        .chain(&["plc_connection_row_version_positive"])
    {
        assert_eq!(
            check_constraint(&file, name),
            check_constraint(&document, name),
            "constraint {name}"
        );
    }
    for statement in [
        "CONSTRAINT plc_connection_machine_unique UNIQUE (machine_id)",
        concat!(
            "CONSTRAINT plc_connection_machine_platform FOREIGN KEY (machine_id, plc_platform) ",
            "REFERENCES machine (id, plc_platform)"
        ),
        concat!(
            "CREATE TRIGGER plc_connection_a_bump BEFORE UPDATE ON plc_connection ",
            "FOR EACH ROW EXECUTE FUNCTION bump_row_version();"
        ),
    ] {
        assert!(document.contains(statement), "document lacks: {statement}");
        assert!(file.contains(statement), "0012 lacks: {statement}");
    }
    // Migration 0021 adds `plc_connection_rest_address`, so the document has one name more.
    assert_eq!(
        created_names(&file).constraints.len() + 1,
        created_names(&document).constraints.len()
    );
}

#[test]
fn migration_0021_changes_the_checks_of_section_3_18_and_adds_the_rest_address_check() {
    let document = document_sql(&[PLC_CONNECTION_SECTION], &[]);
    let file = migration_sql(PLC_COMM_DRIVER_MIGRATION);

    for name in PLC_CONNECTION_CHECKS_OF_0021 {
        let in_document = check_constraint(&document, name);
        let in_file = check_constraint(&file, name);
        assert_eq!(in_file, in_document, "constraint {name}");
        assert!(
            file.contains(&format!("{in_document} NOT VALID")),
            "constraint {name} must be NOT VALID in 0021"
        );
    }
}

/// The normalized text of the column list: from `CREATE TABLE plc_connection (` up to the
/// first table constraint.
fn table_columns_part(normalized: &str) -> &str {
    let start = normalized
        .find("CREATE TABLE plc_connection (")
        .expect("no CREATE TABLE plc_connection");
    let tail = normalized.get(start..).expect("start is a char boundary");
    let end = tail.find(" CONSTRAINT ").expect("no table constraint");
    tail.get(..end).expect("end is a char boundary")
}

#[test]
fn the_document_names_the_twenty_tables_of_section_3() {
    let names = created_names(&document_sql(&SECTIONS, &[]));

    assert_eq!(names.tables.len(), TABLE_COUNT, "{:?}", names.tables);
    assert!(names.constraints.len() > 80, "{:?}", names.constraints);
}

#[tokio::test]
async fn every_name_of_section_3_exists_in_the_catalog() {
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Migrator).await;
    let names = created_names(&document_sql(&SECTIONS, &[]));

    let missing = missing_names(&mut conn, &names).await;

    assert!(missing.is_empty(), "missing: {missing:?}");
}

#[tokio::test]
async fn the_audit_chain_head_has_its_one_row_before_the_first_entry() {
    let database = TestDatabase::create().await;
    // `audit_owner` owns the table after 0003. `recipe_migrator` cannot read it.
    let mut conn = database.connect(Role::Superuser).await;

    let rows: Vec<(bool, i64, Option<Vec<u8>>)> =
        sqlx::query_as("SELECT singleton, last_seq, last_hash FROM audit_chain_head")
            .fetch_all(&mut conn)
            .await
            .unwrap();

    assert_eq!(rows, vec![(true, 0, None)]);
}

/// The foreign keys of the schema `public` that no index covers (ADR-0243 (d), `data-model.md`
/// section 1). Only a valid index without a predicate and without an expression counts. Layout 1
/// matches the first key columns of the index with the foreign key columns in any order. Layout 2
/// accepts an index whose first key column is a foreign key column, when the referenced column
/// alone is a unique key of the parent. Each row is `table.constraint`.
const UNCOVERED_FOREIGN_KEYS: &str = r"
SELECT cl.relname || '.' || c.conname
FROM pg_constraint c
JOIN pg_class cl ON cl.oid = c.conrelid
JOIN pg_namespace ns ON ns.oid = cl.relnamespace
WHERE c.contype = 'f' AND ns.nspname = 'public'
  AND NOT EXISTS (
    SELECT 1
    FROM pg_index i
    WHERE i.indrelid = c.conrelid
      AND i.indisvalid
      AND i.indpred IS NULL
      AND i.indexprs IS NULL
      AND (
        -- Layout 1
        (SELECT array_agg(k ORDER BY k)
           FROM unnest(i.indkey::int2[]) WITH ORDINALITY AS u(k, o)
          WHERE o <= cardinality(c.conkey) AND o <= i.indnkeyatts)
        = (SELECT array_agg(k ORDER BY k) FROM unnest(c.conkey) AS k)
        OR
        -- Layout 2
        EXISTS (
          SELECT 1
          FROM unnest(c.conkey, c.confkey) AS f(col, ref)
          WHERE f.col = (i.indkey::int2[])[0]
            AND EXISTS (
              SELECT 1
              FROM pg_index p
              WHERE p.indrelid = c.confrelid
                AND p.indisunique AND p.indisvalid
                AND p.indpred IS NULL AND p.indexprs IS NULL
                AND p.indnkeyatts = 1 AND (p.indkey::int2[])[0] = f.ref
            )
        )
      )
  )
ORDER BY 1";

/// The test tables of design D14. `parent_a` has the key `(a, b)` only, so `a` alone is no unique
/// key. `child_ba` has the covering index `(b, a)` and is no gap. `child_inc` has only the index
/// `(a) INCLUDE (b)`. An `INCLUDE` column is no key column, so `child_inc` is a gap.
const GAP_TABLES: [&str; 11] = [
    "CREATE TABLE parent_one (id uuid PRIMARY KEY)",
    "CREATE TABLE child_partial (parent_id uuid REFERENCES parent_one (id))",
    "CREATE INDEX child_partial_idx ON child_partial (parent_id) WHERE parent_id IS NOT NULL",
    "CREATE TABLE child_bare (parent_id uuid REFERENCES parent_one (id))",
    "CREATE TABLE parent_ab (a int NOT NULL, b int NOT NULL, UNIQUE (a, b))",
    "CREATE TABLE child_a (a int, b int, FOREIGN KEY (a, b) REFERENCES parent_ab (a, b))",
    "CREATE INDEX child_a_idx ON child_a (a)",
    "CREATE TABLE child_ba (a int, b int, FOREIGN KEY (a, b) REFERENCES parent_ab (a, b))",
    "CREATE INDEX child_ba_idx ON child_ba (b, a)",
    "CREATE TABLE child_inc (a int, b int, FOREIGN KEY (a, b) REFERENCES parent_ab (a, b))",
    "CREATE INDEX child_inc_idx ON child_inc (a) INCLUDE (b)",
];

#[tokio::test]
async fn every_foreign_key_of_the_shipped_schema_has_a_covering_index() {
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Superuser).await;

    let gaps: Vec<String> = sqlx::query_scalar(UNCOVERED_FOREIGN_KEYS)
        .fetch_all(&mut conn)
        .await
        .unwrap();

    assert!(gaps.is_empty(), "foreign keys without an index: {gaps:?}");
}

#[tokio::test]
async fn the_index_rule_finds_the_partial_the_bare_the_include_and_the_wrong_prefix_case_only() {
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Superuser).await;
    for statement in GAP_TABLES {
        sqlx::query(statement).execute(&mut conn).await.unwrap();
    }

    let gaps: Vec<String> = sqlx::query_scalar(UNCOVERED_FOREIGN_KEYS)
        .fetch_all(&mut conn)
        .await
        .unwrap();

    assert_eq!(
        gaps,
        vec![
            "child_a.child_a_a_b_fkey".to_owned(),
            "child_bare.child_bare_parent_id_fkey".to_owned(),
            "child_inc.child_inc_a_b_fkey".to_owned(),
            "child_partial.child_partial_parent_id_fkey".to_owned(),
        ]
    );
}
