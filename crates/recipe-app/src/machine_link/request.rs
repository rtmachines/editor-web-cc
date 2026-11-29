//! The command `RequestRecipeLoad` (ADR-0227 (ao), (ap), design D7 and decision 11).
//!
//! The stage before the transaction (`check`) does the permission check, the short read of the
//! `load_request_id`, rule 1 and rule 2 of a known id, and the `loadable` check of a new id. The
//! write transaction (`execute`) starts from `RequestCheck::New`. It takes the locks of D7 and
//! applies rules 3 to 7 in order.

use std::time::Duration;

use recipe_domain::audit::{AuditEntry, AuditTarget, RowAction, RowChange};
use recipe_domain::machine_link::{
    EffectiveLinkState, EffectiveLoadRequestState, LinkError, LoadRequestId, MachineState,
    effective_link_state,
};
use recipe_domain::plant::{Machine, MachineId, PlantError};
use recipe_domain::recipe::{RecipeVersionId, ReferenceNumber, VersionState};
use recipe_domain::timestamp::Timestamp;

use super::get::EffectiveLoadRequest;
use super::person::require_machine;
use super::request_check::{
    LoadRequestAnswer, Loadability, RequestCheck, VersionCheck, check_loadable, resolve,
};
use crate::auth::{CurrentUser, Operation, RequestMeta, authorize};
use crate::context::{AppContext, UseCase, audit_context};
use crate::error::{AppError, Missing, StorageError};
use crate::ports::{
    InsertedLoad, Isolation, LinkPolicy, LinkStateRow, Locked, NewLoadRequest, NonEmpty,
    SharedVersion, Transaction,
};

/// Default of `machine_link.claim_timeout` in seconds (`reliability.md` section 7.11).
const DEFAULT_CLAIM_TIMEOUT_SECONDS: u64 = 60;

/// The setting that `RequestRecipeLoad` applies to a new request (`reliability.md` section 7.11).
///
/// The type solves one problem: `claim_deadline = requested_at + machine_link.claim_timeout`, and
/// the value comes from the settings, not from the store. `LinkPolicy` serves the freshness rule
/// and the lease, so this value has its own small type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequestPolicy {
    /// The time from a load request to its `claim_deadline` (`machine_link.claim_timeout`).
    pub claim_timeout: Duration,
}

impl Default for RequestPolicy {
    /// Return the value of `reliability.md` section 7.11.
    fn default() -> Self {
        Self {
            claim_timeout: Duration::from_secs(DEFAULT_CLAIM_TIMEOUT_SECONDS),
        }
    }
}

/// The request of `RequestRecipeLoad`.
///
/// The type solves one problem: the route parses the URL and the form into value objects, and the
/// use case must not parse them again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestRecipeLoadInput {
    /// The reference number of the recipe in the URL.
    pub reference: ReferenceNumber,
    /// The number of the version in the URL.
    pub number: u32,
    /// The `load_request_id` of the form. It becomes the primary key of a new request.
    pub request_id: LoadRequestId,
}

/// Asks the adapter to load one approved version into the PLC of its machine.
///
/// The use case solves one problem: a person must start a load that the adapter then claims, and a
/// retry of a lost answer must find the stored request. A new request is business history, so the
/// command writes an audit entry in the transaction of its write stage.
#[derive(Clone)]
pub struct RequestRecipeLoad {
    ctx: AppContext,
    link: LinkPolicy,
    request: RequestPolicy,
}

impl UseCase for RequestRecipeLoad {
    const OPERATION: Operation = Operation::RequestRecipeLoad;
}

impl RequestRecipeLoad {
    /// Build the use case over a context, the link settings, and the request settings.
    #[must_use]
    pub const fn new(ctx: AppContext, link: LinkPolicy, request: RequestPolicy) -> Self {
        Self { ctx, link, request }
    }

