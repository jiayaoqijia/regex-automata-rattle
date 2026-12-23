<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">regex-automata-rattle</h1>

<p align="center">
  <strong>Regular expressions with a PikeVM, proved to find what the pattern matches</strong>
  <br />
  The PikeVM of the Rust crate <a href="https://github.com/rust-lang/regex/tree/master/regex-automata"><code>regex-automata</code></a>, and the syntax of <a href="https://github.com/rust-lang/regex/tree/master/regex-syntax"><code>regex-syntax</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20regex%201.13.2-90%2C550%20cases-blue" alt="tested against regex 1.13.2: 90,550 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-lang/regex"><img src="https://img.shields.io/badge/port%20of-regex--automata-dea584?logo=rust&amp;logoColor=white" alt="port of: regex-automata" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** what a pattern matches, by rules on its syntax tree; that the compiler builds the crate's graph of it;
> that the PikeVM's match is a match, that none starts earlier, that it finds one whenever one exists, and that its end
> is the leftmost-first one, the end of the first way through the graph in the order of preference; that the groups
> are those of the same way; that it adds at most (length + 1) × (size + 3) threads; that searching a class by halves
> gives what a scan gives; that the prefilter skips no position where a match begins; that `find_iter` and
> `captures_iter` go through the matches that do not overlap, from left to right, as positions of characters; and that
> no function of the library panics.
> **Only tested:** the parser, which reads the syntax of regex-syntax with the flags `i`, `m`, `s`, `U`, `x`, `R` and
> `u`, classes with `&&`, `--` and `~~`, ASCII and Unicode classes, case folding, `\b` and its kinds, named groups and
> counted repetitions; the byte offsets of matches and groups; and that the bound on the steps of
> `find_iter` and `captures_iter` is never reached. They are compared with the crate in every case that it runs.
> **Missing:** byte patterns (`regex::bytes`), binary Unicode properties such as `\p{Alphabetic}`, script extensions,
> word and sentence breaks, sets of patterns, and the crate's faster engines. Where any position can begin a match it
> is 1.3 to 1.8 times as slow as the crate's own PikeVM, `\w` included; where the prefilter skips, 3 to 12 times as
> fast. It is far slower than `regex::Regex`. The [whole list](#what-is-missing) is below.

A regular expression decides which logs get flagged, which input a server lets through, and what a tool replaces in a
file. Rust's `regex` crate picks one of several engines for each search. The slowest of them, the PikeVM, works for
every pattern, takes time in proportion to the text, and is the one whose answer the others have to match. This is
that PikeVM, with a proof that a span it finds matches the pattern, that no match starts earlier, and that it misses
none. What "matches" means is defined by rules on the pattern's tree, without the PikeVM.

```rust
use regex_automata::Regex;

let re = Regex::new(r"(?P<key>\w+)=(?P<value>[^,]*)").unwrap();
let text = "user=ana,lang=gl,empty=";
for caps in re.captures_iter(text) {
    let k = caps.get(1).unwrap();
    let v = caps.get(2).unwrap();
    println!("{} -> {:?}", &text[k.start()..k.end()], &text[v.start()..v.end()]);
}
// user -> "ana", lang -> "gl", empty -> ""

assert!(re.is_match("a=1"));
assert!(re.find("no pairs").is_none());
```

| Claim | Basis |
|:--|:--|
| A span that the PikeVM gives matches the pattern by the rules on its tree, and no match starts earlier | **Proved**, for every tree and text |
| If it finds nothing, no span of the text matches | **Proved** |
| Its end is the leftmost-first one: that of the first way through the graph, in the order of preference | **Proved** |
| Its groups are those of that first way: where it last passed each group's start and end | **Proved** |
| It adds at most (length + 1) × (size + 3) threads | **Proved** |
| The starts that it skips by the first characters of a match have no match | **Proved** |
| `captures_iter` and `find_iter` follow the rule written in the specification for matches that do not overlap | **Proved**, in positions of characters |
| No function panics, the parser included | **Proved**, for every input |
| The parser reads a pattern as regex-syntax does, and the matches and groups are the crate's | **Tested**: the same in all 90,529 cases that both take, 0 different |
| It runs in 1.3 to 1.8 times the time of the crate's PikeVM where any position can begin a match, 3 to 12 times faster where the prefilter skips, and compiles a pattern 15 times as fast | **Measured**, on one machine |

**Related work.** [coilregex](https://github.com/iluebbe/coilregex/tree/c6cdef8e777c164b07524ace4cc43a5144d85040/coilregex)
is a proved regular expression engine in Rattle, for bytes, with leftmost-longest matches and a small syntax.
[rattle-libs](https://github.com/johnpyp/rattle-libs/tree/e5e4f1ad5a638eefd3b581063ae24d91573d05be/lib/regex) has a
full engine in Rattle, whose iterator's cursor is proved. This one follows the `regex` crate: its syntax, its
leftmost-first matches, and its graph.

## Features

- **The crate's syntax**: flags, classes with set operations, Unicode general categories and scripts, simple case
  folding, `\b`, `\b{start}`, `\<`, `\b{end-half}` and the rest, named groups, counted and lazy repetitions.
- **The crate's answers**: leftmost-first matches, the groups of each, and its rule for empty matches in iteration.
- **The crate's names**: `Regex::new`, `is_match`, `find`, `captures`, `find_iter`, `captures_iter`, `Match::start`.
- **A definition you can use in proofs**: `Matches` on the tree, and lemmas in
  [`regex_automata/specs/Lemmas`](regex_automata/specs/Lemmas), such as that a walk through the program reads exactly
  what `Matches` says.
- **Linear time**, proved as a bound on the PikeVM's threads.
- **No panics**: the crate is `#![never_panics]`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [rustup](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so the first lines build its compiler from source. That takes four to six hours, needs 32 GiB of memory, and
has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository beside it: check every proof, and run the example
git clone https://github.com/jiayaoqijia/regex-automata-rattle.git
cd regex-automata-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, from its own test files and at random, and replay them here
cargo run --release --manifest-path tests/oracle/Cargo.toml -- $PWD/tests/vectors/cases.txt
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about two minutes more. The oracle and the Rust benchmarks need Rust 1.85 or newer.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "regex_automata_rattle")
local_path_override(module_name = "regex_automata_rattle", path = "../regex-automata-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@regex_automata_rattle//regex_automata",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition in [`regex_automata/specs`](regex_automata/specs). This is its core, what a node of the tree matches from
position `i` to `j` of a text of characters:

```
Matches Empty text i j = i ≡ j
Matches (Class ranges) text i j = (j ≡ suc i) × (i < length text) × (in_ranges ranges (get_or text i 0) ≡ true)
Matches (Look kind) text i j = (j ≡ i) × (holds kind text i ≡ true)
Matches (Cat a b) text i j = (m : ℕ) × Matches a text i m × Matches b text m j
Matches (Alt a b) text i j = Matches a text i j ⊎ Matches b text i j
Matches (Group _ a) text i j = Matches a text i j
Matches (Repeat low high _ a) text i j =                -- k spans of a in a row, low ≤ k, and k ≤ high if any
    (k : ℕ) × (low ≤ k) × Within high low k × Times (Matches a text) k i j
```

`holds` gives the 18 assertions of regex-automata, `^`, `$`, `\b`, `\b{start-half}` and the others, with and without
Unicode and CRLF. `program n` is the crate's Thompson graph of the tree, written as clauses.

```mermaid
flowchart LR
    pat["pattern text"] --> parse["<b>parse</b><br/>tested"]
    parse --> tree["syntax tree"]
    tree --> compile["<b>compile</b><br/>proved: gives program n"]
    compile --> pike["<b>pike</b><br/>proved: a real match, none missed,<br/>the leftmost-first one"]
    tree -. "Matches, by rules" .-> spec["the definition"]
    pike -. "accept_sound, accept_complete" .-> spec
    compile --> groups["<b>pike_groups</b><br/>proved: the groups of the first way"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef tested fill:#fff3bf,stroke:#e67700,color:#1b1b1b
    class compile,pike,groups good
    class parse tested
```

### What is proved

**The compiler builds the crate's graph.** `compile(tree)` gives exactly `program tree`, or `None` exactly when it would
have more than 500,000 points.

**A walk through the graph reads what the tree matches.** A walk from the start of `program n` to its end reads the
characters from `i` to `j` exactly if `Matches n text i j`: `accept_sound` and `accept_complete` in
[`specs/Lemmas/Graph.antt`](regex_automata/specs/Lemmas/Graph.antt).

**The PikeVM finds the leftmost match.** `find_chars(tree, text)` gives `None` exactly when the tree is too large.
Otherwise:

```rattle
pub fn find_chars(pattern: &Node, text: &[u32]) -> Option<(Option<(usize, usize)>, usize)>
    ensures refused { (result ≡ None) ↔ (specs.checked pattern.now ≡ None) }
    ensures found {
        (t e steps : ℕ) → result ≡ Some (Some (t, e), steps)
          → (t ≤ e) × (e ≤ length text.now) × specs.Matches pattern.now text.now t e
    }
    ensures first {
        (t e steps : ℕ) → result ≡ Some (Some (t, e), steps) → (s e2 : ℕ) → s < t
          → specs.Matches pattern.now text.now s e2 → ⊥
    }
    ensures none {
        (steps : ℕ) → result ≡ Some (None, steps) → (s e : ℕ) → s ≤ length text.now
          → specs.Matches pattern.now text.now s e → ⊥
    }
    ensures steps {
        (f : Option (ℕ × ℕ)) (steps : ℕ) → result ≡ Some (f, steps)
          → steps ≤ (length text.now + 1) * (specs.size pattern.now + 3)
    }
```

`is_match_chars` is true exactly if some span matches. `Regex::find` and `Regex::is_match` run the same PikeVM, with the prefilter below, on the
program that `compile` gave, and turn positions of characters into byte offsets.

**The PikeVM picks the crate's end.** One more clause of `find_chars` says which match it gives:

```rattle
    ensures ends {
        (f : Option (ℕ × ℕ)) (steps : ℕ) → result ≡ Some (f, steps) → f ≡ specs.first_match pattern.now text.now
    }
```

`first_match` is a search written as clauses in [`specs/Lib.antt`](regex_automata/specs/Lib.antt), apart from the
PikeVM. It tries the starts from the left, and from each start it follows the ways of the graph depth first, in the
order of preference: at a choice the first branch, then the second. A way that comes back to a point without reading
is cut, as the PikeVM drops a thread that is already in its list. The answer is the first start that has a way to the
end, with the end of its first way. The proof keeps, through each step of `add` and of the scan, an equation between
what the PikeVM's lists give, read in order, and what this search still has to give.

**The groups are those of the first way.** `groups_chars(tree, text, slots)` runs `pike_groups`, a PikeVM whose
threads carry slots, two for each group. Its answer is that of `first_groups`, the same search by clauses as
`first_match`, in which a way also notes the position where it passes each `Save` point:

```rattle
pub fn groups_chars(pattern: &Node, text: &[u32], slots: usize) -> Option<Option<Vec<usize>>>
    ensures refused { (result ≡ None) ↔ (specs.checked pattern.now ≡ None) }
    ensures groups {
        (g : Option (List ℕ)) → result ≡ Some g → g ≡ specs.first_groups (specs.program pattern.now) text.now 0 slots
    }
```

A slot that the first way never set is `usize::MAX`. `add_groups` follows the ways from a point with one array of
slots: a `Save` notes the old value on the stack and sets the new one, and the old value is put back when the stack
comes to it, so each way sees exactly the slots that its own path set. The proof keeps, for each frame on the stack,
the slots that its way will see, and shows that whether a way ends does not depend on the slots: that is why marking a
point once a position stays right with groups. `Regex::captures` and `captures_iter` call `pike_groups` (through `pike_groups_with`, below), and with it
`find_iter`.

**A large class is searched by halves.** `sorted_classes` marks the classes whose ranges are in order and apart, and
is proved to mark only those. The PikeVM searches a marked class by halving (`in_sorted`), which is proved to give
what the scan from the start (`in_ranges`) gives for such a list. `Regex::new` marks the classes once. The parser
sorts and joins the ranges of every class it builds; a tree built by hand may have a class out of order, which is then
scanned.

**All the matches are those of a rule.** `all_groups` in the specification states how `captures_iter` goes on: the
first search starts at 0; after a match that ends at `e`, the next starts at `e`; an empty match at `e` right after
that match is skipped, and the search starts at `e + 1`. Each search is `first_groups`. `groups_iter` is proved to
give exactly that list, and `spans_iter` the first two slots of each, in positions of characters. `captures_iter` and
`find_iter` turn them into byte offsets. The rule counts its steps, two for each position and three more; a step
either moves on or skips one empty match, so no text uses them up, but that is tested, not proved.

**Starts that no match can have are skipped.** `start_filter` reads the program once: it finds the points that the
start reaches without reading (`start_points`), and if none of them is the end, it joins the classes of those that
read into one list of ranges, at most four. Each match must begin with a character of that list. Its contract says so
in terms of the program (`specs.FilterOk`): every point reached from the start before a read is in a closed set, none
is the end, and each one that reads wants a character of the list. While the PikeVM has no threads and has found
nothing, `jump` moves its position to the next character of the list, eight characters at a time where it can (with
the safe `Simd::from_slice`, as [memchr-rattle](https://github.com/jiayaoqijia/memchr-rattle) loads its bytes) and one
at a time at the end. `jump` is proved to skip only characters outside the list, and two lemmas carry that to the
answers: from such a position no way of `first_match`'s search ends (`starts_skip`), and no walk of the graph ends a
match or passes the next position (`walk_miss`). So both PikeVMs keep every contract they had, and `Regex` builds the
filter once, in `new`.

**Nothing panics.** The library's root says `#![never_panics]`, so this is proved of every function, also of the parser
and of `Regex`. That every call ends is not proved.

**Every program built here has no undefined behaviour**, whatever its input: [SOUNDNESS.md](SOUNDNESS.md) says what
that covers.

### What is only tested

| Part | How |
|:--|:--|
| The parser, and the refusals | Its tree gives the crate's answers on every case, and it refuses what the crate refuses |
| Byte offsets, and that the rule for an empty match right after another is the crate's | `captures_iter` agrees with the crate's on every group of every match |
| That `Regex` passes a pattern's program and number of slots to the proved functions | The same comparison |

### What the proofs rest on

The definition in `specs`, the contracts, AnTT, Rattle's front end and standard library, and the build.
[SOUNDNESS.md](SOUNDNESS.md) lists them, with what is known to be weak.

## What it took

Lines, with comments:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 896 proved, 1,650 tested only | 1,565 | 5,917 |

Most of the proofs are about the graph: that the compiler's points fit together, that a walk through a repetition is a
repetition of walks, and that the PikeVM's list of threads, with the points it marks as seen, keeps every walk that may
still match. About a third are about order: that the lists, read in order, give the first way of the search by
preference, for which `add` keeps a ghost note of the points each way on its stack may still pass, and `add_groups`
also of the slots that each way will see. Before any proof, a backtracking model of the definition in Rust was
compared with the crate's PikeVM in
23.9 million searches, to settle how the graph cuts empty loops.

## Design

**Three layers.** The parser turns text into a tree, `compile` turns the tree into a program, and `pike` runs the
program. Only the parser is untrusted: the proofs start at the tree.

**The tree is small.** Seven kinds of nodes: the empty pattern, a class of character ranges, one of 18 assertions,
two nodes in a row, a choice of two, a group, and a repetition from `low` to `high`, greedy or lazy. The parser lowers
literals, `.`, flags, case folding, set operations and Unicode names into classes.

**The program is the crate's graph.** A repetition `{n,m}` is n copies, then m − n nested choices that may each skip
the rest; `*` is `(x+)?` when x may match the empty text; the first copy of `+` may be empty. A walk that comes back
to a point without reading is cut, as the PikeVM drops a thread that is already in its list. This is why the
definition is stated through the graph and not only by rules on the tree: the rules give the language, the graph
gives which path comes first.

**The PikeVM keeps a list of threads for one position, in order of preference.** A thread is a point that reads a
character, or the end. `add` follows every way from a point without reading, depth first with an explicit stack, and
marks each point that it adds, so each point enters a list once a position. That is the bound on its work. When a
thread reaches the end, the threads after it are dropped, and no new ones start.

**Text is characters.** Patterns for text can only match whole characters, so the PikeVM steps over a `&[u32]` of
them, and `Regex` turns positions into byte offsets.

## API

| Item | What it does | Basis |
|:--|:--|:--|
| `find_chars(&Node, &[u32])` | The leftmost match, and the threads that it took | Proved |
| `is_match_chars(&Node, &[u32])` | Whether some span matches | Proved |
| `compile(&Node)` | The program of a tree | Proved |
| `pike(&[Inst], &[u32])` | The PikeVM on a program | Proved |
| `pike_with(&[Inst], &[bool], &[u32])` | The same, with the classes to search by halves given | Proved |
| `groups_chars(&Node, &[u32], usize)` | The groups of the leftmost-first match | Proved |
| `pike_groups(&[Inst], &[bool], &[u32], usize, usize)` | The PikeVM with groups, from a start | Proved |
| `sorted_classes(&[Inst])` | Which classes have their ranges in order, for `pike_with` | Proved |
| `groups_iter(&[Inst], &[bool], &Option<Vec<u32>>, &[u32], usize)` | The matches that do not overlap, with their groups (`all_groups`) | Proved |
| `spans_iter(…)`, the same arguments | Their spans | Proved |
| `start_filter(&[Inst])` | The characters that every match begins with, if there are few | Proved |
| `pike_with_filter(&[Inst], &[bool], &Option<Vec<u32>>, &[u32])` | `pike_with`, skipping the starts that the filter rules out | Proved |
| `pike_groups_with(&[Inst], &[bool], &Option<Vec<u32>>, &[u32], usize, usize)` | `pike_groups`, the same way | Proved |
| `Regex::new(&str)` | Parses and compiles a pattern | Never panics; the rest tested |
| `Regex::is_match`, `Regex::find` | As above, on `&str`, with byte offsets | Run `pike_with_filter`; the offsets tested |
| `Regex::captures` | The first match with its groups | Runs `pike_groups_with`; the offsets tested |
| `Regex::captures_iter`, `find_iter` | All the matches that do not overlap, with and without groups | Run `groups_iter` and `spans_iter`; the offsets tested |
| `Regex::captures_len`, `group_index` | The number of groups, and the number of a name | Tested |
| `parse::parse(&[u32])` | The tree of a pattern, and the names of its groups | Never panics; the rest tested |

### What is missing

- **Byte patterns** (`regex::bytes::Regex`) and `(?-u)` classes that can match invalid UTF-8, which the crate also
  refuses for text.
- **Unicode properties** other than general categories and scripts: binary ones such as `\p{Alphabetic}` and
  `\p{Emoji}`, script extensions, ages, and grapheme, word and sentence breaks. Such a pattern is refused.
- **Sets of patterns**, anchored searches, searches within bounds, other match kinds, and the crate's size limits,
  which differ: here a program may have up to 500,000 points.
- **The faster engines**: prefilters on literals (only the first characters are filtered here), the one-pass DFA,
  the lazy DFA and the backtracker. There is room for
  them in front of the PikeVM, which stays the reference.
- **Octal escapes, `\Q…\E`, look-around and backreferences**, as in the crate, are refused.

## Use it with an AI model

[`skills/regex-automata-rattle`](skills/regex-automata-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/regex-automata-rattle
/plugin install regex-automata-rattle@regex-automata-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/regex-automata-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Find error codes like `E7` in log lines, and prove that a line is flagged exactly if it has one.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`regex_automata/src`](regex_automata/src) | The code, with its contracts: `lib.rt` proved, `parse.rt` and `search.rt` tested |
| [`regex_automata/specs`](regex_automata/specs) | The definition, and [lemmas](regex_automata/specs/Lemmas) for callers |
| [`regex_automata/proofs`](regex_automata/proofs) | The proofs |
| [`example`](example) | A program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the crate, and the experiment that settled the definition |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |
| [`tools`](tools) | The script that writes the Unicode tables |

## Tests

`tests/oracle` reads the crate's own test files, the `testdata` folder of `regex` 1.13.2, and keeps the 550 tests that
a pattern for text runs from the start without bounds. It leaves out 657: byte patterns, anchored searches, bounds,
other match kinds, and sets. It adds 30,000 random patterns with three random texts each, over flags, classes, Unicode
names, assertions, groups and every kind of repetition, and texts with letters in both cases, `é`, `ß`, `Ω`, digits,
spaces and line ends.

For each case it writes one line: whether the pattern matches, the first match, and every match of `captures_iter`
with every group, or that the crate refused the pattern. The same file,
[`tests/vector_test/src/cases.rs`](tests/vector_test/src/cases.rs), compiles against the crate and against this
library, so both write their lines the same way.

| Cases | The same | Refused here, but taken by the crate | Different |
|--:|--:|--:|--:|
| 90,550 | 90,529 | 21 | 0 |

The 21 use binary Unicode properties or the breaks of words, sentences and graphemes, which are
[missing](#what-is-missing).

Eleven bugs were planted, one at a time, and the build refused each with an open goal of a contract or a proof that
fails at a value: a choice compiled the wrong way round, a size limit one too low, an empty pattern counted as one
point, `\b` swapped with `\B`, two threads counted for one, a thread that starts one position late, a match one
character too long, a result for a tree that can't be compiled, an `is_match_chars` that says the opposite, one that
always gives `None`, and in the example a class of digits without `9`.

For the groups, fifteen more were planted, and the build refused all fifteen; eleven of them with an open goal or a
proof that fails at a value: slots read from the wrong thread, in either function that reads them, a buffer of slots
not emptied first, an unset slot written as 0, every other slot copied, a choice followed the wrong way round, a group
that starts one position late, a point marked for the wrong position, a match given the first thread's groups, a
search that starts at 0 and not where it was asked, and a `groups_chars` that always says that nothing matches.

## Benchmarks

The time to search 64 KiB of words, numbers and a few addresses for all matches, in milliseconds; the lower the better.
Rust is compiled by rustc 1.97 with LTO, and Rattle always assumes a processor with AVX2, so the last column lets rustc
assume it too.

Against the crate's PikeVM, the engine that this one follows, `regex_automata::nfa::thompson::pikevm`:

| Search | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `[a-z]+ing` | 5.08 | 3.97 | 3.89 |
| `\b\w+\b` | 12.17 | 6.84 | 7.34 |
| `[0-9]+` | 0.369 | 2.37 | 2.38 |
| `(\w+)@(\w+)\.com`, with groups | 6.97 | 4.52 | 4.99 |
| `(?i)fox\|dog` | 1.33 | 3.97 | 4.28 |
| `Sherlock\|Holmes`, no match | 0.184 | 2.21 | 2.30 |
| compile a pattern with `\d{4}`, `\p{Greek}` and `\w` | 0.040 | 0.613 | 0.614 |

Against `regex::Regex`, which picks a faster engine where it can:

| Search | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `[a-z]+ing` | 5.08 | 0.371 | 0.404 |
| `\b\w+\b` | 12.17 | 4.61 | 4.57 |
| `[0-9]+` | 0.369 | 0.056 | 0.057 |
| `(\w+)@(\w+)\.com`, with groups | 6.97 | 0.031 | 0.030 |
| `(?i)fox\|dog` | 1.33 | 0.103 | 0.103 |
| `Sherlock\|Holmes`, no match | 0.184 | 0.012 | 0.011 |
| compile the same pattern | 0.040 | 1.140 | 1.136 |

Measured on an Intel Xeon at 2.2 GHz, on a busy machine, with the programs taking turns in 15 rounds. Each number is
the least of the 15. A class is a list of ranges, and `\w` has 796 of them; when its ranges are in order, as the
parser makes every class, the PikeVM searches it by halves, in about ten steps. The crate compiles a class into a small
automaton over bytes instead, which is why compiling is faster here.

The last three searches are fast because of the prefilter, proved in [Formal verification](#formal-verification): no match can start at a character that no
first step takes, so the search jumps over those, 8 characters at a time. In the first three rows every letter or
every word character can start a match, and the filter is off or skips little. Without the 8-character scan, with
the same filter tested one character at a time, the rows took 5.10, 11.89, 0.655, 6.86, 1.68 and 0.546 ms: the scan
makes `[0-9]+` 1.8 times, `(?i)fox|dog` 1.3 times and `Sherlock|Holmes` 3 times as fast.

`cargo run --release --manifest-path bench/rust/Cargo.toml --bin meta` (or `--bin pikevm`) and `bazel run //bench`
time the same source, [`bench/src/times.rs`](bench/src/times.rs).

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `regex` there.

### Is the parser proved?

No. It is tested: it gives the crate's answers or the crate's refusal in every comparison. The proofs start at the
tree, so a program that builds its tree itself, as [`example`](example) does, needs no trust in the parser.

### Is the match the same as the crate's?

In every test, yes, groups included. The proofs say that it is a match, that it starts as far left as any match, that
a pattern that matches somewhere is found, that its end is the leftmost-first one, and that its groups are those of
the same way.

### Can a pattern make it slow?

Not more than in proportion to the text: the PikeVM adds at most (length + 1) × (size + 3) threads, and that is proved.
A large class such as `\w` makes each step a little slower, since its ranges are searched by halves.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //regex_automata:regex_automata.dev` is faster than a build and
lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/regex-automata-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

regex-automata-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The graph, the PikeVM and the syntax follow [`regex-automata`](https://github.com/rust-lang/regex/tree/master/regex-automata)
and [`regex-syntax`](https://github.com/rust-lang/regex/tree/master/regex-syntax) by Andrew Gallant and the Rust Project
Developers, which are under the MIT or the Apache 2.0 license ([licenses](licenses)). The Unicode tables are Unicode
16.0.0 data, under the [Unicode license](licenses/unicode/LICENSE-UNICODE). Neither has a part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
