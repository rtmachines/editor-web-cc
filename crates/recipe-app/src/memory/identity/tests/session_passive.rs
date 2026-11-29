//! Tests of `SessionStore::authenticate_passive` on the in-memory store (design D10, ADR-0227).

use std::time::Duration;

use recipe_domain::identity::Role;

use super::{IDLE, at, csrf, new_session, new_user, session_id, store, user_id};
use crate::memory::MemoryStore;
use crate::ports::{SessionLimits, SessionStore as _};

fn limits() -> SessionLimits {
    SessionLimits {
        idle_timeout: IDLE,
        absolute_timeout: Duration::from_secs(12 * 60 * 60),
    }
}

fn seeded() -> MemoryStore {
    let store = store();
    let mut user = new_user(1, "anna", Role::ProcessEngineer);
    user.must_change_password = true;
    store.seed_user(&user);
    store.seed_session(&new_session(1, user_id(1), 0));
    store
}

fn idle_seconds() -> i64 {
    i64::try_from(IDLE.as_secs()).unwrap()
}

#[tokio::test]
async fn machine_link_memory_session_passive_returns_the_user_data_and_moves_no_time() {
    let store = seeded();
    store.clock().advance(time::Duration::seconds(600));
    let row = store
        .authenticate_passive(&session_id(1), &limits())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.user_id, user_id(1));
    assert_eq!(row.login.as_str(), "anna");
    assert_eq!(row.role, Role::ProcessEngineer);
    assert!(row.must_change_password);
    assert_eq!(row.epoch, 0);
    assert_eq!(row.csrf_token.to_hex(), csrf(1).to_hex());
    assert_eq!(row.created_at, at(0));
    assert_eq!(row.last_seen_at, at(0));
    assert_eq!(row.expires_at, at(idle_seconds()));
    let stored = store.state().sessions.get(&session_id(1)).unwrap().clone();
    assert_eq!(stored.last_seen_at, at(0));
    assert_eq!(stored.expires_at, at(idle_seconds()));
}

#[tokio::test]
async fn machine_link_memory_session_passive_polls_do_not_keep_a_session_alive() {
    let store = seeded();
    let half = idle_seconds() / 2;
    for step in [half, half - 1] {
        store.clock().advance(time::Duration::seconds(step));
        let row = store
            .authenticate_passive(&session_id(1), &limits())
            .await
            .unwrap();
        assert!(row.is_some());
    }
    store.clock().advance(time::Duration::seconds(1));
    let row = store
        .authenticate_passive(&session_id(1), &limits())
        .await
        .unwrap();
    assert!(row.is_none());
}

#[tokio::test]
async fn machine_link_memory_session_passive_refuses_a_missing_session() {
    let store = store();
    let row = store
        .authenticate_passive(&session_id(1), &limits())
        .await
        .unwrap();
    assert!(row.is_none());
}

#[tokio::test]
async fn machine_link_memory_session_passive_refuses_an_idle_expired_session() {
    let store = seeded();
    store
        .clock()
        .advance(time::Duration::seconds(idle_seconds()));
    let row = store
        .authenticate_passive(&session_id(1), &limits())
        .await
        .unwrap();
    assert!(row.is_none());
}

#[tokio::test]
async fn machine_link_memory_session_passive_refuses_a_session_past_the_absolute_timeout() {
    let store = seeded();
    store.clock().advance(time::Duration::seconds(600));
    let short = SessionLimits {
        idle_timeout: IDLE,
        absolute_timeout: Duration::from_secs(600),
    };
    let row = store
        .authenticate_passive(&session_id(1), &short)
        .await
        .unwrap();
    assert!(row.is_none());
}

#[tokio::test]
async fn machine_link_memory_session_passive_refuses_an_old_epoch() {
    let store = seeded();
    store.update_state(|state, _now| {
        state.users.get_mut(&user_id(1)).unwrap().session_epoch = 1;
    });
    let row = store
        .authenticate_passive(&session_id(1), &limits())
        .await
        .unwrap();
    assert!(row.is_none());
}

#[tokio::test]
async fn machine_link_memory_session_passive_refuses_an_inactive_account() {
    let store = seeded();
    store.update_state(|state, _now| {
        state.users.get_mut(&user_id(1)).unwrap().is_active = false;
    });
    let row = store
        .authenticate_passive(&session_id(1), &limits())
        .await
        .unwrap();
    assert!(row.is_none());
}

#[tokio::test]
async fn machine_link_memory_session_passive_leaves_the_state_unchanged_after_a_refusal() {
    let store = seeded();
    store.update_state(|state, _now| {
        state.users.get_mut(&user_id(1)).unwrap().is_active = false;
    });
    let before = store.state().sessions.get(&session_id(1)).unwrap().clone();
    let _ = store
        .authenticate_passive(&session_id(1), &limits())
        .await
        .unwrap();
    let after = store.state().sessions.get(&session_id(1)).unwrap().clone();
    assert_eq!(after.last_seen_at, before.last_seen_at);
    assert_eq!(after.expires_at, before.expires_at);
}
