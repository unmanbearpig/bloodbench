// Ported from pkg/regex/engine/literal.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/engine/literal.blood:5
pub const LITERAL_LIMIT: usize = 64;

// pkg/regex/engine/literal.blood:9
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ExactByte {
    pub ok: bool,
    pub b: u8,
    pub fold: bool,
}

// pkg/regex/engine/literal.blood:18
pub fn exact_ascii(mut s: &Set) -> ExactByte {
    let mut n: usize = ((*s).ranges).len();
    if (n == 1) {
        let mut r: Chars = ((*s).ranges)[0];
        if (r.lo < 128) && (r.hi == (r.lo + 1)) {
            return ExactByte {
                ok: true,
                b: (r.lo as u8),
                fold: false,
            };
        };
    } else if (n == 2) {
        let mut r0: Chars = ((*s).ranges)[0];
        let mut r1: Chars = ((*s).ranges)[1];
        if (r0.hi == (r0.lo + 1))
            && (r1.hi == (r1.lo + 1))
            && (r0.lo >= 65)
            && (r0.lo <= 90)
            && (r1.lo == (r0.lo + 32))
        {
            return ExactByte {
                ok: true,
                b: (r1.lo as u8),
                fold: true,
            };
        };
    };
    ExactByte {
        ok: false,
        b: 0u8,
        fold: false,
    }
}

// pkg/regex/engine/literal.blood:36
pub fn literal_scalar(mut s: &Set) -> Option<usize> {
    if (((*s).ranges).len() != 1) {
        return None;
    };
    let mut r = ((*s).ranges)[0];
    if (((r.hi != (r.lo + 1)) || (r.lo >= PAT_SCALARS)) || ((r.lo >= 55296) && (r.lo < 57344))) {
        return None;
    };
    Some(r.lo)
}

// pkg/regex/engine/literal.blood:45
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FixedScalar {
    pub scalar: usize,
    pub width: usize,
    pub fold: bool,
}

// pkg/regex/engine/literal.blood:51
pub fn fixed_scalar(mut s: &Set) -> FixedScalar {
    if let Some(c) = (literal_scalar(&(*s))) {
        return FixedScalar {
            scalar: c,
            width: utf8_width(c),
            fold: false,
        };
    };
    let mut ascii = exact_ascii(&(*s));
    if ascii.ok {
        return FixedScalar {
            scalar: (ascii.b as usize),
            width: 1,
            fold: ascii.fold,
        };
    };
    FixedScalar {
        scalar: 0,
        width: 0,
        fold: false,
    }
}

// pkg/regex/engine/literal.blood:62
pub fn literal_twin(mut s: &Set) -> SkipKind {
    if (((*s).ranges).len() != 3) {
        return SkipKind::None;
    };
    let mut upper = ((*s).ranges)[0];
    let mut lower = ((*s).ranges)[1];
    let mut wide = ((*s).ranges)[2];
    if (((upper.hi != (upper.lo + 1)) || (lower.hi != (lower.lo + 1)))
        || (wide.hi != (wide.lo + 1)))
    {
        return SkipKind::None;
    };
    if (upper.lo == ('S' as usize)) && (lower.lo == ('s' as usize)) && (wide.lo == 383) {
        return SkipKind::Byte3 {
            a: b'S',
            b: b's',
            c: 0xc5,
        };
    };
    if (upper.lo == ('K' as usize)) && (lower.lo == ('k' as usize)) && (wide.lo == 8490) {
        return SkipKind::Byte3 {
            a: b'K',
            b: b'k',
            c: 0xe2,
        };
    };
    SkipKind::None
}

// pkg/regex/engine/literal.blood:78
pub fn literal_push_scalar(mut c: usize, mut dst: &mut Vec<u8>) -> () {
    if (c >= PAT_SCALARS) {
        return ();
    };
    let mut bytes: [u8; 4] = [0; 4];
    let mut width = (std_bytes_encode_utf8_at(&mut (bytes), 0, (c as u32))).unwrap_or_else(|_| 0);
    for i in 0..width {
        (*dst).push((bytes)[i]);
    }
}

// pkg/regex/engine/literal.blood:85
pub fn literal_push(mut bytes: &mut Vec<u8>, mut fmask: &mut usize, mut fs: FixedScalar) -> () {
    if fs.fold {
        (*fmask) = ((*fmask) | (1usize << (*bytes).len()));
    };
    literal_push_scalar(fs.scalar, &mut (*bytes));
}

// pkg/regex/engine/literal.blood:91
pub fn literal_append_masked(
    mut dst: &mut Vec<u8>,
    mut dst_fmask: &mut usize,
    mut src: &[u8],
    mut src_fmask: usize,
) -> () {
    for i in 0..src.len() {
        let mut pos: usize = (*dst).len();
        if (pos >= LITERAL_LIMIT) {
            break;
        };
        (*dst).push((src)[i]);
        if (((src_fmask >> (i & 63)) & 1usize) != 0) {
            (*dst_fmask) = ((*dst_fmask) | (1usize << pos));
        };
    }
}

