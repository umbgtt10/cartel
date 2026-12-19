// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The exhaustive matrix tier, the queries: every set of three ballots open,
// each with a vote, asked to show each ballot, to list them and to show the
// books; and one choice's voters, shown and counted, asked as
// `OneChoiceQuestions` asks -- the crate's receipt and the books it leaves
// against the specification's model's, and every row of the queries reached.

use crate::support::both_sides::BothSides;
use crate::support::one_choice_questions::OneChoiceQuestions;
use crate::support::receipt_kind::ReceiptKind;
use cartel::ballot::Ballot;
use cartel::bounds::Bounds;
use cartel::choice::Choice;
use cartel::command::Command;
use std::collections::BTreeSet;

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

#[test]
fn process_of_every_count_of_voters_answers_as_the_model_does() {
    // Arrange
    let questions =
        OneChoiceQuestions::new(|ballot, choice| Command::CountVoters { ballot, choice });

    // Act
    let (departures, reached) = questions.process();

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
            "VotersCounted"
        ]
        .map(String::from)
        .into_iter()
        .collect()
    );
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
                    choice: Choice::new(&[at as u8]),
                });
            }
            let (from_crate, from_model) = sides.process(query);
            if from_crate != from_model {
                departures.push(format!(
                    "{query:?} at {mask}: crate {from_crate}, model {from_model}"
                ));
            }
            reached.insert(ReceiptKind::of(&from_crate));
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
    let questions =
        OneChoiceQuestions::new(|ballot, choice| Command::ShowVoters { ballot, choice });

    // Act
    let (departures, reached) = questions.process();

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
