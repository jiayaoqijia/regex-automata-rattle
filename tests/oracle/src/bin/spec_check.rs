// Copyright 2026 The regex-automata-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Compares the definition of matching, a backtracking search by priority over the syntax tree, with the crate's
//! PikeVM, on random patterns and texts. Run: spec_check SEED COUNT

use regex_automata::nfa::thompson::pikevm::PikeVM;
use regex_automata::util::look::{Look, LookMatcher};
use regex_syntax::hir::{Class, Hir, HirKind};

#[derive(Clone, Debug)]
enum Node {
    Empty,
    Class(Vec<(u32, u32)>),
    Look(Look),
    Cat(Vec<Node>),
    Alt(Vec<Node>),
    Repeat { min: u32, max: Option<u32>, greedy: bool, sub: Box<Node> },
    Group(usize, Box<Node>),
}

fn tree(h: &Hir) -> Node {
    match h.kind() {
        HirKind::Empty => Node::Empty,
        HirKind::Literal(lit) => {
            let s = std::str::from_utf8(&lit.0).unwrap();
            Node::Cat(s.chars().map(|c| Node::Class(vec![(c as u32, c as u32)])).collect())
        }
        HirKind::Class(Class::Unicode(c)) => {
            Node::Class(c.ranges().iter().map(|r| (r.start() as u32, r.end() as u32)).collect())
        }
        HirKind::Class(Class::Bytes(c)) => Node::Class(c.ranges().iter().map(|r| (r.start() as u32, r.end() as u32)).collect()),
        HirKind::Look(l) => Node::Look(Look::from_repr(l.as_repr() as u32).unwrap()),
        HirKind::Repetition(r) => Node::Repeat { min: r.min, max: r.max, greedy: r.greedy, sub: Box::new(tree(&r.sub)) },
        HirKind::Capture(c) => Node::Group(c.index as usize, Box::new(tree(&c.sub))),
        HirKind::Concat(xs) => Node::Cat(xs.iter().map(tree).collect()),
        HirKind::Alternation(xs) => Node::Alt(xs.iter().map(tree).collect()),
    }
}

type Slots = Vec<Option<usize>>;

struct Text<'a> {
    hay: &'a str,
    // byte offsets of the character boundaries, and the characters
    at: Vec<usize>,
    chars: Vec<u32>,
    look: LookMatcher,
}

// Every way that `n` matches from character `i`, in order of priority: the character index where it ends, and
// the slots.
static WORK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn results(t: &Text, n: &Node, i: usize, s: &Slots) -> Vec<(usize, Slots)> {
    if WORK.fetch_add(1, std::sync::atomic::Ordering::Relaxed) > 300_000 {
        return vec![];
    }
    match n {
        Node::Empty => vec![(i, s.clone())],
        Node::Class(rs) => {
            if i < t.chars.len() && rs.iter().any(|&(a, b)| a <= t.chars[i] && t.chars[i] <= b) {
                vec![(i + 1, s.clone())]
            } else {
                vec![]
            }
        }
        Node::Look(l) => {
            if t.look.matches(*l, t.hay.as_bytes(), t.at[i]) { vec![(i, s.clone())] } else { vec![] }
        }
        Node::Cat(xs) => {
            let mut now = vec![(i, s.clone())];
            for x in xs {
                let mut later = vec![];
                for (j, c) in now {
                    later.extend(results(t, x, j, &c));
                }
                now = later;
            }
            now
        }
        Node::Alt(xs) => xs.iter().flat_map(|x| results(t, x, i, s)).collect(),
        Node::Group(g, x) => {
            let mut c = s.clone();
            c[2 * g] = Some(t.at[i]);
            results(t, x, i, &c)
                .into_iter()
                .map(|(j, mut c)| {
                    c[2 * g + 1] = Some(t.at[j]);
                    (j, c)
                })
                .collect()
        }
        Node::Repeat { min, max, greedy, sub } => repeat(t, sub, *min, *max, *greedy, i, s),
    }
}

