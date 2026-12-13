// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::vocabulary::spelling::Spelling;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandName {
    OpenBallot,
    CastVote,
    CloseBallots,
    CloseBallot,
    MeasureWatermark,
    ExamineClaim,
    ShowBallot,
    ShowVoters,
    CountVoters,
    ListBallots,
    ShowBooks,
}

impl CommandName {
    pub const SPELLING: Spelling<CommandName> = Spelling {
        kind: "a command",
        words: &[
            (CommandName::OpenBallot, "OpenBallot"),
            (CommandName::CastVote, "CastVote"),
            (CommandName::CloseBallots, "CloseBallots"),
            (CommandName::CloseBallot, "CloseBallot"),
            (CommandName::MeasureWatermark, "MeasureWatermark"),
            (CommandName::ExamineClaim, "ExamineClaim"),
            (CommandName::ShowBallot, "ShowBallot"),
            (CommandName::ShowVoters, "ShowVoters"),
            (CommandName::CountVoters, "CountVoters"),
            (CommandName::ListBallots, "ListBallots"),
            (CommandName::ShowBooks, "ShowBooks"),
        ],
    };
}
