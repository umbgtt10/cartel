// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::fixtures::Fixtures;
use cartel::ballot_record::BallotRecord;
use cartel::output::Output;
use cartel::registry::open_ballot::OpenBallot;
use cartel::rejection::Rejection;
use cartel::votes::Votes;

fn ballot() -> OpenBallot {
    OpenBallot::default().refilled(&[4, 2, 1, 3], &[3, 1])
}

// The ballot above with member 4 counted for one choice and member 1 for another, refilled for the members given.
fn refilled(electorate: &[u64]) -> OpenBallot {
    let mut voted = ballot();
    let _ = voted.count(4, &Fixtures::choice(&[0xcc]));
    let _ = voted.count(1, &Fixtures::choice(&[0xaa]));
    voted.refilled(electorate, &[2])
}

#[test]
fn count_of_a_vote_that_reaches_a_threshold_answers_the_quorum() {
    // Arrange
    let mut ballot = ballot();
    let _ = ballot.count(4, &Fixtures::choice(&[0xaa]));
    let _ = ballot.count(1, &Fixtures::choice(&[0xaa]));

    // Act
    let output = ballot.count(2, &Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(
        output,
        Output::QuorumReached {
            count: 3,
            thresholds: vec![3],
            voters: vec![1, 2, 4],
        }
    );
}

#[test]
fn count_of_a_vote_that_reaches_no_threshold_answers_the_count() {
    // Arrange
    let mut ballot = ballot();
    let _ = ballot.count(1, &Fixtures::choice(&[0xaa]));

    // Act
    let output = ballot.count(2, &Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(output, Output::VoteCounted { count: 2 });
}

#[test]
fn counted_of_a_member_is_the_choice_it_is_a_voter_of() {
    // Arrange
    let mut ballot = ballot();
    let _ = ballot.count(2, &Fixtures::choice(&[0xbb]));

    // Act
    let counted = [ballot.counted(2), ballot.counted(3)];

    // Assert
    assert_eq!(counted, [Some(&Fixtures::choice(&[0xbb])), None]);
}

#[test]
fn is_member_of_the_electorate_s_members_alone_holds() {
    // Arrange
    let ballot = ballot();

    // Act & Assert
    assert_eq!([ballot.is_member(4), ballot.is_member(5)], [true, false]);
}

#[test]
fn record_of_a_ballot_is_its_electorate_thresholds_and_tally_in_order() {
    // Arrange
    let mut ballot = ballot();
    let _ = ballot.count(3, &Fixtures::choice(&[0xff]));
    let _ = ballot.count(2, &Fixtures::choice(&[0x01, 0x00]));
    let _ = ballot.count(1, &Fixtures::choice(&[0xff]));

    // Act
    let record = ballot.record(Fixtures::ballot(1, 2, 3));

    // Assert
    assert_eq!(
        record,
        BallotRecord {
            ballot: Fixtures::ballot(1, 2, 3),
            electorate: vec![1, 2, 3, 4],
            thresholds: vec![1, 3],
            tally: vec![
                Votes {
                    choice: Fixtures::choice(&[0x01, 0x00]),
                    voters: vec![2],
                },
                Votes {
                    choice: Fixtures::choice(&[0xff]),
                    voters: vec![1, 3],
                },
            ],
        }
    );
}

#[test]
fn refusal_of_a_first_vote_by_a_member_is_none() {
    // Arrange
    let mut ballot = ballot();
    let _ = ballot.count(1, &Fixtures::choice(&[0xaa]));

    // Act
    let refused = ballot.refusal(2, &Fixtures::choice(&[0xbb]));

    // Assert
    assert_eq!(refused, None);
}

#[test]
fn refusal_of_a_vote_by_a_member_for_another_choice_is_an_equivocation() {
    // Arrange
    let mut ballot = ballot();
    let _ = ballot.count(1, &Fixtures::choice(&[0xaa]));

    // Act
    let refused = ballot.refusal(1, &Fixtures::choice(&[0xbb]));

    // Assert
    assert_eq!(
        refused,
        Some(Rejection::Equivocation {
            counted: Fixtures::choice(&[0xaa]),
        })
    );
}

#[test]
fn refusal_of_a_vote_by_a_member_for_its_own_choice_is_already_counted() {
    // Arrange
    let mut ballot = ballot();
    let _ = ballot.count(1, &Fixtures::choice(&[0xaa]));

    // Act
    let refused = ballot.refusal(1, &Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(refused, Some(Rejection::AlreadyCounted));
}

#[test]
fn refusal_of_a_vote_by_a_non_member_is_not_a_member() {
    // Arrange
    let ballot = ballot();

    // Act
    let refused = ballot.refusal(5, &Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(refused, Some(Rejection::NotAMember));
}

#[test]
fn voter_count_of_a_choice_is_how_many_members_voted_for_it() {
    // Arrange
    let mut ballot = ballot();
    let _ = ballot.count(4, &Fixtures::choice(&[0xaa]));
    let _ = ballot.count(2, &Fixtures::choice(&[0xbb]));
    let _ = ballot.count(1, &Fixtures::choice(&[0xaa]));

    // Act
    let count = ballot.voter_count(&Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(count, 2);
}

#[test]
fn voter_count_of_a_choice_no_member_voted_for_is_zero() {
    // Arrange
    let mut ballot = ballot();
    let _ = ballot.count(1, &Fixtures::choice(&[0xaa, 0xbb]));

    // Act
    let count = ballot.voter_count(&Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(count, 0);
}

#[test]
fn voters_of_a_choice_are_its_voters_in_ascending_order() {
    // Arrange
    let mut ballot = ballot();
    let _ = ballot.count(4, &Fixtures::choice(&[0xaa]));
    let _ = ballot.count(2, &Fixtures::choice(&[0xbb]));
    let _ = ballot.count(1, &Fixtures::choice(&[0xaa]));

    // Act
    let voters = ballot.voters(&Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(voters, vec![1, 4]);
}

#[test]
fn voters_of_a_choice_no_member_voted_for_are_none() {
    // Arrange
    let mut ballot = ballot();
    let _ = ballot.count(1, &Fixtures::choice(&[0xaa, 0xbb]));

    // Act
    let voters = ballot.voters(&Fixtures::choice(&[0xaa]));

    // Assert
    assert_eq!(voters, Vec::<u64>::new());
}

#[test]
fn count_in_a_refilled_ballot_counts_a_choice_from_its_first_voter() {
    // Arrange
    let mut ballot = refilled(&[1, 4, 7]);

    // Act
    let output = ballot.count(7, &Fixtures::choice(&[0xbb]));

    // Assert
    assert_eq!(output, Output::VoteCounted { count: 1 });
    assert_eq!(
        ballot.record(Fixtures::ballot(2, 0, 0)).tally,
        vec![Votes {
            choice: Fixtures::choice(&[0xbb]),
            voters: vec![7],
        }]
    );
}

#[test]
fn count_in_a_refilled_ballot_keeps_its_choices_in_ascending_order() {
    // Arrange
    let mut ballot = refilled(&[1, 4, 7]);
    let _ = ballot.count(1, &Fixtures::choice(&[0xcc]));
    let _ = ballot.count(7, &Fixtures::choice(&[0xdd]));

    // Act
    let _ = ballot.count(4, &Fixtures::choice(&[0xbb]));

    // Assert
    assert_eq!(
        ballot.record(Fixtures::ballot(2, 0, 0)).tally,
        vec![
            Votes {
                choice: Fixtures::choice(&[0xbb]),
                voters: vec![4],
            },
            Votes {
                choice: Fixtures::choice(&[0xcc]),
                voters: vec![1],
            },
            Votes {
                choice: Fixtures::choice(&[0xdd]),
                voters: vec![7],
            },
        ]
    );
}

#[test]
fn malformed_of_lists_is_the_first_row_they_break_in_the_matrix_s_order() {
    // Arrange
    let openings: [(&[u64], &[u64]); 7] = [
        (&[], &[]),
        (&[2, 1, 2], &[]),
        (&[1, 2], &[]),
        (&[1, 2], &[5, 0, 3, 3]),
        (&[1, 2], &[4, 3, 3]),
        (&[1, 2, 3], &[2, 2]),
        (&[1, 2, 3], &[2]),
    ];

    // Act
    let refused = openings.map(|(electorate, thresholds)| {
        OpenBallot::default()
            .refilled(electorate, thresholds)
            .malformed()
    });

    // Assert
    assert_eq!(
        refused,
        [
            Some(Rejection::EmptyElectorate),
            Some(Rejection::RepeatedMember { member: 2 }),
            Some(Rejection::NoThresholds),
            Some(Rejection::ThresholdOutOfRange { threshold: 0 }),
            Some(Rejection::ThresholdOutOfRange { threshold: 3 }),
            Some(Rejection::RepeatedThreshold { threshold: 2 }),
            None,
        ]
    );
}

#[test]
fn refilled_of_a_voted_ballot_holds_the_new_lists_and_no_choice() {
    // Arrange
    let mut voted = ballot();
    let _ = voted.count(4, &Fixtures::choice(&[0xcc]));
    let _ = voted.count(1, &Fixtures::choice(&[0xaa]));

    // Act
    let ballot = voted.refilled(&[8, 7], &[2]);

    // Assert
    assert_eq!(
        (
            ballot.record(Fixtures::ballot(2, 0, 0)),
            ballot.counted(4),
            ballot.voter_count(&Fixtures::choice(&[0xaa])),
            ballot.is_member(1),
        ),
        (
            BallotRecord {
                ballot: Fixtures::ballot(2, 0, 0),
                electorate: vec![7, 8],
                thresholds: vec![2],
                tally: Vec::new(),
            },
            None,
            0,
            false,
        )
    );
}
