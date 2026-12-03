//! The error of every use case (`reliability.md` section 1.1).
//!
//! `Display` gives the user message of `reliability.md` section 1.2.
//! It ends before the sentence "Reference: {request_id}.", because only the request knows the reference (design D4).

use std::fmt;

use recipe_domain::error_codes::ErrorCode;
use recipe_domain::export::ExportError;
use recipe_domain::identity::IdentityError;
use recipe_domain::machine_link::LinkError;
use recipe_domain::plant::{MachineCode, PlantError, PlantErrors};
use recipe_domain::recipe::{DraftError, RecipeError, RecipeErrors, ReferenceNumber};

use super::missing::Missing;
use super::storage::{AuditError, StorageError};
use crate::auth::Operation;

/// The stage of a use case that ran out of time (`E-WEB-009`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeoutStage {
    /// The wait for the Argon2 permit.
    Argon2Permit,
    /// The snapshot validation.
    Validation,
    /// The export.
    Export,
    /// The whole request.
    Request,
    /// The wait for a diff permit and the diff of two versions (ADR-0050 (g)).
    Diff,
    /// The wait for a slot of `identity.detached_tasks` (ADR-0172 (w)).
    DetachedSlot,
    /// The wait for a permit of the value routes (ADR-0211 (o)).
    ValueBodyPermit,
}

impl fmt::Display for TimeoutStage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Argon2Permit => "password hash permit",
            Self::Validation => "validation",
            Self::Export => "export",
            Self::Request => "request",
            Self::Diff => "diff",
            Self::DetachedSlot => "security step slot",
            Self::ValueBodyPermit => "value body permit",
        })
    }
}

/// The kind of work that did not complete (`E-WEB-011`).
///
/// The work is a blocking task or the read of random bytes from the system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskStage {
    /// The Argon2id hash.
    PasswordHash,
    /// The snapshot validation.
    Validation,
    /// The rebuild and the hash of the export body.
    Export,
    /// The read of random bytes for a session token, a CSRF token, or a one-time password.
    Token,
    /// The diff of two versions (ADR-0050 (g)).
    Diff,
    /// The detached task of a security step that ended without a result (ADR-0172 (aa)).
    Detached,
}

impl fmt::Display for TaskStage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::PasswordHash => "password hash",
            Self::Validation => "validation",
            Self::Export => "export",
            Self::Token => "token generation",
            Self::Diff => "diff",
            Self::Detached => "security step",
        })
    }
}

