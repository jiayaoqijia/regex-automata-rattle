// Copyright 2026 The regex-automata-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes the cases of the vector test with what the Rust crate `regex` 1.13.2 gives for each: the tests of the
//! crate's own `testdata` folder that a pattern for text can run, then random patterns and texts.
//!
//! Run: oracle OUT [COUNT], where OUT is the file to write; its folder is made if it is missing. The `testdata`
//! folder is found where cargo put the source of regex 1.13.2.

use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;

pub use regex::Regex;

#[path = "../../vector_test/src/cases.rs"]
mod cases;

fn hex(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        write!(out, "{:02x}", b).unwrap();
    }
    out
}

/// The escapes of the test files' `unescape = true`: `\n`, `\r`, `\t`, `\\`, `\0` and `\xNN`.
fn unescape(s: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 1 < b.len() {
            match b[i + 1] {
                b'n' => bytes.push(b'\n'),
                b'r' => bytes.push(b'\r'),
                b't' => bytes.push(b'\t'),
                b'\\' => bytes.push(b'\\'),
                b'0' => bytes.push(0),
                b'x' if i + 3 < b.len() => {
                    let v = u8::from_str_radix(std::str::from_utf8(&b[i + 2..i + 4]).ok()?, 16).ok()?;
                    bytes.push(v);
                    i += 2;
                }
                other => {
                    bytes.push(b'\\');
                    bytes.push(other);
                }
            }
            i += 2;
        } else {
            bytes.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(bytes).ok()
}

fn files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir).expect("the testdata folder").map(|e| e.unwrap().path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            files(&p, out);
        } else if p.extension().map_or(false, |e| e == "toml") {
            out.push(p);
        }
    }
}

/// The tests that a pattern for text, searched from the start without bounds, can run.
fn from_testdata(dir: &Path, cases: &mut Vec<(String, String, String)>) -> usize {
    let mut skipped = 0;
    let mut paths = Vec::new();
    files(dir, &mut paths);
    for path in paths {
        let file = path.strip_prefix(dir).unwrap().display().to_string();
        let text = std::fs::read_to_string(&path).unwrap();
        let table: toml::Table = toml::from_str(&text).unwrap();
        let tests = match table.get("test") {
            Some(toml::Value::Array(a)) => a.clone(),
            _ => continue,
        };
        for t in tests {
            let t = t.as_table().unwrap();
            let name = format!("{}/{}", file, t.get("name").and_then(|v| v.as_str()).unwrap_or("?"));
            let flag = |k: &str| t.get(k).and_then(|v| v.as_bool());
            let s = |k: &str| t.get(k).and_then(|v| v.as_str());
            let pattern = match t.get("regex") {
                Some(toml::Value::String(p)) => p.clone(),
                _ => {
                    skipped += 1;
                    continue;
                }
            };
            let refused = flag("anchored") == Some(true)
                || flag("unicode") == Some(false)
                || flag("utf8") == Some(false)
                || t.contains_key("line-terminator")
                || t.contains_key("bounds")
                || s("search-kind").map_or(false, |k| k != "leftmost")
                || s("match-kind").map_or(false, |k| k != "leftmost-first");
            if refused {
                skipped += 1;
                continue;
            }
            let mut haystack = s("haystack").unwrap_or("").to_string();
            if flag("unescape") == Some(true) {
                haystack = match unescape(&haystack) {
                    Some(h) => h,
                    None => {
                        skipped += 1;
                        continue;
                    }
                };
            }
            let pattern = if flag("case-insensitive") == Some(true) { format!("(?i){}", pattern) } else { pattern };
            cases.push((name, pattern, haystack));
        }
    }
    skipped
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.below(xs.len() as u64) as usize]
    }
}

