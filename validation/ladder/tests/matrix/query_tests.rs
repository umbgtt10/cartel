// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix tier, the queries: every set of three ballots open,
// each with a vote, asked to show each ballot, to list them and to show the
// books; and one choice's voters, asked of a ballot open over three members
// and of one not open, after every way the members may have voted two
// choices, under every choice bound up to two, none included, for choices of
// none to three bytes, the ballot open or closed -- the crate's receipt and
// the books it leaves against the specification's model's, and every row of
// the queries reached.

use crate::support::both_sides::BothSides;
use cartel::ballot::Ballot;
use cartel::bounds::Bounds;
use cartel::choice::Choice;
use cartel::close_point::ClosePoint;
use cartel::command::Command;
use serde_json::Value;
use std::collections::BTreeSet;

const ASKED: Ballot = Ballot {
    question: 1,
    round: 0,
    phase: 0,
};
const BALLOTS: [Ballot; 3] = [
    Ballot {
        question: 2,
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
        round: 0,
        phase: 1,
    },
];

// Every way each of three members may have voted: not at all, or one of two
// choices.
fn assignments() -> Vec<Vec<(u64, Option<u8>)>> {
    [1, 2, 3].iter().fold(vec![Vec::new()], |found, member| {
        found
            .iter()
            .flat_map(|assigned| {
                [None, Some(0xaa), Some(0xbb)].map(|vote| {
                    let mut longer = assigned.clone();
                    longer.push((*member, vote));
                    longer
                })
            })
            .collect()
    })
}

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

#[test]
fn process_of_every_query_answers_as_the_model_does() {
    // Arrange
    let mut departures = Vec::new();
    let mut reached = BTreeSet::new();
    let queries: Vec<Command> = BALLOTS
        .iter()
        .map(|ballot| Command::ShowBallot { ballot: *ballot })
        .chain([Command::ListBallots, Command::ShowBooks])
        .collect();

    // Act
    for mask in 0..1_u32 << BALLOTS.len() {
        for query in &queries {
            let mut sides = BothSides::new(Bounds::default());
            for (at, ballot) in BALLOTS
                .iter()
                .enumerate()
                .filter(|(at, _)| mask & (1 << at) != 0)
            {
                let _ = sides.process(&Command::OpenBallot {
                    ballot: *ballot,
                    electorate: vec![1, 2],
                    thresholds: vec![2],
                });
                let _ = sides.process(&Command::CastVote {
                    ballot: *ballot,
                    member: at as u64 % 2 + 1,
                    choice: Choice {
                        bytes: vec![at as u8],
                    },
                });
            }
            let (from_crate, from_model) = sides.process(query);
            if from_crate != from_model {
                departures.push(format!(
                    "{query:?} at {mask}: crate {from_crate}, model {from_model}"
                ));
            }
            reached.insert(kind(&from_crate));
        }
    }

    // Assert
    assert!(departures.is_empty(), "{departures:#?}");
    assert_eq!(
        reached,
        [
            "BallotNotOpen",
            "BallotShown",
            "BallotsListed",
            "BooksShown"
        ]
        .map(String::from)
        .into_iter()
        .collect()
    );
}

#[test]
fn process_of_every_show_of_voters_answers_as_the_model_does() {
    // Arrange
    let mut departures = Vec::new();
    let mut reached = BTreeSet::new();
    let probes: Vec<Command> = [ASKED, Ballot { phase: 1, ..ASKED }]
        .into_iter()
        .flat_map(|ballot| {
            [
                &[][..],
                &[0xaa],
                &[0xbb],
                &[0xaa, 0xbb],
                &[0xaa, 0xbb, 0xcc],
            ]
            .map(|bytes| Command::ShowVoters {
                ballot,
                choice: Choice {
                    bytes: bytes.to_vec(),
                },
            })
        })
        .collect();
    let cases: Vec<(Option<u64>, bool)> = [None, Some(0), Some(1), Some(2)]
        .into_iter()
        .flat_map(|bound| [false, true].map(|closed| (bound, closed)))
        .collect();

    // Act
    for (bound, closed) in cases {
        for assigned in assignments() {
            for probe in &probes {
                let mut sides = BothSides::new(Bounds {
                    choice: bound,
                    ..Bounds::default()
                });
                let _ = sides.process(&Command::OpenBallot {
                    ballot: ASKED,
                    electorate: vec![1, 2, 3],
                    thresholds: vec![2],
                });
                for (member, voted) in &assigned {
                    if let Some(byte) = voted {
                        let _ = sides.process(&Command::CastVote {
                            ballot: ASKED,
                            member: *member,
                            choice: Choice { bytes: vec![*byte] },
                        });
                    }
                }
                if closed {
                    let _ = sides.process(&Command::CloseBallots {
                        before: ClosePoint {
                            question: 1,
                            round: 1,
                        },
                    });
                }
                let answered = sides.process(probe);
                let left = sides.process(&Command::ShowBooks);
                if answered.0 != answered.1 || left.0 != left.1 {
                    departures.push(format!(
                        "{probe:?} after {assigned:?} under {bound:?}: crate {answered:?}, books {left:?}"
                    ));
                }
                reached.insert(kind(&answered.0));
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
    assert_eq!(
        reached,
        [
            "BallotClosed",
            "BallotNotOpen",
            "ChoiceTooLong",
            "VotersShown"
        ]
        .map(String::from)
        .into_iter()
        .collect()
    );
}
