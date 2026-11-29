//! Use cases of the adapter link (ADR-0227, design D5 to D10 of the change `machine-link`).
//!
//! The query `GetMachineLink` and the adapter report `ReportMachineState` are here. The commands
//! of the link join this module in later tasks.

mod get;
#[cfg(test)]
mod get_tests;
mod report;
#[cfg(test)]
mod report_tests;

pub use get::{
    EffectiveLoadRequest, GetMachineLink, GetMachineLinkInput, LoadedComparison, MachineLinkStatus,
};
pub use report::{ReportMachineState, ReportMachineStateInput};
