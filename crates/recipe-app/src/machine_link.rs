//! Use cases of the adapter link (ADR-0227, design D5 to D10 of the change `machine-link`).
//!
//! The query `GetMachineLink`, the adapter report `ReportMachineState`, and the command
//! `RequestRecipeLoad` are here. The other commands of the link join this module in
//! later tasks.

mod get;
#[cfg(test)]
mod get_tests;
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

pub use get::{
    EffectiveLoadRequest, GetMachineLink, GetMachineLinkInput, LoadedComparison, MachineLinkStatus,
};
pub use report::{ReportMachineState, ReportMachineStateInput};
pub use request::{RequestPolicy, RequestRecipeLoad, RequestRecipeLoadInput};
pub use request_check::{Loadability, RequestCheck, VersionCheck};
