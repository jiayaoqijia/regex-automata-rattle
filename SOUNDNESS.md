# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**What a pattern matches is defined on its tree**, by rules: `Matches n text i j` in
[`regex_automata/specs/Lib.antt`](regex_automata/specs/Lib.antt) says that the characters from position `i` to `j` of
the text match the node `n`. A class matches one character in its ranges, an assertion such as `\b` an empty span where
it holds, a sequence spans that follow each other, a repetition `{n,m}` from n to m spans in a row. Which match is
preferred is defined on the graph, by `leftmost_first` in the same file: the first start with a way to the end, and the
end of the first way from it, the ways tried depth first in the order of preference.

**The compiler builds the crate's graph.** `compile` gives exactly `program n`, a definition by clauses that follows
regex-automata's Thompson compiler, or `None` exactly when the pattern would have more than 500,000 points.
`accept_sound` and `accept_complete` in [`regex_automata/specs/Lemmas/Graph.antt`](regex_automata/specs/Lemmas/Graph.antt)
show that a walk through the program from its start to its end reads `i..j` exactly if `Matches n text i j`.

**The PikeVM finds a match exactly if there is one, and the leftmost.** For `find_chars(pattern, text)`:

- a span that it gives matches the pattern, and lies in the text;
- no match starts earlier;
- if it finds none, no span of the text matches;
- the match is `first_match pattern text`, the leftmost-first one;
- it adds at most (length of the text + 1) × (size of the pattern + 3) threads, so its work is linear in the text.

`in_sorted`, the search by halves that the PikeVM uses for a class whose ranges are in order, is proved to give what
`in_ranges` gives, and `sorted_classes` to mark only such classes.

`is_match_chars` is true exactly if some span of the text matches. Both give `None` exactly if `compile` does. The
contracts are in [`regex_automata/src/lib.rt`](regex_automata/src/lib.rt).

**No function panics.** The crate's root says `#![never_panics]`, so every function of the library, the parser and
`Regex` included, is proved never to panic, whatever its input. It is not proved that every call ends.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does the parser read a pattern as regex-syntax does? | Only tested: the same result as the crate, or the same refusal, in every comparison |
| Are the groups of a match right? | `groups_chars`, `pike_groups` and `pike_groups_with` are proved to give the groups of the first way (`first_groups`). That `captures` turns them into the crate's byte offsets is tested |
| Are `find_iter` and `captures_iter` right? | In positions of characters they are proved to give `all_groups`, the rule written in the specification. That this rule is the crate's, and the byte offsets, are tested |
| Do `Regex::find` and `Regex::is_match` keep the promises of `find_chars`? | They run the proved `pike_with_filter`, which has `pike_with`'s contract, on the program that `compile` gave, with the classes that `sorted_classes` marked and the filter of `start_filter`, and turn positions of characters into byte offsets. That step is tested, not proved |
| Does every call end? | Not proved. The PikeVM's own work is bounded, as above |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved. That the prefilter skips only starts that no match has is proved; how much it skips is not |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that. The parser goes 250 groups deep at most |

## What the proofs rest on

- **The definition of matching**, `Matches` and `holds` in [`regex_automata/specs/Lib.antt`](regex_automata/specs/Lib.antt),
  and the table of `\w` in [`regex_automata/specs/Data.antt`](regex_automata/specs/Data.antt).
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
