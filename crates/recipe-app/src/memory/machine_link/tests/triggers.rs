//! The trigger rules of `load_request` on a changed row (`data-model.md` section 4.16, ADR-0227).
//!
//! `check_transition` mirrors `load_request_transition`: the same checks in the same order, with
//! the same codes. A port method can reach `E-LNK-030`, `E-LNK-035`, and `E-LNK-037`. The other
//! codes guard rows that the methods never build, so only the pure function shows them.

use std::time::Duration;

use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::Sha256;
use recipe_domain::machine_link::{LoadFailureReason, LoadRequestState, WrittenExtent};

use super::super::triggers::check_transition;
use super::{LoadRequestRow, at, claimed, load_id, mid, pending, user, version_of, world};
use crate::error::StorageError;
use crate::memory::fixtures::Fixture;
use crate::ports::{Isolation, LoadRequestRepository as _, LoadResultBody, StoredOutcome};

/// The code of the refusal, or `None` for a change that the trigger accepts.
fn refused(old: &LoadRequestRow, new: &LoadRequestRow) -> Option<ErrorCode> {
    let error = check_transition(old, new).err()?;
    assert!(
        matches!(error, StorageError::Constraint { .. }),
        "not a trigger error: {error:?}"
    );
    Some(error.code())
}

/// A request that `by` claimed and that nobody released.
fn held() -> LoadRequestRow {
    claimed(7, 1, 5, at(50))
}

/// `held()` after the first result: the hash that the adapter reports is the hash of the request.
fn succeeded() -> LoadRequestRow {
    LoadRequestRow {
        state: LoadRequestState::Succeeded,
        reported_at: Some(at(0)),
        received: Some(LoadResultBody::Succeeded {
            content_sha256: Sha256::from([0xab; 32]),
        }),
        outcome: Some(StoredOutcome::Succeeded),
        ..held()
    }
}

/// `held()` after a failed result.
fn failed() -> LoadRequestRow {
    LoadRequestRow {
        state: LoadRequestState::Failed,
        reported_at: Some(at(0)),
        received: Some(LoadResultBody::Failed {
            reason: LoadFailureReason::WriteFailed,
            written: WrittenExtent::Partial,
            vendor_code: None,
        }),
        outcome: Some(StoredOutcome::Failed {
            reason: LoadFailureReason::WriteFailed,
            written: WrittenExtent::Partial,
        }),
        ..held()
    }
}

/// `held()` after a release.
fn released() -> LoadRequestRow {
    LoadRequestRow {
        state: LoadRequestState::Released,
        released_by: Some(user(9)),
        released_at: Some(at(-1)),
        ..held()
    }
}

#[test]
fn machine_link_memory_triggers_accept_every_legal_change() {
    let ended = |state| LoadRequestRow {
        state,
        ended_at: Some(at(0)),
        ..pending(7, 1)
    };
    let mismatch = LoadRequestRow {
        received: Some(LoadResultBody::Succeeded {
            content_sha256: Sha256::from([0xcd; 32]),
        }),
        outcome: Some(StoredOutcome::Failed {
            reason: LoadFailureReason::HashMismatch,
            written: WrittenExtent::All,
        }),
        ..failed()
    };
    let later = LoadRequestRow {
        result_deadline: Some(at(90)),
        ..held()
    };
    let changes = [
        (pending(7, 1), held(), "claim"),
        (pending(7, 1), ended(LoadRequestState::Expired), "expire"),
        (pending(7, 1), ended(LoadRequestState::Cancelled), "cancel"),
        (held(), later, "lease"),
        (held(), released(), "release"),
        (held(), succeeded(), "succeeded"),
        (held(), failed(), "failed"),
        (held(), mismatch.clone(), "hash mismatch"),
        (
            released(),
            LoadRequestRow {
                released_by: Some(user(9)),
                released_at: Some(at(-1)),
                ..succeeded()
            },
            "late result",
        ),
        (
            released(),
            LoadRequestRow {
                released_by: Some(user(9)),
                released_at: Some(at(-1)),
                ..mismatch
            },
            "late mismatch",
        ),
    ];
    for (old, new, name) in changes {
        assert_eq!(refused(&old, &new), None, "{name}");
    }
}

