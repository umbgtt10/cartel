// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::fixtures::Fixtures;
use cartel::ballot_record::BallotRecord;
use cartel::bounds::Bounds;
use cartel::registry::open_ballot::OpenBallot;
use cartel::registry::open_ballots::OpenBallots;
use cartel::rejection::Rejection;
use cartel::rows::bound_rows::BoundRows;
use cartel::rows::closing_rows::ClosingRows;
use cartel::rows::opening_rows::OpeningRows;

// A ballot the books hold: one member, one threshold.
fn held() -> OpenBallot {
    OpenBallot::default().refilled(&[1], &[1])
}

// Ballot (1, 0, 0) open; the opening asked for is of that ballot.
fn refusal(electorate: &[u64], thresholds: &[u64]) -> Option<Rejection> {
    let mut ballots = OpenBallots::default();
    ballots.insert(Fixtures::ballot(1, 0, 0), held());
    OpeningRows::new(&ballots, ClosingRows::new(None), unbounded())
        .opened(
            Fixtures::ballot(1, 0, 0),
            OpenBallot::default(),
            electorate,
            thresholds,
        )
        .err()
}

fn unbounded() -> BoundRows {
    BoundRows::new(Bounds::default())
}

#[test]
fn opened_in_the_books_a_closed_ballot_left_holds_the_opening_s_lists_and_no_choice() {
    // Arrange
    let ballots = OpenBallots::default();
    let rows = OpeningRows::new(&ballots, ClosingRows::new(None), unbounded());
    let mut left = OpenBallot::default().refilled(&[9, 8, 7, 6], &[3, 4]);
    let _ = left.count(9, &Fixtures::choice(&[0xaa]));

    // Act
    let opened = rows.opened(Fixtures::ballot(2, 0, 0), left, &[3, 1, 2], &[2]);

    // Assert
    assert_eq!(
        opened.map(|books| books.record(Fixtures::ballot(2, 0, 0))),
        Ok(BallotRecord {
            ballot: Fixtures::ballot(2, 0, 0),
            electorate: vec![1, 2, 3],
            thresholds: vec![2],
            tally: Vec::new(),
        })
    );
}

#[test]
fn opened_of_a_ballot_below_the_close_point_is_closed_once_its_form_is_checked() {
    // Arrange
    let ballots = OpenBallots::default();
    let rows = OpeningRows::new(
        &ballots,
        ClosingRows::new(Some(Fixtures::point(3, 0))),
        unbounded(),
    );

    // Act
    let refused = [
        rows.opened(Fixtures::ballot(2, 5, 0), OpenBallot::default(), &[1], &[1])
            .err(),
        rows.opened(Fixtures::ballot(2, 5, 0), OpenBallot::default(), &[], &[1])
            .err(),
        rows.opened(Fixtures::ballot(3, 0, 0), OpenBallot::default(), &[1], &[1])
            .err(),
    ];

    // Assert
    assert_eq!(
        refused,
        [
            Some(Rejection::BallotClosed),
            Some(Rejection::EmptyElectorate),
            None
        ]
    );
}

#[test]
fn opened_of_a_ballot_not_open_and_well_formed_is_none() {
    // Arrange
    let ballots = OpenBallots::default();

    // Act
    let refused = OpeningRows::new(&ballots, ClosingRows::new(None), unbounded())
        .opened(
            Fixtures::ballot(2, 0, 0),
            OpenBallot::default(),
            &[3, 1, 2],
            &[3, 2],
        )
        .err();

    // Assert
    assert_eq!(refused, None);
}

#[test]
fn opened_of_a_ballot_well_formed_keeps_its_electorate_and_thresholds_in_ascending_order() {
    // Arrange
    let ballots = OpenBallots::default();

    // Act
    let opened = OpeningRows::new(&ballots, ClosingRows::new(None), unbounded())
        .opened(
            Fixtures::ballot(2, 0, 0),
            OpenBallot::default(),
            &[3, 1, 2],
            &[3, 2],
        )
        .map(|ballot| ballot.record(Fixtures::ballot(2, 0, 0)));

    // Assert
    assert_eq!(
        opened,
        Ok(BallotRecord {
            ballot: Fixtures::ballot(2, 0, 0),
            electorate: vec![1, 2, 3],
            thresholds: vec![2, 3],
            tally: Vec::new(),
        })
    );
}

