// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use cartel::rows::ascending::Ascending;

#[test]
fn contains_of_numbers_is_whether_a_number_is_among_them() {
    // Arrange
    let ascending = Ascending::new(&[9, 5, 3, 7]);

    // Act
    let contained = [0, 3, 4, 5, 9, 10].map(|number| ascending.contains(number));

    // Assert
    assert_eq!(contained, [false, true, false, true, true, false]);
}

#[test]
fn into_distinct_of_numbers_given_more_than_once_is_each_once_in_ascending_order() {
    // Arrange
    let ascending = Ascending::new(&[9, 5, 3, 5, 3, 9, 1]);

    // Act
    let distinct = ascending.into_distinct();

    // Assert
    assert_eq!(distinct, vec![1, 3, 5, 9]);
}

#[test]
fn lowest_repeat_of_distinct_numbers_is_none() {
    // Arrange
    let ascending = Ascending::new(&[3, 1, 2]);

    // Act
    let lowest = ascending.lowest_repeat();

    // Assert
    assert_eq!(lowest, None);
}

#[test]
fn lowest_repeat_of_numbers_given_more_than_once_is_the_lowest_of_them() {
    // Arrange
    let ascending = Ascending::new(&[5, 3, 5, 3, 9]);

    // Act
    let lowest = ascending.lowest_repeat();

    // Assert
    assert_eq!(lowest, Some(3));
}

#[test]
fn numbers_of_numbers_given_in_any_order_is_them_in_ascending_order() {
    // Arrange
    let ascending = Ascending::new(&[9, 5, 3, 5, 1]);

    // Act
    let numbers = ascending.numbers();

    // Assert
    assert_eq!(numbers, [1, 3, 5, 5, 9]);
}

#[test]
fn refilled_of_numbers_holds_the_numbers_given_in_ascending_order_and_none_held_before() {
    // Arrange
    let ascending = Ascending::new(&[9, 5, 3, 7]);

    // Act
    let refilled = ascending.refilled(&[4, 1, 6]);

    // Assert
    assert_eq!(refilled.numbers(), &[1, 4, 6]);
}

#[test]
fn repeats_of_numbers_is_every_one_given_more_than_once_in_ascending_order() {
    // Arrange & Act
    let all = [
        Ascending::new(&[9, 5, 3, 5, 3, 9, 1]).repeats(),
        Ascending::new(&[3, 1, 2]).repeats(),
    ];

    // Assert
    assert_eq!(all, [vec![3, 5, 9], Vec::new()]);
}
