//! Tests of the Basic permit (task 3.7, design D2 step 1, ADR-0109 (n)).

use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::time::Duration;

use recipe_domain::audit::RequestId;
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::{KeyRing, Password, PasswordHash, TypedLogin};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::auth::RequestMeta;
use crate::blocking::AppSettings;
use crate::context::AppContext;
use crate::error::{AppError, TimeoutStage};
use crate::identity::fixtures::{IdentityFixture, fake_hash};
use crate::identity::{
    BasicPool, BlockingHasher, HashGate, IdentityContext, IdentitySettings, Login, LoginInput,
};
use crate::memory::{MemoryClock, MemoryStore};

const PASSWORD: &str = "correct-horse-battery";

fn login_input() -> LoginInput {
    LoginInput {
        login: TypedLogin::parse("anna").unwrap(),
        password: Password::parse(PASSWORD).unwrap(),
        client_ip: IpAddr::V4(Ipv4Addr::new(10, 0, 0, 5)),
        old_session: None,
    }
}

fn meta() -> RequestMeta {
    RequestMeta::new(RequestId::from(Uuid::from_u128(0x77)), None, None, None)
}

#[tokio::test(start_paused = true)]
async fn a_second_basic_check_times_out_after_the_acquire_timeout() {
    let fixture = IdentityFixture::new();
    let timeout = fixture.context.settings().argon2_acquire_timeout;
    let first = fixture
        .context
        .acquire_basic(BasicPool::Export)
        .await
        .unwrap();

    let started = tokio::time::Instant::now();
    let error = fixture
        .context
        .acquire_basic(BasicPool::Export)
        .await
        .err()
        .unwrap();

    assert!(started.elapsed() >= timeout);
    assert_eq!(error.code(), ErrorCode::WEB_009);
    assert!(matches!(
        error,
        AppError::Timeout {
            stage: TimeoutStage::Argon2Permit
        }
    ));
    drop(first);
}

#[tokio::test(start_paused = true)]
async fn a_dropped_basic_check_lets_the_next_basic_check_in() {
    let fixture = IdentityFixture::new();
    let first = fixture
        .context
        .acquire_basic(BasicPool::Export)
        .await
        .unwrap();

    drop(first);

    assert!(
        fixture
            .context
            .acquire_basic(BasicPool::Export)
            .await
            .is_ok()
    );
}

#[tokio::test(start_paused = true)]
async fn a_login_still_gets_an_argon2_permit_while_a_basic_check_holds_its_permits() {
    let fixture = IdentityFixture::new();
    fixture.seed_anna(PASSWORD, false);
    let held = fixture
        .context
        .acquire_basic(BasicPool::Export)
        .await
        .unwrap();
    let total = fixture.context.settings().argon2_permits;
    assert_eq!(
        fixture.context.gate().available_permits(),
        total.checked_sub(1).unwrap()
    );

    let outcome = Login::new(fixture.context.clone())
        .execute(&meta(), login_input())
        .await;

    assert!(outcome.is_ok(), "{:?}", outcome.err());
    drop(held);
    assert_eq!(fixture.context.gate().available_permits(), total);
}

#[tokio::test(start_paused = true)]
async fn the_basic_gate_uses_the_acquire_timeout_for_the_hash_permit_too() {
    let fixture = IdentityFixture::new();
    let timeout = fixture.context.settings().argon2_acquire_timeout;
    let total = fixture.context.settings().argon2_permits;
    let mut hash_permits = Vec::new();
    for _ in 0..total {
        hash_permits.push(fixture.context.gate().acquire().await.unwrap());
    }

    let started = tokio::time::Instant::now();
    let error = fixture
        .context
        .acquire_basic(BasicPool::Export)
        .await
        .err()
        .unwrap();

    assert!(started.elapsed() >= timeout);
    assert_eq!(error.code(), ErrorCode::WEB_009);
    drop(hash_permits);
    // The failed call must give the Basic permit back.
    assert!(
        fixture
            .context
            .acquire_basic(BasicPool::Export)
            .await
            .is_ok()
    );
}

const LOGIN_KEY: &str = "0101010101010101010101010101010101010101010101010101010101010101";

