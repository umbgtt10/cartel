// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// How often, in percent, the transport loses a vote, delivers it twice, a node
// crashes before a delivery -- restarting fresh, its books lost -- and a node
// closes the ballot alone before a delivery and opens it again, the votes it
// had counted forgotten.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FaultPolicy {
    pub loss: u64,
    pub duplication: u64,
    pub crash: u64,
    pub reopening: u64,
}
