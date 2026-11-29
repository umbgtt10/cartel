// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// Ballots closed alone and opened again: nodes that, before deliveries, close
// the ballot by itself and open it again on the same instance forget the
// votes they had counted, as a restart forgets. Forgetting is safe: over
// random clusters with reopenings, the invariants hold through every one --
// and the ballots opened again are counted afresh in them.

use cartel_core_validation::cluster_invariants::ClusterInvariants;
use cartel_core_validation::cluster_setup::ClusterSetup;
use cartel_core_validation::cluster_simulation::ClusterSimulation;
use cartel_core_validation::fault_policy::FaultPolicy;
use proptest::prelude::ProptestConfig;
use proptest::prelude::any;
use proptest::proptest;
use std::collections::BTreeSet;

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn run_of_any_cluster_with_reopenings_keeps_every_invariant(
        members in 4..=8_u64,
        seed in any::<u64>(),
        reopening in 1..=40_u64,
    ) {
        // Arrange
        let equivocating = (members - 1) / 3;
        let setup = ClusterSetup {
            members,
            equivocating,
            silent: 0,
            threshold: (members + equivocating) / 2 + 1,
            faults: FaultPolicy {
                loss: 10,
                duplication: 10,
                crash: 0,
                reopening,
            },
            seed,
        };
        let cast = ClusterSimulation::cast();

        // Act
        let sightings = ClusterSimulation::new(setup).run();

        // Assert
        let invariants = ClusterInvariants::new(members, equivocating, &cast);
        assert_eq!(invariants.check(&sightings), None, "{setup:?}: {sightings:#?}");
    }
}

// A threshold of one is reached by the first vote a ballot counts, so a node
// sights it twice in one incarnation only when the ballot was opened again
// and counted afresh.
#[test]
fn run_with_reopenings_sees_a_threshold_reached_again_in_one_incarnation() {
    // Arrange
    let setup = |seed| ClusterSetup {
        members: 4,
        equivocating: 0,
        silent: 0,
        threshold: 1,
        faults: FaultPolicy {
            loss: 0,
            duplication: 0,
            crash: 0,
            reopening: 30,
        },
        seed,
    };

    // Act
    let repeated: Vec<bool> = (0..50)
        .map(|seed| {
            let sightings = ClusterSimulation::new(setup(seed)).run();
            let distinct: BTreeSet<(u64, u64)> = sightings
                .iter()
                .map(|sighting| (sighting.node, sighting.incarnation))
                .collect();
            distinct.len() < sightings.len()
        })
        .collect();

    // Assert
    assert!(repeated.contains(&true));
}
