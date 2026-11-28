//! Types of the adapter link (`domain-model.md` section 2.5, ADR-0227).

mod load_request;
mod reason;
mod run_id;
mod seq;
mod state;

pub use load_request::{LoadRequestId, LoadRequestState};
pub use reason::LinkParseReason;
pub use run_id::AdapterRunId;
pub use seq::ReportSeq;
pub use state::MachineState;

#[cfg(test)]
mod tests;
