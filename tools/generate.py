#!/usr/bin/env python3
# Copyright 2026 The regex-automata-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
"""Writes the tables of the definition and of the code from the Unicode tables of regex-automata.

Usage: generate.py CRATE ROOT SYNTAX, where CRATE is the folder of regex-automata 0.4.19, ROOT this repository and
SYNTAX the folder of regex-syntax 0.8.12, whose tables give the parser's classes.
"""
import re
import sys

CRATE, ROOT, SYNTAX = sys.argv[1], sys.argv[2], sys.argv[3]

HEADER = "Copyright 2026 The regex-automata-rattle Authors\nSPDX-License-Identifier: GPL-3.0-only"

def char(lit):
    lit = lit[1:-1]
    m = re.fullmatch(r"\\u\{([0-9a-fA-F]+)\}", lit)
    if m:
        return int(m.group(1), 16)
    esc = {"\\'": "'", '\\\\': '\\', '\\n': '\n', '\\t': '\t', '\\r': '\r', '\\0': '\0', '\\"': '"'}
    if lit in esc:
        return ord(esc[lit])
    assert len(lit) == 1, lit
    return ord(lit)

def ranges(path, name):
    text = open(path, encoding="utf-8").read()
    body = text[text.index(f"pub const {name}:"):]
    body = body[body.index("&[") + 2: body.index("];")]
    out = []
    for a, b in re.findall(r"\(('(?:\\u\{[0-9a-fA-F]+\}|\\.|[^'\\])'), ('(?:\\u\{[0-9a-fA-F]+\}|\\.|[^'\\])')\)", body):
        out.append((char(a), char(b)))
    return out

CH = r"('(?:\\u\{[0-9a-fA-F]+\}|\\.|[^'\\])')"
T = f"{SYNTAX}/src/unicode_tables"

def by_name(path):
    text = open(path, encoding="utf-8").read()
    body = text[text.index("BY_NAME"):]
    body = body[: body.index("];")]
    return dict(re.findall(r'\("([^"]+)", ([A-Z0-9_]+)\)', body))

def values(prop):
    text = open(f"{T}/property_values.rs", encoding="utf-8").read()
    body = text[text.index(f'"{prop}",'):]
    body = body[: body.index("]")]
    return re.findall(r'\("([^"]+)", "([^"]+)"\)', body)

def complement(rs):
    out, at = [], 0
    for a, b in sorted(rs):
        if a > at:
            out.append((at, a - 1))
        at = max(at, b + 1)
    if at <= 0x10FFFF:
        out.append((at, 0x10FFFF))
    return out

