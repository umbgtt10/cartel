// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::allocation_counter::AllocationCounter;
use crate::memory_profile::MemoryProfile;
use cartel::ballot::Ballot;
use cartel::bounds::Bounds;
use cartel::cartel::Cartel;
use cartel::choice::Choice;
use cartel::command::Command;
use cartel::fresh::Fresh;
use cartel::instance_id::InstanceId;
use cartel::no_op_observer::NoOpObserver;
use cartel::origin::Origin;

const ALTERNATIVES: u64 = 2;

// Questions counted side by side on one instance, as a protocol that settles
// them out of order counts them: each question in rounds of its own, each
// round a ballot for each of two alternatives, a phase apiece, opened over the
// members given with a majority their threshold. Round after round, the
// highest question first, every member's vote is counted in both of a
// question's ballots, the two are closed alone, and the question's next round
// opened -- a close before a point would end every lower question still
// counting. The counter runs from before the instance is created.
pub struct SideBySideQuestions<'a> {
    counter: &'a dyn AllocationCounter,
    questions: u64,
    members: u64,
}

impl<'a> SideBySideQuestions<'a> {
    pub fn new(counter: &'a dyn AllocationCounter, questions: u64, members: u64) -> Self {
        Self {
            counter,
            questions,
            members,
        }
    }

    pub fn run(&self, rounds: u64) -> MemoryProfile {
        self.counter.start();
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
        let skeleton = self.counter.live();
        for question in 1..=self.questions {
            for phase in 0..ALTERNATIVES {
                let _ = cartel.process(self.opening(Self::ballot(question, 0, phase)));
            }
        }
        for round in 0..rounds {
            for question in (1..=self.questions).rev() {
                for phase in 0..ALTERNATIVES {
                    let ballot = Self::ballot(question, round, phase);
                    for member in 1..=self.members {
                        let _ = cartel.process(Self::vote(ballot, member));
                    }
                    let _ = cartel.process(Command::CloseBallot { ballot });
                    let _ = cartel.process(self.opening(Self::ballot(question, round + 1, phase)));
                }
            }
        }
        let held_after_all = self.counter.live();
        drop(cartel);
        let after_drop = self.counter.live();
        self.counter.stop();
        MemoryProfile {
            skeleton,
            held_after_all,
            after_drop,
        }
    }

    fn ballot(question: u64, round: u64, phase: u64) -> Ballot {
        Ballot {
            question,
            round,
            phase,
        }
    }

    fn opening(&self, ballot: Ballot) -> Command {
        Command::OpenBallot {
            ballot,
            electorate: (1..=self.members).collect(),
            thresholds: vec![self.members / 2 + 1],
        }
    }

    fn vote(ballot: Ballot, member: u64) -> Command {
        Command::CastVote {
            ballot,
            member,
            choice: Choice { bytes: Vec::new() },
        }
    }
}
