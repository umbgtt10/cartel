// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// Numbers copied once and kept in ascending order, where a number given more
// than once is two neighbours equal: the member an electorate or a measure's
// positions name twice, the threshold an opening gives twice, the voters a
// claim names twice. The same copy is the list a ballot keeps, or a claim's
// electorate searched for a member, or its voters each once.
pub struct Ascending {
    numbers: Vec<u64>,
}

impl Ascending {
    pub fn new(numbers: &[u64]) -> Self {
        let mut ascending = numbers.to_vec();
        ascending.sort_unstable();
        Self { numbers: ascending }
    }

    pub fn contains(&self, number: u64) -> bool {
        self.numbers.binary_search(&number).is_ok()
    }

    // Each number once, in ascending order, in the copy's own place.
    pub fn into_distinct(self) -> Vec<u64> {
        let mut distinct = self.numbers;
        distinct.dedup();
        distinct
    }

    pub fn lowest_repeat(&self) -> Option<u64> {
        self.numbers
            .windows(2)
            .find(|pair| pair[0] == pair[1])
            .map(|pair| pair[0])
    }

    pub fn numbers(&self) -> &[u64] {
        &self.numbers
    }

    // Every number given more than once, each once, in ascending order: each
    // that equals the one before it, once.
    pub fn repeats(&self) -> Vec<u64> {
        let mut repeated: Vec<u64> = self
            .numbers
            .windows(2)
            .filter(|pair| pair[0] == pair[1])
            .map(|pair| pair[0])
            .collect();
        repeated.dedup();
        repeated
    }
}