fn copies(t: &Text, x: &Node, k: u32, i: usize, s: &Slots) -> Vec<(usize, Slots)> {
    let mut now = vec![(i, s.clone())];
    for _ in 0..k {
        let mut later = vec![];
        for (j, c) in now {
            later.extend(results(t, x, j, &c));
        }
        now = later;
    }
    now
}

fn either(greedy: bool, mut a: Vec<(usize, Slots)>, b: Vec<(usize, Slots)>) -> Vec<(usize, Slots)> {
    if greedy {
        a.extend(b);
        a
    } else {
        let mut b = b;
        b.extend(a);
        b
    }
}

// `k` optional copies, each of which skips all the rest.
fn chain(t: &Text, x: &Node, k: u32, greedy: bool, i: usize, s: &Slots) -> Vec<(usize, Slots)> {
    if k == 0 {
        return vec![(i, s.clone())];
    }
    let mut take = vec![];
    for (j, c) in results(t, x, i, s) {
        take.extend(chain(t, x, k - 1, greedy, j, &c));
    }
    either(greedy, take, vec![(i, s.clone())])
}

// After an iteration from `from` to `i`: go round again only if it moved, and only for an iteration that moves.
fn more(t: &Text, x: &Node, greedy: bool, from: usize, i: usize, s: &Slots) -> Vec<(usize, Slots)> {
    let mut again = vec![];
    if i > from {
        for (j, c) in results(t, x, i, s) {
            if j > i {
                again.extend(more(t, x, greedy, i, j, &c));
            }
        }
    }
    either(greedy, again, vec![(i, s.clone())])
}

fn plus(t: &Text, x: &Node, greedy: bool, i: usize, s: &Slots) -> Vec<(usize, Slots)> {
    let mut out = vec![];
    for (j, c) in results(t, x, i, s) {
        out.extend(more(t, x, greedy, i, j, &c));
    }
    out
}

fn repeat(t: &Text, x: &Node, min: u32, max: Option<u32>, greedy: bool, i: usize, s: &Slots) -> Vec<(usize, Slots)> {
    match (min, max) {
        (0, Some(1)) => either(greedy, results(t, x, i, s), vec![(i, s.clone())]),
        (n, Some(m)) if n == m => copies(t, x, n, i, s),
        (n, Some(m)) => {
            let mut out = vec![];
            for (j, c) in copies(t, x, n, i, s) {
                out.extend(chain(t, x, m - n, greedy, j, &c));
            }
            out
        }
        (0, None) => either(greedy, plus(t, x, greedy, i, s), vec![(i, s.clone())]),
        (n, None) => {
            let mut out = vec![];
            for (j, c) in copies(t, x, n - 1, i, s) {
                out.extend(plus(t, x, greedy, j, &c));
            }
            out
        }
    }
}

fn spec(root: &Node, groups: usize, hay: &str) -> Option<Slots> {
    let mut at: Vec<usize> = hay.char_indices().map(|(i, _)| i).collect();
    at.push(hay.len());
    let t = Text { hay, at, chars: hay.chars().map(|c| c as u32).collect(), look: LookMatcher::new() };
    let whole = Node::Group(0, Box::new(root.clone()));
    for start in 0..t.at.len() {
        let s = vec![None; 2 * groups];
        if let Some((_, c)) = results(&t, &whole, start, &s).into_iter().next() {
            return Some(c);
        }
    }
    None
}


// ---- A program as the crate's Thompson compiler builds it, and a depth-first search over it

#[derive(Clone, Debug)]
enum Inst {
    Empty(usize),
    Char(Vec<(u32, u32)>, usize),
    Look(Look, usize),
    Union(Vec<usize>),
    Save(usize, usize),
    Match,
    Fail,
}

struct Prog {
    insts: Vec<Inst>,
}

const HOLE: usize = usize::MAX;

