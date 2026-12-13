// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::ballot::Ballot;
use crate::ballot_record::BallotRecord;
use crate::choice::Choice;
use crate::output::Output;
use crate::registry::open_ballot::OpenBallot;
use alloc::vec::Vec;

// The open ballots in canonical order, each with its books: a list sorted by
// ballot and searched by halves. A node holds a handful at once, and a list
// holds them in the bytes they take, one place more as each is opened, where a
// tree holds a node of eleven for the first of them.
#[derive(Default)]
pub struct OpenBallots {
    held: Vec<(Ballot, OpenBallot)>,
}

impl OpenBallots {
    pub fn ballots(&self) -> Vec<Ballot> {
        self.held.iter().map(|(ballot, _)| *ballot).collect()
    }

    // A vote in a ballot held, met by the ballot's own rows and counted if
    // none refuses it; none where the ballot is not held.
    pub fn cast(&mut self, ballot: Ballot, member: u64, choice: &Choice) -> Option<Output> {
        let at = self.place(ballot).ok()?;
        let open = &mut self.held[at].1;
        Some(match open.refusal(member, choice) {
            Some(rejection) => Output::CommandRejected(rejection),
            None => open.count(member, choice),
        })
    }

    // Every ballot before the one given closed, and named in order.
    pub fn close_below(&mut self, first_kept: Ballot) -> Vec<Ballot> {
        let below = self
            .held
            .partition_point(|(ballot, _)| *ballot < first_kept);
        self.held.drain(..below).map(|(ballot, _)| ballot).collect()
    }

    pub fn contains(&self, ballot: Ballot) -> bool {
        self.place(ballot).is_ok()
    }

    pub fn count(&self) -> usize {
        self.held.len()
    }

    pub fn get(&self, ballot: Ballot) -> Option<&OpenBallot> {
        self.place(ballot).ok().map(|at| &self.held[at].1)
    }

    // A ballot's books put in their place, after every ballot before it. The
    // rows refuse a ballot open already, so the one given is not held.
    pub fn insert(&mut self, ballot: Ballot, open: OpenBallot) {
        let at = self.held.partition_point(|(held, _)| *held < ballot);
        self.held.reserve_exact(1);
        self.held.insert(at, (ballot, open));
    }

    pub fn records(&self) -> Vec<BallotRecord> {
        self.held
            .iter()
            .map(|(ballot, open)| open.record(*ballot))
            .collect()
    }

    pub fn remove(&mut self, ballot: Ballot) -> Option<OpenBallot> {
        self.place(ballot).ok().map(|at| self.held.remove(at).1)
    }

    // Where a ballot is in the list, or where it would go.
    fn place(&self, ballot: Ballot) -> Result<usize, usize> {
        self.held.binary_search_by(|(held, _)| held.cmp(&ballot))
    }
}
