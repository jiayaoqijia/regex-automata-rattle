// Copyright 2026 The regex-automata-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the cases that tests/oracle wrote, one a line: a name, the pattern and the text in hexadecimal, and what the
// Rust crate gives, as tab-separated fields. Compares the line of this library with each.

mod cases;

pub use regex_automata::Regex;

fn hex_value(b: u8) -> u8 {
    if b >= b'a' {
        b - b'a' + 10
    } else {
        b - b'0'
    }
}

fn unhex(field: &[u8]) -> Option<String> {
    let mut bytes = Vec::new();
    let mut i = 0;
    while i + 1 < field.len() {
        bytes.push(hex_value(field[i]) * 16 + hex_value(field[i + 1]));
        i += 2;
    }
    String::from_utf8(bytes).ok()
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut same = 0;
    let mut refused = 0;
    let mut wrong = 0;
    let mut last_wrong: Vec<u8> = Vec::new();
    for line in data.split(|b| *b == b'\n') {
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&[u8]> = line.split(|b| *b == b'\t').collect();
        if fields.len() != 4 {
            println!("a line without four fields");
            std::process::exit(2);
        }
        let name = String::from_utf8_lossy(fields[0]).to_string();
        let (pattern, haystack) = match (unhex(fields[1]), unhex(fields[2])) {
            (Some(p), Some(h)) => (p, h),
            _ => {
                println!("a field that isn't text: {}", name);
                std::process::exit(2);
            }
        };
        let expected = String::from_utf8_lossy(fields[3]).to_string();
        let got = cases::line(&pattern, &haystack);
        if got == expected {
            same += 1;
        } else if got == "error" {
            refused += 1;
            if refused <= 30 {
                println!("refused {}: {:?}", name, pattern);
            }
        } else {
            wrong += 1;
            let shown = last_wrong.as_slice() == pattern.as_bytes();
            last_wrong = pattern.as_bytes().to_vec();
            if !shown && wrong <= 400 {
                println!("wrong {}: {:?} on {:?}", name, pattern, haystack);
                println!("    crate: {}", expected);
                println!("     here: {}", got);
            }
        }
    }
    println!("vector_test: {} the same, {} refused here that the crate takes, {} different", same, refused, wrong);
    if wrong != 0 || same == 0 {
        std::process::exit(1);
    }
}