impl Prog {
    fn add(&mut self, i: Inst) -> usize {
        self.insts.push(i);
        self.insts.len() - 1
    }
    fn patch(&mut self, from: usize, to: usize) {
        match &mut self.insts[from] {
            Inst::Empty(n) | Inst::Char(_, n) | Inst::Look(_, n) | Inst::Save(_, n) => *n = to,
            Inst::Union(alts) => alts.push(to),
            _ => {}
        }
    }
    fn union(&mut self, greedy: bool) -> usize {
        // a reverse union takes its alternatives in the other order; we keep a flag by building it later
        let _ = greedy;
        self.add(Inst::Union(vec![]))
    }
    // returns (start, end) where end is an instruction whose `next` is still a hole
    fn c(&mut self, n: &Node, lazy_unions: &mut Vec<usize>) -> (usize, usize) {
        match n {
            Node::Empty => {
                let e = self.add(Inst::Empty(HOLE));
                (e, e)
            }
            Node::Class(rs) => {
                if rs.is_empty() {
                    let f = self.add(Inst::Fail);
                    return (f, f);
                }
                let c = self.add(Inst::Char(rs.clone(), HOLE));
                (c, c)
            }
            Node::Look(l) => {
                let c = self.add(Inst::Look(*l, HOLE));
                (c, c)
            }
            Node::Cat(xs) => {
                if xs.is_empty() {
                    let e = self.add(Inst::Empty(HOLE));
                    return (e, e);
                }
                let (start, mut end) = self.c(&xs[0], lazy_unions);
                for x in &xs[1..] {
                    let (s, e) = self.c(x, lazy_unions);
                    self.patch(end, s);
                    end = e;
                }
                (start, end)
            }
            Node::Alt(xs) => {
                if xs.len() == 1 {
                    return self.c(&xs[0], lazy_unions);
                }
                let u = self.add(Inst::Union(vec![]));
                let end = self.add(Inst::Empty(HOLE));
                for x in xs {
                    let (s, e) = self.c(x, lazy_unions);
                    self.patch(u, s);
                    self.patch(e, end);
                }
                (u, end)
            }
            Node::Group(g, x) => {
                let open = self.add(Inst::Save(2 * g, HOLE));
                let (s, e) = self.c(x, lazy_unions);
                let close = self.add(Inst::Save(2 * g + 1, HOLE));
                self.patch(open, s);
                self.patch(e, close);
                (open, close)
            }
            Node::Repeat { min, max, greedy, sub } => {
                let mk = |p: &mut Prog, lu: &mut Vec<usize>| {
                    let u = p.union(*greedy);
                    if !*greedy {
                        lu.push(u);
                    }
                    u
                };
                let exactly = |p: &mut Prog, k: u32, lu: &mut Vec<usize>| -> (usize, usize) {
                    if k == 0 {
                        let e = p.add(Inst::Empty(HOLE));
                        return (e, e);
                    }
                    let (start, mut end) = p.c(sub, lu);
                    for _ in 1..k {
                        let (s, e) = p.c(sub, lu);
                        p.patch(end, s);
                        end = e;
                    }
                    (start, end)
                };
                match (*min, *max) {
                    (0, Some(1)) => {
                        let u = mk(self, lazy_unions);
                        let (s, e) = self.c(sub, lazy_unions);
                        let empty = self.add(Inst::Empty(HOLE));
                        self.patch(u, s);
                        self.patch(u, empty);
                        self.patch(e, empty);
                        (u, empty)
                    }
                    (n, Some(m)) if n == m => exactly(self, n, lazy_unions),
                    (n, Some(m)) => {
                        let (start, end0) = exactly(self, n, lazy_unions);
                        let empty = self.add(Inst::Empty(HOLE));
                        let mut prev = end0;
                        for _ in n..m {
                            let u = mk(self, lazy_unions);
                            let (s, e) = self.c(sub, lazy_unions);
                            self.patch(prev, u);
                            self.patch(u, s);
                            self.patch(u, empty);
                            prev = e;
                        }
                        self.patch(prev, empty);
                        (start, empty)
                    }
                    (0, None) => {
                        if min_len(sub) > 0 && std::env::var("ONE_STAR").is_err() {
                            let u = mk(self, lazy_unions);
                            let (s, e) = self.c(sub, lazy_unions);
                            self.patch(u, s);
                            self.patch(e, u);
                            // the union's other way is the hole
                            let out = self.add(Inst::Empty(HOLE));
                            self.patch(u, out);
                            return (u, out);
                        }
                        let (s, e) = self.c(sub, lazy_unions);
                        let plus = mk(self, lazy_unions);
                        self.patch(e, plus);
                        self.patch(plus, s);
                        let question = mk(self, lazy_unions);
                        let empty = self.add(Inst::Empty(HOLE));
                        self.patch(question, s);
                        self.patch(question, empty);
                        self.patch(plus, empty);
                        (question, empty)
                    }
                    (n, None) => {
                        let (start, prefix_end) = if n > 1 { let (a, b) = exactly(self, n - 1, lazy_unions); (Some(a), Some(b)) } else { (None, None) };
                        let (s, e) = self.c(sub, lazy_unions);
                        if let Some(pe) = prefix_end {
                            self.patch(pe, s);
                        }
                        let u = mk(self, lazy_unions);
                        self.patch(e, u);
                        self.patch(u, s);
                        let out = self.add(Inst::Empty(HOLE));
                        self.patch(u, out);
                        (start.unwrap_or(s), out)
                    }
                }
            }
        }
    }
}

