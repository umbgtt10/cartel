// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The memory tier, questions side by side: settled out of order, each round's
// ballots closed one at a time as its question moves on -- the books holding
// as much after a hundred rounds as after one, since a ballot closed alone
// leaves nothing of itself behind, and nothing once the instance is gone.

use crate::support::installed::ALLOCATOR;
use cartel_memory::side_by_side_questions::SideBySideQuestions;

const ROUNDS: u64 = 100;

#[test]
fn run_of_questions_closed_one_ballot_at_a_time_holds_as_much_after_a_hundred_rounds_as_after_one()
{
    // Arrange
    let questions = SideBySideQuestions::new(&ALLOCATOR, 4, 4);

    // Act
    let profiles = [questions.run(1), questions.run(ROUNDS)];

    // Assert
    let [one, hundred] = profiles;
    assert!(
        one.held_after_all > one.skeleton,
        "the counter never moved: {one:?}"
    );
    assert_eq!(
        hundred.held_after_all, one.held_after_all,
        "{hundred:?}, {one:?}"
    );
}

#[test]
fn run_of_questions_side_by_side_leaves_nothing_once_the_instance_is_gone() {
    // Arrange
    let questions = SideBySideQuestions::new(&ALLOCATOR, 4, 4);

    // Act
    let profile = questions.run(ROUNDS);

    // Assert
    assert_eq!(profile.after_drop, 0, "{profile:?}");
}
