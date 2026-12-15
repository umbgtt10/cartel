// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The memory tier, one opening alone: a ballot opened where another was closed
// takes the books it left for its own -- its lists refilled in the room they
// have -- so it holds nothing more and makes nothing. Opened beside another, it
// holds its electorate and its thresholds as lists, eight bytes a member and a
// threshold, its tally empty until a vote, and the books take one place more
// for it, in the bytes it takes.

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
fn held_of_a_ballot_opened_where_another_was_closed_is_nothing() {
    // Arrange
    let opening = SingleOpening::new(&ALLOCATOR, 7, true);

    // Act
    let held = opening.held();

    // Assert
    assert_eq!(held, 0);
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
fn made_of_an_opening_where_another_was_closed_is_nothing() {
    // Arrange
    let opening = SingleOpening::new(&ALLOCATOR, 7, true);

    // Act
    let made = opening.made();

    // Assert
    assert_eq!(made, 0);
}
