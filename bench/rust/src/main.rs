// Copyright 2026 The regex-automata-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark with `regex::Regex`, which picks among the crate's engines.

#[path = "../../src/times.rs"]
mod times;

pub use regex::Regex;

fn main() {
    times::all();
}
