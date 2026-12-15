// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::ballot::Ballot;
use crate::registry::open_ballot::OpenBallot;
use crate::registry::open_ballots::OpenBallots;
use crate::rejection::Rejection;
use crate::rows::bound_rows::BoundRows;
use crate::rows::closing_rows::ClosingRows;

// The rows a ballot meets before it is opened, in the matrix's order: what the
// command carries -- its electorate, then its thresholds, each copied once into
// the books the ballot is opened in and checked there, then the electorate's
// size against its bound -- then whether the ballot is below the close point,
// whether it is open already, and whether the books are full.
pub struct OpeningRows<'a> {
    ballots: &'a OpenBallots,
    closing: ClosingRows,
    bounding: BoundRows,
}

impl<'a> OpeningRows<'a> {
    pub fn new(ballots: &'a OpenBallots, closing: ClosingRows, bounding: BoundRows) -> Self {
        Self {
            ballots,
            closing,
            bounding,
        }
    }

    // The ballot the opening opens, in the books given, or the first row that
    // refuses it.
    pub fn opened(
        &self,
        ballot: Ballot,
        books: OpenBallot,
        electorate: &[u64],
        thresholds: &[u64],
    ) -> Result<OpenBallot, Rejection> {
        let formed = books.refilled(electorate, thresholds);
        match formed
            .malformed()
            .or_else(|| self.bounding.electorate(electorate))
            .or_else(|| self.place(ballot))
        {
            Some(rejection) => Err(rejection),
            None => Ok(formed),
        }
    }

    // Where the ballot stands: below the close point, open already, or one
    // more than the books may hold.
    fn place(&self, ballot: Ballot) -> Option<Rejection> {
        if self.closing.covers(ballot) {
            return Some(Rejection::BallotClosed);
        }
        if self.ballots.contains(ballot) {
            return Some(Rejection::BallotAlreadyOpen);
        }
        self.bounding.books(self.ballots.count())
    }
}
