//! Audit coverage of the plant use cases: machines, units, and user-defined types.

use recipe_domain::audit::{AggregateType, AuditAction};
use recipe_domain::export::Sha256;
use recipe_domain::identity::Role;
use recipe_domain::machine_link::{LoadRequestId, LoadRequestState};
use recipe_domain::plant::PlcPlatform;
use recipe_domain::timestamp::Timestamp;
use time::Duration;

use super::assert_trail;
use crate::memory::fixtures::scenarios;
use crate::memory::fixtures::{Fixture, actor, instant, meta, mid, user, uuid, vid};
use crate::plant::{
    AddUnit, ArchiveMachine, ArchiveUnit, CreateMachine, DefineUdt, RenameMachine, RenameUnit,
    SetMachineDataBlock, SetMachineStringEncoding,
};
use crate::ports::LoadRequestRow;

#[tokio::test]
async fn create_machine_writes_the_machine_then_its_main_unit() {
    let fixture = Fixture::new();
    let user = actor(Role::Administrator);
    let request = meta();
    CreateMachine::new(fixture.context())
        .execute(&user, &request, scenarios::create_machine_input())
        .await
        .unwrap();
    assert_trail(
        &fixture.store.audit_entries(),
        &user,
        &request,
        "CreateMachine",
        &[
            (
                AuditAction::MachineCreated,
                "machine",
                AggregateType::Machine,
            ),
            (AuditAction::UnitAdded, "unit", AggregateType::Machine),
        ],
    );
}

#[tokio::test]
async fn rename_machine_writes_one_machine_entry() {
    let fixture = scenarios::plant();
    let user = actor(Role::Administrator);
    let request = meta();
    RenameMachine::new(fixture.context())
        .execute(&user, &request, scenarios::rename_machine_input())
        .await
        .unwrap();
    assert_trail(
        &fixture.store.audit_entries(),
        &user,
        &request,
        "RenameMachine",
        &[(
            AuditAction::MachineRenamed,
            "machine",
            AggregateType::Machine,
        )],
    );
}

#[tokio::test]
async fn set_machine_data_block_writes_one_machine_entry() {
    let fixture = Fixture::new();
    fixture.seed_machine_on(PlcPlatform::S7_300, 1, "M1");
    let user = actor(Role::Administrator);
    let request = meta();
    SetMachineDataBlock::new(fixture.context())
        .execute(&user, &request, scenarios::set_machine_data_block_input())
        .await
        .unwrap();
    assert_trail(
        &fixture.store.audit_entries(),
        &user,
        &request,
        "SetMachineDataBlock",
        &[(
            AuditAction::MachineDataBlockSet,
            "machine",
            AggregateType::Machine,
        )],
    );
}

#[tokio::test]
async fn adr_0202_set_machine_string_encoding_writes_one_machine_entry() {
    let fixture = scenarios::plant();
    let user = actor(Role::Administrator);
    let request = meta();
    SetMachineStringEncoding::new(fixture.context())
        .execute(
            &user,
            &request,
            scenarios::set_machine_string_encoding_input(),
        )
        .await
        .unwrap();
    assert_trail(
        &fixture.store.audit_entries(),
        &user,
        &request,
        "SetMachineStringEncoding",
        &[(
            AuditAction::MachineStringEncodingSet,
            "machine",
            AggregateType::Machine,
        )],
    );
}

#[tokio::test]
async fn archive_machine_writes_one_machine_entry() {
    let fixture = scenarios::plant();
    let user = actor(Role::Administrator);
    let request = meta();
    ArchiveMachine::new(fixture.context())
        .execute(&user, &request, scenarios::archive_machine_input())
        .await
        .unwrap();
    assert_trail(
        &fixture.store.audit_entries(),
        &user,
        &request,
        "ArchiveMachine",
        &[(
            AuditAction::MachineArchived,
            "machine",
            AggregateType::Machine,
        )],
    );
}

/// A `pending` request of `M1` with the claim deadline 60 seconds after the fixture clock.
fn pending_request_of_m1() -> LoadRequestRow {
    let at =
        |seconds: i64| Timestamp::from(instant().checked_add(Duration::seconds(seconds)).unwrap());
    LoadRequestRow {
        id: LoadRequestId::from(uuid(8)),
        machine: mid(1),
        version: vid(101),
        content_sha256: Sha256::from([0; 32]),
        requested_by: user(4),
        requested_at: at(0),
        claim_deadline: at(60),
        state: LoadRequestState::Pending,
        claimed_by: None,
        claimed_at: None,
        result_deadline: None,
        ended_at: None,
        released_by: None,
        released_at: None,
        reported_at: None,
        received: None,
        outcome: None,
    }
}