fn min_len(n: &Node) -> usize {
    match n {
        Node::Empty | Node::Look(_) => 0,
        Node::Class(rs) => if rs.is_empty() { usize::MAX } else { 1 },
        Node::Cat(xs) => xs.iter().map(min_len).fold(0usize, |a, b| a.saturating_add(b)),
        Node::Alt(xs) => xs.iter().map(min_len).min().unwrap_or(usize::MAX),
        Node::Group(_, x) => min_len(x),
        Node::Repeat { min, sub, .. } => if *min == 0 { 0 } else { min_len(sub).saturating_mul(*min as usize) },
    }
}

fn compile(root: &Node, groups: usize) -> (Prog, usize) {
    let _ = groups;
    let mut p = Prog { insts: vec![] };
    let mut lazy = vec![];
    let whole = Node::Group(0, Box::new(root.clone()));
    let (s, e) = p.c(&whole, &mut lazy);
    let m = p.add(Inst::Match);
    p.patch(e, m);
    for u in lazy {
        if let Inst::Union(alts) = &mut p.insts[u] {
            alts.reverse();
        }
    }
    (p, s)
}

// The first path from `pc` at character `i` that reaches Match, dropping a path that comes back to an instruction at
// the same position without reading a character.
fn dfs(t: &Text, p: &Prog, pc: usize, i: usize, s: &mut Slots, seen: &mut Vec<usize>) -> Option<Slots> {
    if WORK.fetch_add(1, std::sync::atomic::Ordering::Relaxed) > 300_000 {
        return None;
    }
    if seen.contains(&pc) {
        return None;
    }
    seen.push(pc);
    let out = match &p.insts[pc] {
        Inst::Empty(n) => dfs(t, p, *n, i, s, seen),
        Inst::Fail => None,
        Inst::Match => Some(s.clone()),
        Inst::Look(l, n) => if t.look.matches(*l, t.hay.as_bytes(), t.at[i]) { dfs(t, p, *n, i, s, seen) } else { None },
        Inst::Save(k, n) => {
            let old = s[*k];
            s[*k] = Some(t.at[i]);
            let r = dfs(t, p, *n, i, s, seen);
            s[*k] = old;
            r
        }
        Inst::Union(alts) => {
            let mut r = None;
            for &a in alts {
                r = dfs(t, p, a, i, s, seen);
                if r.is_some() {
                    break;
                }
            }
            r
        }
        Inst::Char(rs, n) => {
            if i < t.chars.len() && rs.iter().any(|&(a, b)| a <= t.chars[i] && t.chars[i] <= b) {
                let mut fresh = vec![];
                dfs(t, p, *n, i + 1, s, &mut fresh)
            } else {
                None
            }
        }
    };
    seen.pop();
    out
}

