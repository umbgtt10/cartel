// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::allocation_counter::AllocationCounter;
use cartel::ballot::Ballot;
use cartel::bounds::Bounds;
use cartel::cartel::Cartel;
use cartel::command::Command;
use cartel::fresh::Fresh;
use cartel::instance_id::InstanceId;
use cartel::no_op_observer::NoOpObserver;
use cartel::origin::Origin;

// One opening measured alone: a first ballot opened over the members given, a
// majority its threshold, then a second like it with the counter running from
// before its command is made -- the command freed as it is answered, so what
// the counter shows after is what the books keep of the second ballot.
pub struct SingleOpening<'a> {
    counter: &'a dyn AllocationCounter,
    members: u64,
}

impl<'a> SingleOpening<'a> {
    pub fn new(counter: &'a dyn AllocationCounter, members: u64) -> Self {
        Self { counter, members }
    }

    // What the books hold of the second ballot once it is open.
    pub fn held(&self) -> isize {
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
        let _ = cartel.process(self.opening(1));
        self.counter.start();
        let _ = cartel.process(self.opening(2));
        let held = self.counter.live();
        self.counter.stop();
        held
    }

    fn opening(&self, question: u64) -> Command {
        Command::OpenBallot {
            ballot: Ballot {
                question,
                round: 0,
                phase: 0,
            },
            electorate: (1..=self.members).rev().collect(),
            thresholds: vec![self.members / 2 + 1],
        }
    }
}
