// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use cartel::ballot::Ballot;
use cartel::bounds::Bounds;
use cartel::choice::Choice;
use cartel::close_point::ClosePoint;
use cartel::command::Command;
use cartel::fresh::Fresh;
use cartel::instance_id::InstanceId;
use cartel::member_position::MemberPosition;
use cartel::origin::Origin;
use serde_json::Value;

// The specification's JSON read into cartel's own types: a command and an
// origin, as a caller would hand them to an instance.
pub struct SpecReader;

impl SpecReader {
    pub fn command(value: &Value) -> Command {
        let (name, payload) = value
            .as_object()
            .and_then(|object| object.iter().next())
            .expect("a command: an object of one member");
        match name.as_str() {
            "OpenBallot" => Command::OpenBallot {
                ballot: Self::ballot(&payload["ballot"]),
                electorate: Self::numbers(&payload["electorate"]),
                thresholds: Self::numbers(&payload["thresholds"]),
            },
            "CastVote" => Command::CastVote {
                ballot: Self::ballot(&payload["ballot"]),
                member: Self::number(&payload["member"]),
                choice: Self::choice(&payload["choice"]),
            },
            "CloseBallots" => Command::CloseBallots {
                before: ClosePoint {
                    question: Self::number(&payload["before"]["question"]),
                    round: Self::number(&payload["before"]["round"]),
                },
            },
            "CloseBallot" => Command::CloseBallot {
                ballot: Self::ballot(&payload["ballot"]),
            },
            "MeasureWatermark" => Command::MeasureWatermark {
                positions: payload["positions"]
                    .as_array()
                    .expect("positions")
                    .iter()
                    .map(|given| MemberPosition {
                        member: Self::number(&given["member"]),
                        position: Self::number(&given["position"]),
                    })
                    .collect(),
                threshold: Self::number(&payload["threshold"]),
            },
            "ExamineClaim" => Command::ExamineClaim {
                electorate: Self::numbers(&payload["electorate"]),
                threshold: Self::number(&payload["threshold"]),
                voters: Self::numbers(&payload["voters"]),
            },
            "ShowBallot" => Command::ShowBallot {
                ballot: Self::ballot(&payload["ballot"]),
            },
            "ShowVoters" => Command::ShowVoters {
                ballot: Self::ballot(&payload["ballot"]),
                choice: Self::choice(&payload["choice"]),
            },
            "CountVoters" => Command::CountVoters {
                ballot: Self::ballot(&payload["ballot"]),
                choice: Self::choice(&payload["choice"]),
            },
            "ListBallots" => Command::ListBallots,
            "ShowBooks" => Command::ShowBooks,
            other => panic!("no command named {other}"),
        }
    }

    pub fn origin(value: &Value) -> Origin {
        let fresh = &value["Fresh"];
        let instance = &fresh["instance"];
        let bound = |name: &str| {
            fresh
                .get("bounds")
                .and_then(|bounds| bounds.get(name))
                .map(Self::number)
        };
        Origin::Fresh(Fresh {
            instance: InstanceId {
                node: Self::number(&instance["node"]),
                incarnation: Self::number(&instance["incarnation"]),
            },
            bounds: Bounds {
                open_ballots: bound("open_ballots"),
                electorate: bound("electorate"),
                choice: bound("choice"),
            },
        })
    }

    fn ballot(value: &Value) -> Ballot {
        Ballot {
            question: Self::number(&value["question"]),
            round: Self::number(&value["round"]),
            phase: Self::number(&value["phase"]),
        }
    }

    fn choice(value: &Value) -> Choice {
        let digits = value.as_str().expect("a choice's digits");
        let bytes: Vec<u8> = (0..digits.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&digits[at..at + 2], 16).expect("a byte"))
            .collect();
        Choice::new(&bytes)
    }

    fn number(value: &Value) -> u64 {
        value
            .as_str()
            .expect("a u64's digits")
            .parse()
            .expect("a u64")
    }

    fn numbers(value: &Value) -> Vec<u64> {
        value
            .as_array()
            .expect("a list")
            .iter()
            .map(Self::number)
            .collect()
    }
}
