// reliability.md section 2.3: test code may use `unwrap`, `expect`, and indexing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

//! Storage tests of `recipe-db` against a real PostgreSQL server (design D12).
//!
//! The binary starts one container for all tests. Each module covers one area.

mod atomic;
mod audit_chain;
mod constraints;
mod contract;
mod errors;
mod grants;
mod hardening;
mod identifier_rules;
mod load_request;
mod machine_link_state;
mod machine_link_store_lease;
mod machine_link_store_locks;
mod machine_link_store_rules;
mod maintenance;
mod migrate;
mod migration_0011;
mod migration_0013;
mod migration_0014;
mod migration_0015;
mod migration_0017;
mod migration_0018;
mod migration_0021;
mod migration_0022;
mod migration_0023;
mod operations;
mod operations_schema;
mod platform_ranges;
mod platform_ranges_iec;
mod plc_connection;
mod pool;
mod race;
mod rebind_shape;
mod reset_password;
mod restore_code;
mod restore_roles;
mod roles;
mod rollback_query;
mod s7_layout_rules;
mod scenario;
mod schema;
mod security_event_guard;
mod security_events;
mod seed;
mod settings;
mod stored_rules;
mod stored_rules_iec;
mod support;
mod triggers;
mod unit_of_work;
