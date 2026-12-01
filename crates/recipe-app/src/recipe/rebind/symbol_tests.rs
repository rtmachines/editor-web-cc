//! Test that `RebindTypeRevision` keeps the PLC symbol of a moved parameter (ADR-0231).

use recipe_domain::plant::PlcPlatform;
use recipe_domain::recipe::{PlcSymbol, StoredParameter, StoredValue};
use serde_json::json;

use super::fixtures::{ZONE_1, empty_draft, run, stored, zone_request};
use crate::memory::fixtures::{parameter_on, tid, uid, vid};
use crate::recipe::test_support::DRAFT_VERSION;

#[tokio::test]
async fn a_rebind_keeps_the_plc_symbol_of_the_moved_parameter() {
    let fixture = empty_draft();
    let symbol = PlcSymbol::parse("MAIN.Zone").unwrap();
    let zone = StoredParameter {
        plc_type: tid(ZONE_1),
        value: StoredValue::from(json!({"setpoint": 1})),
        limits: Vec::new(),
        plc_symbol: Some(symbol.clone()),
        ..parameter_on(PlcPlatform::TwinCat3, 11, "ZONE1", uid(101), 0)
    };
    fixture.store.seed_parameter(vid(DRAFT_VERSION), &zone);

    run(&fixture, zone_request()).await.unwrap();

    let moved = stored(&fixture, 11);
    assert_ne!(moved.plc_type, zone.plc_type, "the parameter must move");
    assert_eq!(moved.plc_symbol, Some(symbol));
}
