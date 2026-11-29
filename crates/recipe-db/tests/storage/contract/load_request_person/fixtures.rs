//! Fixtures of the contract cases of `CancelRecipeLoad` and `ReleaseRecipeLoad` (task 5.5).
//!
//! The release cases need a `claimed` request. Both sides move the seed to `claimed` with the port
//! `claim_request` (task 5.6).

use std::time::Duration;

use recipe_app::ports::LoadRequestRow;
use recipe_domain::machine_link::LoadRequestId;

use crate::contract::harness::{Harness, begin, commit};
use crate::contract::load_request_request::fixtures::{
    World, new_request, read, seed_request, world,
};

/// The result timeout of the seeded claim, in seconds.
const RESULT_TIMEOUT_SECONDS: u64 = 600;

/// Seed a request and a machine, and return both with the request in the state `pending`.
pub async fn pending_request(h: &dyn Harness, n: u128) -> (World, LoadRequestRow) {
    let world = world(h, n).await;
    let stored = seed_request(h, &new_request(h, &world, n)).await;
    (world, stored)
}

/// Seed a request and move it to `claimed` by the harness user. Return the stored row.
pub async fn claimed_request(h: &dyn Harness, n: u128) -> (World, LoadRequestRow) {
    let (world, stored) = pending_request(h, n).await;
    claim(h, world, stored.id).await;
    let claimed = read(h, stored.id).await.expect("the row stays");
    (world, claimed)
}

/// Move the request `id` to `claimed` by the harness user.
async fn claim(h: &dyn Harness, world: World, id: LoadRequestId) {
    let mut tx = begin(h).await;
    tx.load_requests().lock_request(id).await.unwrap();
    tx.load_requests()
        .claim_request(id, h.user(), Duration::from_secs(RESULT_TIMEOUT_SECONDS))
        .await
        .unwrap();
    commit(h, tx, world.machine).await;
}
