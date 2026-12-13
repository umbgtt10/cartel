// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix tier, CloseBallot: with the books never closed or
// closed to a point already, every set of five ballots open around it, two of
// them phases of one round, each with a vote counted, and a close of each of
// them alone or of one never opened -- then an opening, a vote and a query
// for each of the five, and a close of each alone again -- the crate's
// receipt against the specification's model's, and every row a close of one
// ballot meets reached.

use crate::support::both_sides::BothSides;
use cartel::ballot::Ballot;
use cartel::bounds::Bounds;
use cartel::choice::Choice;
use cartel::close_point::ClosePoint;
use cartel::command::Command;
use serde_json::Value;
use std::collections::BTreeSet;

const BALLOTS: [Ballot; 5] = [
    Ballot {
        question: 0,
        round: 5,
        phase: 0,
    },
    Ballot {
        question: 1,
        round: 0,
        phase: 0,
    },
    Ballot {
        question: 1,
        round: 1,
        phase: 0,
    },
    Ballot {
        question: 1,
        round: 1,
        phase: 1,
    },
    Ballot {
        question: 2,
        round: 0,
        phase: 3,
    },
];
const NEVER_OPENED: Ballot = Ballot {
    question: 3,
    round: 0,
    phase: 0,
};

fn kind(receipt: &Value) -> String {
    let (name, payload) = receipt["output"]
        .as_object()
        .and_then(|output| output.iter().next())
        .expect("an output");
    if name == "CommandRejected" {
        payload
            .as_object()
            .and_then(|rejection| rejection.keys().next())
            .expect("a rejection")
            .clone()
    } else {
        name.clone()
    }
}

fn opening(ballot: Ballot) -> Command {
    Command::OpenBallot {
        ballot,
        electorate: vec![1, 2],
        thresholds: vec![2],
    }
}

// An opening, a vote, a query and a close alone for each ballot.
fn probes() -> Vec<Command> {
    BALLOTS
        .iter()
        .flat_map(|ballot| {
            [
                opening(*ballot),
                vote(*ballot),
                Command::ShowBallot { ballot: *ballot },
                Command::ShowVoters {
                    ballot: *ballot,
                    choice: Choice::new(&[0xaa]),
                },
                Command::CountVoters {
                    ballot: *ballot,
                    choice: Choice::new(&[0xaa]),
                },
                Command::CloseBallot { ballot: *ballot },
            ]
        })
        .collect()
}

fn vote(ballot: Ballot) -> Command {
    Command::CastVote {
        ballot,
        member: 1,
        choice: Choice::new(&[0xaa]),
    }
}

#[test]
fn process_of_every_close_of_one_ballot_and_what_meets_it_after_answers_as_the_model_does() {
    // Arrange
    let mut departures = Vec::new();
    let mut closing = BTreeSet::new();
    let probes = probes();

    // Act
    for prior in [
        None,
        Some(ClosePoint {
            question: 1,
            round: 1,
        }),
    ] {
        for mask in 0..1_u32 << BALLOTS.len() {
            for target in BALLOTS.iter().chain([&NEVER_OPENED]) {
                let mut sides = BothSides::new(Bounds::default());
                if let Some(before) = prior {
                    let _ = sides.process(&Command::CloseBallots { before });
                }
                for (_, ballot) in BALLOTS
                    .iter()
                    .enumerate()
                    .filter(|(at, _)| mask & (1 << at) != 0)
                {
                    let _ = sides.process(&opening(*ballot));
                    let _ = sides.process(&vote(*ballot));
                }
                let close = Command::CloseBallot { ballot: *target };
                let (from_crate, from_model) = sides.process(&close);
                closing.insert(kind(&from_crate));
                if from_crate != from_model {
                    departures.push(format!("{close:?}: crate {from_crate}, model {from_model}"));
                }
                for command in probes.iter().chain([&Command::ShowBooks]) {
                    let (from_crate, from_model) = sides.process(command);
                    if from_crate != from_model {
                        departures.push(format!(
                            "{command:?}: crate {from_crate}, model {from_model}"
                        ));
                    }
                }
            }
        }
    }

    // Assert
    assert!(
        departures.is_empty(),
        "{} departures, the first {:?}",
        departures.len(),
        departures.first()
    );
    let rows: BTreeSet<String> = ["BallotForgotten", "BallotNotOpen", "BallotClosed"]
        .map(String::from)
        .into();
    assert_eq!(closing, rows);
}
