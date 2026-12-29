//! A bounded position automaton for Boolean ASCII search. Each consuming
//! occurrence is a bit. Concatenation and loops add edges between occurrences.
//! The state table contains only reachable sets and classes of equivalent bytes.
//! No captures or priority are needed here. Span requests use the full engine.
use regex_syntax::hir::{Class, Hir, HirKind};
use std::collections::HashMap;

const MAX_STATES: usize = 512;
const ACCEPT: u16 = u16::MAX;

#[derive(Clone, Copy, Default)]
struct Fragment {
    first: u128,
    last: u128,
    empty: bool,
}
#[derive(Default)]
struct Compiler {
    after: Vec<u128>,
    symbols: Vec<u128>,
    work: usize,
}
fn bits(mut set: u128) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if set == 0 {
            return None;
        }
        let bit = set.trailing_zeros() as usize;
        set &= set - 1;
        Some(bit)
    })
}
impl Compiler {
    fn leaf(&mut self, chars: u128) -> Option<Fragment> {
        if self.after.len() == 128 {
            return None;
        }
        let bit = 1u128 << self.after.len();
        self.after.push(0);
        self.symbols.push(chars);
        Some(Fragment {
            first: bit,
            last: bit,
            empty: false,
        })
    }
    fn link(&mut self, a: Fragment, b: Fragment) -> Fragment {
        for i in bits(a.last) {
            self.after[i] |= b.first
        }
        Fragment {
            first: a.first | if a.empty { b.first } else { 0 },
            last: b.last | if b.empty { a.last } else { 0 },
            empty: a.empty && b.empty,
        }
    }
    fn build(&mut self, h: &Hir) -> Option<Fragment> {
        self.work += 1;
        if self.work > 1024 {
            return None;
        }
        let epsilon = Fragment {
            empty: true,
            ..Default::default()
        };
        match h.kind() {
            HirKind::Look(_) => None,
            HirKind::Empty => Some(epsilon),
            HirKind::Literal(l) => {
                let mut a = epsilon;
                for &c in l.0.iter() {
                    if !c.is_ascii() {
                        return None;
                    }
                    let b = self.leaf(1 << c)?;
                    a = self.link(a, b)
                }
                Some(a)
            }
            HirKind::Class(c) => {
                let mut chars = 0;
                match c {
                    Class::Bytes(set) => {
                        for r in set.ranges() {
                            for b in r.start()..=r.end().min(127) {
                                chars |= 1u128 << b
                            }
                        }
                    }
                    Class::Unicode(set) => {
                        for r in set.ranges() {
                            if !r.start().is_ascii() {
                                break;
                            }
                            for b in r.start() as u8..=(r.end() as u32).min(127) as u8 {
                                chars |= 1u128 << b
                            }
                        }
                    }
                }
                self.leaf(chars)
            }
            HirKind::Capture(c) => self.build(&c.sub),
            HirKind::Concat(list) => {
                let mut a = epsilon;
                for part in list {
                    let b = self.build(part)?;
                    a = self.link(a, b)
                }
                Some(a)
            }
            HirKind::Alternation(list) => {
                let mut a = Fragment::default();
                for part in list {
                    let b = self.build(part)?;
                    a.first |= b.first;
                    a.last |= b.last;
                    a.empty |= b.empty;
                }
                Some(a)
            }
            HirKind::Repetition(r) => {
                let mut a = epsilon;
                let count = r.max.unwrap_or(r.min.max(1));
                if count > 128 {
                    return None;
                }
                for i in 0..count {
                    let mut b = self.build(&r.sub)?;
                    if r.max.is_none() && i + 1 == count {
                        self.link(b, b);
                    }
                    b.empty |= i >= r.min;
                    a = self.link(a, b)
                }
                Some(a)
            }
        }
    }
}

#[derive(Clone)]
pub struct Table {
    class: [u8; 128],
    transitions: Vec<u16>,
}
impl Table {
    pub fn compile(h: &Hir) -> Option<Self> {
        if matches!(h.kind(), HirKind::Literal(_) | HirKind::Empty) {
            return None;
        }
        let mut c = Compiler::default();
        let root = c.build(h)?;
        if root.empty {
            return None;
        }
        let mut masks = Vec::new();
        let mut class = [0; 128];
        for (b, index) in class.iter_mut().enumerate() {
            let mut mask = 0u128;
            for (i, chars) in c.symbols.iter().enumerate() {
                if chars & (1u128 << b) != 0 {
                    mask |= 1u128 << i
                }
            }
            *index = masks.iter().position(|x| *x == mask).unwrap_or_else(|| {
                masks.push(mask);
                masks.len() - 1
            }) as u8;
        }
        let width = masks.len();
        let mut states = vec![root.first];
        let mut ids = HashMap::from([(root.first, 0u16)]);
        let mut transitions = vec![];
        let mut row = 0;
        while row < states.len() {
            for mask in &masks {
                let hit = states[row] & mask;
                if hit & root.last != 0 {
                    transitions.push(ACCEPT);
                    continue;
                }
                // Unanchored search may start a fresh match at the next byte.
                let mut next = root.first;
                for i in bits(hit) {
                    next |= c.after[i]
                }
                let start = states.len() * width;
                if states.len() >= MAX_STATES || start + width > ACCEPT as usize {
                    return None;
                }
                let base = *ids.entry(next).or_insert_with(|| {
                    states.push(next);
                    start as u16
                });
                transitions.push(base)
            }
            row += 1;
        }
        Some(Self { class, transitions })
    }
    pub fn matches(&self, input: &[u8]) -> Option<bool> {
        let mut row = 0;
        for &c in input {
            let col = *self.class.get(c as usize)?;
            row = self.transitions[row as usize + col as usize];
            if row == ACCEPT {
                return Some(true);
            }
        }
        Some(false)
    }
}
