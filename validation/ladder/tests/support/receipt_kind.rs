// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serde_json::Value;

// The kind of answer a receipt carries, as the matrix's rows name it: its
// output's name, or the rejection's when the output is a refusal.
pub struct ReceiptKind;

impl ReceiptKind {
    pub fn of(receipt: &Value) -> String {
        let (name, payload) = receipt["output"]
            .as_object()
            .and_then(|output| output.iter().next())
            .expect("an output");
        if name == "CommandRejected" {
            payload
                .as_object()
                .and_then(|rejection| rejection.keys().next())
                .expect("a rejection")
                .clone()
        } else {
            name.clone()
        }
    }
}
