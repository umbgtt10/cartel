// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

//! The testing ladder's memory tier: a counting allocator, measured where the
//! allocator sees every `Layout` rather than where the books believe they
//! are, and what it measures -- a run of ballots one after another, an
//! instance filled to its bounds and flooded beyond them, questions counted
//! side by side, their ballots closed one at a time, and one opening, one vote
//! and one read alone. Not published: it exists for its tests.

pub mod allocation_counter;
pub mod ballot_sequence;
pub mod bounded_flood;
pub mod counting_allocator;
pub mod flood_profile;
pub mod memory_profile;
pub mod side_by_side_questions;
pub mod single_answer;
pub mod single_opening;
pub mod single_read;
pub mod single_vote;
