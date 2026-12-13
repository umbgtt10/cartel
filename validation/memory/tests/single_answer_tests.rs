// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The memory tier, one answer from what a command carries: a measure makes one
// copy of its positions and nothing else; a claim one copy of its electorate
// and one of its voters, that copy the members counted -- and a list more for
// the outsiders and one for the repeats, when it has any.

use crate::support::installed::ALLOCATOR;
use cartel::command::Command;
use cartel::member_position::MemberPosition;
use cartel_memory::single_answer::SingleAnswer;

#[test]
fn made_of_a_claim_by_members_alone_is_its_electorate_and_its_voters_copied_once_each() {
    // Arrange
    let answer = SingleAnswer::new(&ALLOCATOR);

    // Act
    let made = answer.made(Command::ExamineClaim {
        electorate: (1..=7).rev().collect(),
        threshold: 5,
        voters: vec![5, 3, 1, 4, 2],
    });

    // Assert
    assert_eq!(made, 2);
}

#[test]
fn made_of_a_claim_with_outsiders_and_repeats_adds_a_list_for_each() {
    // Arrange
    let answer = SingleAnswer::new(&ALLOCATOR);

    // Act
    let made = answer.made(Command::ExamineClaim {
        electorate: (1..=7).collect(),
        threshold: 5,
        voters: vec![9, 2, 1, 2],
    });

    // Assert
    assert_eq!(made, 4);
}

#[test]
fn made_of_a_measure_is_its_positions_copied_once() {
    // Arrange
    let answer = SingleAnswer::new(&ALLOCATOR);

    // Act
    let made = answer.made(Command::MeasureWatermark {
        positions: [(4, 10), (2, 30), (5, 20), (1, 50), (3, 40)]
            .into_iter()
            .map(|(member, position)| MemberPosition { member, position })
            .collect(),
        threshold: 3,
    });

    // Assert
    assert_eq!(made, 1);
}
