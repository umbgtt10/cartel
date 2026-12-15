// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::ballot::Ballot;
use crate::ballot_record::BallotRecord;
use crate::choice::Choice;
use crate::output::Output;
use crate::rejection::Rejection;
use crate::rows::ascending::Ascending;
use crate::votes::Votes;
use alloc::vec;
use alloc::vec::Vec;

// One open ballot's books: who may vote, the thresholds, and each choice's
// voters. A member is a voter of at most one choice: the rows a vote meets,
// checked before it is counted, keep it so. Each is a list in ascending order,
// the tally's choices by their bytes: a ballot's members, thresholds and
// choices are few, and a list holds them in the bytes they take, where a tree
// holds a node of eleven for the first of them. The tally's first places are
// this ballot's choices; any after them are the places a closed ballot's
// choices took, each with its list of voters, kept for this ballot's next.
#[derive(Default)]
pub struct OpenBallot {
    electorate: Ascending,
    thresholds: Ascending,
    tally: Vec<Votes>,
    choices: usize,
}

impl OpenBallot {
    // A vote counted: the choice's count with it, and the quorum when the
    // count is one of the thresholds. A vote raises the count by one, so it
    // reaches at most one.
    pub fn count(&mut self, member: u64, choice: &Choice) -> Output {
        let at = match self.place(choice) {
            Ok(at) => at,
            Err(at) => self.placed(at, choice),
        };
        let voters = &mut self.tally[at].voters;
        voters.insert(voters.partition_point(|voter| *voter < member), member);
        let count = voters.len() as u64;
        if self.thresholds.contains(count) {
            Output::QuorumReached {
                count,
                thresholds: vec![count],
                voters: voters.clone(),
            }
        } else {
            Output::VoteCounted { count }
        }
    }

    pub fn counted(&self, member: u64) -> Option<&Choice> {
        self.tally[..self.choices]
            .iter()
            .find(|votes| votes.voters.binary_search(&member).is_ok())
            .map(|votes| &votes.choice)
    }

    pub fn is_member(&self, member: u64) -> bool {
        self.electorate.contains(member)
    }

    // The first row the electorate and thresholds an opening gave these books
    // break, in the matrix's order -- the electorate empty, a member in it
    // twice, no threshold, a threshold out of the electorate's range, a
    // threshold twice -- or none. Each list is in ascending order, so a repeat
    // is two neighbours equal: the copy that shows it is the list the ballot
    // keeps.
    pub fn malformed(&self) -> Option<Rejection> {
        let members = self.electorate.numbers();
        if members.is_empty() {
            return Some(Rejection::EmptyElectorate);
        }
        if let Some(member) = self.electorate.lowest_repeat() {
            return Some(Rejection::RepeatedMember { member });
        }
        let levels = self.thresholds.numbers();
        if levels.is_empty() {
            return Some(Rejection::NoThresholds);
        }
        let size = members.len() as u64;
        if let Some(threshold) = levels.iter().copied().find(|at| !(1..=size).contains(at)) {
            return Some(Rejection::ThresholdOutOfRange { threshold });
        }
        self.thresholds
            .lowest_repeat()
            .map(|threshold| Rejection::RepeatedThreshold { threshold })
    }

    pub fn record(&self, ballot: Ballot) -> BallotRecord {
        BallotRecord {
            ballot,
            electorate: self.electorate.numbers().to_vec(),
            thresholds: self.thresholds.numbers().to_vec(),
            tally: self.tally[..self.choices].to_vec(),
        }
    }

    // These books holding the electorate and thresholds given, each in
    // ascending order, and no choice: a closed ballot's lists refilled in the
    // room they have, and every place its tally took kept for the choices to
    // come.
    pub fn refilled(self, electorate: &[u64], thresholds: &[u64]) -> Self {
        Self {
            electorate: self.electorate.refilled(electorate),
            thresholds: self.thresholds.refilled(thresholds),
            tally: self.tally,
            choices: 0,
        }
    }

    // The first row that refuses a vote in this ballot, in the matrix's order --
    // the member, then the choice it is already a voter of -- or none: then it
    // is counted.
    pub fn refusal(&self, member: u64, choice: &Choice) -> Option<Rejection> {
        if !self.is_member(member) {
            return Some(Rejection::NotAMember);
        }
        match self.counted(member) {
            Some(counted) if counted == choice => Some(Rejection::AlreadyCounted),
            Some(counted) => Some(Rejection::Equivocation {
                counted: counted.clone(),
            }),
            None => None,
        }
    }

    // How many voters a choice has: none for a choice no member voted for.
    pub fn voter_count(&self, choice: &Choice) -> u64 {
        self.place(choice)
            .map_or(0, |at| self.tally[at].voters.len() as u64)
    }

    // A choice's voters in ascending order: none for a choice no member voted
    // for, which the tally does not hold.
    pub fn voters(&self, choice: &Choice) -> Vec<u64> {
        self.place(choice)
            .map(|at| self.tally[at].voters.clone())
            .unwrap_or_default()
    }

    // Where a choice is in the tally, or where it would go.
    fn place(&self, choice: &Choice) -> Result<usize, usize> {
        self.tally[..self.choices].binary_search_by(|votes| votes.choice.cmp(choice))
    }

    // A choice the ballot counts for the first time, put in its place with no
    // voter and a list with room for the whole electorate, so no later vote
    // for it moves the list: the first place a closed ballot's choices left,
    // where one is left, or one place more.
    fn placed(&mut self, at: usize, choice: &Choice) -> usize {
        let room = self.electorate.numbers().len();
        if self.choices == self.tally.len() {
            self.tally.reserve_exact(1);
            self.tally.push(Votes {
                choice: choice.clone(),
                voters: Vec::with_capacity(room),
            });
        } else {
            let left = &mut self.tally[self.choices];
            left.choice = choice.clone();
            left.voters.clear();
            left.voters.reserve_exact(room);
        }
        self.tally[at..=self.choices].rotate_right(1);
        self.choices += 1;
        at
    }
}
