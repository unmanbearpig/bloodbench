// Ported from pkg/regex/prefilter.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/prefilter.blood:10
pub const BYTE_FREQ: [u16; 256] = [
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

// pkg/regex/prefilter.blood:32
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ByteMask {
    pub lo: usize,
    pub hi: usize,
    pub wide: bool,
}

// pkg/regex/prefilter.blood:40
#[inline]
pub fn ByteMask_allows(mut m: ByteMask, mut b: u8) -> bool {
    if (b < 64u8) {
        (((m.lo >> (b as usize)) & 1usize) != 0)
    } else if (b < 128u8) {
        (((m.hi >> ((b - 64u8) as usize)) & 1usize) != 0)
    } else {
        m.wide
    }
}

// pkg/regex/prefilter.blood:54
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ReqByte {
    pub b: u8,
    pub fold: bool,
    pub min_before: usize,
    pub min_after: usize,
    pub prev: ByteMask,
    pub next: ByteMask,
}

// pkg/regex/prefilter.blood:65
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum Prefilter {
    None,
    Byte {
        anchor: ReqByte,
        has_after: bool,
        after_b: u8,
        after_fold: bool,
        after_gap: usize,
    },
    Pair {
        first: ReqByte,
        b2: u8,
        fold2: bool,
        gap: usize,
        min_after2: usize,
        prev2: ByteMask,
        next2: ByteMask,
    },
}

// pkg/regex/prefilter.blood:88
pub const MASK_EMPTY: ByteMask = ByteMask {
    lo: 0,
    hi: 0,
    wide: false,
};

// pkg/regex/prefilter.blood:89
pub const MASK_ANY: ByteMask = ByteMask {
    lo: usize::MAX,
    hi: usize::MAX,
    wide: true,
};

// pkg/regex/prefilter.blood:90
pub const PREFILTER_MAX_REQS: usize = 64;

// pkg/regex/prefilter.blood:91
pub const PREFILTER_MAX_GAP: usize = 64;

// pkg/regex/prefilter.blood:92
pub const PREFILTER_MAX_UNROLL: usize = 8;

// pkg/regex/prefilter.blood:97
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ByteBounds {
    pub min: usize,
    pub max: usize,
    pub dead: bool,
}

// pkg/regex/prefilter.blood:106
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct EdgeMask {
    pub mask: ByteMask,
    pub ne: bool,
}

// pkg/regex/prefilter.blood:113
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ReqEntry {
    pub b: u8,
    pub fold: bool,
    pub seg: usize,
    pub seg_off: usize,
    pub min_before: usize,
    pub max_before: usize,
    pub min_after: usize,
    pub prev: ByteMask,
    pub next: ByteMask,
    pub before: ByteMask,
}

// pkg/regex/prefilter.blood:127
#[derive(Clone, Debug, PartialEq)]
pub struct WalkState {
    pub seg: usize,
    pub seg_off: usize,
    pub min_before: usize,
    pub max_before: usize,
    pub seen_mask: ByteMask,
    pub reqs: Vec<ReqEntry>,
    pub dead: bool,
    pub raw_ill: bool,
}

// pkg/regex/prefilter.blood:141
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum LeadSkip {
    None,
    Exact {
        full: bool,
        o1: usize,
        c1: u8,
        o2: usize,
        c2: u8,
    },
    Fold {
        full: bool,
        o1: usize,
        c1: u8,
        m1: u8,
        o2: usize,
        c2: u8,
        m2: u8,
        fmask: usize,
    },
    Byte3 {
        a: u8,
        b: u8,
        c: u8,
    },
}

// pkg/regex/prefilter.blood:148
#[derive(Clone, Debug, PartialEq)]
pub struct LeadExtract {
    pub lead: LeadSkip,
    pub lit: String,
}

// pkg/regex/prefilter.blood:152
pub fn extract_lead(mut parsed: &Parsed, mut wrap_word: bool) -> LeadExtract {
    let mut a = literal_prefix(
        &((*parsed).parts),
        &((*parsed).sets),
        (*parsed).root,
        0,
        LiteralUse::Lead,
    );
    let mut can_full = ((((!(a.extra) && !(wrap_word)) && !((*parsed).anchored))
        && !((*parsed).mixed_anchor))
        && !((*parsed).has_multiline));
    let mut bytes = (a.bytes).as_slice();
    let mut exact: usize = 0;
    while (exact < bytes.len()) && (((a.fmask >> exact) & 1) == 0) {
        exact += 1;
    }
    if ((exact >= 2) || ((can_full && (exact == 1)) && (bytes.len() == 1))) {
        let mut ex: &[u8] = (&(bytes)[0..exact]);
        let mut probes = literal_probes(ex, 0usize, LiteralUse::Lead);
        return LeadExtract {
            lead: LeadSkip::Exact {
                full: (can_full && (exact == bytes.len())),
                o1: probes.o1,
                c1: probes.c1,
                o2: probes.o2,
                c2: probes.c2,
            },
            lit: String::from_utf8_lossy(ex).into_owned(),
        };
    };
    if (a.fmask != 0) && (bytes.len() > 0) {
        let mut probes = literal_probes(bytes, a.fmask, LiteralUse::Lead);
        return LeadExtract {
            lead: LeadSkip::Fold {
                full: can_full,
                o1: probes.o1,
                c1: probes.c1,
                m1: probes.m1,
                o2: probes.o2,
                c2: probes.c2,
                m2: probes.m2,
                fmask: a.fmask,
            },
            lit: String::from_utf8_lossy(bytes).into_owned(),
        };
    };
    if let SkipKind::Byte3 {
        a: upper,
        b: b,
        c: c,
    } = (a.twin)
    {
        return LeadExtract {
            lead: LeadSkip::Byte3 {
                a: upper,
                b: b,
                c: c,
            },
            lit: "".to_owned(),
        };
    };
    LeadExtract {
        lead: LeadSkip::None,
        lit: "".to_owned(),
    }
}

// pkg/regex/prefilter.blood:185
#[inline]
pub fn eq_fold_lit(mut d: &[u8], mut at: usize, mut lit: &[u8], mut fmask: usize) -> bool {
    let mut k: usize = 0;
    while (k < lit.len()) {
        let mut mk: u8 = if (((fmask >> (k & 63)) & 1) != 0) {
            32u8
        } else {
            0u8
        };
        if (((d)[(at + k)] | mk) != (lit)[k]) {
            return false;
        };
        k += 1;
    }
    true
}

// pkg/regex/prefilter.blood:199
#[cold]
pub fn fold_first_in_mask(
    mut d: &[u8],
    mut lit: &[u8],
    mut fmask: usize,
    mut base: usize,
    mut mask_in: usize,
) -> usize {
    let mut n: usize = lit.len();
    let mut mask: usize = mask_in;
    while (mask != 0usize) {
        let mut cand: usize = (base + ((mask).trailing_zeros() as usize));
        if (cand <= (d.len() - n)) && eq_fold_lit(d, cand, lit, fmask) {
            return cand;
        };
        mask = (mask).clear_lowest();
    }
    d.len()
}

// pkg/regex/prefilter.blood:214
pub fn lead_fold_next(
    mut d: &[u8],
    mut from: usize,
    mut lit: &[u8],
    mut o1: usize,
    mut c1: u8,
    mut m1: u8,
    mut o2: usize,
    mut c2: u8,
    mut m2: u8,
    mut fmask: usize,
) -> usize {
    let mut n: usize = lit.len();
    if (n == 0) {
        return from;
    };
    if ((d.len() - from) < n) {
        return d.len();
    };
    if (n == 1) {
        return pf_scan_byte(d, from, d.len(), c1, (m1 != 0u8));
    };
    let mut starts: usize = (((d.len() - from) - n) + 1);
    let mut at: usize = 0;
    if (starts >= 64) && (o1 < n) && (o2 < n) {
        let mut a: &[u8] = (&(d)[(from + o1)..((from + o1) + starts)]);
        let mut b: &[u8] = (&(d)[(from + o2)..((from + o2) + starts)]);
        if (a.len() == starts) && (b.len() == starts) {
            let mut vm1: Lane<32> = Lane::<32>::splat(m1);
            let mut vc1: Lane<32> = Lane::<32>::splat(c1);
            let mut vm2: Lane<32> = Lane::<32>::splat(m2);
            let mut vc2: Lane<32> = Lane::<32>::splat(c2);
            if (starts >= 128usize) {
                let mut lim128: usize = (starts - 128usize);
                while (at <= lim128) {
                    let mut h0: Lane<32> = (((Lane::<32>::load(a, at) | vm1).eqv(vc1))
                        & ((Lane::<32>::load(b, at) | vm2).eqv(vc2)));
                    let mut h1: Lane<32> = (((Lane::<32>::load(a, (at + 32usize)) | vm1).eqv(vc1))
                        & ((Lane::<32>::load(b, (at + 32usize)) | vm2).eqv(vc2)));
                    let mut h2: Lane<32> = (((Lane::<32>::load(a, (at + 64usize)) | vm1).eqv(vc1))
                        & ((Lane::<32>::load(b, (at + 64usize)) | vm2).eqv(vc2)));
                    let mut h3: Lane<32> = (((Lane::<32>::load(a, (at + 96usize)) | vm1).eqv(vc1))
                        & ((Lane::<32>::load(b, (at + 96usize)) | vm2).eqv(vc2)));
                    if (((h0 | h1) | (h2 | h3)).bitmask() != 0u32) {
                        let mut ma: usize =
                            (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
                        if (ma != 0usize) {
                            let mut hit: usize = fold_first_in_mask(d, lit, fmask, (from + at), ma);
                            if (hit < d.len()) {
                                return hit;
                            };
                        };
                        let mut mb: usize =
                            (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32usize));
                        if (mb != 0usize) {
                            let mut hit: usize =
                                fold_first_in_mask(d, lit, fmask, ((from + at) + 64usize), mb);
                            if (hit < d.len()) {
                                return hit;
                            };
                        };
                    };
                    at += 128usize;
                }
            };
            if (at >= starts) {
                return d.len();
            };
            if ((starts - at) >= 64usize) {
                let mut h0: Lane<32> = (((Lane::<32>::load(a, at) | vm1).eqv(vc1))
                    & ((Lane::<32>::load(b, at) | vm2).eqv(vc2)));
                let mut h1: Lane<32> = (((Lane::<32>::load(a, (at + 32usize)) | vm1).eqv(vc1))
                    & ((Lane::<32>::load(b, (at + 32usize)) | vm2).eqv(vc2)));
                if ((h0 | h1).bitmask() != 0u32) {
                    let mut mask: usize =
                        (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
                    let mut hit: usize = fold_first_in_mask(d, lit, fmask, (from + at), mask);
                    if (hit < d.len()) {
                        return hit;
                    };
                };
                at += 64usize;
                if (at >= starts) {
                    return d.len();
                };
            };
        };
    };
    let mut last: usize = (((d.len() - n) + o1) + 1);
    let mut scan: usize = ((from + at) + o1);
    let mut f1: bool = (m1 != 0u8);
    while (scan < last) {
        let mut hit: usize = pf_scan_byte(d, scan, last, c1, f1);
        if (hit >= last) {
            return d.len();
        };
        let mut cand: usize = (hit - o1);
        if (((d)[(cand + o2)] | m2) == c2) && eq_fold_lit(d, cand, lit, fmask) {
            return cand;
        };
        scan = (hit + 1);
    }
    d.len()
}

// pkg/regex/prefilter.blood:281
pub fn lead_next(mut lead: LeadSkip, mut lit: &[u8], mut d: &[u8], mut from: usize) -> usize {
    match lead {
        LeadSkip::None => from,
        LeadSkip::Exact {
            o1: o1,
            c1: c1,
            o2: o2,
            c2: c2,
            ..
        } => {
            if (lit.len() >= 2usize)
                && ((d.len() - from) >= 128usize)
                && (o1 < lit.len())
                && (o2 < lit.len())
            {
                find_exact_rare_simd(d, from, lit, o1, c1, o2, c2)
            } else {
                std_bytes_find(d, from, d.len(), lit)
            }
        }
        LeadSkip::Fold {
            full: _,
            o1: o1,
            c1: c1,
            m1: m1,
            o2: o2,
            c2: c2,
            m2: m2,
            fmask: fmask,
        } => lead_fold_next(d, from, lit, o1, c1, m1, o2, c2, m2, fmask),
        LeadSkip::Byte3 { a: a, b: b, c: c } => std_bytes_find_byte3(&(d), from, d.len(), a, b, c),
    }
}

// pkg/regex/prefilter.blood:296
pub fn skip_range(mut d: &[u8], mut from: usize, mut lo: u8, mut span: u8) -> usize {
    let mut at: usize = from;
    if ((d.len() - at) >= 64) {
        let mut lim64: usize = (d.len() - 64);
        while (at <= lim64) {
            let mut h0: Lane<32> = (Lane::<32>::load(d, at) - lo).lev(Lane::splat(span));
            let mut h1: Lane<32> = (Lane::<32>::load(d, (at + 32)) - lo).lev(Lane::splat(span));
            if ((h0 | h1).bitmask() != 0) {
                let mut m: usize = (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32));
                return (at + ((m).trailing_zeros() as usize));
            };
            at += 64;
        }
    };
    while ((d.len() - at) >= 32) {
        let mut pm: u32 = ((Lane::<32>::load(d, at) - lo).lev(Lane::splat(span))).bitmask();
        if (pm != 0) {
            return (at + ((pm as usize).trailing_zeros() as usize));
        };
        at += 32;
    }
    while (at < d.len()) {
        if (((d)[at] - lo) <= span) {
            return at;
        };
        at += 1;
    }
    d.len()
}

// pkg/regex/prefilter.blood:324
pub fn skip_fold3(mut d: &[u8], mut from: usize, mut a: u8, mut b: u8, mut c: u8) -> usize {
    let mut at: usize = from;
    if ((d.len() - at) >= 64) {
        let mut lim64: usize = (d.len() - 64);
        while (at <= lim64) {
            let mut v0: Lane<32> = (Lane::<32>::load(d, at) | 32u8);
            let mut v1: Lane<32> = (Lane::<32>::load(d, (at + 32)) | 32u8);
            let mut h0: Lane<32> = ((((v0).eqv(Lane::splat(a))) | ((v0).eqv(Lane::splat(b))))
                | ((v0).eqv(Lane::splat(c))));
            let mut h1: Lane<32> = ((((v1).eqv(Lane::splat(a))) | ((v1).eqv(Lane::splat(b))))
                | ((v1).eqv(Lane::splat(c))));
            if ((h0 | h1).bitmask() != 0) {
                let mut m: usize = (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32));
                return (at + ((m).trailing_zeros() as usize));
            };
            at += 64;
        }
    };
    while ((d.len() - at) >= 32) {
        let mut v: Lane<32> = (Lane::<32>::load(d, at) | 32u8);
        let mut pm: u32 = ((((v).eqv(Lane::splat(a))) | ((v).eqv(Lane::splat(b))))
            | ((v).eqv(Lane::splat(c))))
        .bitmask();
        if (pm != 0) {
            return (at + ((pm as usize).trailing_zeros() as usize));
        };
        at += 32;
    }
    while (at < d.len()) {
        let mut v: u8 = ((d)[at] | 32u8);
        if (((v == a) || (v == b)) || (v == c)) {
            return at;
        };
        at += 1;
    }
    d.len()
}

