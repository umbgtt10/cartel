// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::both_sides::BothSides;
use crate::support::receipt_kind::ReceiptKind;
use cartel::ballot::Ballot;
use cartel::bounds::Bounds;
use cartel::choice::Choice;
use cartel::close_point::ClosePoint;
use cartel::command::Command;
use std::collections::BTreeSet;

const ASKED: Ballot = Ballot {
    question: 1,
    round: 0,
    phase: 0,
};

// One question about one choice -- its voters, or their count -- asked of a
// ballot open over three members and of one not open, after every way the
// members may have voted two choices, under every choice bound up to two, none
// included, for choices of none to three bytes, the ballot open or closed: the
// crate's receipt and the books it leaves against the specification's model's.
pub struct OneChoiceQuestions {
    asked: fn(Ballot, Choice) -> Command,
}

impl OneChoiceQuestions {
    pub fn new(asked: fn(Ballot, Choice) -> Command) -> Self {
        Self { asked }
    }

    // Every departure found, and the kind of every answer the crate gave.
    pub fn process(&self) -> (Vec<String>, BTreeSet<String>) {
        let mut departures = Vec::new();
        let mut reached = BTreeSet::new();
        let probes = self.probes();
        for (bound, closed) in Self::cases() {
            for assigned in Self::assignments() {
                for probe in &probes {
                    let mut sides = Self::voted(bound, &assigned);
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
                    reached.insert(ReceiptKind::of(&answered.0));
                }
            }
        }
        (departures, reached)
    }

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

    fn cases() -> Vec<(Option<u64>, bool)> {
        [None, Some(0), Some(1), Some(2)]
            .into_iter()
            .flat_map(|bound| [false, true].map(|closed| (bound, closed)))
            .collect()
    }

    fn probes(&self) -> Vec<Command> {
        [ASKED, Ballot { phase: 1, ..ASKED }]
            .into_iter()
            .flat_map(|ballot| {
                [
                    &[][..],
                    &[0xaa],
                    &[0xbb],
                    &[0xaa, 0xbb],
                    &[0xaa, 0xbb, 0xcc],
                ]
                .map(|bytes| (self.asked)(ballot, Choice::new(bytes)))
            })
            .collect()
    }

    // Both sides under the bound, the ballot open over three members and the
    // members' votes counted.
    fn voted(bound: Option<u64>, assigned: &[(u64, Option<u8>)]) -> BothSides {
        let mut sides = BothSides::new(Bounds {
            choice: bound,
            ..Bounds::default()
        });
        let _ = sides.process(&Command::OpenBallot {
            ballot: ASKED,
            electorate: vec![1, 2, 3],
            thresholds: vec![2],
        });
        for (member, voted) in assigned {
            if let Some(byte) = voted {
                let _ = sides.process(&Command::CastVote {
                    ballot: ASKED,
                    member: *member,
                    choice: Choice::new(&[*byte]),
                });
            }
        }
        sides
    }
}
