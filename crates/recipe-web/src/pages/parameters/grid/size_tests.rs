//! Size bounds of the grid row model (ADR-0226 (g)).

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
    // The bound is the measured size. It misses the estimate of 288 B by 8 B, within the
    // 32 B miss rule of task 3.3.
    assert!(
        size_of::<LeafRow>() <= 296,
        "LeafRow is {} B",
        size_of::<LeafRow>()
    );
}