    /// Run the stage before the transaction.
    ///
    /// After the permission check, a short `ReadOnly` read finds the `load_request_id`. A known id
    /// gives rule 1 or rule 2 at once, with no permit and no check. Rule 1 gives the effective
    /// state of the stored request at `now()` of this read. For a new id, the stage runs
    /// the `loadable` check of an `Approved` version under a permit of `export.permits` and opens
    /// no transaction that takes a lock.
    ///
    /// # Errors
    ///
    /// Returns `Forbidden` (`E-WEB-002`) when the role lacks `RecipeLoadRequest`.
    /// Returns `NotFound` (`E-WEB-005`) when no recipe or version has the URL.
    /// Returns `LinkError::LoadRequestIdInUse` (`E-LNK-018`) when a known id names another
    /// machine, recipe, or version.
    /// Returns `AppError::Timeout` (`E-WEB-009`) when the gate stays busy or the check passes
    /// `timeout.export`.
    /// Returns `AppError::TaskFailed` (`E-WEB-011`) when the blocking task fails.
    /// Returns `AppError::Storage` when the database fails.
    #[tracing::instrument(name = "use_case", skip_all, fields(operation = %Self::OPERATION))]
    pub async fn check(
        &self,
        user: &CurrentUser,
        meta: &RequestMeta,
        input: RequestRecipeLoadInput,
    ) -> Result<RequestCheck, AppError> {
        authorize(Self::OPERATION, user, meta, self.ctx.security.as_ref()).await?;
        let resolved = resolve(&self.ctx, &input).await?;
        let target = resolved.target;
        if let Some(row) = resolved.stored {
            let request = known_id(row, target.machine, target.version)?;
            return Ok(RequestCheck::Stored(Box::new(LoadRequestAnswer {
                request,
                machine: resolved.code,
            })));
        }
        let loadability = match resolved.machine {
            Some(machine) if resolved.state == VersionState::Approved => {
                check_loadable(&self.ctx, &target, machine).await?
            }
            _ => Loadability::NotApproved,
        };
        Ok(RequestCheck::New(VersionCheck {
            recipe: target.recipe,
            version: target.version,
            machine: target.machine,
            loadability,
        }))
    }

    /// Run the command: the stage before the transaction, then the write transaction.
    ///
    /// A known id gives rule 1 (the stored request) or rule 2 (`E-LNK-018`) at once. For a new id,
    /// the write transaction takes the locks of D7 and applies rules 3 to 7. The first rule that
    /// matches gives the answer, and rules 1 and 2 run again after the `machine` lock, so a
    /// parallel retry sees the first commit. The effective states use `now()` of the transaction.
    /// The answer carries the effective state of the request at that time, so a retry of a stored
    /// request past its deadline names `expired` or `unknown` and not the stored state.
    ///
    /// Orchestrator decision: when the pre-check found the version not `Approved` but the version
    /// is `Approved` under the lock, the command has no `loadable` result. It answers `E-LNK-014`
    /// and writes nothing. A retry runs the pre-check again.
    ///
    /// # Errors
    ///
    /// Returns every error of [`check`](Self::check).
    /// Returns `NotFound` (`E-WEB-005`) when the machine, recipe, or version vanished after the
    /// pre-check.
    /// Returns `PlantError::MachineArchived` (`E-PLT-010`) for an archived machine (rule 3).
    /// Returns `LinkError::VersionNotApproved` (`E-LNK-014`) for a version that is not `Approved`
    /// (rule 3).
    /// Returns `LinkError::VersionNotLoadable` (`E-LNK-015`) for `loadable = false` (rule 4).
    /// Returns `LinkError::NoFreshReport` (`E-LNK-001`) or `LinkError::MachineNotReady`
    /// (`E-LNK-002`) from the link state (rule 5).
    /// Returns `LinkError::LoadRequestActive` (`E-LNK-003`) for an active request (rule 6).
    /// Returns `LinkError::LoadRequestIdInUse` (`E-LNK-018`) when the insert finds an id of another
    /// request (rule 2).
    /// Returns `AppError::Storage` or `AppError::AuditWriteFailed` when the database fails.
    #[tracing::instrument(name = "use_case", skip_all, fields(operation = %Self::OPERATION))]
    pub async fn execute(
        &self,
        user: &CurrentUser,
        meta: &RequestMeta,
        input: RequestRecipeLoadInput,
    ) -> Result<LoadRequestAnswer, AppError> {
        let version = match self.check(user, meta, input.clone()).await? {
            RequestCheck::Stored(request) => return Ok(*request),
            RequestCheck::New(version) => version,
        };
        self.write(user, meta, &input, &version).await
    }

