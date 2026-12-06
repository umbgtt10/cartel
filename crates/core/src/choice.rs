// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

const HELD: usize = 32;

// What a vote is for: bytes, possibly none, ordered byte by byte -- the first
// byte that differs decides, and a choice that starts another comes before
// it. Cartel never interprets them.
//
// Up to 32 bytes, a hash's length, are held in place, so a choice that size is
// made without the heap; a longer one is held whole apart, its first 32 bytes
// in place beside it. The fields' order is the bytes' order: the first 32
// bytes, zero-padded, decide where they differ -- no byte is below a padding
// zero -- then the bytes held apart, of which a choice of 32 or fewer has none,
// then how many of the 32 are held, which tells a choice from one it starts.
// Each choice has one form, so equality is the bytes' too.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Choice {
    head: [u8; HELD],
    whole: Vec<u8>,
    held: u8,
}

impl Choice {
    #[must_use]
    pub fn new(bytes: &[u8]) -> Self {
        let held = bytes.len().min(HELD);
        let mut head = [0; HELD];
        head[..held].copy_from_slice(&bytes[..held]);
        Self {
            head,
            whole: if bytes.len() > HELD {
                bytes.to_vec()
            } else {
                Vec::new()
            },
            held: held as u8,
        }
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        if self.whole.is_empty() {
            &self.head[..usize::from(self.held)]
        } else {
            &self.whole
        }
    }
}
