// Copyright 2026 The regex-automata-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark with the PikeVM of `regex-automata`, the engine that this library follows, behind the names of
// `regex::Regex`.

use regex_automata::nfa::thompson::pikevm::{Cache, PikeVM};
use std::cell::RefCell;

#[path = "../../../src/times.rs"]
mod times;

pub struct Regex {
    vm: PikeVM,
    cache: RefCell<Cache>,
}

pub struct Captures(regex_automata::util::captures::Captures);

pub struct Group {
    start: usize,
    end: usize,
}

impl Group {
    pub fn start(&self) -> usize {
        self.start
    }

    pub fn end(&self) -> usize {
        self.end
    }
}

impl Captures {
    pub fn get(&self, i: usize) -> Option<Group> {
        self.0.get_group(i).map(|s| Group { start: s.start, end: s.end })
    }
}

impl Regex {
    pub fn new(pattern: &str) -> Result<Regex, regex_automata::nfa::thompson::BuildError> {
        let vm = PikeVM::new(pattern)?;
        let cache = RefCell::new(vm.create_cache());
        Ok(Regex { vm, cache })
    }

    pub fn is_match(&self, text: &str) -> bool {
        self.vm.is_match(&mut self.cache.borrow_mut(), text)
    }

    pub fn find_iter(&self, text: &str) -> Vec<regex_automata::Match> {
        self.vm.find_iter(&mut self.cache.borrow_mut(), text).collect()
    }

    pub fn captures_iter(&self, text: &str) -> Vec<Captures> {
        self.vm.captures_iter(&mut self.cache.borrow_mut(), text).map(Captures).collect()
    }
}

fn main() {
    times::all();
}
