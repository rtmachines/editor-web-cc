//! The ports of the adapter link must be usable as trait objects (task 3.1 of `machine-link`).
//!
//! Each stub below returns a fixed answer. A port that is not object safe, or a method that
//! the use cases of D5 to D7 and D10 need but the trait lacks, fails to compile here. The real
//! in-memory adapters belong to the tasks 3.2 to 3.4.

use std::time::Duration;

use async_trait::async_trait;
use recipe_domain::export::Sha256;
use recipe_domain::identity::{SessionId, SessionToken, UserId};
use recipe_domain::machine_link::{
    AdapterRunId, EffectiveLoadRequestState, LoadFailureReason, LoadRequestId, LoadRequestState,
    MachineState, ReportSeq, VendorCode, WrittenExtent,
};
use recipe_domain::plant::{MachineCode, MachineId};
use recipe_domain::recipe::{RecipeId, RecipeVersionId, ReferenceNumber};
use recipe_domain::timestamp::Timestamp;
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

use super::{
    EntryOutcome, EntryRefusal, EntryResult, InsertedLoad, LinkPolicy, LinkStateRow, LinkedRequest,
    LoadRequestRepository, LoadRequestRow, LoadResultBody, LoadedLookup, LoadedRecipe, Locked,
    MachineLinkReads, MachineLinkStore, MachineLinkView, NewLoadRequest, OpenRequest, RowImage,
    SessionLimits, SessionRow, SessionStore, StatusEntry, StatusReport, StoredOutcome,
};
use crate::error::StorageError;

fn instant(seconds: i64) -> Timestamp {
    Timestamp::from(OffsetDateTime::from_unix_timestamp(seconds).unwrap())
}

fn uuid(number: u128) -> Uuid {
    Uuid::from_u128(number)
}

fn hash(byte: u8) -> Sha256 {
    Sha256::from([byte; 32])
}

fn image() -> RowImage {
    RowImage::new(json!({ "state": "pending" }))
}

fn pending_row() -> LoadRequestRow {
    LoadRequestRow {
        id: LoadRequestId::from(uuid(1)),
        machine: MachineId::from(uuid(2)),
        version: RecipeVersionId::from(uuid(3)),
        content_sha256: hash(0xab),
        requested_by: UserId::from(uuid(4)),
        requested_at: instant(100),
        claim_deadline: instant(160),
        state: LoadRequestState::Pending,
        claimed_by: None,
        claimed_at: None,
        result_deadline: None,
        ended_at: None,
        released_by: None,
        released_at: None,
        reported_at: None,
        received: None,
        outcome: None,
    }
}

fn link_row() -> LinkStateRow {
    LinkStateRow {
        machine: MachineId::from(uuid(2)),
        state: MachineState::ReadyForChangeover,
        run_id: AdapterRunId::from(uuid(5)),
        seq: ReportSeq::parse(7).unwrap(),
        loaded: None,
        reported_by: UserId::from(uuid(6)),
        received_at: instant(90),
    }
}

fn open_request() -> OpenRequest {
    OpenRequest {
        id: LoadRequestId::from(uuid(1)),
        machine: MachineCode::parse("M12").unwrap(),
        reference: ReferenceNumber::parse("R-100").unwrap(),
        version: 3,
        content_sha256: hash(0xab),
        result_deadline: None,
    }
}

fn policy() -> LinkPolicy {
    LinkPolicy {
        stale_after: Duration::from_secs(30),
        result_timeout: Duration::from_secs(300),
    }
}

fn report() -> StatusReport {
    StatusReport {
        account: UserId::from(uuid(6)),
        run_id: AdapterRunId::from(uuid(5)),
        seq: ReportSeq::parse(8).unwrap(),
        entries: vec![StatusEntry {
            machine: MachineCode::parse("M12").unwrap(),
            state: MachineState::Running,
            loaded: Some(LoadedRecipe {
                reference: ReferenceNumber::parse("R-100").unwrap(),
                version: 3,
                content_sha256: hash(0xab),
            }),
            claim: Some(LoadRequestId::from(uuid(1))),
        }],
    }
}

struct StoreStub;

#[async_trait]
impl MachineLinkStore for StoreStub {
    async fn record(
        &self,
        report: &StatusReport,
        _policy: &LinkPolicy,
    ) -> Result<Vec<EntryOutcome>, StorageError> {
        Ok(report
            .entries
            .iter()
            .map(|entry| EntryOutcome {
                machine: entry.machine,
                result: EntryResult::Refused {
                    reason: EntryRefusal::OtherRun,
                    claim_lost: entry.claim,
                },
            })
            .collect())
    }
}

