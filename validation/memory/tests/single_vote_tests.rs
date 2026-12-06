// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The memory tier, one vote alone: a vote for a choice its ballot already
// counts copies nothing at any moment -- the books hold that choice already --
// while a vote for a choice new to its ballot rises by what the books keep of it.

use crate::support::installed::ALLOCATOR;
use cartel_memory::single_vote::SingleVote;

const MEMBERS: u64 = 7;

#[test]
fn rise_of_a_vote_for_a_choice_its_ballot_counts_already_is_nothing() {
    // Arrange
    let vote = SingleVote::new(&ALLOCATOR, MEMBERS);

    // Act
    let rise = vote.rise(1);

    // Assert
    assert_eq!(rise, 0);
}

#[test]
fn rise_of_a_vote_for_a_choice_new_to_its_ballot_is_what_the_books_keep_of_it() {
    // Arrange
    let vote = SingleVote::new(&ALLOCATOR, MEMBERS);

    // Act
    let rise = vote.rise(0);

    // Assert
    assert!(rise > 0, "the counter never moved: {rise}");
}
