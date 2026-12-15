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

const HASH: [u8; 32] = [0xaa; 32];

// One vote measured alone: a ballot opened over the members given, a majority
// its threshold -- where a first ballot was voted in and closed, when asked, so
// the books it left are the second's -- the first members' votes for a 32-byte
// choice counted, then the next member's vote for it processed with the counter
// running -- its command made before, so what the counter sees is the books'
// alone.
pub struct SingleVote<'a> {
    counter: &'a dyn AllocationCounter,
    members: u64,
    first_closed: bool,
}

impl<'a> SingleVote<'a> {
    pub fn new(counter: &'a dyn AllocationCounter, members: u64, first_closed: bool) -> Self {
        Self {
            counter,
            members,
            first_closed,
        }
    }

    // The most the books held, while the vote was processed, above what they
    // held before it, with this many members' votes counted before it.
    pub fn rise(&self, counted_before: u64) -> isize {
        let (mut cartel, question) = self.opened();
        for member in 1..=counted_before {
            let _ = cartel.process(Self::vote(question, member));
        }
        let vote = Self::vote(question, counted_before + 1);
        self.counter.start();
        let _ = cartel.process(vote);
        let rise = self.counter.peak();
        self.counter.stop();
        rise
    }

    fn ballot(question: u64) -> Ballot {
        Ballot {
            question,
            round: 0,
            phase: 0,
        }
    }

    // The instance with the ballot the vote is cast in open, and that ballot's
    // question: the first, or the second where the first was voted in and
    // closed.
    fn opened(&self) -> (Cartel, u64) {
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
        if !self.first_closed {
            return (cartel, 1);
        }
        let _ = cartel.process(Self::vote(1, 1));
        let _ = cartel.process(Command::CloseBallot {
            ballot: Self::ballot(1),
        });
        let _ = cartel.process(self.opening(2));
        (cartel, 2)
    }

    fn opening(&self, question: u64) -> Command {
        Command::OpenBallot {
            ballot: Self::ballot(question),
            electorate: (1..=self.members).collect(),
            thresholds: vec![self.members / 2 + 1],
        }
    }

    fn vote(question: u64, member: u64) -> Command {
        Command::CastVote {
            ballot: Self::ballot(question),
            member,
            choice: Choice::new(&HASH),
        }
    }
}
