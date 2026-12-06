// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// The numbers given more than once, and the lowest of them: the member an
// electorate or a measure's positions name twice, the threshold an opening
// gives twice, the voters a claim names twice.
pub struct Repeats;

impl Repeats {
    // Every number given more than once, each once, in ascending order: the
    // numbers sorted, and each that equals the one before it, once.
    pub fn all(numbers: &[u64]) -> Vec<u64> {
        let mut sorted = numbers.to_vec();
        sorted.sort_unstable();
        let mut repeated: Vec<u64> = sorted
            .windows(2)
            .filter(|pair| pair[0] == pair[1])
            .map(|pair| pair[0])
            .collect();
        repeated.dedup();
        repeated
    }

    pub fn lowest(numbers: &[u64]) -> Option<u64> {
        let repeated = Self::all(numbers);
        repeated.first().copied()
    }
}
