// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The memory tier, one vote alone: a vote for a choice its ballot already
// counts copies nothing at any moment -- the books hold that choice already --
// while a vote for a choice new to its ballot rises by what the books keep of
// it, unless the ballot was opened where a voted one was closed: then the
// choice takes the place and the list of voters that one left.

use crate::support::installed::ALLOCATOR;
use cartel::votes::Votes;
use cartel_memory::single_vote::SingleVote;
use std::mem::size_of;

const MEMBERS: u64 = 7;

#[test]
fn rise_of_a_vote_for_a_choice_its_ballot_counts_already_is_nothing() {
    // Arrange
    let vote = SingleVote::new(&ALLOCATOR, MEMBERS, false);

    // Act
    let rise = vote.rise(1);

    // Assert
    assert_eq!(rise, 0);
}

// The choice is held in its place in the tally, beside its voters' list, sized
// once for every member the ballot may count.
#[test]
fn rise_of_a_vote_for_a_choice_new_to_its_ballot_is_its_place_in_the_tally_and_its_voters_list() {
    // Arrange
    let vote = SingleVote::new(&ALLOCATOR, MEMBERS, false);

    // Act
    let rise = vote.rise(0);

    // Assert
    assert_eq!(
        rise,
        (size_of::<Votes>() + MEMBERS as usize * size_of::<u64>()) as isize
    );
}

#[test]
fn rise_of_a_vote_for_a_choice_new_to_a_ballot_opened_where_a_voted_one_was_closed_is_nothing() {
    // Arrange
    let vote = SingleVote::new(&ALLOCATOR, MEMBERS, true);

    // Act
    let rise = vote.rise(0);

    // Assert
    assert_eq!(rise, 0);
}
