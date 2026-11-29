//! Contract cases of `SessionStore::authenticate_passive` (task 5.10 of `machine-link`, ADR-0227).
//!
//! Each case runs on `MemoryStore` and on `Database`. A passive check writes no column, so a
//! valid session keeps `last_seen_at` and `expires_at`. A refusal equals the refusal of the
//! normal statement.

use std::time::Duration;

use recipe_app::ports::SessionLimits;
use recipe_domain::identity::{Role, SessionId, SessionToken};

use super::{INSERT_IDLE, LIMITS, new_session, store, user_with_session};
use crate::contract::harness::{Harness, begin, commit, new_user, seed_user};
use crate::contract::seed::machine_id;

async fn passive(h: &dyn Harness, id: &SessionId) -> bool {
    h.session_store()
        .authenticate_passive(id, &LIMITS)
        .await
        .unwrap()
        .is_some()
}

async fn session_passive_check_of_a_valid_session_moves_no_time(h: &dyn Harness) {
    let mut user = new_user("akowal", Role::ProcessEngineer);
    user.must_change_password = true;
    seed_user(h.unit_of_work().as_ref(), &user).await;
    let (_, session) = new_session(user.id, 0, 7, INSERT_IDLE);
    store(h, &session).await;

    let first = h
        .session_store()
        .authenticate_passive(&session.id, &LIMITS)
        .await
        .unwrap()
        .expect("the session is valid");
    let second = h
        .session_store()
        .authenticate_passive(&session.id, &LIMITS)
        .await
        .unwrap()
        .expect("the session is valid");

    assert_eq!(first.id, session.id);
    assert_eq!(first.user_id, user.id);
    assert_eq!(first.login, user.login);
    assert_eq!(first.role, Role::ProcessEngineer);
    assert!(first.must_change_password);
    assert_eq!(first.epoch, 0);
    assert_eq!(first.csrf_token.to_hex(), session.csrf_token.to_hex());
    let first_deadline = first
        .created_at
        .as_offset_date_time()
        .checked_add(time::Duration::try_from(INSERT_IDLE).unwrap());
    assert_eq!(first.last_seen_at, first.created_at);
    assert_eq!(
        Some(*first.expires_at.as_offset_date_time()),
        first_deadline
    );
    assert_eq!(second.last_seen_at, first.last_seen_at);
    assert_eq!(second.expires_at, first.expires_at);
}

async fn session_passive_check_leaves_the_stored_times_that_the_normal_check_moves(
    h: &dyn Harness,
) {
    let (_, id) = user_with_session(h, "akowal", 7).await;
    let before = h
        .session_store()
        .authenticate_passive(&id, &LIMITS)
        .await
        .unwrap()
        .expect("the session is valid");

    let moved = h
        .session_store()
        .authenticate(&id, &LIMITS)
        .await
        .unwrap()
        .expect("the session is valid");
    let after = h
        .session_store()
        .authenticate_passive(&id, &LIMITS)
        .await
        .unwrap()
        .expect("the session is valid");

    assert!(moved.expires_at > before.expires_at);
    assert_eq!(after.last_seen_at, moved.last_seen_at);
    assert_eq!(after.expires_at, moved.expires_at);
}

async fn session_passive_check_of_an_idle_session_gives_none(h: &dyn Harness) {
    let user = new_user("akowal", Role::Operator);
    seed_user(h.unit_of_work().as_ref(), &user).await;
    let (_, session) = new_session(user.id, 0, 7, Duration::ZERO);
    store(h, &session).await;

    assert!(!passive(h, &session.id).await);
}

async fn session_passive_check_past_the_absolute_timeout_gives_none(h: &dyn Harness) {
    let (_, id) = user_with_session(h, "akowal", 7).await;
    let limits = SessionLimits {
        idle_timeout: LIMITS.idle_timeout,
        absolute_timeout: Duration::ZERO,
    };

    let row = h
        .session_store()
        .authenticate_passive(&id, &limits)
        .await
        .unwrap();

    assert!(row.is_none());
    assert!(passive(h, &id).await);
}

async fn session_passive_check_of_an_inactive_user_gives_none(h: &dyn Harness) {
    let user = new_user("akowal", Role::Operator);
    seed_user(h.unit_of_work().as_ref(), &user).await;
    let (_, session) = new_session(user.id, 1, 7, INSERT_IDLE);
    let mut tx = begin(h).await;
    tx.users().deactivate(user.id).await.unwrap();
    tx.sessions().insert(&session).await.unwrap();
    commit(h, tx, machine_id(1)).await;

    assert!(!passive(h, &session.id).await);
}

async fn session_passive_check_with_an_old_epoch_gives_none(h: &dyn Harness) {
    let (user, id) = user_with_session(h, "akowal", 7).await;
    assert!(passive(h, &id).await);

    let mut tx = begin(h).await;
    tx.users().set_role(user, Role::Operator).await.unwrap();
    commit(h, tx, machine_id(1)).await;

    assert!(!passive(h, &id).await);
}

async fn session_passive_check_of_a_deleted_and_an_unknown_session_gives_none(h: &dyn Harness) {
    let (_, id) = user_with_session(h, "akowal", 7).await;
    let mut tx = begin(h).await;
    tx.sessions().delete(&id).await.unwrap();
    commit(h, tx, machine_id(1)).await;
    let unknown = SessionId::of(&SessionToken::from_bytes([0xee; 16]));

    let deleted = h.session_store().authenticate_passive(&id, &LIMITS).await;
    let missing = h
        .session_store()
        .authenticate_passive(&unknown, &LIMITS)
        .await;

    assert!(matches!(deleted, Ok(None)), "{deleted:?}");
    assert!(matches!(missing, Ok(None)), "{missing:?}");
}

contract_case!(
    session_passive_check_of_a_valid_session_moves_no_time,
    session_passive_check_of_a_valid_session_moves_no_time_memory,
    session_passive_check_of_a_valid_session_moves_no_time_postgres
);
contract_case!(
    session_passive_check_leaves_the_stored_times_that_the_normal_check_moves,
    session_passive_check_leaves_the_stored_times_that_the_normal_check_moves_memory,
    session_passive_check_leaves_the_stored_times_that_the_normal_check_moves_postgres
);
contract_case!(
    session_passive_check_of_an_idle_session_gives_none,
    session_passive_check_of_an_idle_session_gives_none_memory,
    session_passive_check_of_an_idle_session_gives_none_postgres
);
contract_case!(
    session_passive_check_past_the_absolute_timeout_gives_none,
    session_passive_check_past_the_absolute_timeout_gives_none_memory,
    session_passive_check_past_the_absolute_timeout_gives_none_postgres
);
contract_case!(
    session_passive_check_of_an_inactive_user_gives_none,
    session_passive_check_of_an_inactive_user_gives_none_memory,
    session_passive_check_of_an_inactive_user_gives_none_postgres
);
contract_case!(
    session_passive_check_with_an_old_epoch_gives_none,
    session_passive_check_with_an_old_epoch_gives_none_memory,
    session_passive_check_with_an_old_epoch_gives_none_postgres
);
contract_case!(
    session_passive_check_of_a_deleted_and_an_unknown_session_gives_none,
    session_passive_check_of_a_deleted_and_an_unknown_session_gives_none_memory,
    session_passive_check_of_a_deleted_and_an_unknown_session_gives_none_postgres
);
