// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::ballot::Ballot;
use crate::ballot_record::BallotRecord;
use crate::choice::Choice;
use crate::output::Output;
use crate::registry::open_ballot::OpenBallot;
use alloc::vec::Vec;
use core::mem::take;

// The open ballots in canonical order, each with its books: a list sorted by
// ballot and searched by halves. A node holds a handful at once, and a list
// holds them in the bytes they take, one place more as each is opened, where a
// tree holds a node of eleven for the first of them. The list's first places
// are the open ballots; any after them hold the books closed ballots left, for
// the openings to come: a ballot opened takes them rather than lists of its
// own, so the books never hold more places than were ever open at once.
#[derive(Default)]
pub struct OpenBallots {
    held: Vec<(Ballot, OpenBallot)>,
    open: usize,
}

impl OpenBallots {
    pub fn ballots(&self) -> Vec<Ballot> {
        self.opened().iter().map(|(ballot, _)| *ballot).collect()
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

    // Every ballot before the one given closed, and named in order: their
    // books moved behind the open ballots'.
    pub fn close_below(&mut self, first_kept: Ballot) -> Vec<Ballot> {
        let below = self
            .opened()
            .partition_point(|(ballot, _)| *ballot < first_kept);
        let closed = self.held[..below]
            .iter()
            .map(|(ballot, _)| *ballot)
            .collect();
        self.held[..self.open].rotate_left(below);
        self.open -= below;
        closed
    }

    pub fn contains(&self, ballot: Ballot) -> bool {
        self.place(ballot).is_ok()
    }

    pub fn count(&self) -> usize {
        self.open
    }

    // A ballot closed alone, its books moved behind the open ballots'; false
    // where it is not open.
    pub fn forget(&mut self, ballot: Ballot) -> bool {
        let Ok(at) = self.place(ballot) else {
            return false;
        };
        self.held[at..self.open].rotate_left(1);
        self.open -= 1;
        true
    }

    pub fn get(&self, ballot: Ballot) -> Option<&OpenBallot> {
        self.place(ballot).ok().map(|at| &self.held[at].1)
    }

    // A ballot's books put in their place, after every ballot before it: in
    // the place the books it was given were taken from, where a closed ballot
    // left them, or one place more. The rows refuse a ballot open already, so
    // the one given is not held.
    pub fn insert(&mut self, ballot: Ballot, open: OpenBallot) {
        let at = self.opened().partition_point(|(held, _)| *held < ballot);
        if self.open == self.held.len() {
            self.held.reserve_exact(1);
            self.held.push((ballot, open));
        } else {
            self.held[self.open] = (ballot, open);
        }
        self.held[at..=self.open].rotate_right(1);
        self.open += 1;
    }

    pub fn records(&self) -> Vec<BallotRecord> {
        self.opened()
            .iter()
            .map(|(ballot, open)| open.record(*ballot))
            .collect()
    }

    // The books an opening fills: the first a closed ballot left, taken from
    // their place, or new ones holding nothing where none is left. An opening
    // refused lets the books it took go, so what it was given never stays.
    pub fn spare(&mut self) -> OpenBallot {
        self.held
            .get_mut(self.open)
            .map(|(_, left)| take(left))
            .unwrap_or_default()
    }

    // The open ballots and their books, in order.
    fn opened(&self) -> &[(Ballot, OpenBallot)] {
        &self.held[..self.open]
    }

    // Where a ballot is in the list, or where it would go.
    fn place(&self, ballot: Ballot) -> Result<usize, usize> {
        self.opened()
            .binary_search_by(|(held, _)| held.cmp(&ballot))
    }
}
