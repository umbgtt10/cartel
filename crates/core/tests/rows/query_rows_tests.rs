// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::fixtures::Fixtures;
use cartel::bounds::Bounds;
use cartel::output::Output;
use cartel::registry::books::Books;
use cartel::rejection::Rejection;

fn books() -> Books {
    let mut books = Books::new(Fixtures::instance(), Bounds::default());
    let _ = books.open(Fixtures::ballot(2, 0, 0), &[1], &[1]);
    let _ = books.open(Fixtures::ballot(1, 0, 1), &[1], &[1]);
    books
}

#[test]
fn ballot_of_a_ballot_below_the_close_point_is_refused_as_closed() {
    // Arrange
    let mut books = books();
    let _ = books.close(Fixtures::point(2, 0));

    // Act
    let output = books.query_rows().ballot(Fixtures::ballot(1, 0, 1));

    // Assert
    assert_eq!(output, Output::CommandRejected(Rejection::BallotClosed));
}

#[test]
fn ballot_of_a_ballot_not_open_is_refused() {
    // Arrange
    let books = books();

    // Act
    let output = books.query_rows().ballot(Fixtures::ballot(1, 0, 0));

    // Assert
    assert_eq!(output, Output::CommandRejected(Rejection::BallotNotOpen));
}

#[test]
fn ballot_of_an_open_ballot_shows_its_record() {
    // Arrange
    let books = books();

    // Act
    let output = books.query_rows().ballot(Fixtures::ballot(2, 0, 0));

    // Assert
    let Output::BallotShown(record) = output else {
        panic!("a record shown, not {output:?}");
    };
    assert_eq!(record.ballot, Fixtures::ballot(2, 0, 0));
}

#[test]
fn ballots_of_the_books_lists_the_open_ballots_in_canonical_order() {
    // Arrange
    let books = books();

    // Act
    let output = books.query_rows().ballots();

    // Assert
    assert_eq!(
        output,
        Output::BallotsListed {
            ballots: vec![Fixtures::ballot(1, 0, 1), Fixtures::ballot(2, 0, 0)],
        }
    );
}

#[test]
fn voter_count_of_a_ballot_below_the_close_point_is_refused_as_closed() {
    // Arrange
    let mut books = books();
    let _ = books.close(Fixtures::point(2, 0));

    // Act
    let output = books
        .query_rows()
        .voter_count(Fixtures::ballot(1, 0, 1), &Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(output, Output::CommandRejected(Rejection::BallotClosed));
}

#[test]
fn voter_count_of_a_ballot_not_open_is_refused() {
    // Arrange
    let books = books();

    // Act
    let output = books
        .query_rows()
        .voter_count(Fixtures::ballot(1, 0, 0), &Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(output, Output::CommandRejected(Rejection::BallotNotOpen));
}

#[test]
fn voter_count_of_a_choice_longer_than_its_bound_is_refused_before_the_ballot() {
    // Arrange
    let books = Books::new(
        Fixtures::instance(),
        Bounds {
            choice: Some(1),
            ..Bounds::default()
        },
    );

    // Act
    let output = books
        .query_rows()
        .voter_count(Fixtures::ballot(1, 0, 0), &Fixtures::choice(&[0xaa, 0xbb]));

    // Assert
    assert_eq!(
        output,
        Output::CommandRejected(Rejection::ChoiceTooLong { bound: 1 })
    );
}

#[test]
fn voter_count_of_a_choice_within_its_bound_is_the_ballot_s_answer() {
    // Arrange
    let mut books = Books::new(
        Fixtures::instance(),
        Bounds {
            choice: Some(1),
            ..Bounds::default()
        },
    );
    let _ = books.open(Fixtures::ballot(1, 0, 0), &[1, 2], &[2]);
    let _ = books.cast(Fixtures::ballot(1, 0, 0), 2, &Fixtures::choice(&[0xaa]));

    // Act
    let output = books
        .query_rows()
        .voter_count(Fixtures::ballot(1, 0, 0), &Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(output, Output::VotersCounted { count: 1 });
}

#[test]
fn voter_count_of_an_open_ballot_counts_that_choice_s_voters() {
    // Arrange
    let mut books = books();
    let _ = books.cast(Fixtures::ballot(2, 0, 0), 1, &Fixtures::choice(&[0xaa]));

    // Act
    let output = books
        .query_rows()
        .voter_count(Fixtures::ballot(2, 0, 0), &Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(output, Output::VotersCounted { count: 1 });
}

#[test]
fn voters_of_a_ballot_below_the_close_point_is_refused_as_closed() {
    // Arrange
    let mut books = books();
    let _ = books.close(Fixtures::point(2, 0));

    // Act
    let output = books
        .query_rows()
        .voters(Fixtures::ballot(1, 0, 1), &Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(output, Output::CommandRejected(Rejection::BallotClosed));
}

#[test]
fn voters_of_a_ballot_not_open_is_refused() {
    // Arrange
    let books = books();

    // Act
    let output = books
        .query_rows()
        .voters(Fixtures::ballot(1, 0, 0), &Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(output, Output::CommandRejected(Rejection::BallotNotOpen));
}

#[test]
fn voters_of_an_open_ballot_shows_that_choice_s_voters() {
    // Arrange
    let mut books = books();
    let _ = books.cast(Fixtures::ballot(2, 0, 0), 1, &Fixtures::choice(&[0xaa]));

    // Act
    let output = books
        .query_rows()
        .voters(Fixtures::ballot(2, 0, 0), &Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(output, Output::VotersShown { voters: vec![1] });
}
