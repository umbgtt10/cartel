// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::ballot::Ballot;
use crate::registry::open_ballot::OpenBallot;
use crate::rejection::Rejection;
use crate::rows::ascending::Ascending;
use crate::rows::bound_rows::BoundRows;
use crate::rows::closing_rows::ClosingRows;
use alloc::collections::BTreeMap;

// The rows a ballot meets before it is opened, in the matrix's order: what the
// command carries -- its electorate, then its thresholds, then the
// electorate's size against its bound -- then whether the ballot is below the
// close point, whether it is open already, and whether the books are full.
pub struct OpeningRows<'a> {
    ballots: &'a BTreeMap<Ballot, OpenBallot>,
    closing: ClosingRows,
    bounding: BoundRows,
}

impl<'a> OpeningRows<'a> {
    pub fn new(
        ballots: &'a BTreeMap<Ballot, OpenBallot>,
        closing: ClosingRows,
        bounding: BoundRows,
    ) -> Self {
        Self {
            ballots,
            closing,
            bounding,
        }
    }

    // The ballot the opening opens, or the first row that refuses it.
    pub fn opened(
        &self,
        ballot: Ballot,
        electorate: &[u64],
        thresholds: &[u64],
    ) -> Result<OpenBallot, Rejection> {
        let opened = self.form(electorate, thresholds)?;
        match self
            .bounding
            .electorate(electorate)
            .or_else(|| self.place(ballot))
        {
            Some(rejection) => Err(rejection),
            None => Ok(opened),
        }
    }

    // What the command carries: its electorate, then its thresholds. Each is
    // copied once, in ascending order, when its rows reach it: the copy that
    // shows a repeat is the list the ballot keeps.
    fn form(&self, electorate: &[u64], thresholds: &[u64]) -> Result<OpenBallot, Rejection> {
        if electorate.is_empty() {
            return Err(Rejection::EmptyElectorate);
        }
        let members = Ascending::new(electorate);
        if let Some(member) = members.lowest_repeat() {
            return Err(Rejection::RepeatedMember { member });
        }
        if thresholds.is_empty() {
            return Err(Rejection::NoThresholds);
        }
        let size = electorate.len() as u64;
        if let Some(threshold) = thresholds
            .iter()
            .copied()
            .filter(|at| !(1..=size).contains(at))
            .min()
        {
            return Err(Rejection::ThresholdOutOfRange { threshold });
        }
        let levels = Ascending::new(thresholds);
        match levels.lowest_repeat() {
            Some(threshold) => Err(Rejection::RepeatedThreshold { threshold }),
            None => Ok(OpenBallot::new(members, levels)),
        }
    }

    // Where the ballot stands: below the close point, open already, or one
    // more than the books may hold.
    fn place(&self, ballot: Ballot) -> Option<Rejection> {
        if self.closing.covers(ballot) {
            return Some(Rejection::BallotClosed);
        }
        if self.ballots.contains_key(&ballot) {
            return Some(Rejection::BallotAlreadyOpen);
        }
        self.bounding.books(self.ballots.len())
    }
}
