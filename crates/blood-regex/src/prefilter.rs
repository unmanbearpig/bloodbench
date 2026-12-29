/// How common each byte is in ordinary text, in one part in 10,000: measured over English prose,
/// source code, and JSON logs, clamped so rare bytes stay distinguishable. Shared with callers
/// such as `bgrep` so byte frequency lives in one place.
const BYTE_FREQ: [u16; 256] = [
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 114, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1175, 3, 640, 6, 2, 2, 7, 6, 61, 61, 30, 5, 255, 101, 155, 78, 163, 128, 151, 84, 89, 74,
    107, 62, 66, 62, 253, 15, 10, 36, 18, 10, 2, 13, 16, 15, 10, 16, 21, 5, 4, 22, 1, 4, 10, 8, 23,
    28, 11, 1, 14, 22, 31, 7, 8, 5, 1, 1, 15, 15, 5, 15, 1, 69, 141, 399, 124, 228, 240, 660, 116,
    101, 150, 278, 8, 45, 256, 144, 277, 320, 172, 16, 325, 481, 490, 177, 89, 68, 26, 75, 4, 50,
    24, 50, 1, 1, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 4, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1,
];
use crate::scan::Pair;
use regex_syntax::hir::{Class, Hir, HirKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Strategy {
    #[default]
    All,
    Literal,
    Common,
    Alternatives,
    Required,
}
#[derive(Default, Debug)]
pub struct Stats {
    pub strategy: Strategy,
    pub false_positives: usize,
    pub candidates: usize,
    pub tried_required: bool,
}

// Return a conservative set of prefixes and whether each is an entire match.
// Refuse to truncate an alternation: ignoring a branch would lose matches.
fn prefixes(h: &Hir) -> (Vec<Vec<u8>>, bool) {
    use HirKind::*;
    let stop = || (vec![vec![]], false);
    match h.kind() {
        Literal(l) => (vec![l.0.to_vec()], true),
        Empty | Look(_) => (vec![vec![]], true),
        Capture(c) => prefixes(&c.sub),
        Repetition(r) if r.min > 0 => {
            let (v, e) = prefixes(&r.sub);
            (v, e && r.max == Some(1))
        }
        Alternation(branches) => {
            let mut all = vec![];
            let mut exact = true;
            for x in branches {
                let (v, e) = prefixes(x);
                exact &= e;
                if all.len() + v.len() > 16 {
                    return stop();
                }
                all.extend(v);
            }
            (all, exact)
        }
        Concat(xs) => {
            let mut out = vec![Vec::new()];
            for x in xs {
                let (next, e) = prefixes(x);
                if out.len() * next.len() > 16 || out.iter().any(|s| s.len() > 128) {
                    return (out, false);
                }
                out = out
                    .iter()
                    .flat_map(|s| next.iter().map(move |t| [s.as_slice(), t].concat()))
                    .collect();
                if !e {
                    return (out, false);
                }
            }
            (out, true)
        }
        _ => stop(),
    }
}

// A literal followed by a small byte class in a required concatenation.
// Never promote text inside an optional branch to a mandatory filter.
fn required(h: &Hir) -> Option<Vec<Vec<u8>>> {
    let HirKind::Concat(parts) = h.kind() else {
        return None;
    };
    for pair in parts.windows(2).rev() {
        let (HirKind::Literal(l), HirKind::Class(class)) = (pair[0].kind(), pair[1].kind()) else {
            continue;
        };
        if l.0.len() < 2 || l.0.len() > 128 {
            continue;
        }
        let bytes: Vec<u8> = match class {
            Class::Unicode(c) => c
                .ranges()
                .iter()
                .flat_map(|r| r.start()..=r.end())
                .take(4)
                .filter_map(|c| c.is_ascii().then_some(c as u8))
                .collect(),
            Class::Bytes(c) => c
                .ranges()
                .iter()
                .flat_map(|r| r.start()..=r.end())
                .take(4)
                .collect(),
        };
        if let Class::Unicode(c) = class
            && c.ranges().iter().any(|r| !r.end().is_ascii())
        {
            continue;
        }
        if (1..=3).contains(&bytes.len()) {
            return Some(
                bytes
                    .iter()
                    .map(|&b| {
                        let mut x = l.0.to_vec();
                        x.push(b);
                        x
                    })
                    .collect(),
            );
        }
    }
    None
}

#[derive(Clone)]
struct Filter {
    words: Vec<Vec<u8>>,
    common: Option<Pair>,
    alternate: Option<Pair>,
}
impl Filter {
    fn new(mut words: Vec<Vec<u8>>) -> Option<Self> {
        words.sort();
        words.dedup();
        let n = words.iter().map(Vec::len).min()?.min(16);
        if n == 0 || words.iter().any(|x| x.contains(&b'\n')) {
            return None;
        }
        let mut shared = None;
        let mut diff = None;
        for i in 0..n {
            for j in i + 1..n {
                let mut pairs = Vec::new();
                for w in &words {
                    if !pairs.contains(&(w[i], w[j])) {
                        pairs.push((w[i], w[j]));
                    }
                }
                if pairs.len() > 3 {
                    continue;
                }
                let score = pairs
                    .iter()
                    .map(|&(a, b)| BYTE_FREQ[a as usize] as usize * BYTE_FREQ[b as usize] as usize)
                    .sum::<usize>();
                let best = if pairs.len() == 1 {
                    &mut shared
                } else {
                    &mut diff
                };
                if best.as_ref().is_none_or(|(v, _)| score < *v) {
                    *best = Some((score, Pair::new(i, j, &pairs)));
                }
            }
        }
        Some(Self {
            words,
            common: shared.map(|(_, p)| p),
            alternate: diff.map(|(_, p)| p),
        })
    }
    fn next(&self, data: &[u8], mut pos: usize, stats: &mut Stats) -> Option<usize> {
        loop {
            let pair = if stats.strategy == Strategy::Alternatives {
                self.alternate
            } else {
                self.common.or(self.alternate)
            };
            let Some(p) = pair else {
                return self
                    .words
                    .iter()
                    .filter_map(|s| memchr::memmem::find(&data[pos..], s))
                    .min()
                    .map(|x| pos + x);
            };
            pos += p.find(&data[pos..])?;
            if self.words.iter().any(|w| data[pos..].starts_with(w)) {
                return Some(pos);
            }
            pos += 1;
            stats.false_positives += 1;
            if stats.strategy == Strategy::Common
                && self.alternate.is_some()
                && stats.false_positives >= 32
                && pos < stats.false_positives.saturating_mul(1024)
            {
                stats.strategy = Strategy::Alternatives;
            }
        }
    }
}
#[derive(Clone, Default)]
pub(crate) struct Plan {
    primary: Option<Filter>,
    other: Option<Filter>,
}
impl Plan {
    pub fn from_hir(h: &Hir) -> Self {
        let (words, _) = prefixes(h);
        let other = required(h).and_then(Filter::new);
        let primary = Filter::new(words);
        if primary.is_none() {
            return Self {
                primary: other,
                other: None,
            };
        }
        Self { primary, other }
    }
    pub fn visit(
        &self,
        data: &[u8],
        mut visit: impl FnMut(std::ops::Range<usize>) -> bool,
    ) -> Stats {
        let mut stats = Stats::default();
        let Some(primary) = &self.primary else {
            let mut offset = 0;
            for line in data.split_inclusive(|b| *b == 10) {
                stats.candidates += 1;
                if !visit(offset..offset + line.len()) {
                    break;
                }
                offset += line.len();
            }
            return stats;
        };
        stats.strategy = if primary.words.len() == 1 {
            Strategy::Literal
        } else if primary.common.is_some() {
            Strategy::Common
        } else {
            Strategy::Alternatives
        };
        let mut cursor = 0;
        let mut trial = None;
        let mut filter = primary;
        while cursor < data.len() {
            let Some(at) = filter.next(data, cursor, &mut stats) else {
                break;
            };
            let lo = memchr::memrchr(10, &data[cursor..at]).map_or(cursor, |x| cursor + x + 1);
            let end = memchr::memchr(10, &data[at..]).map_or(data.len(), |x| at + x + 1);
            stats.candidates += 1;
            if !visit(lo..end) {
                break;
            }
            cursor = end;
            if stats.candidates == 64
                && cursor < 64 * 512
                && let Some(alt) = &self.other
            {
                trial = Some((cursor, stats.strategy));
                stats.tried_required = true;
                stats.strategy = Strategy::Required;
                filter = alt;
            } else if let Some((start, old)) = trial {
                let span = cursor - start;
                if stats.candidates == 128 {
                    if span * 4 < (start / 64) * 64 * 5 {
                        filter = primary;
                        stats.strategy = old
                    }
                    trial = None;
                } else if span >= 32768 {
                    trial = None
                }
            }
        }
        stats
    }
}
