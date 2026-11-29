//! The three adapter routes under `/adapter/v1/` (design D4, ADR-0227, `api.md` section 10).

mod reports;
#[cfg(test)]
mod reports_tests;

use crate::routes::RouteEntry;

/// Return the route rows of the adapter routes. Each row has the class `Access::Adapter`.
pub(crate) fn rows() -> Vec<RouteEntry> {
    reports::rows()
}
