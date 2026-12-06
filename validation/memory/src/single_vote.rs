// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::allocation_counter::AllocationCounter;
use cartel::ballot::Ballot;
use cartel::bounds::Bounds;
use cartel::cartel::Cartel;
use cartel::choice::Choice;
use cartel::command::Command;
use cartel::fresh::Fresh;
use cartel::instance_id::InstanceId;
use cartel::no_op_observer::NoOpObserver;
use cartel::origin::Origin;

const BALLOT: Ballot = Ballot {
    question: 1,
    round: 0,
    phase: 0,
};
const HASH: [u8; 32] = [0xaa; 32];

// One vote measured alone: a ballot opened over the members given, a majority
// its threshold, the first members' votes for a 32-byte choice counted, then
// the next member's vote for it processed with the counter running -- its
// command made before, so what the counter sees is the books' alone.
pub struct SingleVote<'a> {
    counter: &'a dyn AllocationCounter,
    members: u64,
}

impl<'a> SingleVote<'a> {
    pub fn new(counter: &'a dyn AllocationCounter, members: u64) -> Self {
        Self { counter, members }
    }

    // The most the books held, while the vote was processed, above what they
    // held before it, with this many members' votes counted before it.
    pub fn rise(&self, counted_before: u64) -> isize {
        let mut cartel = Cartel::new(
            Origin::Fresh(Fresh {
                instance: InstanceId {
                    node: 1,
                    incarnation: 1,
                },
                bounds: Bounds::default(),
            }),
            Box::new(NoOpObserver),
        );
        let _ = cartel.process(Command::OpenBallot {
            ballot: BALLOT,
            electorate: (1..=self.members).collect(),
            thresholds: vec![self.members / 2 + 1],
        });
        for member in 1..=counted_before {
            let _ = cartel.process(Self::vote(member));
        }
        let vote = Self::vote(counted_before + 1);
        self.counter.start();
        let _ = cartel.process(vote);
        let rise = self.counter.peak();
        self.counter.stop();
        rise
    }

    fn vote(member: u64) -> Command {
        Command::CastVote {
            ballot: BALLOT,
            member,
            choice: Choice {
                bytes: HASH.to_vec(),
            },
        }
    }
}
