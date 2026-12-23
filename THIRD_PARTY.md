# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crates `regex-automata` and `regex-syntax`

Copyright 2014 The Rust Project Developers, under the MIT ([regex-automata](licenses/regex-automata/LICENSE-MIT),
[regex-syntax](licenses/regex-syntax/LICENSE-MIT)) or the Apache 2.0
([regex-automata](licenses/regex-automata/LICENSE-APACHE), [regex-syntax](licenses/regex-syntax/LICENSE-APACHE))
license.

| Files | Follow |
|:--|:--|
| `regex_automata/specs/Lib.antt`, `regex_automata/src/lib.rt` | `nfa/thompson/compiler.rs` of regex-automata 0.4.19: how a repetition is compiled, so that the program has the crate's graph; `nfa/thompson/pikevm.rs`: the PikeVM, with its lists of threads by preference and its stack |
| `regex_automata/src/search.rt` | `nfa/thompson/pikevm.rs`: slots that are put back when the stack unwinds; `util/iter.rs`: the rule for an empty match after the previous one |
| `regex_automata/src/parse.rt` | `ast/parse.rs`, `hir/translate.rs` and `unicode.rs` of regex-syntax 0.8.12: the syntax, the flags, which escapes and names it takes, how classes are folded and negated, and when a pattern without Unicode is refused |
| `regex_automata/src/tables.rt`, `regex_automata/specs/Data.antt` | Written by `tools/generate.py` from `src/unicode_tables` of regex-syntax and `src/util/unicode_data` of regex-automata |

`tests/oracle` and `bench/rust` depend on the crates `regex`, `regex-automata`, `regex-syntax` and `toml`, and `cargo`
downloads them. The oracle reads the test files in the `testdata` folder of `regex` 1.13.2 (MIT or Apache 2.0, like the
crates above) where cargo put them. No copy of them is in this repository.

## Unicode data

The tables of classes and of case folding are Unicode 16.0.0 data, under the [Unicode license](licenses/unicode/LICENSE-UNICODE).

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
