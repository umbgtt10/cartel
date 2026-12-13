// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::member_position::MemberPosition;
use crate::output::Output;
use crate::rejection::Rejection;

// A measure, answered from the positions it is given and nothing the books
// keep: refused if they name a member twice or the threshold is out of range,
// and otherwise the watermark -- the highest position at least the threshold's
// number of members have reached, which is the threshold's place among the
// positions from the highest down.
pub struct WatermarkRows<'a> {
    positions: &'a [MemberPosition],
    threshold: u64,
}

impl<'a> WatermarkRows<'a> {
    pub fn new(positions: &'a [MemberPosition], threshold: u64) -> Self {
        Self {
            positions,
            threshold,
        }
    }

    // The positions copied once and sorted by member, where a member named
    // twice is two neighbours equal; then the same copy partly ordered by
    // position, from the highest down, as far as the threshold's place.
    pub fn answer(&self) -> Output {
        let mut given = self.positions.to_vec();
        given.sort_unstable_by_key(|at| at.member);
        if let Some(pair) = given
            .windows(2)
            .find(|pair| pair[0].member == pair[1].member)
        {
            return Output::CommandRejected(Rejection::RepeatedMember {
                member: pair[0].member,
            });
        }
        if !(1..=given.len() as u64).contains(&self.threshold) {
            return Output::CommandRejected(Rejection::ThresholdOutOfRange {
                threshold: self.threshold,
            });
        }
        let place = (self.threshold - 1) as usize;
        let (_, reached, _) = given
            .select_nth_unstable_by(place, |first, second| second.position.cmp(&first.position));
        Output::WatermarkMeasured {
            position: reached.position,
        }
    }
}