#[tokio::test]
async fn machine_link_ports_record_answers_one_outcome_per_entry() {
    let store: &dyn MachineLinkStore = &StoreStub;

    let outcomes = store.record(&report(), &policy()).await.unwrap();

    assert_eq!(outcomes.len(), 1);
    assert_eq!(
        outcomes[0].result,
        EntryResult::Refused {
            reason: EntryRefusal::OtherRun,
            claim_lost: Some(LoadRequestId::from(uuid(1))),
        }
    );
}

#[test]
fn machine_link_ports_an_applied_entry_holds_pending_claimed_and_claim_lost() {
    let applied = EntryResult::Applied {
        pending: None,
        claimed: Some(open_request()),
        claim_lost: None,
    };

    assert!(matches!(
        applied,
        EntryResult::Applied { claimed: Some(request), .. } if request.version == 3
    ));
}

struct RequestsStub;

#[async_trait]
impl LoadRequestRepository for RequestsStub {
    async fn transaction_time(&mut self) -> Result<Timestamp, StorageError> {
        Ok(instant(120))
    }

    async fn link_state(
        &mut self,
        _machine: MachineId,
    ) -> Result<Option<LinkStateRow>, StorageError> {
        Ok(Some(link_row()))
    }

    async fn lock_recipe_key_share(&mut self, _recipe: RecipeId) -> Result<bool, StorageError> {
        Ok(true)
    }

    async fn lock_active_request(
        &mut self,
        _machine: MachineId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        Ok(Some(Locked {
            state: pending_row(),
            before: image(),
        }))
    }

    async fn lock_request(
        &mut self,
        _id: LoadRequestId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        Ok(None)
    }

    async fn lock_machine_request(
        &mut self,
        _machine: MachineId,
        _id: LoadRequestId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
        Ok(None)
    }

    async fn request_machine(
        &mut self,
        _id: LoadRequestId,
    ) -> Result<Option<MachineId>, StorageError> {
        Ok(Some(MachineId::from(uuid(2))))
    }

    async fn active_request(
        &mut self,
        _machine: MachineId,
    ) -> Result<Option<LoadRequestRow>, StorageError> {
        Ok(Some(pending_row()))
    }

    async fn insert_request(&mut self, new: &NewLoadRequest) -> Result<InsertedLoad, StorageError> {
        let mut row = pending_row();
        row.id = new.id;
        Ok(InsertedLoad::Inserted {
            row,
            after: image(),
        })
    }

    async fn expire_request(&mut self, _id: LoadRequestId) -> Result<RowImage, StorageError> {
        Ok(image())
    }

    async fn cancel_request(&mut self, _id: LoadRequestId) -> Result<RowImage, StorageError> {
        Ok(image())
    }

    async fn claim_request(
        &mut self,
        _id: LoadRequestId,
        _by: UserId,
        _result_timeout: Duration,
    ) -> Result<RowImage, StorageError> {
        Ok(image())
    }

    async fn release_request(
        &mut self,
        _id: LoadRequestId,
        _by: UserId,
    ) -> Result<RowImage, StorageError> {
        Ok(image())
    }

    async fn record_result(
        &mut self,
        _id: LoadRequestId,
        _received: &LoadResultBody,
        _stored: &StoredOutcome,
    ) -> Result<RowImage, StorageError> {
        Ok(image())
    }
}

fn new_request() -> NewLoadRequest {
    NewLoadRequest {
        id: LoadRequestId::from(uuid(9)),
        machine: MachineId::from(uuid(2)),
        version: RecipeVersionId::from(uuid(3)),
        content_sha256: hash(0xab),
        requested_by: UserId::from(uuid(4)),
        claim_timeout: Duration::from_secs(60),
    }
}

