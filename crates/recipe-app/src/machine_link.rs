//! Use cases of the adapter link (ADR-0227, design D5 to D10 of the change `machine-link`).
//!
//! The query `GetMachineLink` is here. The commands of the link join this module in later tasks.

mod get;
#[cfg(test)]
mod get_tests;

pub use get::{
    EffectiveLoadRequest, GetMachineLink, GetMachineLinkInput, LoadedComparison, MachineLinkStatus,
};
