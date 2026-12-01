//! Postgres only: the writes of the PLC symbol and its unique index as the second line
//! (design D4, `data-model.md` section 6, rows `AddParameter` and `UpdateParameterDefinition`).
//!
//! The domain checks a duplicate symbol first. These cases skip that check and write through the
//! port, so only the index `parameter_plc_symbol_ci_unique` can refuse the write.

use recipe_app::error::StorageError;
use recipe_domain::recipe::{PlcSymbol, StoredParameter};
use sqlx::PgConnection;
use uuid::Uuid;

use super::fixtures::{commit_draft, domain, full_parameter, live_draft};
use crate::contract::harness::{Harness, begin};
use crate::contract::images::{Kind, assert_shape, field};
use crate::contract::postgres_harness::PgHarness;
use crate::contract::recipe_seed::{
    approve, create_version, parameter, recipe_id, seed, version_id,
};
use crate::support::Role;

/// The unique index of the symbols of one version, compared without case.
const SYMBOL_INDEX: &str = "parameter_plc_symbol_ci_unique";

fn symbol(text: &str) -> PlcSymbol {
    PlcSymbol::parse(text).unwrap()
}

fn with_symbol(mut stored: StoredParameter, text: Option<&str>) -> StoredParameter {
    stored.plc_symbol = text.map(symbol);
    stored
}

async fn stored_symbol(session: &mut PgConnection, id: Uuid) -> Option<String> {
    sqlx::query_scalar("SELECT plc_symbol FROM parameter WHERE id = $1")
        .bind(id)
        .fetch_one(session)
        .await
        .unwrap()
}

async fn count(session: &mut PgConnection, table: &'static str) -> i64 {
    sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
        .fetch_one(session)
        .await
        .unwrap()
}

async fn symbol_of_tag(session: &mut PgConnection, version: Uuid, tag: &str) -> Option<String> {
    sqlx::query_scalar("SELECT plc_symbol FROM parameter WHERE recipe_version_id = $1 AND tag = $2")
        .bind(version)
        .bind(tag)
        .fetch_one(session)
        .await
        .unwrap()
}

fn is_symbol_duplicate(error: &StorageError) -> bool {
    matches!(error, StorageError::Duplicate { constraint } if constraint == SYMBOL_INDEX)
}

#[tokio::test]
async fn postgres_only_insert_writes_the_symbol_into_the_row_and_the_image() {
    let h = PgHarness::create().await;
    let d = live_draft(&h, 80).await;
    let stored = with_symbol(parameter(&d.plant, 1, "SYM"), Some("Main.Zone1"));
    let mut tx = begin(&h).await;
    tx.drafts().lock_draft(d.version).await.unwrap().unwrap();
    tx.drafts().touch_draft(d.version, h.user()).await.unwrap();

    let image = tx
        .drafts()
        .insert_parameter(d.version, &domain(&stored))
        .await
        .unwrap();
    commit_draft(&h, &d, tx).await;

    assert_eq!(
        field(&image, "plc_symbol"),
        &serde_json::json!("Main.Zone1")
    );
    let mut session = h.database.connect(Role::Migrator).await;
    assert_eq!(
        stored_symbol(&mut session, *stored.id.as_uuid()).await,
        Some("Main.Zone1".to_owned())
    );
}

#[tokio::test]
async fn postgres_only_insert_without_a_symbol_writes_null_and_a_null_image_key() {
    let h = PgHarness::create().await;
    let d = live_draft(&h, 81).await;
    let stored = parameter(&d.plant, 1, "NOSYM");
    let mut tx = begin(&h).await;
    tx.drafts().lock_draft(d.version).await.unwrap().unwrap();

    let image = tx
        .drafts()
        .insert_parameter(d.version, &domain(&stored))
        .await
        .unwrap();
    commit_draft(&h, &d, tx).await;

    assert_shape(&image, &super::fixtures::parameter_shape(Kind::Number));
    let mut session = h.database.connect(Role::Migrator).await;
    assert_eq!(
        stored_symbol(&mut session, *stored.id.as_uuid()).await,
        None
    );
}

