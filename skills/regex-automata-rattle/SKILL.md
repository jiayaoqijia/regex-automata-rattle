---
name: regex-automata-rattle
description: "Use regex-automata-rattle, regular expressions for Rattle with the syntax and the leftmost-first matches of Rust's regex crate, by a proved PikeVM. Use when Rattle code (.rt files) searches text with a pattern, when porting Rust code that uses `regex::Regex`, or when a proof has to say that a text matches a pattern, or doesn't."
license: GPL-3.0-only
---

# regex-automata-rattle

Regular expressions on text, with the names and answers of the `regex` crate. What a pattern matches is defined on its
syntax tree, and the PikeVM is proved to find a match exactly if there is one, with the leftmost start and the
leftmost-first end (`first_match` in the specs), and the groups of that way (`first_groups`). The parser is tested
against the crate, not proved.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `regex-automata-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/regex-automata-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "regex_automata_rattle")
   local_path_override(module_name = "regex_automata_rattle", path = "../regex-automata-rattle")
   ```

3. Add `"@regex_automata_rattle//regex_automata"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use regex_automata::Regex;

let re = match Regex::new(r"(\d{4})-(\d{2})") { Ok(re) => re, Err(_) => return };
let text = "from 2026-12 to 2027-01";
let first = re.find(text);                     // Some(Match) with start() 5 and end() 12, in bytes
for caps in re.captures_iter(text) {
    let year = caps.get(1);                    // Option<Match>; None for a group that took no part
}
let all = re.find_iter(text);                  // a Vec<Match>, not an iterator
```

- **Text only.** There is no `regex::bytes`. Offsets are in bytes, on character boundaries.
- **`find_iter` and `captures_iter` give a `Vec`.** Loop over it with `for`, or `.iter()`.
- **`Regex::new` refuses** what the crate refuses, and also binary Unicode properties (`\p{Alphabetic}`, `\p{Emoji}`),
  script extensions and the break properties. `Error` has a `kind`, one of the constants in `regex_automata::parse`,
  and the position `at`, in characters.
- No sets of patterns, no anchored search, no bounds. The README has the list of what is missing.
- `\w`, `\d` and `\s` are Unicode unless `(?-u)` is set, as in the crate. A class with many ranges, such as `\w`, is
  searched by halves, so it costs little more than a small one.

## Prove with it

A proof can't see into the parser, so build the pattern as a tree in code when a contract is about it:

```rattle
use regex_automata::{is_match_chars, find_chars, Node};

// E[0-9]: a class is a flat list of ranges, first and last character of each
let mut e: Vec<u32> = Vec::new(); e.push(69); e.push(69);
let mut d: Vec<u32> = Vec::new(); d.push(48); d.push(57);
let pattern = Node::Cat(Box::new(Node::Class(e)), Box::new(Node::Class(d)));
let found = is_match_chars(&pattern, &line_chars);   // Option<bool>; None if the tree is too large
```

`Rattle.regex_automata.specs` has the definitions; `Rattle.regex_automata.types` has `Node` and its constructors
`Empty`, `Class`, `Look`, `Cat`, `Alt`, `Group` and `Repeat`.

| Word | Meaning |
|:--|:--|
| `Matches n text i j` | The characters from `i` to `j` of `text` match the tree `n` |
| `in_ranges rs c` | Whether character `c` is in the flat list of ranges `rs` |
| `holds kind text i` | Whether assertion `kind` holds at `i`: 0 `\A`, 1 `\z`, 2 and 3 `(?m)^` and `$`, 8 `\b`, 9 `\B`, … |
| `checked n` | `None` if the tree is too large to compile, else its size |
| `program n` | The program that `compile` gives |
| `first_match n text` | The leftmost-first match, `Some (start, end)`, by a search of `program n` in order of preference |

| After | The fact is |
|:--|:--|
| `is_match_chars(&p, t)` | `known.is_match_chars.ensures.exactly b eq : (b ≡ true) ↔ ((s e : ℕ) × (s ≤ length t) × Matches p t s e)`, and `.refused` |
| `find_chars(&p, t)` | `.found`: the span matches; `.first`: none starts earlier; `.none`: no span matches; `.ends`: the result is `first_match p t`; `.steps`: the bound |
| `groups_chars(&p, t, n)` | `.groups`: the slots are `first_groups (program p) t 0 n`, two for each group, `usize::MAX` if unset; `.refused` |

`Rattle.regex_automata.specs.Lemmas.Classes` turns matches of small trees into facts about characters: `in_range`,
`class_span`, and `pair_span` and `pair_back` for two classes in a row. `Lemmas.Graph` has `accept_sound` and
`accept_complete`, for code that runs `pike` on `compile`'s program directly. [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt)
shows the whole proof of a contract with `↔`.

To rule out `None` for a fixed tree, `checked` computes: `subst (λ n. checked n ≡ None) eq h` gives a contradiction by
`ap`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
