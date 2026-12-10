//! The adapter routes under `/adapter/v1/` (design D4, ADR-0227, `api.md` section 10).

mod claim;
#[cfg(test)]
mod claim_tests;
#[cfg(test)]
mod integer_field_tests;
mod reports;
#[cfg(test)]
mod reports_store_fault_tests;
#[cfg(test)]
mod reports_tests;
mod result;
#[cfg(test)]
mod result_tests;

use crate::routes::RouteEntry;

/// Return the route rows of the adapter routes. Each row has the class `Access::Adapter`.
pub(crate) fn rows() -> Vec<RouteEntry> {
    let mut rows = reports::rows();
    rows.extend(claim::rows());
    rows.extend(result::rows());
    rows
}
