//! Document test of the migrations `0003`, `0012`, and `0013` against the SQL blocks of
//! `data-model.md` section 5.2 (design D11). Block 0 is `0003`, block 1 is `0012`, block 2 is `0013`,
//! block 3 is `0017` (ADR-0202), blocks 4 and 5 are `0020` (ADR-0227), and block 6 is `0021` (ADR-0231).

use crate::support::{document_sql, migration_sql};

const MIGRATION: &str = "0003_grants.sql";
const PLC_CONNECTION_MIGRATION: &str = "0012_plc_connection.sql";
const MACHINE_DB_NUMBER_MIGRATION: &str = "0013_machine_db_number.sql";
const MACHINE_STRING_ENCODING_MIGRATION: &str = "0017_machine_string_encoding.sql";
const MACHINE_LINK_MIGRATION: &str = "0020_machine_link.sql";
const PLC_COMM_DRIVER_MIGRATION: &str = "0021_plc_comm_driver.sql";
const GUARD_MIGRATION: &str = "0005_security_event_guard.sql";
const INSERT_COLUMNS_MIGRATION: &str = "0008_audit_log_insert_columns.sql";

#[test]
fn migration_0003_equals_the_sql_block_of_section_5_2() {
    let document = document_sql(
        &["5.2"],
        &[
            ("5.2", 1),
            ("5.2", 2),
            ("5.2", 3),
            ("5.2", 4),
            ("5.2", 5),
            ("5.2", 6),
        ],
    );
    let file = migration_sql(MIGRATION);

    assert!(document.starts_with("REVOKE ALL ON SCHEMA public FROM PUBLIC;"));
    assert!(document.ends_with("TO recipe_app;"));
    assert_eq!(file, document);
}

#[test]
fn migration_0012_holds_the_second_sql_block_of_section_5_2() {
    let document = document_sql(
        &["5.2"],
        &[
            ("5.2", 0),
            ("5.2", 2),
            ("5.2", 3),
            ("5.2", 4),
            ("5.2", 5),
            ("5.2", 6),
        ],
    );
    let file = migration_sql(PLC_CONNECTION_MIGRATION);

    assert!(!document.is_empty());
    assert!(
        file.contains(&document),
        "0012_plc_connection.sql lacks the second SQL block of section 5.2"
    );
}

#[test]
fn migration_0013_holds_the_third_sql_block_of_section_5_2() {
    let document = document_sql(
        &["5.2"],
        &[
            ("5.2", 0),
            ("5.2", 1),
            ("5.2", 3),
            ("5.2", 4),
            ("5.2", 5),
            ("5.2", 6),
        ],
    );
    let file = migration_sql(MACHINE_DB_NUMBER_MIGRATION);

    assert_eq!(
        document,
        "GRANT UPDATE (db_number) ON machine TO recipe_app;"
    );
    assert!(
        file.contains(&document),
        "0013_machine_db_number.sql lacks the third SQL block of section 5.2"
    );
}

#[test]
fn adr_0202_migration_0017_holds_the_fourth_sql_block_of_section_5_2() {
    let document = document_sql(
        &["5.2"],
        &[
            ("5.2", 0),
            ("5.2", 1),
            ("5.2", 2),
            ("5.2", 4),
            ("5.2", 5),
            ("5.2", 6),
        ],
    );
    let file = migration_sql(MACHINE_STRING_ENCODING_MIGRATION);

    assert_eq!(
        document,
        "GRANT UPDATE (string_encoding) ON machine TO recipe_app;"
    );
    assert!(
        file.contains(&document),
        "0017_machine_string_encoding.sql lacks the fourth SQL block of section 5.2"
    );
}

#[test]
fn adr_0227_migration_0020_holds_the_fifth_sql_block_of_section_5_2() {
    let document = document_sql(
        &["5.2"],
        &[
            ("5.2", 0),
            ("5.2", 1),
            ("5.2", 2),
            ("5.2", 3),
            ("5.2", 5),
            ("5.2", 6),
        ],
    );
    let file = migration_sql(MACHINE_LINK_MIGRATION);

    assert!(document.contains("ON machine_link_state TO recipe_app;"));
    assert!(
        file.contains(&document),
        "0020_machine_link.sql lacks the fifth SQL block of section 5.2"
    );
}

#[test]
fn adr_0227_migration_0020_holds_the_sixth_sql_block_of_section_5_2() {
    let document = document_sql(
        &["5.2"],
        &[
            ("5.2", 0),
            ("5.2", 1),
            ("5.2", 2),
            ("5.2", 3),
            ("5.2", 4),
            ("5.2", 6),
        ],
    );
    let file = migration_sql(MACHINE_LINK_MIGRATION);

    assert!(document.contains("ON load_request TO recipe_app;"));
    assert!(
        file.contains(&document),
        "0020_machine_link.sql lacks the sixth SQL block of section 5.2"
    );
}

#[test]
fn adr_0231_migration_0021_holds_the_seventh_sql_block_of_section_5_2() {
    let document = document_sql(
        &["5.2"],
        &[
            ("5.2", 0),
            ("5.2", 1),
            ("5.2", 2),
            ("5.2", 3),
            ("5.2", 4),
            ("5.2", 5),
        ],
    );
    let file = migration_sql(PLC_COMM_DRIVER_MIGRATION);

    assert_eq!(
        document,
        "GRANT UPDATE (plc_symbol) ON parameter TO recipe_app;"
    );
    assert!(
        file.contains(&document),
        "0021_plc_comm_driver.sql lacks the seventh SQL block of section 5.2"
    );
}

#[test]
fn migration_0005_equals_the_sql_block_of_section_5_4() {
    let document = document_sql(&["5.4"], &[]);
    let file = migration_sql(GUARD_MIGRATION);

    assert!(document.starts_with("GRANT CREATE ON SCHEMA public TO audit_owner;"));
    assert!(document.ends_with("REVOKE CREATE ON SCHEMA public FROM audit_owner;"));
    assert_eq!(file, document);
}

#[test]
fn migration_0008_equals_the_sql_block_of_section_5_7() {
    let document = document_sql(&["5.7"], &[]);
    let file = migration_sql(INSERT_COLUMNS_MIGRATION);

    assert!(document.starts_with("GRANT CREATE ON SCHEMA public TO audit_owner;"));
    assert!(document.ends_with("REVOKE CREATE ON SCHEMA public FROM audit_owner;"));
    assert_eq!(file, document);
}
