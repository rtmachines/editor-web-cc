//! Fixtures of the contract cases of the load request store (task 5.4).
//!
//! The fixtures go through the ports and `UnitOfWork::commit` on both adapters (design D13).

use std::time::Duration;

use recipe_app::ports::{InsertedLoad, LoadRequestRow, NewLoadRequest, RowImage};
use recipe_domain::machine_link::LoadRequestId;
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::{RecipeId, RecipeVersionId};
use uuid::Uuid;

use crate::contract::harness::{Harness, begin, commit, fixture_hash};
use crate::contract::images::Kind;
use crate::contract::recipe_seed::{approve, create_recipe, plant};

/// The claim timeout of the fixtures, in seconds.
pub const CLAIM_TIMEOUT_SECONDS: u64 = 60;
/// The name of the partial unique index of `data-model.md` section 3.20.
pub const ACTIVE_UNIQUE: &str = "load_request_machine_id_active_unique";

/// A machine with a recipe and its approved version.
#[derive(Clone, Copy, Debug)]
pub struct World {
    /// The machine.
    pub machine: MachineId,
    /// The recipe of the machine.
    pub recipe: RecipeId,
    /// The approved version of the recipe.
    pub version: RecipeVersionId,
}

/// Insert the machine number `n`, one recipe, and its approved first version.
pub async fn world(h: &dyn Harness, n: u128) -> World {
    let built = plant(h, n, &format!("M{n}")).await;
    let recipe = create_recipe(h, &built, n, &format!("REF{n}")).await;
    let version = recipe.versions()[0].id();
    approve(h, version).await;
    World {
        machine: built.machine,
        recipe: recipe.id(),
        version,
    }
}

/// The id of the load request number `n`.
pub fn request_id(n: u128) -> LoadRequestId {
    LoadRequestId::from(Uuid::from_u128(0x1000_u128.checked_add(n).unwrap()))
}

/// The values of the request number `n` for `world`.
pub fn new_request(h: &dyn Harness, world: &World, n: u128) -> NewLoadRequest {
    NewLoadRequest {
        id: request_id(n),
        machine: world.machine,
        version: world.version,
        content_sha256: fixture_hash(),
        requested_by: h.user(),
        claim_timeout: Duration::from_secs(CLAIM_TIMEOUT_SECONDS),
    }
}

/// Insert a request in its own committed transaction and return the stored row.
pub async fn seed_request(h: &dyn Harness, new: &NewLoadRequest) -> LoadRequestRow {
    let mut tx = begin(h).await;
    let answer = tx.load_requests().insert_request(new).await.unwrap();
    commit(h, tx, new.machine).await;
    into_inserted(answer).expect("the seed id is new").0
}

/// Return the row and the image of an insert that stored a row. An existing row gives `None`.
pub fn into_inserted(answer: InsertedLoad) -> Option<(LoadRequestRow, RowImage)> {
    match answer {
        InsertedLoad::Inserted { row, after } => Some((row, after)),
        InsertedLoad::Existing(_) => None,
    }
}

/// Return the stored row of an insert that found its id. A stored row gives `None`.
pub fn into_existing(answer: InsertedLoad) -> Option<LoadRequestRow> {
    match answer {
        InsertedLoad::Existing(row) => Some(row),
        InsertedLoad::Inserted { .. } => None,
    }
}

/// Read a request by id in a transaction that nothing commits.
pub async fn read(h: &dyn Harness, id: LoadRequestId) -> Option<LoadRequestRow> {
    let mut tx = begin(h).await;
    tx.machine_link_reads().load_request(id).await.unwrap()
}

/// The shape of a `load_request` image of a request that nobody changed (`data-model.md` section 3.20).
pub fn pending_shape() -> Vec<(&'static str, Kind)> {
    let text = [
        "id",
        "machine_id",
        "recipe_version_id",
        "content_sha256",
        "requested_by",
        "requested_at",
        "claim_deadline",
        "state",
        "created_at",
        "updated_at",
    ];
    let empty = [
        "claimed_by",
        "claimed_at",
        "result_deadline",
        "ended_at",
        "released_by",
        "released_at",
        "reported_at",
        "received_outcome",
        "received_sha256",
        "received_reason",
        "received_written",
        "vendor_code",
        "reason",
        "written",
    ];
    text.iter()
        .map(|key| (*key, Kind::String))
        .chain(empty.iter().map(|key| (*key, Kind::Null)))
        .collect()
}