// pkg/regex/engine/literal.blood:102
#[inline]
pub fn literal_eq_masked(mut a: &[u8], mut af: usize, mut b: &[u8], mut bf: usize) -> bool {
    (((a.len() == b.len()) && (af == bf)) && std_bytes_eq(a, b))
}

// pkg/regex/engine/literal.blood:109
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum LiteralUse {
    Lead,
    Probe,
}

// pkg/regex/engine/literal.blood:111
#[derive(Clone, Debug, PartialEq)]
pub struct LiteralPrefix {
    pub bytes: Vec<u8>,
    pub fmask: usize,
    pub twin: SkipKind,
    pub extra: bool,
}

// pkg/regex/engine/literal.blood:118
pub fn literal_prefix(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut depth: usize,
    mut usage: LiteralUse,
) -> LiteralPrefix {
    let mut out = LiteralPrefix {
        bytes: Vec::<u8>::new(),
        fmask: 0,
        twin: SkipKind::None,
        extra: false,
    };
    if !(literal_walk(&(*parts), &(*sets), id, depth, usage, &mut (out))) {
        out.extra = true;
    };
    out.clone()
}

// pkg/regex/engine/literal.blood:126
pub fn literal_walk(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut depth: usize,
    mut usage: LiteralUse,
    mut out: &mut LiteralPrefix,
) -> bool {
    let mut lead = matches!(usage, LiteralUse::Lead);
    if ((depth >= PCRE_MAX_AST_DEPTH) || (lead && (depth > PAT_DEPTH))) {
        return false;
    };
    match (*parts)[id].clone() {
        Part::Nothing => true,
        Part::AtStart
        | Part::AtEnd
        | Part::LineStart { .. }
        | Part::LineEnd { .. }
        | Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::WordBound { .. }
        | Part::ResetStart
        | Part::Not { .. } => {
            (*out).extra = true;
            true
        }
        Part::Look {
            kind: kind,
            body: body,
        } => {
            (*out).extra = true;
            if let PcreLookKind::PosAhead = (kind)
                && (((*out).bytes).len() == 0)
            {
                let _ = literal_walk(&(*parts), &(*sets), body, (depth + 1), usage, &mut (*out));
                if (((*out).bytes).len() > 0) {
                    return false;
                };
            };
            true
        }
        Part::Sym { set: set } => {
            let mut s = (*sets)[set].clone();
            let mut fs = fixed_scalar(&(s));
            if ((fs.width == 0) || (lead && (fs.width != 1))) {
                if lead && (((*out).bytes).len() == 0) {
                    (*out).twin = literal_twin(&(s));
                };
                if ((s.ranges).len() == 0) {
                    ((*out).bytes).clear();
                    (*out).fmask = 0;
                };
                return false;
            };
            if ((((*out).bytes).len() + fs.width) > LITERAL_LIMIT) {
                return false;
            };
            literal_push(&mut ((*out).bytes), &mut ((*out).fmask), fs);
            true
        }
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => {
            literal_walk(&(*parts), &(*sets), body, (depth + 1), usage, &mut (*out))
        }
        Part::Series { kids: kids } => {
            for i in 0..(kids).len() {
                if !(literal_walk(
                    &(*parts),
                    &(*sets),
                    (kids)[i],
                    (depth + 1),
                    usage,
                    &mut (*out),
                )) {
                    return false;
                };
            }
            true
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            ..
        } => {
            if (min == 0) {
                return false;
            };
            let mut limit = if lead { LITERAL_LIMIT } else { 16 };
            let mut reps = if (min < limit) { min } else { limit };
            for _i in 0..reps {
                let mut before = ((*out).bytes).len();
                if !(literal_walk(&(*parts), &(*sets), body, (depth + 1), usage, &mut (*out))) {
                    return false;
                };
                if (((*out).bytes).len() == before) {
                    break;
                };
            }
            ((min == max) && (reps == min))
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 1) {
                return literal_walk(
                    &(*parts),
                    &(*sets),
                    (kids)[0],
                    (depth + 1),
                    usage,
                    &mut (*out),
                );
            };
            if !(lead) && ((kids).len() > 1) && (((*out).bytes).len() < LITERAL_LIMIT) {
                literal_common(&(*parts), &(*sets), &(kids), (depth + 1), &mut (*out));
            };
            false
        }
        Part::Backref { .. } | Part::Grapheme => false,
    }
}

