// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::ballot::Ballot;
use crate::choice::Choice;
use crate::output::Output;
use crate::registry::open_ballot::OpenBallot;
use crate::rejection::Rejection;
use crate::rows::closing_rows::ClosingRows;
use alloc::collections::BTreeMap;

// What the queries answer from the books: one ballot's record, or one of its
// choices' voters -- each refused as closed below the close point, as not open
// above it -- or the open ballots in canonical order.
pub struct QueryRows<'a> {
    ballots: &'a BTreeMap<Ballot, OpenBallot>,
    closing: ClosingRows,
}

impl<'a> QueryRows<'a> {
    pub fn new(ballots: &'a BTreeMap<Ballot, OpenBallot>, closing: ClosingRows) -> Self {
        Self { ballots, closing }
    }

    pub fn ballot(&self, ballot: Ballot) -> Output {
        match self.open(ballot) {
            Ok(open) => Output::BallotShown(open.record(ballot)),
            Err(rejection) => Output::CommandRejected(rejection),
        }
    }

    pub fn ballots(&self) -> Output {
        Output::BallotsListed {
            ballots: self.ballots.keys().copied().collect(),
        }
    }

    pub fn voters(&self, ballot: Ballot, choice: &Choice) -> Output {
        match self.open(ballot) {
            Ok(open) => Output::VotersShown {
                voters: open.voters(choice),
            },
            Err(rejection) => Output::CommandRejected(rejection),
        }
    }

    // The ballot a query names, or the row that refuses it.
    fn open(&self, ballot: Ballot) -> Result<&OpenBallot, Rejection> {
        if self.closing.covers(ballot) {
            return Err(Rejection::BallotClosed);
        }
        self.ballots.get(&ballot).ok_or(Rejection::BallotNotOpen)
    }
}