def write_parser_tables(f):
    classes, ids = [], {}
    def add(key, rs):
        ids[key] = len(classes)
        classes.append(rs)
    gc = by_name(f"{T}/general_category.rs")
    for name, const in sorted(gc.items()):
        add(("gc", name), ranges(f"{T}/general_category.rs", const))
    add(("gc", "Any"), [(0, 0x10FFFF)])
    add(("gc", "ASCII"), [(0, 0x7F)])
    add(("gc", "Assigned"), complement(classes[ids[("gc", "Unassigned")]]))
    sc = by_name(f"{T}/script.rs")
    for name, const in sorted(sc.items()):
        add(("sc", name), ranges(f"{T}/script.rs", const))
    digit = ranges(f"{T}/perl_decimal.rs", "DECIMAL_NUMBER")
    space = ranges(f"{T}/perl_space.rs", "WHITE_SPACE")
    add(("perl", "digit"), digit)
    add(("perl", "space"), space)
    assert classes[ids[("gc", "Decimal_Number")]] == digit
    aliases = []
    # A category without characters, such as Surrogate, is refused, as regex-syntax refuses it.
    for norm, canon in values("General_Category"):
        if ("gc", canon) in ids:
            aliases.append((norm, 0, ids[("gc", canon)]))
    for norm, canon in (("any", "Any"), ("assigned", "Assigned"), ("ascii", "ASCII")):
        aliases.append((norm, 0, ids[("gc", canon)]))
    for norm, canon in values("Script"):
        if ("sc", canon) in ids:
            aliases.append((norm, 1, ids[("sc", canon)]))
    text = open(f"{T}/property_names.rs", encoding="utf-8").read()
    props = re.findall(r'\("([a-z0-9]+)", "([A-Za-z_0-9]+)"\)', text)
    for norm, canon in props:
        kind = {"General_Category": 2, "Script": 3}.get(canon, 4)
        aliases.append((norm, kind, 0))
    names, rows = [], []
    for norm, kind, cid in aliases:
        rows += [len(names), len(norm), kind * 0x10000 + cid]
        names += [ord(c) for c in norm]
    flat, spans = [], []
    for rs in classes:
        spans += [len(flat) // 2, len(rs)]
        flat += [x for r in rs for x in r]
    text = open(f"{T}/case_folding_simple.rs", encoding="utf-8").read()
    keys, starts, vals = [], [], []
    for k, vs in re.findall(r"\(" + CH + r", &\[([^\]]*)\]\)", text):
        keys.append(char(k))
        starts.append(len(vals))
        vals += [char(v) for v in re.findall(CH, vs)]
    starts.append(len(vals))
    assert keys == sorted(keys) and len(keys) > 2000
    def table(name, doc, ty, xs):
        f.write(f"\n/// {doc}\n")
        f.write(f"pub static {name}: [{ty}; {len(xs)}] = [\n")
        for i in range(0, len(xs), 12):
            f.write("    " + ", ".join(f"0x{x:X}" for x in xs[i:i + 12]) + ",\n")
        f.write("];\n")
    table("CLASS_RANGES", f"The ranges of the {len(classes)} named classes, first and last, one class after the other.", "u32", flat)
    table("CLASSES", "For each named class: where its ranges start in `CLASS_RANGES`, in ranges, and how many there are.", "u32", spans)
    table("NAMES", "The names of classes and properties, as regex-syntax normalizes them, one after the other.", "u8", names)
    table("ALIASES", "For each name: where it starts in `NAMES`, its length, and its kind times 0x10000 plus its class: kind 0 is a general category, 1 a script, 2 and 3 the properties of these, 4 another property.", "u32", rows)
    table("FOLD_KEYS", "The characters that simple case folding maps to others, in order.", "u32", keys)
    table("FOLD_STARTS", "Where the characters of each key start in `FOLD_VALUES`, and at the end where they stop.", "u32", starts)
    table("FOLD_VALUES", "The characters of each key's case folding class, other than the key.", "u32", vals)
    f.write(f"\n/// The class of `\\d`.\npub const DIGIT: usize = {ids[('perl', 'digit')]};\n")
    f.write(f"\n/// The class of `\\s`.\npub const SPACE: usize = {ids[('perl', 'space')]};\n")

word = ranges(f"{CRATE}/src/util/unicode_data/perl_word.rs", "PERL_WORD")
assert len(word) > 700 and word[0] == (0x30, 0x39)
flat = [x for r in word for x in r]

def antt_list(xs, per=12):
    lines = []
    for i in range(0, len(xs), per):
        lines.append("    " + ", ".join(f"0x{x:X}" for x in xs[i:i + per]))
    return "[\n" + ",\n".join(lines) + "\n  ]"

with open(f"{ROOT}/regex_automata/specs/Data.antt", "w", encoding="utf-8") as f:
    f.write("-- " + HEADER.replace("\n", "\n-- ") + "\n\n")
    f.write("-- The tables of the definition, written by tools/generate.py from the Unicode tables of regex-automata 0.4.19.\n\n")
    f.write("from Prim.Native.Nat use ℕ\nfrom std.List use List, [], ◌∷◌\n\n")
    f.write(f"-- The characters of `\\w`, as pairs of the first and the last of each of {len(word)} ranges.\n")
    f.write("abbrev pub word_ranges : List ℕ\n")
    f.write("word_ranges = " + antt_list(flat) + "\n")

with open(f"{ROOT}/regex_automata/src/tables.rt", "w", encoding="utf-8") as f:
    f.write("// " + HEADER.replace("\n", "\n// ") + "\n\n")
    f.write("//! The tables of the code, written by tools/generate.py from the Unicode tables of regex-automata 0.4.19.\n\n")
    f.write(f"/// The characters of `\\w`: the first and the last of each of {len(word)} ranges.\n")
    f.write(f"pub static WORD: [u32; {len(flat)}] = [\n")
    for i in range(0, len(flat), 12):
        f.write("    " + ", ".join(f"0x{x:X}" for x in flat[i:i + 12]) + ",\n")
    f.write("];\n")
    write_parser_tables(f)
print(len(word), "ranges of \\w")
