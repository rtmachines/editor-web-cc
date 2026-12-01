//! Tests of the migration `0023_parameter_plc_symbol_unique.sql` (ADR-0231, design D4 and D9).
//!
//! The file is the first `-- no-transaction` file of `migrations/`. It holds the one statement
//! `CREATE UNIQUE INDEX CONCURRENTLY` and has no `IF NOT EXISTS`. The database tests of the index
//! are in `constraints/plc_symbol.rs`.

use crate::support::{Role, TestDatabase, document_sql, migration_sql, migration_texts};

const MIGRATION: &str = "0023_parameter_plc_symbol_unique.sql";
const INDEX_NAME: &str = "parameter_plc_symbol_ci_unique";
const DOCUMENT_HEAD: &str = "CREATE UNIQUE INDEX parameter_plc_symbol_ci_unique";
const FILE_HEAD: &str = "CREATE UNIQUE INDEX CONCURRENTLY parameter_plc_symbol_ci_unique";

/// The normalized statement that starts with `head`, up to and with its `;`.
fn statement(sql: &str, head: &str) -> String {
    let start = sql
        .find(head)
        .expect("a statement that starts with the head");
    let tail = sql.get(start..).expect("a find index is a char boundary");
    let (body, _) = tail.split_once(';').expect("a ; after the statement");
    format!("{body};")
}

#[test]
fn plc_symbol_unique_migration_0023_starts_with_no_transaction() {
    let (_, text) = migration_texts()
        .into_iter()
        .find(|(name, _)| name == MIGRATION)
        .expect("the migration file exists");

    assert_eq!(text.lines().next(), Some("-- no-transaction"));
}

#[test]
fn plc_symbol_unique_migration_0023_holds_the_index_of_section_3_12_as_its_one_statement() {
    let document = document_sql(&["3.12"], &[]);
    let file = migration_sql(MIGRATION);

    let in_document = statement(&document, DOCUMENT_HEAD).replacen(DOCUMENT_HEAD, FILE_HEAD, 1);
    let in_file = statement(&file, FILE_HEAD);

    assert_eq!(in_file, in_document);
    assert!(
        in_document.contains("(recipe_version_id, lower(plc_symbol)) WHERE plc_symbol IS NOT NULL"),
        "{in_document}"
    );
    assert_eq!(file.matches(';').count(), 1, "one statement: {file}");
    assert!(!file.contains("IF NOT EXISTS"), "{file}");
}

#[tokio::test]
async fn plc_symbol_unique_index_is_valid_after_migrate() {
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Migrator).await;

    let valid: bool = sqlx::query_scalar(
        "SELECT i.indisvalid FROM pg_index i JOIN pg_class c ON c.oid = i.indexrelid \
         WHERE c.relname = $1",
    )
    .bind(INDEX_NAME)
    .fetch_one(&mut conn)
    .await
    .unwrap();

    assert!(valid);
}
