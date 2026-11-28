//! Types of the adapter link (`domain-model.md` section 2.5, ADR-0227).

mod effective;
mod error;
mod failure_reason;
mod load_request;
mod reason;
mod run_id;
mod seq;
mod state;
mod vendor_code;
mod written_extent;

pub use effective::{
    EffectiveLinkState, EffectiveLoadRequestState, LoadRequestTimes, StoredLinkState,
    effective_link_state, is_link_stale, last_finished_request,
};
pub use error::LinkError;
pub use failure_reason::LoadFailureReason;
pub use load_request::{LoadRequestId, LoadRequestState};
pub use reason::LinkParseReason;
pub use run_id::AdapterRunId;
pub use seq::ReportSeq;
pub use state::MachineState;
pub use vendor_code::VendorCode;
pub use written_extent::WrittenExtent;

#[cfg(test)]
mod tests;
