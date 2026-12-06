use recipe_domain::error_codes::ErrorCode;
use recipe_domain::identity::Role;
use recipe_domain::plant::{PlantError, PlcPlatform};

use super::super::{DefineUdt, DefineUdtMode};
use super::tests::{fixture, own_rows, zone_input};
use crate::error::AppError;
use crate::memory::JournalEntry;
use crate::memory::fixtures::{actor, meta, mid};
use crate::ports::Isolation;

#[tokio::test]
async fn the_id_of_another_machine_gives_plt_059_and_writes_nothing() {
    for mode in [DefineUdtMode::New, DefineUdtMode::Revision] {
        let fixture = fixture(PlcPlatform::TwinCat3);
        let mut sent = zone_input(mode);
        sent.machine = mid(2);
        let error = DefineUdt::new(fixture.context())
            .execute(&actor(Role::Administrator), &meta(), sent)
            .await
            .unwrap_err();
        assert_eq!(error.code(), ErrorCode::PLT_059);
        assert!(matches!(
            error,
            AppError::Plant(PlantError::MachineFormMismatch { .. })
        ));
        assert_eq!(
            fixture.store.journal(),
            vec![JournalEntry::Begin(Isolation::ReadOnly)]
        );
        assert!(fixture.store.audit_entries().is_empty());
        assert!(own_rows(&fixture).is_empty());
    }
}