const ATOMS: &[&str] = &[
    "a", "b", "A", "é", " ", ".", "\\w", "\\W", "\\d", "\\s", "\\S", "[ab]", "[^a]", "[a-c]", "[[:alpha:]]",
    "[\\w&&[^b]]", "[a-z--b]", "\\p{L}", "\\p{Lu}", "\\pN", "\\p{Greek}", "\\x41", "\\u{e9}", "\\n", "^", "$", "\\b",
    "\\B", "\\A", "\\z", "\\b{start}", "\\b{end}", "\\<", "\\>", "\\b{start-half}", "(?-u:\\b)", "1", "_",
];

const FLAGS: &[&str] = &["", "", "", "(?i)", "(?m)", "(?s)", "(?U)", "(?R)", "(?mR)", "(?x)", "(?-u)", "(?i-u)"];

fn atom(r: &mut Rng, depth: u32) -> String {
    if depth < 3 && r.below(5) == 0 {
        let inner = alternation(r, depth + 1);
        return match r.below(5) {
            0 => format!("(?:{})", inner),
            1 => format!("(?P<g{}>{})", r.below(1000), inner),
            2 => format!("(?i:{})", inner),
            _ => format!("({})", inner),
        };
    }
    r.pick(ATOMS).to_string()
}

fn piece(r: &mut Rng, depth: u32) -> String {
    let a = atom(r, depth);
    let q = match r.below(12) {
        0 => "*",
        1 => "+",
        2 => "?",
        3 => "*?",
        4 => "+?",
        5 => "??",
        6 => "{2}",
        7 => "{1,3}",
        8 => "{0,2}?",
        9 => "{2,}",
        _ => "",
    };
    format!("{}{}", a, q)
}

fn concatenation(r: &mut Rng, depth: u32) -> String {
    let n = r.below(4);
    (0..n).map(|_| piece(r, depth)).collect()
}

fn alternation(r: &mut Rng, depth: u32) -> String {
    let mut s = concatenation(r, depth);
    while r.below(4) == 0 {
        s.push('|');
        s.push_str(&concatenation(r, depth));
    }
    s
}

fn text(r: &mut Rng) -> String {
    let alphabet = ["a", "b", "A", "B", "é", " ", "\n", "\r", "1", "_", "Ω", "ß", "k", "K"];
    let n = r.below(9);
    (0..n).map(|_| r.pick(&alphabet)).collect()
}

/// The `testdata` folder of regex 1.13.2, in cargo's copy of its source.
fn testdata() -> std::path::PathBuf {
    let home = std::env::var("CARGO_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| Path::new(&std::env::var("HOME").unwrap()).join(".cargo"));
    let src = home.join("registry").join("src");
    for entry in std::fs::read_dir(&src).expect("cargo's registry") {
        let dir = entry.unwrap().path().join("regex-1.13.2").join("testdata");
        if dir.is_dir() {
            return dir;
        }
    }
    panic!("no regex-1.13.2/testdata under {}", src.display());
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: oracle OUT [COUNT]");
        std::process::exit(2);
    }
    let count: usize = args.get(2).map_or(30000, |c| c.parse().unwrap());
    let mut all = Vec::new();
    let skipped = from_testdata(&testdata(), &mut all);
    let tested = all.len();
    let mut r = Rng(0x5eed_1234_abcd);
    for i in 0..count {
        let pattern = format!("{}{}", r.pick(FLAGS), alternation(&mut r, 0));
        for j in 0..3 {
            all.push((format!("random/{}.{}", i, j), pattern.clone(), text(&mut r)));
        }
    }
    let out = Path::new(&args[1]);
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    for (name, pattern, haystack) in &all {
        let expected = cases::line(pattern, haystack);
        writeln!(f, "{}\t{}\t{}\t{}", name, hex(pattern), hex(haystack), expected).unwrap();
    }
    eprintln!(
        "{} tests of the crate's testdata ({} left out: byte patterns, anchored or bounded searches, other match kinds), {} random",
        tested, skipped, all.len() - tested
    );
}