#[test]
fn machine_link_memory_triggers_refuse_a_changed_identity_column_with_e_lnk_033() {
    let old = pending(7, 1);
    let changes = [
        LoadRequestRow {
            id: load_id(8),
            ..old.clone()
        },
        LoadRequestRow {
            machine: mid(2),
            ..old.clone()
        },
        LoadRequestRow {
            version: version_of(2),
            ..old.clone()
        },
        LoadRequestRow {
            content_sha256: Sha256::from([0xcd; 32]),
            ..old.clone()
        },
        LoadRequestRow {
            requested_by: user(91),
            ..old.clone()
        },
        LoadRequestRow {
            requested_at: at(-9),
            ..old.clone()
        },
        LoadRequestRow {
            claim_deadline: at(51),
            ..old.clone()
        },
    ];
    for new in changes {
        assert_eq!(refused(&old, &new), Some(ErrorCode::LNK_033), "{new:?}");
    }
}

#[test]
fn machine_link_memory_triggers_check_the_transition_table_before_the_columns() {
    let cancelled = LoadRequestRow {
        state: LoadRequestState::Cancelled,
        ended_at: Some(at(-1)),
        ..pending(7, 1)
    };
    for new in [pending(7, 1), held(), succeeded()] {
        assert_eq!(refused(&cancelled, &new), Some(ErrorCode::LNK_030));
    }
    assert_eq!(refused(&held(), &pending(7, 1)), Some(ErrorCode::LNK_030));
    assert_eq!(refused(&released(), &held()), Some(ErrorCode::LNK_030));
}

#[test]
fn machine_link_memory_triggers_refuse_a_changed_claim_or_release_with_e_lnk_037() {
    let new_claimant = LoadRequestRow {
        claimed_by: Some(user(6)),
        ..held()
    };
    let new_claim_time = LoadRequestRow {
        claimed_at: Some(at(0)),
        ..held()
    };
    let new_releaser = LoadRequestRow {
        released_by: Some(user(8)),
        ..released()
    };
    let new_release_time = LoadRequestRow {
        released_at: Some(at(0)),
        ..released()
    };
    assert_eq!(refused(&held(), &new_claimant), Some(ErrorCode::LNK_037));
    assert_eq!(refused(&held(), &new_claim_time), Some(ErrorCode::LNK_037));
    assert_eq!(
        refused(
            &released(),
            &LoadRequestRow {
                state: LoadRequestState::Succeeded,
                ..new_releaser
            }
        ),
        Some(ErrorCode::LNK_037)
    );
    assert_eq!(
        refused(
            &released(),
            &LoadRequestRow {
                state: LoadRequestState::Succeeded,
                ..new_release_time
            }
        ),
        Some(ErrorCode::LNK_037)
    );
}

#[test]
fn machine_link_memory_triggers_refuse_columns_that_do_not_fit_the_state_with_e_lnk_034() {
    let without_deadline = LoadRequestRow {
        result_deadline: None,
        ..held()
    };
    let claimed_with_release = LoadRequestRow {
        released_by: Some(user(9)),
        released_at: Some(at(0)),
        ..held()
    };
    let half_release = LoadRequestRow {
        released_at: None,
        ..released()
    };
    let claimed_cancelled = LoadRequestRow {
        state: LoadRequestState::Cancelled,
        ended_at: Some(at(0)),
        claimed_by: Some(user(5)),
        claimed_at: Some(at(0)),
        result_deadline: Some(at(50)),
        ..pending(7, 1)
    };
    let release_set_by_a_result = LoadRequestRow {
        released_by: Some(user(9)),
        released_at: Some(at(0)),
        ..succeeded()
    };
    assert_eq!(
        refused(
            &pending(7, 1),
            &LoadRequestRow {
                claimed_by: None,
                ..held()
            }
        ),
        Some(ErrorCode::LNK_034)
    );
    assert_eq!(
        refused(&pending(7, 1), &without_deadline),
        Some(ErrorCode::LNK_034)
    );
    assert_eq!(
        refused(&held(), &claimed_with_release),
        Some(ErrorCode::LNK_034)
    );
    assert_eq!(refused(&held(), &half_release), Some(ErrorCode::LNK_034));
    assert_eq!(
        refused(&pending(7, 1), &claimed_cancelled),
        Some(ErrorCode::LNK_034)
    );
    assert_eq!(
        refused(&held(), &release_set_by_a_result),
        Some(ErrorCode::LNK_034)
    );
}