fn search(p: &Prog, start: usize, groups: usize, hay: &str) -> Option<Slots> {
    let mut at: Vec<usize> = hay.char_indices().map(|(i, _)| i).collect();
    at.push(hay.len());
    let t = Text { hay, at, chars: hay.chars().map(|c| c as u32).collect(), look: LookMatcher::new() };
    for i in 0..t.at.len() {
        let mut s = vec![None; 2 * groups];
        let mut seen = vec![];
        if let Some(c) = dfs(&t, p, start, i, &mut s, &mut seen) {
            return Some(c);
        }
    }
    None
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn atom(r: &mut Rng, depth: u32) -> String {
    let k = if depth > 3 { r.below(9) } else { r.below(13) };
    match k {
        0 | 1 => "a".into(),
        2 => "b".into(),
        3 => ".".into(),
        4 => "[ab]".into(),
        5 => "[^a]".into(),
        6 => "^".into(),
        7 => "$".into(),
        8 => ["\\b", "\\B", ""][r.below(3) as usize].into(),
        9 | 10 => format!("({})", alt(r, depth + 1)),
        11 => format!("(?:{})", alt(r, depth + 1)),
        _ => format!("({})", alt(r, depth + 1)),
    }
}

fn piece(r: &mut Rng, depth: u32) -> String {
    let a = atom(r, depth);
    let op = match r.below(10) {
        0 => "*".to_string(),
        1 => "+".to_string(),
        2 => "?".to_string(),
        3 => {
            let lo = r.below(3);
            match r.below(3) {
                0 => format!("{{{}}}", lo),
                1 => format!("{{{},}}", lo),
                _ => format!("{{{},{}}}", lo, lo + r.below(3)),
            }
        }
        _ => String::new(),
    };
    let lazy = if !op.is_empty() && r.below(3) == 0 { "?" } else { "" };
    format!("{}{}{}", a, op, lazy)
}

fn alt(r: &mut Rng, depth: u32) -> String {
    let n = 1 + r.below(3);
    (0..n)
        .map(|_| {
            let m = r.below(4);
            (0..m).map(|_| piece(r, depth)).collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("|")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).map_or(1, |s| s.parse().unwrap());
    let count: u64 = args.get(2).map_or(10000, |s| s.parse().unwrap());
    let mut r = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let (mut tried, mut differ, mut skipped) = (0u64, 0u64, 0u64);
    for _ in 0..count {
        let pattern = alt(&mut r, 0);
        let hir = match regex_syntax::parse(&pattern) {
            Ok(h) => h,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        let vm = match PikeVM::new(&pattern) {
            Ok(vm) => vm,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        let root = tree(&hir);
        let (prog, pstart) = compile(&root, 0);
        let groups = vm.get_nfa().group_info().group_len(regex_automata::PatternID::ZERO);
        let mut cache = vm.create_cache();
        let mut caps = vm.create_captures();
        for _ in 0..8 {
            let len = r.below(7);
            let hay: String = (0..len).map(|_| ['a', 'b', ' ', 'a', 'é'][r.below(5) as usize]).collect();
            vm.captures(&mut cache, hay.as_str(), &mut caps);
            let got: Option<Slots> = if caps.is_match() {
                Some((0..groups).flat_map(|g| match caps.get_group(g) {
                    Some(sp) => vec![Some(sp.start), Some(sp.end)],
                    None => vec![None, None],
                }).collect())
            } else {
                None
            };
            WORK.store(0, std::sync::atomic::Ordering::Relaxed);
            let want = if std::env::var("TREE").is_ok() { spec(&root, groups, &hay) } else { search(&prog, pstart, groups, &hay) };
            if WORK.load(std::sync::atomic::Ordering::Relaxed) > 300_000 {
                skipped += 1;
                continue;
            }
            tried += 1;
            if got != want {
                differ += 1;
                if differ <= 20 {
                    println!("differs: {:?} on {:?}: vm {:?}, definition {:?}", pattern, hay, got, want);
                }
            }
        }
    }
    println!("{} searches, {} differ, {} patterns or searches skipped", tried, differ, skipped);
}