    /// Run the write transaction for a new id (rules 3 to 7, then the insert).
    async fn write(
        &self,
        user: &CurrentUser,
        meta: &RequestMeta,
        input: &RequestRecipeLoadInput,
        version: &VersionCheck,
    ) -> Result<LoadRequestAnswer, AppError> {
        let mut tx = self.ctx.uow.begin(Isolation::ReadCommitted).await?;
        let machine = require_machine(
            tx.plant()
                .lock_machine_for_no_key_update(version.machine)
                .await?,
            version.machine,
        )?;
        let now = tx.load_requests().transaction_time().await?;
        // Rule 1 and rule 2 run again after the lock: a parallel retry has then committed.
        if let Some(row) = tx
            .machine_link_reads()
            .load_request(input.request_id)
            .await?
        {
            let known = EffectiveLoadRequest::at(row, now);
            return Ok(LoadRequestAnswer {
                request: known_id(known, version.machine, version.version)?,
                machine: machine.code(),
            });
        }
        let shared = self
            .require_requestable(tx.as_mut(), input, version, &machine, now)
            .await?;
        let entries = expire_overdue(tx.as_mut(), user, meta, &machine, now).await?;
        let new = self.new_request(user, input, version, &shared)?;
        let request = self.insert_new(tx, &new, entries, now, user, meta).await?;
        Ok(LoadRequestAnswer {
            request,
            machine: machine.code(),
        })
    }

    /// Apply rules 3 to 5 under the locks and return the locked version.
    async fn require_requestable(
        &self,
        tx: &mut dyn Transaction,
        input: &RequestRecipeLoadInput,
        version: &VersionCheck,
        machine: &Machine,
        now: Timestamp,
    ) -> Result<SharedVersion, AppError> {
        // Rule 3: an archived machine, or a version that is not `Approved`.
        if !machine.is_live() {
            return Err(PlantError::MachineArchived {
                code: machine.code(),
            }
            .into());
        }
        if !tx.recipes().lock_recipe_key_share(version.recipe).await? {
            return Err(AppError::NotFound {
                entity: Missing::Recipe(input.reference.clone()),
            });
        }
        let shared = tx
            .recipes()
            .lock_version_shared(version.version)
            .await?
            .ok_or_else(|| AppError::NotFound {
                entity: Missing::version(&input.reference, input.number),
            })?;
        if shared.state != VersionState::Approved || version.loadability == Loadability::NotApproved
        {
            return Err(LinkError::VersionNotApproved.into());
        }
        // Rule 4: the pre-check gave `loadable = false`.
        version.require_loadable()?;
        // Rule 5: no fresh link state, or a state other than `ready_for_changeover`.
        let link = tx.load_requests().link_state(version.machine).await?;
        require_ready(link.as_ref(), now, self.link, machine)?;
        Ok(shared)
    }

    /// Build the row of rule 7: a `pending` request with the id of the form as its primary key.
    fn new_request(
        &self,
        user: &CurrentUser,
        input: &RequestRecipeLoadInput,
        version: &VersionCheck,
        shared: &SharedVersion,
    ) -> Result<NewLoadRequest, StorageError> {
        let content_sha256 = shared
            .content_sha256
            .ok_or_else(|| StorageError::invariant("an approved version has no content_sha256"))?;
        Ok(NewLoadRequest {
            id: input.request_id,
            machine: version.machine,
            version: version.version,
            content_sha256,
            requested_by: user.user(),
            claim_timeout: self.request.claim_timeout,
        })
    }

