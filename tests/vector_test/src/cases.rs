// Copyright 2026 The regex-automata-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What a pattern gives on a text, as one line: whether it matches, the first match, and every match with its groups.
// This file compiles against this library and against the Rust crate `regex`, so the lines say where they differ.

use super::Regex;

fn span(out: &mut String, start: usize, end: usize) {
    out.push_str(&start.to_string());
    out.push('-');
    out.push_str(&end.to_string());
}

/// `error`, or `M F C`: M is 1 if the text matches, F the first match or `_`, and C the matches, `;` between them,
/// each with its groups, `,` between them, `_` for a group that took no part.
pub fn line(pattern: &str, haystack: &str) -> String {
    let re = match Regex::new(pattern) {
        Ok(re) => re,
        Err(_) => return "error".to_string(),
    };
    let mut out = String::new();
    out.push_str(if re.is_match(haystack) { "1 " } else { "0 " });
    match re.find(haystack) {
        Some(m) => span(&mut out, m.start(), m.end()),
        None => out.push('_'),
    }
    out.push(' ');
    let mut first = true;
    for caps in re.captures_iter(haystack) {
        if !first {
            out.push(';');
        }
        first = false;
        let mut i = 0;
        while i < caps.len() {
            if i > 0 {
                out.push(',');
            }
            match caps.get(i) {
                Some(m) => span(&mut out, m.start(), m.end()),
                None => out.push('_'),
            }
            i += 1;
        }
    }
    out
}
