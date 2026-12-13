// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::ballot::Ballot;
use crate::choice::Choice;
use crate::output::Output;
use crate::registry::open_ballot::OpenBallot;
use crate::rejection::Rejection;
use crate::rows::bound_rows::BoundRows;
use crate::rows::closing_rows::ClosingRows;
use alloc::collections::BTreeMap;

// What the queries answer from the books: one ballot's record, one of its
// choices' voters or their count -- each refused as closed below the close
// point, as not open above it, and a choice longer than its bound refused
// before the books are read -- or the open ballots in canonical order.
pub struct QueryRows<'a> {
    ballots: &'a BTreeMap<Ballot, OpenBallot>,
    closing: ClosingRows,
    bounding: BoundRows,
}

impl<'a> QueryRows<'a> {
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

    pub fn voter_count(&self, ballot: Ballot, choice: &Choice) -> Output {
        self.chosen(ballot, choice)
            .map_or_else(Output::CommandRejected, |open| Output::VotersCounted {
                count: open.voter_count(choice),
            })
    }

    pub fn voters(&self, ballot: Ballot, choice: &Choice) -> Output {
        match self.chosen(ballot, choice) {
            Ok(open) => Output::VotersShown {
                voters: open.voters(choice),
            },
            Err(rejection) => Output::CommandRejected(rejection),
        }
    }

    // The ballot a question about one of its choices names, or the row that
    // refuses it: a choice longer than its bound first, as a vote carrying it
    // is refused, then the ballot's rows.
    fn chosen(&self, ballot: Ballot, choice: &Choice) -> Result<&OpenBallot, Rejection> {
        match self.bounding.choice(choice) {
            Some(rejection) => Err(rejection),
            None => self.open(ballot),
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
