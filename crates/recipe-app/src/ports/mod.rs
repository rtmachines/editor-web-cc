//! Ports of the application layer (design D5).
//!
//! A port is a trait that a use case calls. `recipe-db` implements it with `sqlx`,
//! and the module `memory` implements it for tests.

mod attempt;
mod audit_chain;
mod audit_reads;
mod backup_directory;
mod check_results;
mod clock;
mod credential_cipher;
#[cfg(test)]
mod credential_cipher_tests;
mod diff_reads;
mod disk;
mod document_writer;
mod draft;
mod isolation;
mod load_request;
mod machine_link;
#[cfg(test)]
mod machine_link_ports_tests;
mod machine_link_reads;
mod maintenance;
mod nonempty;
#[cfg(test)]
mod object_tests;
mod operations_reads;
mod plant;
mod plc_connection;
mod read_only;
mod readiness;
mod recipe;
mod recipe_reads;
mod row_image;
mod security;
mod session;
mod setting;
mod state_key;
mod types;
mod unit_of_work;
mod units;
mod user;
mod webhook;
#[cfg(test)]
mod webhook_tests;

pub use attempt::{
    AttemptId, AttemptKey, AttemptOutcome, AttemptRepository, AttemptRow, BasicChange,
    BasicConfirmation, DeletedAttempts, LoginAttemptStore, LoginThrottleState,
};
pub use audit_chain::{
    AuditChainReads, BatchOutcome, ChainBounds, ChainHead, ChainPosition, ChainSeq,
};
pub use audit_reads::{
    AggregateId, AuditEntityType, AuditEntryId, AuditFilter, AuditReads, AuditRecord, AuditRow,
    AuditScope, CursorPage, EntityFilter, EntityId, EntityLabel, LoginMatch, SecurityEventFilter,
    SecurityEventId, SecurityEventRow, TimeRange,
};
pub use backup_directory::{BackupDirectory, BackupFault};
pub use check_results::{
    CheckOutcome, CheckResult, CheckResultFault, CheckResults, ScheduledCheck,
};
pub use clock::Clock;
pub use credential_cipher::{CipherFault, CredentialCipher, SealedSecret, seal_password};
pub use diff_reads::{ChangeFlags, DiffReads, DiffSides};
pub use disk::{DiskFault, DiskSpace, FreeSpace};
pub use document_writer::DocumentWriter;
pub use draft::DraftRepository;
pub use isolation::Isolation;
pub use load_request::{
    ClaimedLoad, InsertedLoad, LoadRequestRepository, LoadRequestRow, LoadResultBody,
    NewLoadRequest, StoredOutcome,
};
pub use machine_link::{
    EntryOutcome, EntryRefusal, EntryResult, LinkPolicy, LinkStateRow, LoadedRecipe,
    MachineLinkStore, OpenRequest, StatusEntry, StatusReport,
};
pub use machine_link_reads::{LinkedRequest, LoadedLookup, MachineLinkReads, MachineLinkView};
pub use maintenance::MaintenanceStore;
pub use nonempty::NonEmpty;
#[cfg(any(test, feature = "memory"))]
pub(crate) use operations_reads::APPLICATION_ROLE;
pub use operations_reads::{
    OperationsReads, OperationsSnapshot, ReplicationState, RoleCheck, SnapshotWindows,
};
pub use plant::{InsertedMachine, MachineFilter, MachineSummary, PlantRepository};
pub use plc_connection::{PasswordWrite, PlcConnections, SharedConnection, StoredConnection};
pub use read_only::ReadOnlySwitch;
pub use readiness::{NotReadyCause, Readiness, ReadinessProbe};
pub use recipe::{InsertedRecipe, NewVersion, RecipeRepository, SharedVersion};
pub use recipe_reads::{
    ExportableRecipe, ExportableRecipes, ParameterRow, RecipeFilter, RecipeReads, RecipeSummary,
    UnitCount, VersionDetail, VersionSummary,
};
pub use row_image::{Locked, RowImage};
pub use security::SecurityEventSink;
pub use session::{NewSession, SessionLimits, SessionRepository, SessionRow, SessionStore};
pub use setting::{STATE_SETTING_KEYS, SettingRepository, SettingRow, SettingWritten};
pub use state_key::{StateValue, TimeStateKey, parse_chain_seq_text};
pub use types::{DerivedTypeLock, Ensured, TypeCatalog, TypeUsageRow};
pub use unit_of_work::{AuditWritten, Transaction, UnitOfWork};
pub use units::UnitLookup;
pub use user::{NewUser, UserRepository, UserRow, UserSummary};
pub use webhook::{AlertCondition, AlertWebhook, WebhookFault};
