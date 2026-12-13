// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::allocation_counter::AllocationCounter;
use cartel::bounds::Bounds;
use cartel::cartel::Cartel;
use cartel::command::Command;
use cartel::fresh::Fresh;
use cartel::instance_id::InstanceId;
use cartel::no_op_observer::NoOpObserver;
use cartel::origin::Origin;

// One command answered from what it carries alone -- a measure, a claim --
// measured on fresh books: the command made before the counter starts, so the
// allocations it counts are the answer's own, its working copies and the
// lists the answer carries.
pub struct SingleAnswer<'a> {
    counter: &'a dyn AllocationCounter,
}

impl<'a> SingleAnswer<'a> {
    pub fn new(counter: &'a dyn AllocationCounter) -> Self {
        Self { counter }
    }

    // How many allocations answering the command makes.
    pub fn made(&self, command: Command) -> u64 {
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
        self.counter.start();
        let _ = cartel.process(command);
        let made = self.counter.allocations();
        self.counter.stop();
        made
    }
}