#[tokio::test]
async fn archive_machine_with_a_live_pending_request_writes_a_cancel_entry_and_the_machine_entry() {
    let fixture = scenarios::plant();
    fixture.store.seed_load_request(&pending_request_of_m1());
    let user = actor(Role::Administrator);
    let request = meta();
    ArchiveMachine::new(fixture.context())
        .execute(&user, &request, scenarios::archive_machine_input())
        .await
        .unwrap();
    assert_trail(
        &fixture.store.audit_entries(),
        &user,
        &request,
        "ArchiveMachine with a live pending request",
        &[
            (
                AuditAction::RecipeLoadCancelled,
                "load_request",
                AggregateType::Machine,
            ),
            (
                AuditAction::MachineArchived,
                "machine",
                AggregateType::Machine,
            ),
        ],
    );
}

#[tokio::test]
async fn archive_machine_with_an_overdue_pending_request_writes_an_expiry_entry_and_the_machine_entry()
 {
    let fixture = scenarios::plant();
    fixture.store.seed_load_request(&pending_request_of_m1());
    fixture.clock.advance(Duration::seconds(60));
    let user = actor(Role::Administrator);
    let request = meta();
    ArchiveMachine::new(fixture.context())
        .execute(&user, &request, scenarios::archive_machine_input())
        .await
        .unwrap();
    assert_trail(
        &fixture.store.audit_entries(),
        &user,
        &request,
        "ArchiveMachine with an overdue pending request",
        &[
            (
                AuditAction::RecipeLoadExpired,
                "load_request",
                AggregateType::Machine,
            ),
            (
                AuditAction::MachineArchived,
                "machine",
                AggregateType::Machine,
            ),
        ],
    );
}

#[tokio::test]
async fn add_unit_writes_one_unit_entry() {
    let fixture = scenarios::plant();
    let user = actor(Role::Administrator);
    let request = meta();
    AddUnit::new(fixture.context())
        .execute(&user, &request, scenarios::add_unit_input())
        .await
        .unwrap();
    assert_trail(
        &fixture.store.audit_entries(),
        &user,
        &request,
        "AddUnit",
        &[(AuditAction::UnitAdded, "unit", AggregateType::Machine)],
    );
}

#[tokio::test]
async fn rename_unit_writes_one_unit_entry() {
    let fixture = scenarios::plant();
    let user = actor(Role::Administrator);
    let request = meta();
    RenameUnit::new(fixture.context())
        .execute(&user, &request, scenarios::rename_unit_input())
        .await
        .unwrap();
    assert_trail(
        &fixture.store.audit_entries(),
        &user,
        &request,
        "RenameUnit",
        &[(AuditAction::UnitRenamed, "unit", AggregateType::Machine)],
    );
}

#[tokio::test]
async fn archive_unit_writes_one_entry_per_archived_unit() {
    let fixture = scenarios::plant();
    let user = actor(Role::Administrator);
    let request = meta();
    ArchiveUnit::new(fixture.context())
        .execute(&user, &request, scenarios::archive_unit_input())
        .await
        .unwrap();
    assert_trail(
        &fixture.store.audit_entries(),
        &user,
        &request,
        "ArchiveUnit",
        &[
            (AuditAction::UnitArchived, "unit", AggregateType::Machine),
            (AuditAction::UnitArchived, "unit", AggregateType::Machine),
        ],
    );
}

#[tokio::test]
async fn define_udt_writes_the_derived_type_before_the_struct() {
    let fixture = scenarios::plant();
    let user = actor(Role::Administrator);
    let request = meta();
    DefineUdt::new(fixture.context())
        .execute(&user, &request, scenarios::define_udt_input())
        .await
        .unwrap();
    assert_trail(
        &fixture.store.audit_entries(),
        &user,
        &request,
        "DefineUdt",
        &[
            (
                AuditAction::DerivedTypeCreated,
                "plc_type",
                AggregateType::Machine,
            ),
            (AuditAction::UdtDefined, "plc_type", AggregateType::Machine),
        ],
    );
}