/// The error that a use case returns.
///
/// The type solves one problem: `recipe-web` maps one error type to the HTTP answer.
/// Each variant owns one code, or it passes the code of the inner error.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// An error of the Plant Model context.
    #[error(transparent)]
    Plant(#[from] PlantError),
    /// A list of errors of the Plant Model context.
    #[error(transparent)]
    Plants(#[from] PlantErrors),
    /// An error of the Recipe Management context.
    #[error(transparent)]
    Recipe(#[from] RecipeError),
    /// A list of errors of the Recipe Management context.
    #[error(transparent)]
    Recipes(#[from] RecipeErrors),
    /// An error of the export.
    #[error(transparent)]
    Export(#[from] ExportError),
    /// An error of the Identity and Access context.
    #[error(transparent)]
    Identity(#[from] IdentityError),
    /// An error of the Machine Link context.
    #[error(transparent)]
    Link(#[from] LinkError),
    /// The role does not permit the operation (`E-WEB-002`).
    #[error("Your role does not permit the operation {operation}.")]
    Forbidden {
        /// The operation that the role may not run.
        operation: Operation,
    },
    /// The request has no session or an expired session (`E-WEB-004`).
    #[error("Log in to continue.")]
    Unauthenticated,
    /// A URL value names an entity that does not exist (`E-WEB-005`).
    #[error("{entity} does not exist.")]
    NotFound {
        /// The entity that does not exist.
        entity: Missing,
    },
    /// Another user changed the version first (`E-WEB-001`).
    #[error(
        "Another user changed version {number} of recipe {reference}. Reload the page and apply your change again."
    )]
    ConcurrentEdit {
        /// The reference number of the recipe.
        reference: ReferenceNumber,
        /// The number of the version.
        number: u32,
        /// The row version that the caller sent.
        expected: i64,
        /// The row version that the version holds.
        actual: i64,
    },
    /// Another user changed the connection settings of a machine first (`E-WEB-013`).
    #[error(
        "Another user changed the connection settings of machine {code}. Reload the page and apply your change again."
    )]
    ConnectionConcurrentEdit {
        /// The code of the machine.
        code: MachineCode,
        /// The sent row version, or the row version of the unlocked read when only that value differs.
        /// A machine without a record counts as 0.
        expected: i64,
        /// The row version that the record holds. A machine without a record counts as 0.
        actual: i64,
    },
    /// The server cannot read the stored PLC password of a machine (`E-WEB-014`).
    ///
    /// The variant holds no fault text, so it cannot hold a key, a password, or a sealed byte.
    #[error(
        "The server cannot read the stored PLC password of machine {code}. Enter the password again or contact the administrator."
    )]
    SecretUnreadable {
        /// The code of the machine.
        code: MachineCode,
    },
    /// A stage ran out of time (`E-WEB-009`).
    #[error("The request took too long and was stopped. Try again.")]
    Timeout {
        /// The stage that ran out of time.
        stage: TimeoutStage,
    },
    /// A blocking task did not complete (`E-WEB-011`).
    #[error("The operation {stage} did not complete. Try again.")]
    TaskFailed {
        /// The kind of blocking work.
        stage: TaskStage,
    },
    /// The system could not write the audit entry (`E-AUD-001`).
    #[error(
        "The change was not saved. The system could not record the audit entry. Contact the administrator."
    )]
    AuditWriteFailed {
        /// The storage error of the audit insert. The `WebError` mapping logs it.
        #[source]
        cause: StorageError,
    },
    /// An error of the storage ports.
    #[error(transparent)]
    Storage(#[from] StorageError),
    /// The audit chain check found a break (`E-AUD-002`, ADR-0089 (a)).
    ///
    /// Only the job `audit_chain_check` returns it. No request returns it.
    #[error(transparent)]
    Audit(#[from] AuditError),
}

impl AppError {
    /// Return the stable code of the error.
    ///
    /// A domain or storage variant gives the code of the inner error.
    #[must_use]
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Plant(error) => error.code(),
            Self::Plants(errors) => errors.first().code(),
            Self::Recipe(error) => error.code(),
            Self::Recipes(errors) => errors.code(),
            Self::Export(error) => error.code(),
            Self::Identity(error) => error.code(),
            Self::Link(error) => error.code(),
            Self::Forbidden { .. } => ErrorCode::WEB_002,
            Self::Unauthenticated => ErrorCode::WEB_004,
            Self::NotFound { .. } => ErrorCode::WEB_005,
            Self::ConcurrentEdit { .. } => ErrorCode::WEB_001,
            Self::ConnectionConcurrentEdit { .. } => ErrorCode::WEB_013,
            Self::SecretUnreadable { .. } => ErrorCode::WEB_014,
            Self::Timeout { .. } => ErrorCode::WEB_009,
            Self::TaskFailed { .. } => ErrorCode::WEB_011,
            Self::AuditWriteFailed { .. } => ErrorCode::AUD_001,
            Self::Storage(error) => error.code(),
            Self::Audit(error) => error.code(),
        }
    }
}

/// Unwrap the inner error of a draft command (ADR-0027).
/// A stored defect becomes `E-DB-008` (ADR-0195).
impl From<DraftError> for AppError {
    fn from(error: DraftError) -> Self {
        match error {
            DraftError::Recipe(inner) => Self::Recipe(inner),
            DraftError::Plant(inner) => Self::Plant(inner),
            DraftError::List(inner) => Self::Recipes(inner),
            DraftError::Stored(defect) => Self::Storage(StorageError::broken_stored_part(*defect)),
        }
    }
}

#[cfg(test)]
mod tests;