#[test]
fn machine_link_memory_triggers_refuse_a_result_or_end_time_that_does_not_fit_with_e_lnk_035() {
    let no_end_time = LoadRequestRow {
        state: LoadRequestState::Expired,
        ..pending(7, 1)
    };
    let end_time_on_a_claim = LoadRequestRow {
        ended_at: Some(at(0)),
        ..held()
    };
    let result_on_a_claim = LoadRequestRow {
        reported_at: Some(at(0)),
        ..held()
    };
    let wrong_hash = LoadRequestRow {
        received: Some(LoadResultBody::Succeeded {
            content_sha256: Sha256::from([0xcd; 32]),
        }),
        ..succeeded()
    };
    let no_report_time = LoadRequestRow {
        reported_at: None,
        ..succeeded()
    };
    let end_time_on_a_result = LoadRequestRow {
        ended_at: Some(at(0)),
        ..succeeded()
    };
    let failed_with_other_reason = LoadRequestRow {
        outcome: Some(StoredOutcome::Failed {
            reason: LoadFailureReason::VerifyFailed,
            written: WrittenExtent::Partial,
        }),
        ..failed()
    };
    let failed_without_outcome = LoadRequestRow {
        outcome: None,
        ..failed()
    };
    let equal_hash_marked_as_mismatch = LoadRequestRow {
        received: Some(LoadResultBody::Succeeded {
            content_sha256: Sha256::from([0xab; 32]),
        }),
        outcome: Some(StoredOutcome::Failed {
            reason: LoadFailureReason::HashMismatch,
            written: WrittenExtent::All,
        }),
        ..failed()
    };
    let succeeded_with_failed_outcome = LoadRequestRow {
        outcome: failed().outcome,
        ..succeeded()
    };
    let cases = [
        (pending(7, 1), no_end_time, "expired without ended_at"),
        (held(), end_time_on_a_claim, "claimed with ended_at"),
        (held(), result_on_a_claim, "claimed with a result"),
        (held(), wrong_hash, "succeeded with another hash"),
        (held(), no_report_time, "succeeded without reported_at"),
        (held(), end_time_on_a_result, "succeeded with ended_at"),
        (
            held(),
            failed_with_other_reason,
            "failed with another reason",
        ),
        (held(), failed_without_outcome, "failed without outcome"),
        (
            held(),
            equal_hash_marked_as_mismatch,
            "equal hash as mismatch",
        ),
        (
            held(),
            succeeded_with_failed_outcome,
            "succeeded with failed outcome",
        ),
    ];
    for (old, new, name) in cases {
        assert_eq!(refused(&old, &new), Some(ErrorCode::LNK_035), "{name}");
    }
}

#[test]
fn machine_link_memory_triggers_refuse_a_result_deadline_that_cannot_change_with_e_lnk_036() {
    let earlier = LoadRequestRow {
        result_deadline: Some(at(49)),
        ..held()
    };
    let moved_by_a_release = LoadRequestRow {
        result_deadline: Some(at(90)),
        ..released()
    };
    let moved_by_a_result = LoadRequestRow {
        result_deadline: Some(at(90)),
        ..succeeded()
    };
    assert_eq!(refused(&held(), &earlier), Some(ErrorCode::LNK_036));
    assert_eq!(
        refused(&held(), &moved_by_a_release),
        Some(ErrorCode::LNK_036)
    );
    assert_eq!(
        refused(&held(), &moved_by_a_result),
        Some(ErrorCode::LNK_036)
    );
}

fn begin(fixture: &Fixture) -> crate::memory::MemoryTransaction {
    fixture
        .store
        .begin_memory(Isolation::ReadCommitted)
        .unwrap()
}

#[tokio::test]
async fn machine_link_memory_triggers_a_second_claim_gives_e_lnk_037_and_writes_nothing() {
    let fixture = world();
    fixture.store.seed_load_request(&held());
    let mut tx = begin(&fixture);

    let error = tx
        .claim_request(load_id(7), user(6), Duration::from_secs(120))
        .await
        .unwrap_err();

    assert_eq!(error.code(), ErrorCode::LNK_037, "{error:?}");
    assert_eq!(tx.state().load_requests.get(&load_id(7)), Some(&held()));
}

#[tokio::test]
async fn machine_link_memory_triggers_a_result_with_another_hash_gives_e_lnk_035_and_writes_nothing()
 {
    let fixture = world();
    fixture.store.seed_load_request(&held());
    let mut tx = begin(&fixture);
    let received = LoadResultBody::Succeeded {
        content_sha256: Sha256::from([0xcd; 32]),
    };

    let error = tx
        .record_result(load_id(7), &received, &StoredOutcome::Succeeded)
        .await
        .unwrap_err();

    assert_eq!(error.code(), ErrorCode::LNK_035, "{error:?}");
    assert_eq!(tx.state().load_requests.get(&load_id(7)), Some(&held()));
}
