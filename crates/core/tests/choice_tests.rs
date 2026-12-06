// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use cartel::choice::Choice;

#[test]
fn bytes_of_a_choice_are_those_it_was_made_of_whatever_their_length() {
    // Arrange
    let lengths = [0_usize, 1, 31, 32, 33, 100];

    // Act
    let kept: Vec<Vec<u8>> = lengths
        .iter()
        .map(|length| Choice::new(&vec![0xab; *length]).bytes().to_vec())
        .collect();

    // Assert
    assert_eq!(
        kept,
        lengths
            .iter()
            .map(|length| vec![0xab; *length])
            .collect::<Vec<Vec<u8>>>()
    );
}

// A hash's 32 bytes are held in place; past them, the bytes are held apart. The
// order is the bytes' alone either way: the first byte that differs decides, and
// a choice that starts another comes before it.
#[test]
fn cmp_of_choices_orders_them_byte_by_byte_whatever_their_length() {
    // Arrange
    let mut choices = vec![
        Choice::new(&[0x02]),
        Choice::new(&[0x01; 33]),
        Choice::new(&[0x01; 32]),
        Choice::new(&[]),
        Choice::new(&[0x01, 0x00]),
        Choice::new(&[0x01]),
    ];

    // Act
    choices.sort();

    // Assert
    assert_eq!(
        choices,
        vec![
            Choice::new(&[]),
            Choice::new(&[0x01]),
            Choice::new(&[0x01, 0x00]),
            Choice::new(&[0x01; 32]),
            Choice::new(&[0x01; 33]),
            Choice::new(&[0x02]),
        ]
    );
}

#[test]
fn eq_of_choices_holds_of_the_same_bytes_alone() {
    // Arrange & Act
    let equal = [
        Choice::new(&[0xaa; 32]) == Choice::new(&[0xaa; 32]),
        Choice::new(&[0xaa; 40]) == Choice::new(&[0xaa; 40]),
        Choice::new(&[0xaa]) == Choice::new(&[0xaa, 0x00]),
        Choice::new(&[0xaa; 32]) == Choice::new(&[0xaa; 33]),
    ];

    // Assert
    assert_eq!(equal, [true, true, false, false]);
}
