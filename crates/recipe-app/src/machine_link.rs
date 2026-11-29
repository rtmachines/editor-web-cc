//! Use cases of the adapter link (ADR-0227, design D5 to D10 of the change `machine-link`).
//!
//! The query `GetMachineLink`, the adapter report `ReportMachineState`, and the commands
//! `RequestRecipeLoad`, `CancelRecipeLoad`, `ReleaseRecipeLoad`, `ClaimLoadRequest`, and
//! `ReportLoadResult` are here.
//! This module holds every command and query of the link.

mod cancel;
#[cfg(test)]
mod cancel_tests;
mod claim;
#[cfg(test)]
mod claim_tests;
mod fresh_id;
#[cfg(test)]
mod fresh_id_tests;
mod get;
#[cfg(test)]
mod get_tests;
mod person;
mod release;
#[cfg(test)]
mod release_tests;
mod report;
#[cfg(test)]
mod report_tests;
mod request;
mod request_check;
#[cfg(test)]
mod request_conflict_tests;
#[cfg(test)]
mod request_rules_tests;
#[cfg(test)]
mod request_tests;
mod result;
#[cfg(test)]
mod result_tests;

pub use cancel::{CancelRecipeLoad, CancelRecipeLoadInput, CancelRecipeLoadOutput};
pub use claim::{ClaimLoadRequest, ClaimLoadRequestInput};
pub use fresh_id::new_load_request_id;
pub use get::{
    EffectiveLoadRequest, GetMachineLink, GetMachineLinkInput, LinkRequest, LoadedComparison,
    MachineLinkStatus,
};
pub use release::{ReleaseRecipeLoad, ReleaseRecipeLoadInput, ReleaseRecipeLoadOutput};
pub use report::{ReportMachineState, ReportMachineStateInput};
pub use request::{RequestPolicy, RequestRecipeLoad, RequestRecipeLoadInput};
pub use request_check::{LoadRequestAnswer, Loadability, RequestCheck, VersionCheck};
pub use result::{ReportLoadResult, ReportLoadResultInput};
