// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::fixtures::Fixtures;
use cartel::ballot::Ballot;
use cartel::ballot_record::BallotRecord;
use cartel::output::Output;
use cartel::registry::open_ballot::OpenBallot;
use cartel::registry::open_ballots::OpenBallots;
use cartel::rejection::Rejection;

// A ballot's books over the members given, the last of them its threshold.
fn open(electorate: &[u64]) -> OpenBallot {
    OpenBallot::default().refilled(electorate, &[electorate.len() as u64])
}

// Ballots (2, 0, 1), (1, 1, 0), (2, 0, 0) and (1, 0, 2) opened in that order.
fn opened() -> OpenBallots {
    let mut ballots = OpenBallots::default();
    for (question, round, phase) in [(2, 0, 1), (1, 1, 0), (2, 0, 0), (1, 0, 2)] {
        ballots.insert(Fixtures::ballot(question, round, phase), open(&[1]));
    }
    ballots
}

fn record(ballot: Ballot, electorate: &[u64]) -> BallotRecord {
    BallotRecord {
        ballot,
        electorate: electorate.to_vec(),
        thresholds: vec![electorate.len() as u64],
        tally: Vec::new(),
    }
}

#[test]
fn ballots_of_ballots_opened_in_any_order_are_in_canonical_order() {
    // Arrange
    let ballots = opened();

    // Act
    let listed = ballots.ballots();

    // Assert
    assert_eq!(
        listed,
        vec![
            Fixtures::ballot(1, 0, 2),
            Fixtures::ballot(1, 1, 0),
            Fixtures::ballot(2, 0, 0),
            Fixtures::ballot(2, 0, 1),
        ]
    );
}

#[test]
fn cast_of_a_vote_in_a_ballot_held_is_counted_there_and_in_one_not_held_none() {
    // Arrange
    let mut ballots = opened();

    // Act
    let cast = [Fixtures::ballot(2, 0, 0), Fixtures::ballot(2, 0, 2)]
        .map(|ballot| ballots.cast(ballot, 1, &Fixtures::choice(&[0xaa])));

    // Assert
    assert_eq!(
        cast,
        [
            Some(Output::QuorumReached {
                count: 1,
                thresholds: vec![1],
                voters: vec![1],
            }),
            None,
        ]
    );
}

#[test]
fn cast_of_a_vote_the_ballot_s_own_rows_refuse_is_refused_and_not_counted() {
    // Arrange
    let mut ballots = opened();
    let _ = ballots.cast(Fixtures::ballot(1, 1, 0), 1, &Fixtures::choice(&[0xaa]));

    // Act
    let cast = [
        ballots.cast(Fixtures::ballot(1, 1, 0), 2, &Fixtures::choice(&[0xaa])),
        ballots.cast(Fixtures::ballot(1, 1, 0), 1, &Fixtures::choice(&[0xbb])),
    ];

    // Assert
    assert_eq!(
        (cast, ballots.records()[1].tally[0].voters.clone()),
        (
            [
                Some(Output::CommandRejected(Rejection::NotAMember)),
                Some(Output::CommandRejected(Rejection::Equivocation {
                    counted: Fixtures::choice(&[0xaa]),
                })),
            ],
            vec![1],
        )
    );
}

#[test]
fn close_below_of_a_ballot_names_every_ballot_before_it_in_order_and_keeps_the_rest() {
    // Arrange
    let mut ballots = opened();

    // Act
    let closed = ballots.close_below(Fixtures::ballot(2, 0, 0));

    // Assert
    assert_eq!(
        (closed, ballots.ballots()),
        (
            vec![Fixtures::ballot(1, 0, 2), Fixtures::ballot(1, 1, 0)],
            vec![Fixtures::ballot(2, 0, 0), Fixtures::ballot(2, 0, 1)],
        )
    );
}

#[test]
fn close_below_of_a_ballot_before_every_one_held_closes_none() {
    // Arrange
    let mut ballots = opened();

    // Act
    let closed = ballots.close_below(Fixtures::ballot(0, 5, 5));

    // Assert
    assert_eq!((closed, ballots.count()), (Vec::new(), 4));
}

#[test]
fn contains_of_a_ballot_is_whether_it_is_held() {
    // Arrange
    let ballots = opened();

    // Act
    let contained = [
        Fixtures::ballot(1, 1, 0),
        Fixtures::ballot(1, 1, 1),
        Fixtures::ballot(2, 0, 1),
        Fixtures::ballot(3, 0, 0),
    ]
    .map(|ballot| ballots.contains(ballot));

    // Assert
    assert_eq!(contained, [true, false, true, false]);
}

#[test]
fn count_of_ballots_opened_is_how_many_are_held() {
    // Arrange
    let mut ballots = opened();
    let _ = ballots.forget(Fixtures::ballot(1, 1, 0));

    // Act
    let count = ballots.count();

    // Assert
    assert_eq!(count, 3);
}

