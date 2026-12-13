// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The memory tier, one read alone: asked for one choice's voters, the books
// make the list of them and nothing else -- not the ballot's record -- and
// for a choice no member voted for, nothing at all; asked for their count,
// nothing at all whatever the count.

use crate::support::installed::ALLOCATOR;
use cartel::ballot::Ballot;
use cartel::choice::Choice;
use cartel::command::Command;
use cartel_memory::single_read::SingleRead;
use std::mem::size_of;

const MEMBERS: u64 = 7;

fn count(ballot: Ballot, choice: Choice) -> Command {
    Command::CountVoters { ballot, choice }
}

fn show(ballot: Ballot, choice: Choice) -> Command {
    Command::ShowVoters { ballot, choice }
}

#[test]
fn rise_of_a_count_of_a_choice_s_voters_is_nothing() {
    // Arrange
    let read = SingleRead::new(&ALLOCATOR, MEMBERS, count);

    // Act
    let rise = read.rise(3);

    // Assert
    assert_eq!(rise, 0);
}

#[test]
fn rise_of_a_read_of_a_choice_no_member_voted_for_is_nothing() {
    // Arrange
    let read = SingleRead::new(&ALLOCATOR, MEMBERS, show);

    // Act
    let rise = read.rise(0);

    // Assert
    assert_eq!(rise, 0);
}

#[test]
fn rise_of_a_read_of_a_choice_s_voters_is_their_list_alone() {
    // Arrange
    let read = SingleRead::new(&ALLOCATOR, MEMBERS, show);

    // Act
    let rise = read.rise(3);

    // Assert
    assert_eq!(rise, (3 * size_of::<u64>()) as isize);
}