#[tokio::test]
async fn postgres_only_update_definition_sets_changes_and_clears_the_symbol() {
    let h = PgHarness::create().await;
    let d = live_draft(&h, 82).await;
    let original = parameter(&d.plant, 1, "SYM");
    seed(&h, d.version, &original).await;
    let mut session = h.database.connect(Role::Migrator).await;
    for text in [Some("Main.Speed"), Some("MAIN.speed2"), None] {
        let changed = with_symbol(original.clone(), text);
        let mut tx = begin(&h).await;
        tx.drafts().lock_draft(d.version).await.unwrap().unwrap();

        tx.drafts()
            .update_definition(d.version, &domain(&changed))
            .await
            .unwrap();
        commit_draft(&h, &d, tx).await;

        assert_eq!(
            stored_symbol(&mut session, *original.id.as_uuid()).await,
            text.map(str::to_owned)
        );
    }
}

#[tokio::test]
async fn postgres_only_a_duplicate_symbol_past_the_domain_check_gives_duplicate_on_insert() {
    let h = PgHarness::create().await;
    let d = live_draft(&h, 83).await;
    let first = with_symbol(parameter(&d.plant, 1, "FIRST"), Some("MAIN.Speed"));
    seed(&h, d.version, &first).await;
    let mut session = h.database.connect(Role::Migrator).await;
    let parameters = count(&mut session, "parameter").await;
    let limits = count(&mut session, "parameter_limit").await;
    let second = with_symbol(full_parameter(&d.plant, 2, "SECOND"), Some("main.SPEED"));
    let mut tx = begin(&h).await;
    tx.drafts().lock_draft(d.version).await.unwrap().unwrap();

    let error = tx
        .drafts()
        .insert_parameter(d.version, &domain(&second))
        .await
        .unwrap_err();
    drop(tx);

    assert!(is_symbol_duplicate(&error), "{error:?}");
    assert_eq!(count(&mut session, "parameter").await, parameters);
    assert_eq!(count(&mut session, "parameter_limit").await, limits);
}

#[tokio::test]
async fn postgres_only_a_duplicate_symbol_past_the_domain_check_gives_duplicate_on_update() {
    let h = PgHarness::create().await;
    let d = live_draft(&h, 84).await;
    let first = with_symbol(parameter(&d.plant, 1, "FIRST"), Some("MAIN.Speed"));
    let second = with_symbol(parameter(&d.plant, 2, "SECOND"), Some("MAIN.Other"));
    seed(&h, d.version, &first).await;
    seed(&h, d.version, &second).await;
    let taken = with_symbol(second.clone(), Some("main.speed"));
    let mut tx = begin(&h).await;
    tx.drafts().lock_draft(d.version).await.unwrap().unwrap();

    let error = tx
        .drafts()
        .update_definition(d.version, &domain(&taken))
        .await
        .unwrap_err();
    drop(tx);

    assert!(is_symbol_duplicate(&error), "{error:?}");
    let mut session = h.database.connect(Role::Migrator).await;
    assert_eq!(
        stored_symbol(&mut session, *second.id.as_uuid()).await,
        Some("MAIN.Other".to_owned())
    );
}

#[tokio::test]
async fn postgres_only_version_writes_copy_the_symbol_of_each_parameter_into_the_new_draft() {
    let h = PgHarness::create().await;
    let d = live_draft(&h, 85).await;
    seed(
        &h,
        d.version,
        &with_symbol(parameter(&d.plant, 1, "SYM"), Some("Main.Zone1")),
    )
    .await;
    seed(&h, d.version, &parameter(&d.plant, 2, "NOSYM")).await;
    approve(&h, d.version).await;
    let copy = version_id(850);

    create_version(&h, (recipe_id(85), copy), 2, Some(d.version)).await;

    let mut session = h.database.connect(Role::Migrator).await;
    let copy = *copy.as_uuid();
    assert_eq!(
        symbol_of_tag(&mut session, copy, "SYM").await,
        Some("Main.Zone1".to_owned())
    );
    assert_eq!(symbol_of_tag(&mut session, copy, "NOSYM").await, None);
}