#[test]
fn get_of_a_ballot_held_is_its_books_and_of_one_not_held_none() {
    // Arrange
    let mut ballots = opened();
    ballots.insert(Fixtures::ballot(1, 2, 0), open(&[4, 5]));

    // Act
    let got = [Fixtures::ballot(1, 2, 0), Fixtures::ballot(1, 2, 1)]
        .map(|ballot| ballots.get(ballot).map(|books| books.record(ballot)));

    // Assert
    assert_eq!(
        got,
        [Some(record(Fixtures::ballot(1, 2, 0), &[4, 5])), None]
    );
}

#[test]
fn insert_of_a_ballot_puts_it_after_every_ballot_before_it() {
    // Arrange
    let mut ballots = opened();

    // Act
    ballots.insert(Fixtures::ballot(1, 1, 1), open(&[7, 8, 9]));

    // Assert
    assert_eq!(
        (ballots.ballots()[2], ballots.records()[2].clone()),
        (
            Fixtures::ballot(1, 1, 1),
            record(Fixtures::ballot(1, 1, 1), &[7, 8, 9])
        )
    );
}

#[test]
fn records_of_ballots_are_their_records_in_canonical_order() {
    // Arrange
    let mut ballots = OpenBallots::default();
    ballots.insert(Fixtures::ballot(3, 0, 0), open(&[2, 3]));
    ballots.insert(Fixtures::ballot(1, 0, 0), open(&[1]));

    // Act
    let records = ballots.records();

    // Assert
    assert_eq!(
        records,
        vec![
            record(Fixtures::ballot(1, 0, 0), &[1]),
            record(Fixtures::ballot(3, 0, 0), &[2, 3]),
        ]
    );
}

#[test]
fn forget_of_a_ballot_held_keeps_its_books_for_the_next_opening_and_of_one_not_held_is_false() {
    // Arrange
    let mut ballots = opened();
    ballots.insert(Fixtures::ballot(1, 1, 1), open(&[4, 5]));

    // Act
    let forgotten =
        [Fixtures::ballot(1, 1, 1), Fixtures::ballot(1, 1, 1)].map(|ballot| ballots.forget(ballot));

    // Assert
    assert_eq!(
        (
            forgotten,
            ballots.ballots(),
            ballots.spare().record(Fixtures::ballot(1, 1, 1))
        ),
        (
            [true, false],
            vec![
                Fixtures::ballot(1, 0, 2),
                Fixtures::ballot(1, 1, 0),
                Fixtures::ballot(2, 0, 0),
                Fixtures::ballot(2, 0, 1),
            ],
            record(Fixtures::ballot(1, 1, 1), &[4, 5]),
        )
    );
}

#[test]
fn close_below_leaves_the_ballots_it_closed_unseen() {
    // Arrange
    let mut ballots = opened();

    // Act
    let _ = ballots.close_below(Fixtures::ballot(2, 0, 0));

    // Assert
    assert_eq!(
        (
            ballots.count(),
            ballots.contains(Fixtures::ballot(1, 1, 0)),
            ballots.get(Fixtures::ballot(1, 0, 2)).is_none(),
            ballots.ballots(),
            ballots.records().len(),
        ),
        (
            2,
            false,
            true,
            vec![Fixtures::ballot(2, 0, 0), Fixtures::ballot(2, 0, 1)],
            2,
        )
    );
}

#[test]
fn insert_of_books_a_close_left_puts_the_ballot_after_every_ballot_before_it() {
    // Arrange
    let mut ballots = opened();
    let _ = ballots.close_below(Fixtures::ballot(1, 1, 0));
    let books = ballots.spare().refilled(&[7], &[1]);

    // Act
    ballots.insert(Fixtures::ballot(1, 2, 0), books);

    // Assert
    assert_eq!(
        (ballots.ballots(), ballots.records()[1].clone()),
        (
            vec![
                Fixtures::ballot(1, 1, 0),
                Fixtures::ballot(1, 2, 0),
                Fixtures::ballot(2, 0, 0),
                Fixtures::ballot(2, 0, 1),
            ],
            record(Fixtures::ballot(1, 2, 0), &[7]),
        )
    );
}

#[test]
fn spare_after_a_close_is_the_books_the_closed_ballot_left() {
    // Arrange
    let mut ballots = opened();
    ballots.insert(Fixtures::ballot(1, 0, 0), open(&[3, 6]));
    let _ = ballots.close_below(Fixtures::ballot(1, 0, 1));

    // Act
    let spare = ballots.spare();

    // Assert
    assert_eq!(
        spare.record(Fixtures::ballot(1, 0, 0)),
        record(Fixtures::ballot(1, 0, 0), &[3, 6])
    );
}

#[test]
fn spare_with_no_ballot_closed_is_books_holding_nothing() {
    // Arrange
    let mut ballots = opened();

    // Act
    let spare = ballots.spare();

    // Assert
    assert_eq!(
        spare.record(Fixtures::ballot(3, 0, 0)),
        BallotRecord {
            ballot: Fixtures::ballot(3, 0, 0),
            electorate: Vec::new(),
            thresholds: Vec::new(),
            tally: Vec::new(),
        }
    );
}