#[tokio::test]
async fn machine_link_ports_the_request_repository_covers_every_step_of_d7() {
    let repository: &mut dyn LoadRequestRepository = &mut RequestsStub;
    let machine = MachineId::from(uuid(2));
    let id = LoadRequestId::from(uuid(1));

    assert_eq!(repository.transaction_time().await.unwrap(), instant(120));
    assert!(repository.link_state(machine).await.unwrap().is_some());
    assert!(
        repository
            .lock_recipe_key_share(RecipeId::from(uuid(8)))
            .await
            .unwrap()
    );
    assert!(
        repository
            .lock_active_request(machine)
            .await
            .unwrap()
            .is_some()
    );
    assert!(repository.lock_request(id).await.unwrap().is_none());
    assert!(
        repository
            .lock_machine_request(machine, id)
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(repository.request_machine(id).await.unwrap(), Some(machine));
    assert!(repository.active_request(machine).await.unwrap().is_some());
    let inserted = repository.insert_request(&new_request()).await.unwrap();
    assert!(matches!(inserted, InsertedLoad::Inserted { row, .. } if row.id == new_request().id));
    repository.expire_request(id).await.unwrap();
    repository.cancel_request(id).await.unwrap();
    repository
        .claim_request(id, UserId::from(uuid(6)), Duration::from_secs(300))
        .await
        .unwrap();
    repository
        .release_request(id, UserId::from(uuid(4)))
        .await
        .unwrap();
    let received = LoadResultBody::Failed {
        reason: LoadFailureReason::InterlockRefused,
        written: WrittenExtent::None,
        vendor_code: Some(VendorCode::parse(1793).unwrap()),
    };
    let stored = StoredOutcome::Failed {
        reason: LoadFailureReason::InterlockRefused,
        written: WrittenExtent::None,
    };
    repository
        .record_result(id, &received, &stored)
        .await
        .unwrap();
}

#[test]
fn machine_link_ports_an_existing_row_answers_a_known_id() {
    let existing = InsertedLoad::Existing(pending_row());

    assert!(
        matches!(existing, InsertedLoad::Existing(row) if row.state == LoadRequestState::Pending)
    );
}

#[test]
fn machine_link_ports_a_row_gives_the_domain_times_for_the_effective_state() {
    let times = pending_row().times();

    assert_eq!(
        times.effective_state(instant(159)),
        EffectiveLoadRequestState::Pending
    );
    assert_eq!(
        times.effective_state(instant(160)),
        EffectiveLoadRequestState::Expired
    );
}

#[test]
fn machine_link_ports_a_link_row_gives_the_stored_state_for_the_freshness_rule() {
    let stored = link_row().stored();

    assert_eq!(stored.state, MachineState::ReadyForChangeover);
    assert_eq!(stored.received_at, instant(90));
}

struct ReadsStub;

#[async_trait]
impl MachineLinkReads for ReadsStub {
    async fn machine_link(&mut self, _machine: MachineId) -> Result<MachineLinkView, StorageError> {
        Ok(MachineLinkView {
            read_at: instant(120),
            link: Some(link_row()),
            active: Some(LinkedRequest {
                row: pending_row(),
                reference: ReferenceNumber::parse("R-1").unwrap(),
                version_number: 3,
            }),
            last_finished: None,
            loaded_lookup: LoadedLookup::UnknownRecipe,
        })
    }

    async fn load_request(
        &mut self,
        _id: LoadRequestId,
    ) -> Result<Option<LoadRequestRow>, StorageError> {
        Ok(Some(pending_row()))
    }
}

#[tokio::test]
async fn machine_link_ports_the_read_port_reads_a_view_and_a_request_by_id() {
    let reads: &mut dyn MachineLinkReads = &mut ReadsStub;

    let view = reads.machine_link(MachineId::from(uuid(2))).await.unwrap();
    let by_id = reads
        .load_request(LoadRequestId::from(uuid(1)))
        .await
        .unwrap();

    assert_eq!(view.read_at, instant(120));
    assert_eq!(view.loaded_lookup, LoadedLookup::UnknownRecipe);
    assert_eq!(by_id.map(|row| row.id), Some(LoadRequestId::from(uuid(1))));
}

struct SessionsStub;

#[async_trait]
impl SessionStore for SessionsStub {
    async fn authenticate(
        &self,
        _id: &SessionId,
        _limits: &SessionLimits,
    ) -> Result<Option<SessionRow>, StorageError> {
        Ok(None)
    }

    async fn authenticate_passive(
        &self,
        _id: &SessionId,
        limits: &SessionLimits,
    ) -> Result<Option<SessionRow>, StorageError> {
        assert_eq!(limits.absolute_timeout, Duration::from_secs(43_200));
        Ok(None)
    }
}

#[tokio::test]
async fn machine_link_ports_the_session_store_has_a_passive_method() {
    let store: &dyn SessionStore = &SessionsStub;
    let token = SessionToken::parse(&"a".repeat(32)).unwrap();
    let limits = SessionLimits {
        idle_timeout: Duration::from_secs(1_800),
        absolute_timeout: Duration::from_secs(43_200),
    };

    let found = store
        .authenticate_passive(&SessionId::of(&token), &limits)
        .await
        .unwrap();

    assert!(found.is_none());
}

#[test]
fn machine_link_ports_every_port_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync + ?Sized>() {}
    fn assert_send<T: Send + ?Sized>() {}

    assert_send_sync::<dyn MachineLinkStore>();
    assert_send::<dyn LoadRequestRepository>();
    assert_send::<dyn MachineLinkReads>();
}
