//! Tests of the parameter part of the migration `0021_plc_comm_driver.sql` (ADR-0231, design D9).
//!
//! The tests compare the column, the check, and the grant with `data-model.md` sections 3.12 and
//! 5.2. The check must be `NOT VALID` in the file, as the migrations `0009` and `0017` add theirs.

use crate::support::{check_constraint, document_sql, migration_sql};

const MIGRATION: &str = "0021_plc_comm_driver.sql";
const CHECK: &str = "parameter_plc_symbol_format";

#[test]
fn adr_0231_plc_symbol_check_of_0021_equals_section_3_12_and_is_not_valid() {
    let document = document_sql(&["3.12"], &[]);
    let file = migration_sql(MIGRATION);

    let in_document = check_constraint(&document, CHECK);
    let in_file = check_constraint(&file, CHECK);

    assert_eq!(in_file, in_document, "constraint {CHECK}");
    assert!(
        file.contains(&format!("{in_document} NOT VALID")),
        "constraint {CHECK} must be NOT VALID in 0021"
    );
}

#[test]
fn adr_0231_plc_symbol_column_of_0021_has_no_default_and_the_grant_follows_section_5_2() {
    let document = document_sql(&["3.12"], &[]);
    let file = migration_sql(MIGRATION);

    assert!(document.contains(" plc_symbol TEXT,"), "{document}");
    assert!(
        file.contains("ALTER TABLE parameter ADD COLUMN plc_symbol TEXT;"),
        "0021 lacks the column without a default"
    );
    assert!(
        file.contains("GRANT UPDATE (plc_symbol) ON parameter TO recipe_app;"),
        "0021 lacks the grant"
    );
}
