//! Tests of the migration `0022_plc_comm_driver_validate.sql` (ADR-0230, ADR-0231, design D9).
//!
//! The file validates the five checks that `0021` added as `NOT VALID`.

use crate::support::{Role, TestDatabase, migration_sql};

const MIGRATION: &str = "0022_plc_comm_driver_validate.sql";
const CHECKS: [(&str, &str); 5] = [
    ("parameter", "parameter_plc_symbol_format"),
    ("plc_connection", "plc_connection_shape"),
    ("plc_connection", "plc_connection_credentials"),
    ("plc_connection", "plc_connection_mode_value"),
    ("plc_connection", "plc_connection_rest_address"),
];

#[test]
fn adr_0230_migration_0022_validates_the_five_checks_of_0021() {
    let file = migration_sql(MIGRATION);

    for (table, name) in CHECKS {
        assert!(
            file.contains(&format!("ALTER TABLE {table} VALIDATE CONSTRAINT {name};")),
            "{MIGRATION} must validate {name}"
        );
    }
}

#[tokio::test]
async fn adr_0230_the_five_checks_of_0021_are_convalidated_after_migrate() {
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Migrator).await;

    let rows: Vec<(String, bool)> = sqlx::query_as(
        "SELECT conname::text, convalidated FROM pg_constraint \
         WHERE conname IN ('parameter_plc_symbol_format', 'plc_connection_shape', \
                           'plc_connection_credentials', 'plc_connection_mode_value', \
                           'plc_connection_rest_address') \
         ORDER BY conname",
    )
    .fetch_all(&mut conn)
    .await
    .unwrap();

    assert_eq!(
        rows,
        vec![
            ("parameter_plc_symbol_format".to_owned(), true),
            ("plc_connection_credentials".to_owned(), true),
            ("plc_connection_mode_value".to_owned(), true),
            ("plc_connection_rest_address".to_owned(), true),
            ("plc_connection_shape".to_owned(), true),
        ]
    );
}
