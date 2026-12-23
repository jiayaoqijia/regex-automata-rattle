// Copyright 2026 The regex-automata-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times searches. This file also compiles against the Rust crates, with which it compares: see README.md.

use super::Regex;
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 5;

fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *state >> 33
}

/// About `size` bytes of words, spaces, some numbers, addresses and lines.
fn text(size: usize) -> String {
    let words = [
        "the", "quick", "brown", "fox", "jumps", "over", "lazy", "dog", "running", "singing", "Ärger", "naïve",
        "ναι", "data", "of", "and", "to", "in", "searching", "reading",
    ];
    let mut state = 7;
    let mut out = String::new();
    while out.len() < size {
        let r = next(&mut state);
        if r % 97 == 0 {
            out.push_str("ana@example.com");
        } else if r % 31 == 0 {
            out.push_str(&(r % 10000).to_string());
        } else {
            out.push_str(words[(r % words.len() as u64) as usize]);
        }
        out.push(if r % 13 == 0 { '\n' } else { ' ' });
    }
    out
}

fn report(name: &str, nanos: u64, bytes: usize) {
    // Mebibytes a second, from the best run.
    let per = if nanos == 0 { 0 } else { bytes as u64 * 1_000_000_000 / nanos / 1024 };
    println!("{:<40} {:>8} KiB/s {:>12} ns", name, per, nanos);
}

fn best<F: FnMut() -> usize>(mut f: F) -> (u64, usize) {
    let mut least = u64::MAX;
    let mut answer = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        answer = black_box(f());
        let took = start.elapsed().as_nanos() as u64;
        if took < least {
            least = took;
        }
    }
    (least, answer)
}

fn iterate(name: &str, pattern: &str, haystack: &str) {
    let re = match Regex::new(pattern) {
        Ok(re) => re,
        Err(_) => {
            println!("{}: refused", name);
            return;
        }
    };
    let (nanos, count) = best(|| {
        let mut n = 0;
        for m in re.find_iter(haystack) {
            n += 1 + m.end() - m.start();
        }
        n
    });
    report(name, nanos, haystack.len());
    black_box(count);
}

fn groups(name: &str, pattern: &str, haystack: &str) {
    let re = match Regex::new(pattern) {
        Ok(re) => re,
        Err(_) => {
            println!("{}: refused", name);
            return;
        }
    };
    let (nanos, count) = best(|| {
        let mut n = 0;
        for caps in re.captures_iter(haystack) {
            if let Some(m) = caps.get(1) {
                n += m.end();
            }
        }
        n
    });
    report(name, nanos, haystack.len());
    black_box(count);
}

fn no_match(name: &str, pattern: &str, haystack: &str) {
    let re = match Regex::new(pattern) {
        Ok(re) => re,
        Err(_) => {
            println!("{}: refused", name);
            return;
        }
    };
    let (nanos, found) = best(|| if re.is_match(haystack) { 1 } else { 0 });
    report(name, nanos, haystack.len());
    black_box(found);
}

pub fn all() {
    let haystack = text(64 * 1024);
    iterate("words ending in ing, [a-z]+ing", "[a-z]+ing", &haystack);
    iterate("Unicode words, \\b\\w+\\b", r"\b\w+\b", &haystack);
    iterate("numbers, [0-9]+", "[0-9]+", &haystack);
    groups("addresses, (\\w+)@(\\w+)\\.com", r"(\w+)@(\w+)\.com", &haystack);
    iterate("case-insensitive, (?i)fox|dog", "(?i)fox|dog", &haystack);
    no_match("no match, Sherlock|Holmes", "Sherlock|Holmes", &haystack);
    let (nanos, _) = best(|| {
        let mut n = 0;
        for _ in 0..100 {
            if Regex::new(r"(?P<y>\d{4})-(?P<m>\d{2})-(?P<d>\d{2})|[\p{Greek}\w]+@\w+").is_ok() {
                n += 1;
            }
        }
        n
    });
    println!("{:<40} {:>12} ns each", "compile a pattern, 100 times", nanos / 100);
}
