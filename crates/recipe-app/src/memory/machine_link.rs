//! In-memory adapters of the link ports (tasks 3.2 and 3.3 of `machine-link`).
//!
//! `store` is the `MachineLinkStore`. `requests` and `reads` are the methods of the transaction
//! for the load requests and for the link panel.

mod image;
mod reads;
mod requests;
mod seed;
mod store;
#[cfg(test)]
mod tests;
mod triggers;
