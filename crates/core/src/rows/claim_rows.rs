// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::output::Output;
use crate::rejection::Rejection;
use crate::rows::ascending::Ascending;
use alloc::vec::Vec;

// A claim, answered from what it carries and nothing the books keep: refused
// if its electorate is empty or names a member twice, or its threshold is out
// of range; otherwise the facts -- the members among the voters, the voters
// outside the electorate, the voters named more than once, each once and in
// ascending order, and whether the members counted reach the threshold.
pub struct ClaimRows<'a> {
    electorate: &'a [u64],
    threshold: u64,
    voters: &'a [u64],
}

impl<'a> ClaimRows<'a> {
    pub fn new(electorate: &'a [u64], threshold: u64, voters: &'a [u64]) -> Self {
        Self {
            electorate,
            threshold,
            voters,
        }
    }

    pub fn answer(&self) -> Output {
        match self.members() {
            Ok(members) => self.facts(&members),
            Err(rejection) => Output::CommandRejected(rejection),
        }
    }

    // The voters copied once, in ascending order: the repeats read from the
    // copy, then the copy made each once and kept as the members counted, the
    // outsiders taken out of it first.
    fn facts(&self, members: &Ascending) -> Output {
        let voters = Ascending::new(self.voters);
        let repeated = voters.repeats();
        let mut counted = voters.into_distinct();
        let outsiders: Vec<u64> = counted
            .iter()
            .copied()
            .filter(|voter| !members.contains(*voter))
            .collect();
        counted.retain(|voter| members.contains(*voter));
        Output::ClaimExamined {
            reached: counted.len() as u64 >= self.threshold,
            counted,
            outsiders,
            repeated,
        }
    }

    // The electorate copied once, in ascending order, if the claim is not
    // refused: the copy that shows no repeat is the one a voter is searched in.
    fn members(&self) -> Result<Ascending, Rejection> {
        if self.electorate.is_empty() {
            return Err(Rejection::EmptyElectorate);
        }
        let members = Ascending::new(self.electorate);
        if let Some(member) = members.lowest_repeat() {
            return Err(Rejection::RepeatedMember { member });
        }
        if (1..=self.electorate.len() as u64).contains(&self.threshold) {
            Ok(members)
        } else {
            Err(Rejection::ThresholdOutOfRange {
                threshold: self.threshold,
            })
        }
    }
}