// pkg/regex/engine/literal.blood:189
pub fn literal_common(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut kids: &Vec<usize>,
    mut depth: usize,
    mut out: &mut LiteralPrefix,
) -> () {
    let mut first = literal_prefix(&(*parts), &(*sets), (*kids)[0], depth, LiteralUse::Probe);
    let mut common = (first.bytes).len();
    for k in 1..(*kids).len() {
        if (common == 0) {
            return ();
        };
        let mut arm = literal_prefix(&(*parts), &(*sets), (*kids)[k], depth, LiteralUse::Probe);
        let mut i: usize = 0;
        while (i < common) && (i < (arm.bytes).len()) {
            if (((first.bytes)[i] != (arm.bytes)[i])
                || ((((first.fmask ^ arm.fmask) >> i) & 1) != 0))
            {
                break;
            };
            i += 1;
        }
        common = i;
    }
    literal_append_masked(
        &mut ((*out).bytes),
        &mut ((*out).fmask),
        &(&((first.bytes).as_slice())[0..common]),
        first.fmask,
    );
}

// pkg/regex/engine/literal.blood:207
#[inline(always)]
pub fn entry_freq(mut b: u8, mut fold: bool) -> usize {
    let mut f: usize = ((BYTE_FREQ)[(b as usize)] as usize);
    if fold && (b >= b'a') && (b <= b'z') {
        (f + ((BYTE_FREQ)[((b - 32u8) as usize)] as usize))
    } else {
        f
    }
}

// pkg/regex/engine/literal.blood:219
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct LiteralProbes {
    pub o1: usize,
    pub c1: u8,
    pub m1: u8,
    pub o2: usize,
    pub c2: u8,
    pub m2: u8,
    pub has_nl: bool,
    pub has_cr: bool,
    pub score: usize,
}

// pkg/regex/engine/literal.blood:225
pub fn literal_probes(mut bytes: &[u8], mut fmask: usize, mut usage: LiteralUse) -> LiteralProbes {
    let mut n: usize = bytes.len();
    let mut has_nl: bool = false;
    let mut has_cr: bool = false;
    let mut o1: usize = 0;
    let mut best_f1: usize = usize::MAX;
    for i in 0..n {
        let mut b: u8 = (bytes)[i];
        if (b == b'\n') {
            has_nl = true;
        };
        if (b == b'\r') {
            has_cr = true;
        };
        let mut fi: bool = (((fmask >> (i & 63)) & 1usize) != 0);
        let mut fr: usize = entry_freq(b, fi);
        if (fr < best_f1) {
            best_f1 = fr;
            o1 = i;
        };
    }
    let mut o2: usize = if (n > 1) {
        if (o1 == 0) { (n - 1) } else { 0 }
    } else {
        0
    };
    let mut best_f2: usize = usize::MAX;
    let mut b1: u8 = if (n > 0) { (bytes)[o1] } else { 0u8 };
    let mut f1_bit: bool = (((fmask >> (o1 & 63)) & 1usize) != 0);
    for i in 0..n {
        if (i == o1) {
            continue;
        };
        let mut bi: u8 = (bytes)[i];
        let mut fi: bool = (((fmask >> (i & 63)) & 1usize) != 0);
        if (bi == b1) && ((matches!(usage, LiteralUse::Lead)) || (fi == f1_bit)) {
            continue;
        };
        let mut fr: usize = entry_freq(bi, fi);
        let mut gap: usize = if (i > o1) { (i - o1) } else { (o1 - i) };
        let mut adj = if let LiteralUse::Lead = (usage) {
            fr
        } else {
            ((fr * 4) / (if (gap < 4) { gap } else { 4 }))
        };
        if (adj < best_f2) {
            best_f2 = adj;
            o2 = i;
        };
    }
    let mut c1: u8 = if (n > 0) { (bytes)[o1] } else { 0u8 };
    let mut m1: u8 = if f1_bit { 32u8 } else { 0u8 };
    let mut c2: u8 = if (n > 0) { (bytes)[o2] } else { 0u8 };
    let mut f2_bit: bool = (((fmask >> (o2 & 63)) & 1usize) != 0);
    let mut m2: u8 = if f2_bit { 32u8 } else { 0u8 };
    let mut freq2: usize = if (n >= 2) {
        entry_freq(c2, f2_bit)
    } else {
        best_f1
    };
    let mut score: usize = if (n == 0) {
        usize::MAX
    } else if (n == 1) {
        ((best_f1 * 16usize) + 100usize)
    } else {
        let mut lcap: usize = if (n > 12) { 12 } else { n };
        (((best_f1 * freq2) / (lcap * 100usize)) + (best_f1 / lcap))
    };
    LiteralProbes {
        o1: o1,
        c1: c1,
        m1: m1,
        o2: o2,
        c2: c2,
        m2: m2,
        has_nl: has_nl,
        has_cr: has_cr,
        score: score,
    }
}
