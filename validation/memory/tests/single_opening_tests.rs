// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The memory tier, one opening alone: a ballot opened beside another holds its
// electorate and its thresholds as lists, eight bytes a member and a
// threshold, and nothing more -- its tally empty until a vote -- and makes
// those two lists and no other.

use crate::support::installed::ALLOCATOR;
use cartel_memory::single_opening::SingleOpening;
use std::mem::size_of;

#[test]
fn held_of_a_ballot_opened_beside_another_is_its_electorate_and_thresholds_as_lists() {
    // Arrange
    let opening = SingleOpening::new(&ALLOCATOR, 7);

    // Act
    let held = opening.held();

    // Assert
    assert_eq!(held, ((7 + 1) * size_of::<u64>()) as isize);
}

#[test]
fn made_of_an_opening_is_its_electorate_and_thresholds_copied_once_each() {
    // Arrange
    let opening = SingleOpening::new(&ALLOCATOR, 7);

    // Act
    let made = opening.made();

    // Assert
    assert_eq!(made, 2);
}
