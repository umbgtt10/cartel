// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::ballot::Ballot;
use crate::ballot_record::BallotRecord;
use crate::choice::Choice;
use crate::output::Output;
use crate::rejection::Rejection;
use crate::votes::Votes;
use alloc::vec;
use alloc::vec::Vec;

// One open ballot's books: who may vote, the thresholds, and each choice's
// voters. A member is a voter of at most one choice: the rows a vote meets,
// checked before it is counted, keep it so. Each is a list in ascending order,
// the tally's choices by their bytes: a ballot's members, thresholds and
// choices are few, and a list holds them in the bytes they take, where a tree
// holds a node of eleven for the first of them.
pub struct OpenBallot {
    electorate: Vec<u64>,
    thresholds: Vec<u64>,
    tally: Vec<Votes>,
}

impl OpenBallot {
    pub fn new(electorate: &[u64], thresholds: &[u64]) -> Self {
        Self {
            electorate: Self::ascending(electorate),
            thresholds: Self::ascending(thresholds),
            tally: Vec::new(),
        }
    }

    // A vote counted: the choice's count with it, and the quorum when the
    // count is one of the thresholds. A vote raises the count by one, so it
    // reaches at most one. A choice the ballot counts for the first time takes
    // its place in the tally, with a list of voters sized for the whole
    // electorate, so no later vote for it moves the list.
    pub fn count(&mut self, member: u64, choice: &Choice) -> Output {
        let at = match self.place(choice) {
            Ok(at) => at,
            Err(at) => {
                self.tally.reserve_exact(1);
                self.tally.insert(
                    at,
                    Votes {
                        choice: choice.clone(),
                        voters: Vec::with_capacity(self.electorate.len()),
                    },
                );
                at
            }
        };
        let voters = &mut self.tally[at].voters;
        voters.insert(voters.partition_point(|voter| *voter < member), member);
        let count = voters.len() as u64;
        if self.thresholds.binary_search(&count).is_ok() {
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
        self.tally
            .iter()
            .find(|votes| votes.voters.binary_search(&member).is_ok())
            .map(|votes| &votes.choice)
    }

    pub fn is_member(&self, member: u64) -> bool {
        self.electorate.binary_search(&member).is_ok()
    }

    pub fn record(&self, ballot: Ballot) -> BallotRecord {
        BallotRecord {
            ballot,
            electorate: self.electorate.clone(),
            thresholds: self.thresholds.clone(),
            tally: self.tally.clone(),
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

    fn ascending(numbers: &[u64]) -> Vec<u64> {
        let mut ascending = numbers.to_vec();
        ascending.sort_unstable();
        ascending
    }

    // Where a choice is in the tally, or where it would go.
    fn place(&self, choice: &Choice) -> Result<usize, usize> {
        self.tally
            .binary_search_by(|votes| votes.choice.cmp(choice))
    }
}