    /// Insert the request of rule 7 and commit it with the entries of the transaction.
    async fn insert_new(
        &self,
        mut tx: Box<dyn Transaction>,
        new: &NewLoadRequest,
        entries: Vec<AuditEntry>,
        now: Timestamp,
        user: &CurrentUser,
        meta: &RequestMeta,
    ) -> Result<EffectiveLoadRequest, AppError> {
        match tx.load_requests().insert_request(new).await? {
            InsertedLoad::Inserted { row, after } => {
                let requested = AuditEntry::row(
                    RowAction::RecipeLoadRequested,
                    AuditTarget::load_request(new.machine, row.id),
                    RowChange::Create {
                        after: after.into_value(),
                    },
                    audit_context(user, meta),
                );
                let entries = NonEmpty::with_last(entries, requested);
                self.ctx.uow.commit(tx, entries).await?;
                Ok(EffectiveLoadRequest::at(row, now))
            }
            // The id belongs to a parallel request. The drop of `tx` rolls back the expiry.
            InsertedLoad::Existing(row) => {
                let known = EffectiveLoadRequest::at(row, now);
                Ok(known_id(known, new.machine, new.version)?)
            }
        }
    }
}

/// Apply rule 6: an active request blocks the new one, unless it is overdue.
///
/// An overdue `pending` request becomes `expired` first, and its entry joins the transaction.
async fn expire_overdue(
    tx: &mut dyn Transaction,
    user: &CurrentUser,
    meta: &RequestMeta,
    machine: &Machine,
    now: Timestamp,
) -> Result<Vec<AuditEntry>, AppError> {
    let mut entries = Vec::new();
    let active = tx.load_requests().lock_active_request(machine.id()).await?;
    if let Some(Locked { state, before }) = active {
        if state.times().effective_state(now) != EffectiveLoadRequestState::Expired {
            return Err(LinkError::LoadRequestActive {
                machine: machine.code(),
            }
            .into());
        }
        let after = tx.load_requests().expire_request(state.id).await?;
        entries.push(AuditEntry::row(
            RowAction::RecipeLoadExpired,
            AuditTarget::load_request(machine.id(), state.id),
            RowChange::Update {
                before: before.into_value(),
                after: after.into_value(),
            },
            audit_context(user, meta),
        ));
    }
    Ok(entries)
}

/// Apply rule 5: the link state must be fresh and `ready_for_changeover`.
fn require_ready(
    link: Option<&LinkStateRow>,
    now: Timestamp,
    policy: LinkPolicy,
    machine: &Machine,
) -> Result<(), LinkError> {
    let state = effective_link_state(link.map(LinkStateRow::stored), now, policy.stale_after);
    match state {
        EffectiveLinkState::NoLink => Err(LinkError::NoFreshReport {
            machine: machine.code(),
        }),
        EffectiveLinkState::Reported(MachineState::ReadyForChangeover) => Ok(()),
        EffectiveLinkState::Reported(_) => Err(LinkError::MachineNotReady {
            machine: machine.code(),
        }),
    }
}

/// Apply rule 1 and rule 2 to a known id.
///
/// The version fixes the recipe, and the recipe fixes the machine. The function still compares the
/// machine, because the stored row names it.
fn known_id(
    request: EffectiveLoadRequest,
    machine: MachineId,
    version: RecipeVersionId,
) -> Result<EffectiveLoadRequest, LinkError> {
    if request.row.version == version && request.row.machine == machine {
        Ok(request)
    } else {
        Err(LinkError::LoadRequestIdInUse)
    }
}
