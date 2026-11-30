//! Test that `CreateVersion` keeps the PLC symbol of a copied parameter (ADR-0231).

use recipe_domain::identity::Role;
use recipe_domain::plant::PlcPlatform;
use recipe_domain::recipe::{PlcSymbol, StoredParameter};

use super::tests::parameters_of;
use super::{CreateVersion, CreateVersionInput};
use crate::memory::fixtures::{Fixture, actor, long_text, meta, parameter_on, reference, uid};

#[tokio::test]
async fn a_copy_keeps_the_plc_symbol_of_each_parameter() {
    let fixture = Fixture::new();
    let machine = fixture.seed_machine_on(PlcPlatform::TwinCat3, 1, "M1");
    let (_, _, approved) = fixture.seed_retired(&machine, 1, "R-1");
    let symbol = PlcSymbol::parse("MAIN.Speed").unwrap();
    let speed = StoredParameter {
        plc_symbol: Some(symbol.clone()),
        ..parameter_on(PlcPlatform::TwinCat3, 1, "SPEED", uid(101), 0)
    };
    let plain = parameter_on(PlcPlatform::TwinCat3, 2, "HOLD", uid(101), 0);
    fixture.store.seed_parameter(approved, &speed);
    fixture.store.seed_parameter(approved, &plain);

    let output = CreateVersion::new(fixture.context())
        .execute(
            &actor(Role::ProcessEngineer),
            &meta(),
            CreateVersionInput {
                reference: reference("R-1"),
                based_on: Some(2),
                change_note: long_text("Next version"),
            },
        )
        .await
        .unwrap();

    let copy = parameters_of(&fixture, output.version).await;
    let symbol_of = |tag: &str| {
        copy.iter()
            .find(|parameter| parameter.tag.as_str() == tag)
            .map(|parameter| parameter.plc_symbol.clone())
    };
    assert_eq!(symbol_of("SPEED"), Some(Some(symbol)));
    assert_eq!(symbol_of("HOLD"), Some(None));
}