// pkg/regex/prefilter.blood:354
pub const PF_SWAR_LO: usize = 0x0101_0101_0101_0101;

// pkg/regex/prefilter.blood:355
pub const PF_SWAR_HI: usize = 0x8080_8080_8080_8080;

// pkg/regex/prefilter.blood:356
pub const PF_SWAR_CASE: usize = 0x2020_2020_2020_2020;

// pkg/regex/prefilter.blood:360
pub fn pf_scan_byte_far(
    mut d: &[u8],
    mut from: usize,
    mut to: usize,
    mut b: u8,
    mut fold: bool,
) -> usize {
    if fold {
        return std_bytes_find_byte2(&(d), from, to, b, (b - 32u8));
    };
    let mut at: usize = from;
    if ((to - at) >= 32usize) {
        let mut pm: u32 = ((Lane::<32>::load(d, at)).eqv(Lane::splat(b))).bitmask();
        if (pm != 0u32) {
            return (at + ((pm as usize).trailing_zeros() as usize));
        };
        at = (at + 32usize);
    };
    if ((to - at) >= 96usize) {
        let mut h0: Lane<32> = (Lane::<32>::load(d, at)).eqv(Lane::splat(b));
        let mut h1: Lane<32> = (Lane::<32>::load(d, (at + 32usize))).eqv(Lane::splat(b));
        let mut h2: Lane<32> = (Lane::<32>::load(d, (at + 64usize))).eqv(Lane::splat(b));
        if (((h0 | h1) | h2).bitmask() != 0u32) {
            let mut m0: usize =
                (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
            if (m0 != 0usize) {
                return (at + ((m0).trailing_zeros() as usize));
            };
            let mut m1: usize = ((h2).bitmask() as usize);
            return ((at + 64usize) + ((m1).trailing_zeros() as usize));
        };
        at = (at + 96usize);
    };
    if ((to - at) >= 128usize) {
        let mut h0: Lane<32> = (Lane::<32>::load(d, at)).eqv(Lane::splat(b));
        let mut h1: Lane<32> = (Lane::<32>::load(d, (at + 32usize))).eqv(Lane::splat(b));
        let mut h2: Lane<32> = (Lane::<32>::load(d, (at + 64usize))).eqv(Lane::splat(b));
        let mut h3: Lane<32> = (Lane::<32>::load(d, (at + 96usize))).eqv(Lane::splat(b));
        if (((h0 | h1) | (h2 | h3)).bitmask() != 0u32) {
            let mut m0: usize =
                (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
            if (m0 != 0usize) {
                return (at + ((m0).trailing_zeros() as usize));
            };
            let mut m1: usize =
                (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32usize));
            return ((at + 64usize) + ((m1).trailing_zeros() as usize));
        };
        at = (at + 128usize);
    };
    std_bytes_find_byte(&(d), at, to, b)
}

// pkg/regex/prefilter.blood:402
#[inline]
pub fn pf_scan_byte(
    mut d: &[u8],
    mut from: usize,
    mut to: usize,
    mut b: u8,
    mut fold: bool,
) -> usize {
    let mut mask: u8 = if fold { 32u8 } else { 0u8 };
    if (from >= to) {
        return to;
    };
    if (((d)[from] | mask) == b) {
        return from;
    };
    let mut at: usize = (from + 1);
    if ((to - at) >= 128usize) {
        return pf_scan_byte_far(d, at, to, b, fold);
    };
    let mut pat: usize = ((b as usize) * PF_SWAR_LO);
    let mut cm: usize = if fold { PF_SWAR_CASE } else { 0usize };
    while ((to - at) >= 8usize) {
        let mut x: usize = ((std_bytes_load_u64_le(d, at) | cm) ^ pat);
        let mut h: usize = (((x - PF_SWAR_LO) & !(x)) & PF_SWAR_HI);
        if (h != 0usize) {
            return (at + (((h).trailing_zeros() as usize) >> 3));
        };
        at = (at + 8usize);
    }
    while (at < to) {
        if (((d)[at] | mask) == b) {
            return at;
        };
        at = (at + 1);
    }
    to
}

// pkg/regex/prefilter.blood:427
#[inline]
pub fn inner_pair_ctx_ok(
    mut d: &[u8],
    mut p: usize,
    mut gap: usize,
    mut min_before: usize,
    mut min_after2: usize,
    mut prev: ByteMask,
    mut next: ByteMask,
    mut prev2: ByteMask,
    mut next2: ByteMask,
) -> bool {
    (((((min_before == 0) || ByteMask_allows(prev, (d)[(p - 1)]))
        && ByteMask_allows(next, (d)[(p + 1)]))
        && ByteMask_allows(prev2, (d)[((p + gap) - 1)]))
        && ((min_after2 == 0) || ByteMask_allows(next2, (d)[((p + gap) + 1)])))
}

// pkg/regex/prefilter.blood:441
#[cold]
pub fn inner_pair_first_in_mask(
    mut d: &[u8],
    mut base: usize,
    mut end_p: usize,
    mut gap: usize,
    mut min_before: usize,
    mut min_after2: usize,
    mut prev: ByteMask,
    mut next: ByteMask,
    mut prev2: ByteMask,
    mut next2: ByteMask,
    mut mask_in: usize,
) -> usize {
    let mut mask: usize = mask_in;
    while (mask != 0usize) {
        let mut tz: usize = ((mask).trailing_zeros() as usize);
        if (tz >= (end_p - base)) {
            return d.len();
        };
        let mut p: usize = (base + tz);
        if inner_pair_ctx_ok(d, p, gap, min_before, min_after2, prev, next, prev2, next2) {
            return p;
        };
        mask = (mask).clear_lowest();
    }
    d.len()
}

// pkg/regex/prefilter.blood:467
pub fn inner_pair_find(
    mut d: &[u8],
    mut from: usize,
    mut b1: u8,
    mut fold1: bool,
    mut b2: u8,
    mut fold2: bool,
    mut gap: usize,
    mut pick2: bool,
    mut min_before: usize,
    mut min_after2: usize,
    mut prev: ByteMask,
    mut next: ByteMask,
    mut prev2: ByteMask,
    mut next2: ByteMask,
) -> usize {
    let mut avail: usize = (d.len() - from);
    if ((((gap == 0usize) || (min_before >= avail)) || ((avail - min_before) <= gap))
        || (((avail - min_before) - gap) <= min_after2))
    {
        return d.len();
    };
    let mut start_p: usize = (from + min_before);
    let mut end_p: usize = ((d.len() - gap) - min_after2);
    let mut starts: usize = (end_p - start_p);
    let mut at: usize = 0usize;
    if (starts >= 32usize) {
        let mut a: &[u8] = (&(d)[start_p..end_p]);
        let mut b: &[u8] = (&(d)[(start_p + gap)..(end_p + gap)]);
        if (a.len() == starts) && (b.len() == starts) {
            let mut vm1: Lane<32> = Lane::<32>::splat(if fold1 { 32u8 } else { 0u8 });
            let mut vc1: Lane<32> = Lane::<32>::splat(b1);
            let mut vm2: Lane<32> = Lane::<32>::splat(if fold2 { 32u8 } else { 0u8 });
            let mut vc2: Lane<32> = Lane::<32>::splat(b2);
            if (starts >= 128usize) {
                let mut lim128: usize = (starts - 128usize);
                while (at <= lim128) {
                    let mut h0: Lane<32> = (((Lane::<32>::load(a, at) | vm1).eqv(vc1))
                        & ((Lane::<32>::load(b, at) | vm2).eqv(vc2)));
                    let mut h1: Lane<32> = (((Lane::<32>::load(a, (at + 32usize)) | vm1).eqv(vc1))
                        & ((Lane::<32>::load(b, (at + 32usize)) | vm2).eqv(vc2)));
                    let mut h2: Lane<32> = (((Lane::<32>::load(a, (at + 64usize)) | vm1).eqv(vc1))
                        & ((Lane::<32>::load(b, (at + 64usize)) | vm2).eqv(vc2)));
                    let mut h3: Lane<32> = (((Lane::<32>::load(a, (at + 96usize)) | vm1).eqv(vc1))
                        & ((Lane::<32>::load(b, (at + 96usize)) | vm2).eqv(vc2)));
                    if (((h0 | h1) | (h2 | h3)).bitmask() != 0u32) {
                        let mut ma: usize =
                            (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
                        if (ma != 0usize) {
                            let mut hit: usize = inner_pair_first_in_mask(
                                d,
                                (start_p + at),
                                end_p,
                                gap,
                                min_before,
                                min_after2,
                                prev,
                                next,
                                prev2,
                                next2,
                                ma,
                            );
                            if (hit < d.len()) {
                                return hit;
                            };
                        };
                        let mut mb: usize =
                            (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32usize));
                        if (mb != 0usize) {
                            let mut hit: usize = inner_pair_first_in_mask(
                                d,
                                ((start_p + at) + 64usize),
                                end_p,
                                gap,
                                min_before,
                                min_after2,
                                prev,
                                next,
                                prev2,
                                next2,
                                mb,
                            );
                            if (hit < d.len()) {
                                return hit;
                            };
                        };
                    };
                    at += 128usize;
                }
            };
            if (at >= starts) {
                return d.len();
            };
            if ((starts - at) >= 64usize) {
                let mut h0: Lane<32> = (((Lane::<32>::load(a, at) | vm1).eqv(vc1))
                    & ((Lane::<32>::load(b, at) | vm2).eqv(vc2)));
                let mut h1: Lane<32> = (((Lane::<32>::load(a, (at + 32usize)) | vm1).eqv(vc1))
                    & ((Lane::<32>::load(b, (at + 32usize)) | vm2).eqv(vc2)));
                if ((h0 | h1).bitmask() != 0u32) {
                    let mut mask: usize =
                        (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
                    let mut hit: usize = inner_pair_first_in_mask(
                        d,
                        (start_p + at),
                        end_p,
                        gap,
                        min_before,
                        min_after2,
                        prev,
                        next,
                        prev2,
                        next2,
                        mask,
                    );
                    if (hit < d.len()) {
                        return hit;
                    };
                };
                at += 64usize;
                if (at >= starts) {
                    return d.len();
                };
            };
            if ((starts - at) >= 32usize) {
                let mut pm: u32 = (((Lane::<32>::load(a, at) | vm1).eqv(vc1))
                    & ((Lane::<32>::load(b, at) | vm2).eqv(vc2)))
                .bitmask();
                if (pm != 0u32) {
                    let mut hit: usize = inner_pair_first_in_mask(
                        d,
                        (start_p + at),
                        end_p,
                        gap,
                        min_before,
                        min_after2,
                        prev,
                        next,
                        prev2,
                        next2,
                        (pm as usize),
                    );
                    if (hit < d.len()) {
                        return hit;
                    };
                };
                at += 32usize;
                if (at >= starts) {
                    return d.len();
                };
            };
        };
    };
    let mut sb: u8 = if pick2 { b2 } else { b1 };
    let mut sf: bool = if pick2 { fold2 } else { fold1 };
    let mut ob: u8 = if pick2 { b1 } else { b2 };
    let mut om: u8 = if pick2 {
        if fold1 { 32u8 } else { 0u8 }
    } else {
        if fold2 { 32u8 } else { 0u8 }
    };
    let mut soff: usize = if pick2 { gap } else { 0usize };
    let mut ooff: usize = if pick2 { 0usize } else { gap };
    let mut end_s: usize = (end_p + soff);
    let mut scan: usize = ((start_p + at) + soff);
    while (scan < end_s) {
        let mut hs: usize = pf_scan_byte(d, scan, end_s, sb, sf);
        if (hs >= end_s) {
            return d.len();
        };
        let mut p: usize = (hs - soff);
        if (((d)[(p + ooff)] | om) == ob)
            && inner_pair_ctx_ok(d, p, gap, min_before, min_after2, prev, next, prev2, next2)
        {
            return p;
        };
        scan = (hs + 1usize);
    }
    d.len()
}

// pkg/regex/prefilter.blood:556
pub fn inner_find_hit(mut inner: InnerSkip, mut d: &[u8], mut from: usize) -> usize {
    match inner {
        InnerSkip::None => from,
        InnerSkip::Byte {
            b: b,
            fold: fold,
            min_before: min_before,
            min_after: min_after,
            prev: prev,
            next: next,
            ..
        } => {
            let mut avail: usize = (d.len() - from);
            if ((min_before >= avail) || ((avail - min_before) <= min_after)) {
                return d.len();
            };
            let mut end_p: usize = (d.len() - min_after);
            let mut scan: usize = (from + min_before);
            while (scan < end_p) {
                let mut hit: usize = pf_scan_byte(d, scan, end_p, b, fold);
                if (hit >= end_p) {
                    return d.len();
                };
                if ((min_before == 0) || ByteMask_allows(prev, (d)[(hit - 1)]))
                    && ((min_after == 0) || ByteMask_allows(next, (d)[(hit + 1)]))
                {
                    return hit;
                };
                scan = (hit + 1);
            }
            d.len()
        }
        InnerSkip::Pair {
            b1: b1,
            fold1: fold1,
            b2: b2,
            fold2: fold2,
            gap: gap,
            pick2: pick2,
            min_before: min_before,
            min_after2: min_after2,
            prev: prev,
            next: next,
            prev2: prev2,
            next2: next2,
            ..
        } => inner_pair_find(
            d, from, b1, fold1, b2, fold2, gap, pick2, min_before, min_after2, prev, next, prev2,
            next2,
        ),
    }
}

// pkg/regex/prefilter.blood:584
#[inline]
pub fn rfind_nl_after(mut d: &[u8], mut floor: usize, mut hit: usize) -> usize {
    let mut p: usize = hit;
    while ((p - floor) >= 32usize) {
        let mut base: usize = (p - 32usize);
        let mut pm: u32 = ((Lane::<32>::load(d, base)).eqv(Lane::splat(10u8))).bitmask();
        if (pm != 0u32) {
            return ((base + 32usize) - ((pm).leading_zeros() as usize));
        };
        p = base;
    }
    while (p > floor) {
        p = (p - 1);
        if ((d)[p] == 10u8) {
            return (p + 1);
        };
    }
    floor
}

// pkg/regex/prefilter.blood:601
#[inline(always)]
pub fn inner_min_before(mut inner: InnerSkip) -> usize {
    match inner {
        InnerSkip::None => 0,
        InnerSkip::Byte {
            min_before: min_before,
            ..
        } => min_before,
        InnerSkip::Pair {
            min_before: min_before,
            ..
        } => min_before,
    }
}

// pkg/regex/prefilter.blood:613
#[inline]
pub fn align_utf8_floor(mut d: &[u8], mut from: usize, mut floor: usize) -> usize {
    let mut p: usize = floor;
    let mut steps: usize = 0;
    while (p > from) && (p < d.len()) && (((d)[p] & 192u8) == 128u8) && (steps < 3) {
        p = (p - 1);
        steps = (steps + 1);
    }
    p
}

// pkg/regex/prefilter.blood:628
#[inline]
pub fn inner_start_floor(
    mut inner: InnerSkip,
    mut d: &[u8],
    mut from: usize,
    mut hit: usize,
) -> usize {
    match inner {
        InnerSkip::None => from,
        InnerSkip::Byte {
            max_before: max_before,
            line_bound: line_bound,
            before: before,
            use_before: use_before,
            ..
        }
        | InnerSkip::Pair {
            max_before: max_before,
            line_bound: line_bound,
            before: before,
            use_before: use_before,
            ..
        } => {
            let mut cap: usize =
                if !(line_bound) && (hit > max_before) && ((hit - max_before) > from) {
                    (hit - max_before)
                } else {
                    from
                };
            if use_before {
                let mut p: usize = hit;
                while (p > cap) && ByteMask_allows(before, (d)[(p - 1usize)]) {
                    p = (p - 1usize);
                }
                return if (p > from) && (p < d.len()) && (((d)[p] & 192u8) == 128u8) {
                    align_utf8_floor(d, from, p)
                } else {
                    p
                };
            };
            if !(line_bound) {
                if (cap > from) {
                    align_utf8_floor(d, from, cap)
                } else {
                    from
                }
            } else {
                rfind_nl_after(d, from, hit)
            }
        }
    }
}

// pkg/regex/prefilter.blood:664
#[inline]
pub fn inner_ready(mut inner: InnerSkip, mut d: &[u8], mut from: usize) -> bool {
    match inner {
        InnerSkip::None => false,
        InnerSkip::Byte {
            line_bound: line_bound,
            b: b,
            fold: fold,
            ..
        } => {
            if !(line_bound) {
                return true;
            };
            let mut freq: usize = entry_freq(b, fold);
            if (freq <= 16) {
                return (((d).len() - from) >= 32);
            };
            if (((d).len() - from) < 128) {
                return false;
            };
            ((freq <= 250) || (pf_scan_byte(d, from, (from + 128), b, fold) == (from + 128)))
        }
        InnerSkip::Pair {
            line_bound: line_bound,
            ..
        } => (!(line_bound) || (((d).len() - from) >= 128)),
    }
}

// pkg/regex/prefilter.blood:679
pub fn prefer_inner(mut lead: LeadSkip, mut inner: InnerSkip) -> bool {
    match inner {
        InnerSkip::Byte {
            min_before: min_before,
            max_before: max_before,
            ..
        }
        | InnerSkip::Pair {
            min_before: min_before,
            max_before: max_before,
            ..
        } => {
            if (min_before >= PREFILTER_MAX_REQS) && (min_before == max_before) {
                return true;
            };
        }
        InnerSkip::None => return false,
    };
    match lead {
        LeadSkip::None => true,
        LeadSkip::Byte3 { .. } => true,
        LeadSkip::Fold {
            full: full,
            o1: o1,
            o2: o2,
            ..
        } => (!(full) && (o1 == o2)),
        LeadSkip::Exact { .. } => false,
    }
}

// pkg/regex/prefilter.blood:696
pub fn skip_from_ascii_mask(mut lo_mask: usize, mut hi_mask: usize) -> SkipKind {
    let mut cnt: usize = 0;
    let mut b0: u8 = 0u8;
    let mut b1: u8 = 0u8;
    let mut b2: u8 = 0u8;
    let mut lo: u8 = 128u8;
    let mut hi: u8 = 0u8;
    for b in 0..128 {
        let mut on: bool = if (b < 64) {
            (((lo_mask >> b) & 1usize) != 0)
        } else {
            (((hi_mask >> (b - 64)) & 1usize) != 0)
        };
        if on {
            let mut bu: u8 = (b as u8);
            if (cnt == 0) {
                b0 = bu;
                lo = bu;
            } else if (cnt == 1) {
                b1 = bu;
            } else if (cnt == 2) {
                b2 = bu;
            };
            hi = bu;
            cnt = (cnt + 1);
        };
    }
    if (cnt == 0) {
        return SkipKind::None;
    };
    if (cnt == 1) {
        return SkipKind::Byte { b: b0 };
    };
    if (cnt == 2) {
        return SkipKind::Byte2 { a: b0, b: b1 };
    };
    if (cnt == 3) {
        return SkipKind::Byte3 {
            a: b0,
            b: b1,
            c: b2,
        };
    };
    if (lo_mask == 0) && ((cnt == 4) || (cnt == 6)) {
        let mut up: usize = ((hi_mask >> 1) & 0x3ff_ffffusize);
        let mut dn: usize = ((hi_mask >> 33) & 0x3ff_ffffusize);
        let mut only_alpha: bool =
            ((hi_mask & !((0x3ff_ffffusize << 1) | (0x3ff_ffffusize << 33))) == 0);
        if only_alpha && (up == dn) {
            let mut fc: usize = 0;
            let mut f0: u8 = 0u8;
            let mut f1: u8 = 0u8;
            let mut f2: u8 = 0u8;
            for k in 0..26 {
                if (((dn >> k) & 1usize) != 0) {
                    let mut ch: u8 = ((97 + k) as u8);
                    if (fc == 0) {
                        f0 = ch;
                    } else if (fc == 1) {
                        f1 = ch;
                    } else {
                        f2 = ch;
                    };
                    fc = (fc + 1);
                };
            }
            if (fc == 2) {
                return SkipKind::Fold2 { a: f0, b: f1 };
            };
            if (fc == 3) {
                return SkipKind::Fold3 {
                    a: f0,
                    b: f1,
                    c: f2,
                };
            };
        };
    };
    if ((hi).wrapping_sub(lo) <= 32u8) {
        SkipKind::Range {
            lo: lo,
            span: (hi).wrapping_sub(lo),
        }
    } else {
        SkipKind::None
    }
}

// pkg/regex/prefilter.blood:740
#[inline]
pub fn edge_to_ascii_skip(mut em: EdgeMask) -> SkipKind {
    if (!(em.ne) || em.mask.wide) {
        return SkipKind::None;
    };
    skip_from_ascii_mask(em.mask.lo, em.mask.hi)
}

// pkg/regex/prefilter.blood:746
pub fn extract_ast_skip(mut parsed: &Parsed) -> SkipKind {
    edge_to_ascii_skip(pf_edge(
        &((*parsed).parts),
        &((*parsed).sets),
        (*parsed).root,
        EdgeSide::First,
        0,
    ))
}

// pkg/regex/prefilter.blood:754
#[inline]
pub fn skip_hits_byte(mut skip: SkipKind, mut v: u8) -> bool {
    match skip {
        SkipKind::None => true,
        SkipKind::Byte { b: b } => (v == b),
        SkipKind::Byte2 { a: a, b: b } => ((v == a) || (v == b)),
        SkipKind::Byte3 { a: a, b: b, c: c } => (((v == a) || (v == b)) || (v == c)),
        SkipKind::Fold2 { a: a, b: b } => {
            let mut lv: u8 = (v | 32u8);
            ((lv == a) || (lv == b))
        }
        SkipKind::Fold3 { a: a, b: b, c: c } => {
            let mut lv: u8 = (v | 32u8);
            (((lv == a) || (lv == b)) || (lv == c))
        }
        SkipKind::Range { lo: lo, span: span } => ((v - lo) <= span),
    }
}

// pkg/regex/prefilter.blood:769
#[inline]
pub fn skip_next(mut skip: SkipKind, mut d: &[u8], mut from: usize) -> usize {
    match skip {
        SkipKind::None => from,
        SkipKind::Byte { b: b } => std_bytes_find_byte(&(d), from, d.len(), b),
        SkipKind::Byte2 { a: a, b: b } => std_bytes_find_byte3(&(d), from, d.len(), a, b, b),
        SkipKind::Byte3 { a: a, b: b, c: c } => std_bytes_find_byte3(&(d), from, d.len(), a, b, c),
        SkipKind::Fold2 { a: a, b: b } => skip_fold3(d, from, a, b, b),
        SkipKind::Fold3 { a: a, b: b, c: c } => skip_fold3(d, from, a, b, c),
        SkipKind::Range { lo: lo, span: span } => skip_range(d, from, lo, span),
    }
}
