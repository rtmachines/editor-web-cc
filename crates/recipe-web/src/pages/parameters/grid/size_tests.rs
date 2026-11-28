//! Size bounds of the grid row model (change `grid-build-memory`, D6).

use std::mem::size_of;

use super::{GridRow, LeafIds, LeafRow};

#[test]
fn grid_row_stays_at_most_16_bytes() {
    assert!(
        size_of::<GridRow>() <= 16,
        "GridRow is {} B",
        size_of::<GridRow>()
    );
}

#[test]
fn leaf_ids_stay_at_most_64_bytes() {
    assert!(
        size_of::<LeafIds>() <= 64,
        "LeafIds is {} B",
        size_of::<LeafIds>()
    );
}

#[test]
fn leaf_row_stays_at_most_296_bytes() {
    assert!(
        size_of::<LeafRow>() <= 296,
        "LeafRow is {} B",
        size_of::<LeafRow>()
    );
}
