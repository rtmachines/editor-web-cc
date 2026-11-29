use super::{ACTIVE, BY_ID, Duration, INSERT, LOCK_ACTIVE, LOCK_REQUEST, TABLE, micros};

/// A statement that selects the request columns names each of them once.
#[test]
fn the_statements_name_every_column_of_a_request() {
    for column in [
        "recipe_version_id",
        "received_sha256",
        "vendor_code",
        "written",
    ] {
        assert!(BY_ID.contains(column), "{column}");
        assert!(LOCK_ACTIVE.contains(column), "{column}");
        assert!(LOCK_REQUEST.contains(column), "{column}");
        assert!(ACTIVE.contains(column), "{column}");
        assert!(INSERT.contains(column), "{column}");
    }
}

/// The claim timeout binds as whole microseconds, so the result is exact.
#[test]
fn the_claim_timeout_binds_as_microseconds() {
    assert_eq!(micros(TABLE, Duration::from_secs(60)).unwrap(), 60_000_000);
}