#[test]
fn opened_of_an_electorate_above_its_bound_comes_after_its_form_and_before_the_ballot() {
    // Arrange
    let mut ballots = OpenBallots::default();
    ballots.insert(Fixtures::ballot(1, 0, 0), held());
    let rows = OpeningRows::new(
        &ballots,
        ClosingRows::new(Some(Fixtures::point(1, 0))),
        BoundRows::new(Bounds {
            electorate: Some(1),
            ..Bounds::default()
        }),
    );

    // Act
    let refused = [
        rows.opened(
            Fixtures::ballot(1, 0, 0),
            OpenBallot::default(),
            &[1, 1],
            &[1],
        )
        .err(),
        rows.opened(
            Fixtures::ballot(1, 0, 0),
            OpenBallot::default(),
            &[1, 2],
            &[1],
        )
        .err(),
        rows.opened(
            Fixtures::ballot(0, 0, 0),
            OpenBallot::default(),
            &[1, 2],
            &[1],
        )
        .err(),
    ];

    // Assert
    assert_eq!(
        refused,
        [
            Some(Rejection::RepeatedMember { member: 1 }),
            Some(Rejection::ElectorateTooLarge { bound: 1 }),
            Some(Rejection::ElectorateTooLarge { bound: 1 }),
        ]
    );
}

#[test]
fn opened_of_an_electorate_naming_members_twice_names_the_lowest() {
    // Arrange & Act
    let refused = refusal(&[5, 3, 5, 3, 9], &[]);

    // Assert
    assert_eq!(refused, Some(Rejection::RepeatedMember { member: 3 }));
}

#[test]
fn opened_of_an_empty_electorate_comes_first() {
    // Arrange & Act
    let refused = refusal(&[], &[]);

    // Assert
    assert_eq!(refused, Some(Rejection::EmptyElectorate));
}

#[test]
fn opened_of_an_open_ballot_well_formed_is_already_open() {
    // Arrange & Act
    let refused = refusal(&[1, 2], &[2]);

    // Assert
    assert_eq!(refused, Some(Rejection::BallotAlreadyOpen));
}

#[test]
fn opened_of_an_opening_at_full_books_is_books_full_after_the_ballot() {
    // Arrange
    let mut ballots = OpenBallots::default();
    ballots.insert(Fixtures::ballot(1, 0, 0), held());
    let rows = OpeningRows::new(
        &ballots,
        ClosingRows::new(Some(Fixtures::point(1, 0))),
        BoundRows::new(Bounds {
            open_ballots: Some(1),
            ..Bounds::default()
        }),
    );

    // Act
    let refused = [
        rows.opened(Fixtures::ballot(2, 0, 0), OpenBallot::default(), &[1], &[1])
            .err(),
        rows.opened(Fixtures::ballot(1, 0, 0), OpenBallot::default(), &[1], &[1])
            .err(),
        rows.opened(Fixtures::ballot(0, 0, 0), OpenBallot::default(), &[1], &[1])
            .err(),
        rows.opened(Fixtures::ballot(2, 0, 0), OpenBallot::default(), &[], &[1])
            .err(),
    ];

    // Assert
    assert_eq!(
        refused,
        [
            Some(Rejection::BooksFull { bound: 1 }),
            Some(Rejection::BallotAlreadyOpen),
            Some(Rejection::BallotClosed),
            Some(Rejection::EmptyElectorate),
        ]
    );
}

#[test]
fn opened_of_no_thresholds_comes_before_the_ballot() {
    // Arrange & Act
    let refused = refusal(&[1], &[]);

    // Assert
    assert_eq!(refused, Some(Rejection::NoThresholds));
}

#[test]
fn opened_of_thresholds_given_twice_names_the_lowest() {
    // Arrange & Act
    let refused = refusal(&[1, 2, 3, 4], &[3, 1, 3, 1]);

    // Assert
    assert_eq!(refused, Some(Rejection::RepeatedThreshold { threshold: 1 }));
}

#[test]
fn opened_of_thresholds_out_of_range_names_the_lowest_before_any_repeat() {
    // Arrange & Act
    let refused = [
        refusal(&[1, 2, 3], &[6, 2, 4]),
        refusal(&[1, 2], &[0]),
        refusal(&[1, 2, 3], &[5, 5]),
    ];

    // Assert
    assert_eq!(
        refused,
        [
            Some(Rejection::ThresholdOutOfRange { threshold: 4 }),
            Some(Rejection::ThresholdOutOfRange { threshold: 0 }),
            Some(Rejection::ThresholdOutOfRange { threshold: 5 }),
        ]
    );
}
