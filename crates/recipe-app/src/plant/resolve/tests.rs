use recipe_domain::plant::{MachineCode, PlantError, PlcPlatform};

use super::{live_machine, live_machine_id};
use crate::error::{AppError, Missing};
use crate::memory::fixtures::{Fixture, mid};

fn code(value: &str) -> MachineCode {
    MachineCode::parse(value).unwrap()
}

#[tokio::test]
async fn a_sent_id_of_the_live_machine_gives_the_machine() {
    let fixture = Fixture::new();
    fixture.seed_machine_on(PlcPlatform::TwinCat3, 1, "M1");
    let machine = live_machine(&fixture.context(), code("M1"), Some(mid(1)))
        .await
        .unwrap();
    assert_eq!(machine.id(), mid(1));
}

#[tokio::test]
async fn another_sent_id_gives_the_form_mismatch_with_the_code() {
    let fixture = Fixture::new();
    fixture.seed_machine_on(PlcPlatform::TwinCat3, 1, "M1");
    let error = live_machine(&fixture.context(), code("M1"), Some(mid(2)))
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        AppError::Plant(PlantError::MachineFormMismatch { code: found }) if found == code("M1")
    ));
}

#[tokio::test]
async fn no_live_machine_gives_not_found_with_or_without_a_sent_id() {
    let fixture = Fixture::new();
    fixture.seed_machine_on(PlcPlatform::TwinCat3, 1, "M1");
    for sent in [None, Some(mid(1))] {
        let error = live_machine(&fixture.context(), code("M2"), sent)
            .await
            .unwrap_err();
        assert!(matches!(
            error,
            AppError::NotFound { entity: Missing::Machine(found) } if found == code("M2")
        ));
    }
}

#[tokio::test]
async fn an_archived_machine_gives_not_found() {
    let fixture = Fixture::new();
    let mut machine = fixture.seed_machine_on(PlcPlatform::TwinCat3, 1, "M1");
    machine
        .archive(crate::memory::fixtures::timestamp(), None)
        .unwrap();
    fixture.store.seed_machine(&machine);
    let error = live_machine(&fixture.context(), code("M1"), Some(mid(1)))
        .await
        .unwrap_err();
    assert!(matches!(error, AppError::NotFound { .. }));
}

#[tokio::test]
async fn without_a_sent_id_the_function_gives_the_live_machine() {
    let fixture = Fixture::new();
    fixture.seed_machine_on(PlcPlatform::TwinCat3, 1, "M1");
    let machine = live_machine(&fixture.context(), code("M1"), None)
        .await
        .unwrap();
    assert_eq!(machine.id(), mid(1));
    let id = live_machine_id(&fixture.context(), code("M1"))
        .await
        .unwrap();
    assert_eq!(id, mid(1));
}
