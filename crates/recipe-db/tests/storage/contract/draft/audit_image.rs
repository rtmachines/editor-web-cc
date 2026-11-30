//! The audit image of a parameter with and without a PLC symbol (ADR-0231, `data-model.md` 10).
//!
//! The image of `delete_parameter` is the `before_state` of `ParameterRemoved`. The case runs the
//! same parameter on `MemoryStore` and on `Database` and compares both images. Until the insert of
//! `recipe-db` writes the symbol, the database case sets it with a direct `UPDATE`.

use recipe_domain::recipe::{PlcSymbol, StoredParameter};
use serde_json::{Value, json};

use super::fixtures::{Draft, commit_draft, live_draft, parameter_shape};
use crate::contract::harness::{Harness, begin};
use crate::contract::images::{Kind, assert_shape};
use crate::contract::postgres_harness::PgHarness;
use crate::contract::recipe_seed::{parameter, seed};
use crate::contract::{MemoryHarness, images};
use crate::support::Role;

const SYMBOL: &str = "MAIN.Speed";

/// Return the image without the keys that hold a time or an identifier that each adapter seeds.
fn comparable(image: &recipe_app::ports::RowImage) -> Value {
    let mut value = images::without_times(image);
    if let Some(object) = value.as_object_mut() {
        object.remove("recipe_version_id");
        object.remove("plc_type_id");
    }
    value
}

/// Delete the parameter in a draft transaction and return the image of the removed row.
async fn removed_image(
    h: &dyn Harness,
    d: &Draft,
    stored: &StoredParameter,
) -> recipe_app::ports::RowImage {
    let mut tx = begin(h).await;
    tx.drafts().lock_draft(d.version).await.unwrap().unwrap();
    tx.drafts().touch_draft(d.version, h.user()).await.unwrap();
    let image = tx
        .drafts()
        .delete_parameter(d.version, stored.key)
        .await
        .unwrap();
    commit_draft(h, d, tx).await;
    image
}

async fn memory_image(symbol: Option<&str>) -> recipe_app::ports::RowImage {
    let h = MemoryHarness::create().await;
    let d = live_draft(&h, 70).await;
    let stored = StoredParameter {
        plc_symbol: symbol.map(|text| PlcSymbol::parse(text).unwrap()),
        ..parameter(&d.plant, 1, "SYM")
    };
    seed(&h, d.version, &stored).await;
    removed_image(&h, &d, &stored).await
}

async fn database_image(symbol: Option<&str>) -> recipe_app::ports::RowImage {
    let h = PgHarness::create().await;
    let d = live_draft(&h, 70).await;
    let stored = parameter(&d.plant, 1, "SYM");
    seed(&h, d.version, &stored).await;
    if let Some(text) = symbol {
        let mut session = h.database.connect(Role::Migrator).await;
        sqlx::query("UPDATE parameter SET plc_symbol = $1 WHERE id = $2")
            .bind(text)
            .bind(*stored.id.as_uuid())
            .execute(&mut session)
            .await
            .unwrap();
    }
    removed_image(&h, &d, &stored).await
}

async fn assert_images_agree(symbol: Option<&str>, expected: Value, kind: Kind) {
    let memory = memory_image(symbol).await;
    let database = database_image(symbol).await;
    let mut shape = parameter_shape(Kind::Number);
    for (key, entry) in &mut shape {
        if *key == "plc_symbol" {
            *entry = kind;
        }
    }
    assert_shape(&memory, &shape);
    assert_shape(&database, &shape);
    assert_eq!(memory.as_value().get("plc_symbol"), Some(&expected));
    assert_eq!(comparable(&memory), comparable(&database));
}

#[tokio::test]
async fn audit_image_of_a_parameter_with_a_symbol_is_equal_in_both_adapters() {
    assert_images_agree(Some(SYMBOL), json!(SYMBOL), Kind::String).await;
}

#[tokio::test]
async fn audit_image_of_a_parameter_without_a_symbol_holds_null_in_both_adapters() {
    assert_images_agree(None, Value::Null, Kind::Null).await;
}
