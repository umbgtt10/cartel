// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The memory tier, one opening alone: a ballot opened in the place another's
// close freed in the books holds its electorate and its thresholds as lists,
// eight bytes a member and a threshold, and nothing more -- its tally empty
// until a vote -- and makes those two lists and no other. Opened beside
// another, the books take one place more for it, in the bytes it takes.

use crate::support::installed::ALLOCATOR;
use cartel::ballot::Ballot;
use cartel::registry::open_ballot::OpenBallot;
use cartel_memory::single_opening::SingleOpening;
use std::mem::size_of;

#[test]
fn held_of_a_ballot_opened_beside_another_adds_its_place_in_the_books_to_its_lists() {
    // Arrange
    let opening = SingleOpening::new(&ALLOCATOR, 7, false);

    // Act
    let held = opening.held();

    // Assert
    assert_eq!(
        held,
        ((7 + 1) * size_of::<u64>() + size_of::<(Ballot, OpenBallot)>()) as isize
    );
}

#[test]
fn held_of_a_ballot_opened_in_the_place_another_freed_is_its_electorate_and_thresholds_as_lists() {
    // Arrange
    let opening = SingleOpening::new(&ALLOCATOR, 7, true);

    // Act
    let held = opening.held();

    // Assert
    assert_eq!(held, ((7 + 1) * size_of::<u64>()) as isize);
}

#[test]
fn made_of_an_opening_beside_another_adds_one_for_its_place_in_the_books() {
    // Arrange
    let opening = SingleOpening::new(&ALLOCATOR, 7, false);

    // Act
    let made = opening.made();

    // Assert
    assert_eq!(made, 3);
}

#[test]
fn made_of_an_opening_in_the_place_another_freed_is_its_electorate_and_thresholds_copied_once_each()
{
    // Arrange
    let opening = SingleOpening::new(&ALLOCATOR, 7, true);

    // Act
    let made = opening.made();

    // Assert
    assert_eq!(made, 2);
}
