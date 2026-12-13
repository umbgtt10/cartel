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
// majority its threshold -- and closed, when asked, so the second takes the
// place it freed in the books -- then a second like it with the counter
// running. For
// what the books keep, from before its command is made -- the command freed as
// it is answered, so what the counter shows after is what the books keep of
// the second ballot; for the allocations it makes, from once its command is
// made, so they are the opening's own.
pub struct SingleOpening<'a> {
    counter: &'a dyn AllocationCounter,
    members: u64,
    first_closed: bool,
}

impl<'a> SingleOpening<'a> {
    pub fn new(counter: &'a dyn AllocationCounter, members: u64, first_closed: bool) -> Self {
        Self {
            counter,
            members,
            first_closed,
        }
    }

    // What the books hold of the second ballot once it is open.
    pub fn held(&self) -> isize {
        let mut cartel = self.first_opened();
        self.counter.start();
        let _ = cartel.process(self.opening(2));
        let held = self.counter.live();
        self.counter.stop();
        held
    }

    // How many allocations the second opening makes.
    pub fn made(&self) -> u64 {
        let mut cartel = self.first_opened();
        let opening = self.opening(2);
        self.counter.start();
        let _ = cartel.process(opening);
        let made = self.counter.allocations();
        self.counter.stop();
        made
    }

    fn ballot(question: u64) -> Ballot {
        Ballot {
            question,
            round: 0,
            phase: 0,
        }
    }

    fn first_opened(&self) -> Cartel {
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
        if self.first_closed {
            let _ = cartel.process(Command::CloseBallot {
                ballot: Self::ballot(1),
            });
        }
        cartel
    }

    fn opening(&self, question: u64) -> Command {
        Command::OpenBallot {
            ballot: Self::ballot(question),
            electorate: (1..=self.members).rev().collect(),
            thresholds: vec![self.members / 2 + 1],
        }
    }
}
