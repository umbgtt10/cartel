// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::states::States;
use cartel_spec_model::ballot_key::BallotKey;
use cartel_spec_model::command::Command;
use cartel_spec_model::member_position::MemberPosition;
use cartel_spec_model::vocabulary::command_name::CommandName;

// Commands as the reader gives them, each carrying what its kind carries.
pub struct Commands;

impl Commands {
    pub fn cast(key: BallotKey, member: u64, choice: &[u8]) -> Command {
        Command {
            ballot: Some(key),
            member: Some(member),
            choice: Some(States::choice(choice)),
            ..Self::of(CommandName::CastVote)
        }
    }

    pub fn close(question: u64, round: u64) -> Command {
        Command {
            before: Some(States::point(question, round)),
            ..Self::of(CommandName::CloseBallots)
        }
    }

    pub fn close_alone(key: BallotKey) -> Command {
        Command {
            ballot: Some(key),
            ..Self::of(CommandName::CloseBallot)
        }
    }

    pub fn examine(electorate: &[u64], threshold: u64, voters: &[u64]) -> Command {
        Command {
            electorate: Some(electorate.to_vec()),
            threshold: Some(threshold),
            voters: Some(voters.to_vec()),
            ..Self::of(CommandName::ExamineClaim)
        }
    }

    pub fn measure(pairs: &[(u64, u64)], threshold: u64) -> Command {
        Command {
            positions: Some(
                pairs
                    .iter()
                    .map(|(member, position)| MemberPosition {
                        member: *member,
                        position: *position,
                    })
                    .collect(),
            ),
            threshold: Some(threshold),
            ..Self::of(CommandName::MeasureWatermark)
        }
    }

    pub fn of(name: CommandName) -> Command {
        Command {
            name,
            before: None,
            positions: None,
            threshold: None,
            ballot: None,
            electorate: None,
            thresholds: None,
            member: None,
            choice: None,
            voters: None,
        }
    }

    pub fn open(key: BallotKey, electorate: &[u64], thresholds: &[u64]) -> Command {
        Command {
            ballot: Some(key),
            electorate: Some(electorate.to_vec()),
            thresholds: Some(thresholds.to_vec()),
            ..Self::of(CommandName::OpenBallot)
        }
    }

    pub fn show(key: BallotKey) -> Command {
        Command {
            ballot: Some(key),
            ..Self::of(CommandName::ShowBallot)
        }
    }

    pub fn count_voters(key: BallotKey, choice: &[u8]) -> Command {
        Command {
            ballot: Some(key),
            choice: Some(States::choice(choice)),
            ..Self::of(CommandName::CountVoters)
        }
    }

    pub fn show_voters(key: BallotKey, choice: &[u8]) -> Command {
        Command {
            ballot: Some(key),
            choice: Some(States::choice(choice)),
            ..Self::of(CommandName::ShowVoters)
        }
    }
}
