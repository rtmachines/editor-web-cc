//! The run rule, the `seq` rule, and the answer order of `MachineLinkStore::record`.

use recipe_app::ports::EntryRefusal;
use recipe_domain::machine_link::MachineState;

use super::super::harness::Harness;
use super::super::load_request_request::fixtures::world;
use super::{
    entry, link_row, refusal, report, run, send_one, send_one_with, send_with, stale_at_once,
    stored,
};
use recipe_app::ports::LinkPolicy;

async fn another_run_while_the_row_is_fresh_is_refused_as_other_run(h: &dyn Harness) {
    let world = world(h, 1).await;

    let first = send_one(h, (1, 50), entry(1, MachineState::Running, None)).await;
    let second = send_one(h, (2, 0), entry(1, MachineState::Stopped, None)).await;

    assert_eq!(refusal(&first), None);
    assert_eq!(refusal(&second), Some(EntryRefusal::OtherRun));
    assert_eq!(
        stored(h, world.machine).await,
        (run(1), 50, MachineState::Running)
    );
}

contract_case!(
    another_run_while_the_row_is_fresh_is_refused_as_other_run,
    machine_link_record_other_run_while_fresh_is_refused_memory,
    machine_link_record_other_run_while_fresh_is_refused_postgres
);

async fn a_stale_row_gives_way_to_another_run_and_keeps_it(h: &dyn Harness) {
    let world = world(h, 1).await;
    send_one(h, (1, 50), entry(1, MachineState::Running, None)).await;

    let takeover = send_one_with(
        h,
        (2, 0),
        entry(1, MachineState::Stopped, None),
        &stale_at_once(),
    )
    .await;
    let late = send_one(h, (1, 51), entry(1, MachineState::Fault, None)).await;

    assert_eq!(refusal(&takeover), None);
    assert_eq!(refusal(&late), Some(EntryRefusal::OtherRun));
    assert_eq!(
        stored(h, world.machine).await,
        (run(2), 0, MachineState::Stopped)
    );
}

contract_case!(
    a_stale_row_gives_way_to_another_run_and_keeps_it,
    machine_link_record_stale_row_gives_way_memory,
    machine_link_record_stale_row_gives_way_postgres
);

async fn the_same_run_needs_a_higher_seq(h: &dyn Harness) {
    let world = world(h, 1).await;
    send_one(h, (1, 5), entry(1, MachineState::Running, None)).await;
    let before = link_row(h, world.machine).await.unwrap().received_at;

    let same = send_one(h, (1, 5), entry(1, MachineState::Stopped, None)).await;
    let lower = send_one(h, (1, 4), entry(1, MachineState::Fault, None)).await;
    let higher = send_one(h, (1, 6), entry(1, MachineState::Stopped, None)).await;

    assert_eq!(refusal(&same), Some(EntryRefusal::StaleSeq));
    assert_eq!(refusal(&lower), Some(EntryRefusal::StaleSeq));
    assert_eq!(refusal(&higher), None);
    assert_eq!(
        stored(h, world.machine).await,
        (run(1), 6, MachineState::Stopped)
    );
    assert!(link_row(h, world.machine).await.unwrap().received_at >= before);
}

contract_case!(
    the_same_run_needs_a_higher_seq,
    machine_link_record_same_run_needs_a_higher_seq_memory,
    machine_link_record_same_run_needs_a_higher_seq_postgres
);

async fn a_lower_seq_of_the_same_run_is_refused_also_when_the_row_is_stale(h: &dyn Harness) {
    let world = world(h, 1).await;
    send_one(h, (1, 5), entry(1, MachineState::Running, None)).await;

    let same = send_one_with(
        h,
        (1, 5),
        entry(1, MachineState::Stopped, None),
        &stale_at_once(),
    )
    .await;
    let higher = send_one_with(
        h,
        (1, 6),
        entry(1, MachineState::Stopped, None),
        &stale_at_once(),
    )
    .await;

    assert_eq!(refusal(&same), Some(EntryRefusal::StaleSeq));
    assert_eq!(refusal(&higher), None);
    assert_eq!(
        stored(h, world.machine).await,
        (run(1), 6, MachineState::Stopped)
    );
}

contract_case!(
    a_lower_seq_of_the_same_run_is_refused_also_when_the_row_is_stale,
    machine_link_record_lower_seq_is_refused_when_stale_memory,
    machine_link_record_lower_seq_is_refused_when_stale_postgres
);

async fn a_refused_entry_changes_nothing_and_the_others_apply(h: &dyn Harness) {
    let first = world(h, 1).await;
    let second = world(h, 2).await;
    send_one(h, (1, 9), entry(1, MachineState::Running, None)).await;
    let before = super::link_row(h, first.machine).await;
    let both = report(
        h,
        (2, 0),
        vec![
            entry(1, MachineState::Stopped, None),
            entry(2, MachineState::Fault, None),
        ],
    );

    let outcomes = send_with(h, &both, &LinkPolicy::default()).await;

    let reasons: Vec<_> = outcomes.iter().map(|o| refusal(&o.result)).collect();
    assert_eq!(reasons, [Some(EntryRefusal::OtherRun), None]);
    assert_eq!(super::link_row(h, first.machine).await, before);
    assert_eq!(
        stored(h, second.machine).await,
        (run(2), 0, MachineState::Fault)
    );
}

contract_case!(
    a_refused_entry_changes_nothing_and_the_others_apply,
    machine_link_record_refused_entry_changes_nothing_memory,
    machine_link_record_refused_entry_changes_nothing_postgres
);

async fn an_unknown_machine_is_refused_and_holds_no_claim_lost(h: &dyn Harness) {
    let lost = recipe_domain::machine_link::LoadRequestId::from(uuid::Uuid::from_u128(0x99));

    let result = send_one(h, (1, 1), entry(9_999, MachineState::Running, Some(lost))).await;

    assert_eq!(refusal(&result), Some(EntryRefusal::UnknownMachine));
    assert_eq!(super::claim_lost(&result), None);
}

contract_case!(
    an_unknown_machine_is_refused_and_holds_no_claim_lost,
    machine_link_record_unknown_machine_is_refused_memory,
    machine_link_record_unknown_machine_is_refused_postgres
);
