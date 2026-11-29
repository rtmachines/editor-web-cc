//! Fixtures of the contract cases of `CancelRecipeLoad` and `ReleaseRecipeLoad` (task 5.5).
//!
//! The release cases need a `claimed` request. `claim_request` is the SQL of task 5.6, so the
//! `Database` side moves the seed to `claimed` with one `UPDATE` as `recipe_app`. Task 5.6 can
//! switch that side to the port and delete `Claimer::Sql`.

use std::time::Duration;

use recipe_app::ports::LoadRequestRow;
use recipe_domain::machine_link::LoadRequestId;
use sqlx::Connection as _;

use crate::contract::harness::{Harness, begin, commit};
use crate::contract::load_request_request::fixtures::{
    World, new_request, read, seed_request, world,
};
use crate::contract::postgres_harness::PgHarness;
use crate::support::Role;

/// The result timeout of the seeded claim, in seconds.
const RESULT_TIMEOUT_SECONDS: u64 = 600;

/// The statement that claims a request on `Database`. It sets the three claimant columns together.
const CLAIM: &str = "\
UPDATE load_request \
SET state = 'claimed', claimed_by = $2, claimed_at = now(), \
    result_deadline = now() + $3 * interval '1 second' \
WHERE id = $1";

/// How a case moves a seeded request to `claimed`.
#[derive(Clone, Copy)]
pub enum Claimer<'a> {
    /// `claim_request` of the port. `MemoryStore` has it.
    Port,
    /// One `UPDATE` as `recipe_app` on `Database`.
    Sql(&'a PgHarness),
}

/// Seed a request and a machine, and return both with the request in the state `pending`.
pub async fn pending_request(h: &dyn Harness, n: u128) -> (World, LoadRequestRow) {
    let world = world(h, n).await;
    let stored = seed_request(h, &new_request(h, &world, n)).await;
    (world, stored)
}

/// Seed a request and move it to `claimed` by the harness user. Return the stored row.
pub async fn claimed_request(
    h: &dyn Harness,
    claimer: Claimer<'_>,
    n: u128,
) -> (World, LoadRequestRow) {
    let (world, stored) = pending_request(h, n).await;
    claim(h, claimer, world, stored.id).await;
    let claimed = read(h, stored.id).await.expect("the row stays");
    (world, claimed)
}

/// Move the request `id` to `claimed` by the harness user.
async fn claim(h: &dyn Harness, claimer: Claimer<'_>, world: World, id: LoadRequestId) {
    match claimer {
        Claimer::Port => {
            let mut tx = begin(h).await;
            tx.load_requests().lock_request(id).await.unwrap();
            tx.load_requests()
                .claim_request(id, h.user(), Duration::from_secs(RESULT_TIMEOUT_SECONDS))
                .await
                .unwrap();
            commit(h, tx, world.machine).await;
        }
        Claimer::Sql(pg) => {
            let mut session = pg.database.connect(Role::App).await;
            let mut tx = session.begin().await.unwrap();
            let changed = sqlx::query(CLAIM)
                .bind(*id.as_uuid())
                .bind(*h.user().as_uuid())
                .bind(i64::try_from(RESULT_TIMEOUT_SECONDS).unwrap())
                .execute(&mut *tx)
                .await
                .unwrap();
            assert_eq!(changed.rows_affected(), 1);
            tx.commit().await.unwrap();
        }
    }
}