/// Build a context whose hasher blocks until a test opens it.
fn blocking_context(hasher: &Arc<BlockingHasher>) -> IdentityContext {
    let clock = MemoryClock::new(OffsetDateTime::from_unix_timestamp(1_000_000).unwrap());
    let store = MemoryStore::with_clock(clock.clone());
    let settings = IdentitySettings::default();
    let app = AppContext::new(
        Arc::new(store.clone()),
        Arc::new(store.sink()),
        Arc::new(clock),
        AppSettings::default(),
    );
    let gate = HashGate::new(
        settings.argon2_permits,
        settings.argon2_acquire_timeout,
        hasher.clone(),
    );
    IdentityContext::new(
        app,
        Arc::new(store.clone()),
        Arc::new(store),
        gate,
        KeyRing::parse(LOGIN_KEY).unwrap(),
        settings,
    )
}

/// Open the hasher when a test ends, so that a failed assertion never leaves a blocked thread.
struct ReleaseOnDrop(Arc<BlockingHasher>);

impl Drop for ReleaseOnDrop {
    fn drop(&mut self) {
        self.0.release();
    }
}

/// Start a hash that holds `permit` until the hasher opens.
fn hold_hash(
    permit: crate::identity::HashPermit,
    stored: PasswordHash,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let typed = Password::parse(PASSWORD).unwrap();
        let _done = permit.verify(typed, Some(stored)).await;
    })
}

/// Wait until the Argon2 gate has `expected` free permits, or until ten real seconds pass.
async fn wait_for_hash_permits(context: &IdentityContext, expected: usize) -> bool {
    let deadline = std::time::Instant::now()
        .checked_add(Duration::from_secs(10))
        .unwrap();
    while context.gate().available_permits() != expected {
        if std::time::Instant::now() > deadline {
            return false;
        }
        tokio::task::yield_now().await;
        std::thread::yield_now();
    }
    true
}

#[tokio::test(start_paused = true)]
async fn a_running_adapter_hash_blocks_only_the_adapter_pool() {
    let hasher = Arc::new(BlockingHasher::new());
    let _release = ReleaseOnDrop(Arc::clone(&hasher));
    let context = blocking_context(&hasher);
    let timeout = context.settings().argon2_acquire_timeout;
    let first = context.acquire_basic(BasicPool::Adapter).await.unwrap();
    let running = hold_hash(first, fake_hash(PASSWORD));
    assert!(hasher.wait_started(1).await, "the hash did not start");

    // A running blocking task stops the auto-advance of paused time, so the test advances it.
    let second = {
        let context = context.clone();
        tokio::spawn(async move { context.acquire_basic(BasicPool::Adapter).await.err() })
    };
    tokio::task::yield_now().await;
    tokio::time::advance(timeout.checked_add(Duration::from_millis(1)).unwrap()).await;
    let error = second
        .await
        .unwrap()
        .expect("a second adapter check got a permit while the first hash runs");
    assert_eq!(error.code(), ErrorCode::WEB_009);
    assert!(matches!(
        error,
        AppError::Timeout {
            stage: TimeoutStage::Argon2Permit
        }
    ));

    let export = context.acquire_basic(BasicPool::Export).await;
    assert!(export.is_ok(), "the export pool lost its permit");
    let first_login = context.gate().acquire().await;
    let second_login = context.gate().acquire().await;
    assert!(first_login.is_ok() && second_login.is_ok());

    drop((export, first_login, second_login));
    hasher.release();
    running.await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn each_pool_gives_its_permit_back_after_the_hash_ends() {
    let hasher = Arc::new(BlockingHasher::new());
    let _release = ReleaseOnDrop(Arc::clone(&hasher));
    let context = blocking_context(&hasher);
    let total = context.settings().argon2_permits;
    let adapter = context.acquire_basic(BasicPool::Adapter).await.unwrap();
    let export = context.acquire_basic(BasicPool::Export).await.unwrap();
    let adapter_hash = hold_hash(adapter, fake_hash(PASSWORD));
    let export_hash = hold_hash(export, fake_hash(PASSWORD));
    assert!(hasher.wait_started(2).await, "the hashes did not start");
    assert_eq!(
        context.gate().available_permits(),
        total.checked_sub(2).unwrap()
    );

    hasher.release();
    adapter_hash.await.unwrap();
    export_hash.await.unwrap();

    assert!(
        wait_for_hash_permits(&context, total).await,
        "permits stayed held"
    );
    assert!(context.acquire_basic(BasicPool::Adapter).await.is_ok());
    assert!(context.acquire_basic(BasicPool::Export).await.is_ok());
}
