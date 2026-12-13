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

// One read measured alone: a ballot opened over the members given, every one
// of them its threshold, the first members' votes for a 32-byte choice
// counted, then that choice asked about -- its voters, or their count -- with
// the counter running: the query made before, so what the counter sees is the
// books' answer alone.
pub struct SingleRead<'a> {
    counter: &'a dyn AllocationCounter,
    members: u64,
    asked: fn(Ballot, Choice) -> Command,
}

impl<'a> SingleRead<'a> {
    pub fn new(
        counter: &'a dyn AllocationCounter,
        members: u64,
        asked: fn(Ballot, Choice) -> Command,
    ) -> Self {
        Self {
            counter,
            members,
            asked,
        }
    }

    // The most the books held, while the read was answered, above what they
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
            thresholds: vec![self.members],
        });
        for member in 1..=counted_before {
            let _ = cartel.process(Command::CastVote {
                ballot: BALLOT,
                member,
                choice: Self::choice(),
            });
        }
        let read = (self.asked)(BALLOT, Self::choice());
        self.counter.start();
        let _ = cartel.process(read);
        let rise = self.counter.peak();
        self.counter.stop();
        rise
    }

    fn choice() -> Choice {
        Choice::new(&HASH)
    }
}
