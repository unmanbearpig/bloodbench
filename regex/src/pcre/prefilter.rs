// Ported from pkg/regex/pcre/prefilter.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pcre/prefilter.blood:14
pub const PCRE_MAX_RUNS: usize = 32;

// pkg/regex/pcre/prefilter.blood:17
pub const PCRE_MAX_ALT_LITS: usize = 8;

// pkg/regex/pcre/prefilter.blood:20
#[derive(Clone, Debug, PartialEq)]
pub struct PcreLitSpec {
    pub bytes: Vec<u8>,
    pub fmask: usize,
    pub o1: usize,
    pub c1: u8,
    pub m1: u8,
    pub o2: usize,
    pub c2: u8,
    pub m2: u8,
    pub any_fold: bool,
    pub has_nl: bool,
    pub has_cr: bool,
    pub score: usize,
    pub pre: ByteMask,
    pub pre_ne: bool,
}

// pkg/regex/pcre/prefilter.blood:40
#[derive(Clone, Debug, PartialEq)]
pub enum PcreBufPf {
    None,
    Lit1 {
        req: PcreLitSpec,
        at_line_start: bool,
    },
    Lit2 {
        req1: PcreLitSpec,
        req2: PcreLitSpec,
        at_line_start: bool,
    },
    AltLits {
        lits: Vec<PcreLitSpec>,
        any_nl: bool,
        any_cr: bool,
    },
    StartSkip {
        kind: SkipKind,
    },
}

// pkg/regex/pcre/prefilter.blood:67
#[derive(Clone, Debug, PartialEq)]
pub enum PcreStartScan {
    None,
    Lit {
        lit: PcreLitSpec,
        behind_shift: usize,
    },
    Skip {
        kind: SkipKind,
    },
    WordStart {
        word_set_id: u32,
    },
}

// pkg/regex/pcre/prefilter.blood:87
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PcrePosMasks {
    pub len: u8,
    pub m0: ByteMask,
    pub m1: ByteMask,
    pub m2: ByteMask,
    pub m3: ByteMask,
}

// pkg/regex/pcre/prefilter.blood:96
#[derive(Clone, Debug, PartialEq)]
pub struct PcrePlan {
    pub start_scan: PcreStartScan,
    pub start_mask: ByteMask,
    pub pos_masks: PcrePosMasks,
    pub min_match_bytes: usize,
    pub min_behind_bytes: usize,
    pub min_line_bytes: usize,
    pub buf_pf: PcreBufPf,
    pub anchor: PcreRunAnchor,
}

// pkg/regex/pcre/prefilter.blood:111
#[derive(Clone, Debug, PartialEq)]
pub struct PcreRunAnchor {
    pub ok: bool,
    pub use_lit: bool,
    pub lit: PcreLitSpec,
    pub x_set: u32,
    pub has_gap: bool,
    pub gap_set: u32,
    pub follow_mask: ByteMask,
    pub run_skip_ok: bool,
}

// pkg/regex/pcre/prefilter.blood:123
pub fn pcre_run_anchor_none() -> PcreRunAnchor {
    PcreRunAnchor {
        ok: false,
        use_lit: false,
        lit: pcre_lit_finish(Vec::<u8>::new(), 0),
        x_set: 0,
        has_gap: false,
        gap_set: 0,
        follow_mask: MASK_ANY,
        run_skip_ok: false,
    }
}

// pkg/regex/pcre/prefilter.blood:137
pub fn pcre_lit_finish(mut bytes: Vec<u8>, mut fmask: usize) -> PcreLitSpec {
    let mut probes = literal_probes(&((bytes).as_slice()), fmask, LiteralUse::Probe);
    PcreLitSpec {
        bytes: bytes.clone(),
        fmask: fmask,
        o1: probes.o1,
        c1: probes.c1,
        m1: probes.m1,
        o2: probes.o2,
        c2: probes.c2,
        m2: probes.m2,
        any_fold: (fmask != 0),
        has_nl: probes.has_nl,
        has_cr: probes.has_cr,
        score: probes.score,
        pre: MASK_ANY,
        pre_ne: false,
    }
}

// pkg/regex/pcre/prefilter.blood:148
pub fn pcre_lit_clone(mut lit: &PcreLitSpec) -> PcreLitSpec {
    PcreLitSpec {
        bytes: ((*lit).bytes).clone(),
        fmask: (*lit).fmask,
        o1: (*lit).o1,
        c1: (*lit).c1,
        m1: (*lit).m1,
        o2: (*lit).o2,
        c2: (*lit).c2,
        m2: (*lit).m2,
        any_fold: (*lit).any_fold,
        has_nl: (*lit).has_nl,
        has_cr: (*lit).has_cr,
        score: (*lit).score,
        pre: (*lit).pre,
        pre_ne: (*lit).pre_ne,
    }
}

// pkg/regex/pcre/prefilter.blood:169
#[inline]
pub fn pcre_exact_holds(mut d: &[u8], mut at: usize, mut bv: &[u8]) -> bool {
    (((at <= d.len()) && ((d.len() - at) >= bv.len())) && lead_exact_eq(d, at, bv))
}

// pkg/regex/pcre/prefilter.blood:174
pub fn pcre_next_byte256(mut a: &[u8], mut from: usize, mut c: u8) -> usize {
    let mut n: usize = a.len();
    if (from >= n) {
        return n;
    };
    let mut at: usize = from;
    let mut vc: Lane<32> = Lane::<32>::splat(c);
    if ((n - at) >= 32) {
        let mut pm0: u32 = ((Lane::<32>::load(a, at)).eqv(vc)).bitmask();
        if (pm0 != 0) {
            return (at + ((pm0 as usize).trailing_zeros() as usize));
        };
        at += 32;
    };
    if (n >= 256) && (at <= (n - 256)) {
        let mut lim256: usize = (n - 256);
        while (at <= lim256) {
            let mut h0: Lane<32> = (Lane::<32>::load(a, at)).eqv(vc);
            let mut h1: Lane<32> = (Lane::<32>::load(a, (at + 32))).eqv(vc);
            let mut h2: Lane<32> = (Lane::<32>::load(a, (at + 64))).eqv(vc);
            let mut h3: Lane<32> = (Lane::<32>::load(a, (at + 96))).eqv(vc);
            let mut h4: Lane<32> = (Lane::<32>::load(a, (at + 128))).eqv(vc);
            let mut h5: Lane<32> = (Lane::<32>::load(a, (at + 160))).eqv(vc);
            let mut h6: Lane<32> = (Lane::<32>::load(a, (at + 192))).eqv(vc);
            let mut h7: Lane<32> = (Lane::<32>::load(a, (at + 224))).eqv(vc);
            if ((((h0 | h1) | (h2 | h3)) | ((h4 | h5) | (h6 | h7))).bitmask() != 0) {
                let mut m01: usize =
                    (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32));
                if (m01 != 0) {
                    return (at + ((m01).trailing_zeros() as usize));
                };
                let mut m23: usize =
                    (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32));
                if (m23 != 0) {
                    return ((at + 64) + ((m23).trailing_zeros() as usize));
                };
                let mut m45: usize =
                    (((h4).bitmask() as usize) | (((h5).bitmask() as usize) << 32));
                if (m45 != 0) {
                    return ((at + 128) + ((m45).trailing_zeros() as usize));
                };
                let mut m67: usize =
                    (((h6).bitmask() as usize) | (((h7).bitmask() as usize) << 32));
                return ((at + 192) + ((m67).trailing_zeros() as usize));
            };
            at += 256;
        }
    };
    while ((n - at) >= 32) {
        let mut pm: u32 = ((Lane::<32>::load(a, at)).eqv(vc)).bitmask();
        if (pm != 0) {
            return (at + ((pm as usize).trailing_zeros() as usize));
        };
        at += 32;
    }
    while (at < n) {
        if ((a)[at] == c) {
            return at;
        };
        at += 1;
    }
    n
}

// pkg/regex/pcre/prefilter.blood:221
pub fn pcre_next_pair128(
    mut a: &[u8],
    mut b: &[u8],
    mut from: usize,
    mut c1: u8,
    mut c2: u8,
) -> usize {
    let mut n: usize = a.len();
    if ((b.len() != n) || (from >= n)) {
        return n;
    };
    let mut at: usize = from;
    let mut vc1: Lane<32> = Lane::<32>::splat(c1);
    let mut vc2: Lane<32> = Lane::<32>::splat(c2);
    if ((n - at) >= 32) {
        let mut pm0: u32 =
            (((Lane::<32>::load(a, at)).eqv(vc1)) & ((Lane::<32>::load(b, at)).eqv(vc2))).bitmask();
        if (pm0 != 0) {
            return (at + ((pm0 as usize).trailing_zeros() as usize));
        };
        at += 32;
    };
    if (n >= 128) && (at <= (n - 128)) {
        let mut lim128: usize = (n - 128);
        while (at <= lim128) {
            let mut h0: Lane<32> =
                (((Lane::<32>::load(a, at)).eqv(vc1)) & ((Lane::<32>::load(b, at)).eqv(vc2)));
            let mut h1: Lane<32> = (((Lane::<32>::load(a, (at + 32))).eqv(vc1))
                & ((Lane::<32>::load(b, (at + 32))).eqv(vc2)));
            let mut h2: Lane<32> = (((Lane::<32>::load(a, (at + 64))).eqv(vc1))
                & ((Lane::<32>::load(b, (at + 64))).eqv(vc2)));
            let mut h3: Lane<32> = (((Lane::<32>::load(a, (at + 96))).eqv(vc1))
                & ((Lane::<32>::load(b, (at + 96))).eqv(vc2)));
            if (((h0 | h1) | (h2 | h3)).bitmask() != 0) {
                let mut lo: usize = (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32));
                if (lo != 0) {
                    return (at + ((lo).trailing_zeros() as usize));
                };
                let mut hi: usize = (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32));
                return ((at + 64) + ((hi).trailing_zeros() as usize));
            };
            at += 128;
        }
    };
    while ((n - at) >= 32) {
        let mut pm: u32 =
            (((Lane::<32>::load(a, at)).eqv(vc1)) & ((Lane::<32>::load(b, at)).eqv(vc2))).bitmask();
        if (pm != 0) {
            return (at + ((pm as usize).trailing_zeros() as usize));
        };
        at += 32;
    }
    while (at < n) {
        if ((a)[at] == c1) && ((b)[at] == c2) {
            return at;
        };
        at += 1;
    }
    n
}

// pkg/regex/pcre/prefilter.blood:261
pub fn pcre_exact_lit_find(mut lit: &PcreLitSpec, mut d: &[u8], mut from: usize) -> usize {
    let mut bv: &[u8] = ((*lit).bytes).as_slice();
    let mut m: usize = bv.len();
    if ((from >= d.len()) || ((d.len() - from) < m)) {
        return d.len();
    };
    if (((*lit).o1 >= m) || ((*lit).o2 >= m)) {
        return std_bytes_find(d, from, d.len(), bv);
    };
    let mut starts: usize = (((d.len() - from) - m) + 1);
    let mut a: &[u8] = (&(d)[(from + (*lit).o1)..((from + (*lit).o1) + starts)]);
    if (a.len() != starts) {
        return std_bytes_find(d, from, d.len(), bv);
    };
    let mut at: usize = 0;
    if (starts >= 2048) {
        let mut fp: usize = 0;
        while (at < starts) {
            let mut hit: usize = pcre_next_byte256(a, at, (*lit).c1);
            if (hit >= starts) {
                return d.len();
            };
            if pcre_exact_holds(d, (from + hit), bv) {
                return (from + hit);
            };
            fp += 1;
            at = (hit + 1);
            if (fp >= 8) && (at < (fp * 2048)) {
                break;
            };
        }
    };
    if ((*lit).o1 == (*lit).o2) {
        while (at < starts) {
            let mut hit: usize = pcre_next_byte256(a, at, (*lit).c1);
            if (hit >= starts) {
                return d.len();
            };
            if pcre_exact_holds(d, (from + hit), bv) {
                return (from + hit);
            };
            at = (hit + 1);
        }
        return d.len();
    };
    let mut b: &[u8] = (&(d)[(from + (*lit).o2)..((from + (*lit).o2) + starts)]);
    if (b.len() != starts) {
        return std_bytes_find(d, from, d.len(), bv);
    };
    while (at < starts) {
        let mut hit: usize = pcre_next_pair128(a, b, at, (*lit).c1, (*lit).c2);
        if (hit >= starts) {
            return d.len();
        };
        if pcre_exact_holds(d, (from + hit), bv) {
            return (from + hit);
        };
        at = (hit + 1);
    }
    d.len()
}

// pkg/regex/pcre/prefilter.blood:303
#[inline]
pub fn pcre_lit_find(mut lit: &PcreLitSpec, mut d: &[u8], mut from: usize) -> usize {
    let mut bv: &[u8] = ((*lit).bytes).as_slice();
    if (bv.len() == 0) {
        return if (from <= d.len()) { from } else { d.len() };
    };
    if ((from >= d.len()) || ((d.len() - from) < bv.len())) {
        return d.len();
    };
    if !((*lit).any_fold) {
        if (bv.len() == 1) {
            std_bytes_find_byte(&(d), from, d.len(), (bv)[0])
        } else {
            pcre_exact_lit_find(&(*lit), d, from)
        }
    } else {
        lead_fold_next(
            d,
            from,
            bv,
            (*lit).o1,
            (*lit).c1,
            (*lit).m1,
            (*lit).o2,
            (*lit).c2,
            (*lit).m2,
            (*lit).fmask,
        )
    }
}

// pkg/regex/pcre/prefilter.blood:320
#[inline]
pub fn pcre_lit_holds_at(mut lit: &PcreLitSpec, mut d: &[u8], mut at: usize) -> bool {
    let mut bv: &[u8] = ((*lit).bytes).as_slice();
    if ((at > d.len()) || ((d.len() - at) < bv.len())) {
        return false;
    };
    if !((*lit).any_fold) {
        pcre_exact_holds(d, at, bv)
    } else {
        eq_fold_lit(d, at, bv, (*lit).fmask)
    }
}

// pkg/regex/pcre/prefilter.blood:331
pub fn PcreMatcher_min_line_bytes(mut m: &PcreMatcher) -> usize {
    (*m).plan.min_line_bytes
}

// pkg/regex/pcre/prefilter.blood:336
pub fn PcreMatcher_has_buf_prefilter(mut m: &PcreMatcher, mut crlf: bool) -> bool {
    match (*m).plan.buf_pf.clone() {
        PcreBufPf::None => false,
        PcreBufPf::Lit1 { req: req, .. } => (!(req.has_nl) && (!(crlf) || !(req.has_cr))),
        PcreBufPf::Lit2 {
            req1: req1,
            req2: req2,
            ..
        } => {
            ((!(req1.has_nl) && !(req2.has_nl)) && (!(crlf) || (!(req1.has_cr) && !(req2.has_cr))))
        }
        PcreBufPf::AltLits {
            any_nl: any_nl,
            any_cr: any_cr,
            ..
        } => (!(any_nl) && (!(crlf) || !(any_cr))),
        PcreBufPf::StartSkip { .. } => true,
    }
}

// pkg/regex/pcre/prefilter.blood:347
pub fn PcreMatcher_buf_candidate_is_start(mut m: &PcreMatcher) -> bool {
    (!((*m).has_start_search) && (matches!((*m).plan.buf_pf, PcreBufPf::StartSkip { .. })))
}

// pkg/regex/pcre/prefilter.blood:352
pub fn PcreMatcher_buf_prefilter_needs_scratch(mut m: &PcreMatcher) -> bool {
    matches!((*m).plan.buf_pf, PcreBufPf::AltLits { .. })
}

// pkg/regex/pcre/prefilter.blood:356
pub fn pcre_next_line(mut data: &[u8], mut at: usize, mut crlf: bool) -> usize {
    let mut end = if crlf {
        std_bytes_find_byte2(&(data), at, data.len(), b'\r', b'\n')
    } else {
        std_bytes_find_byte(&(data), at, data.len(), b'\n')
    };
    if (end == data.len()) {
        return end;
    };
    if crlf && ((data)[end] == b'\r') && ((end + 1) < data.len()) && ((data)[(end + 1)] == b'\n') {
        (end + 2)
    } else {
        (end + 1)
    }
}

// pkg/regex/pcre/prefilter.blood:368
pub fn PcreMatcher_find_buf_candidate_fast(
    mut m: &PcreMatcher,
    mut data: &[u8],
    mut from: usize,
    mut crlf: bool,
) -> usize {
    if (from >= data.len()) {
        return data.len();
    };
    match (*m).plan.buf_pf.clone() {
        PcreBufPf::None | PcreBufPf::AltLits { .. } => from,
        PcreBufPf::Lit1 {
            req: req,
            at_line_start: at_line_start,
        }
        | PcreBufPf::Lit2 {
            req1: req,
            at_line_start: at_line_start,
            ..
        } => {
            let mut cur: usize = from;
            while (cur < data.len()) {
                let mut p: usize = pcre_lit_find(&(req), data, cur);
                if (p >= data.len()) {
                    return data.len();
                };
                if (*m).plan.anchor.use_lit && !(pcre_lit_pre_ok(&(req), data, p)) {
                    cur = (p + 1);
                    continue;
                };
                if at_line_start && !(pike_assertion(AssertKind::StartLine { crlf: crlf }, data, p))
                {
                    cur = pcre_next_line(data, p, crlf);
                    continue;
                };
                return p;
            }
            data.len()
        }
        PcreBufPf::StartSkip { kind: kind } => {
            let mut cur: usize = from;
            let mut pm: PcrePosMasks = (*m).plan.pos_masks;
            let mut min_m: usize = (*m).plan.min_match_bytes;
            while (cur < data.len()) {
                let mut p: usize = skip_next(kind, data, cur);
                if (p >= data.len()) {
                    return data.len();
                };
                if (*m).anchored && !(pike_assertion(AssertKind::StartLine { crlf: crlf }, data, p))
                {
                    cur = pcre_next_line(data, p, crlf);
                    continue;
                };
                if ((data.len() - p) < min_m) {
                    return data.len();
                };
                if (pm.len >= 2u8) && !(pcre_pos_masks_ok(pm, data, p)) {
                    cur = (p + 1);
                    continue;
                };
                return p;
            }
            data.len()
        }
    }
}

// pkg/regex/pcre/prefilter.blood:415
pub fn pcre_alt_lits_next(
    mut lits: &Vec<PcreLitSpec>,
    mut data: &[u8],
    mut from: usize,
    mut sc: &mut PcreScratch,
) -> usize {
    let mut first = if ((*sc).alt_first < (*lits).len()) {
        (*sc).alt_first
    } else {
        0
    };
    if pcre_lit_holds_at(&((*lits)[first]), data, from) {
        return from;
    };
    let mut cur = from;
    while (cur < data.len()) {
        let mut stop = if ((data.len() - cur) > 4096) {
            (cur + 4096)
        } else {
            data.len()
        };
        let mut best = stop;
        for j in 0..(*lits).len() {
            let mut i = if (j == 0) {
                first
            } else if (j == first) {
                0
            } else {
                j
            };
            let mut extra = ((((*lits)[i]).bytes).len() - 1);
            let mut end = if ((data.len() - best) < extra) {
                data.len()
            } else {
                (best + extra)
            };
            let mut hit = pcre_lit_find(&((*lits)[i]), &(&(data)[0..end]), cur);
            if (hit < best) {
                (*sc).alt_first = i;
                best = hit;
                if (best == cur) {
                    break;
                };
            };
        }
        if (best < stop) {
            return best;
        };
        cur = stop;
    }
    data.len()
}

// pkg/regex/pcre/prefilter.blood:441
pub fn PcreMatcher_find_buf_candidate(
    mut m: &PcreMatcher,
    mut data: &[u8],
    mut from: usize,
    mut crlf: bool,
    mut sc: &mut PcreScratch,
) -> usize {
    if (from >= data.len()) {
        return data.len();
    };
    if let PcreBufPf::AltLits { lits: lits, .. } = ((*m).plan.buf_pf.clone()) {
        return pcre_alt_lits_next(&(lits), data, from, &mut (*sc));
    };
    PcreMatcher_find_buf_candidate_fast(&(*m), data, from, crlf)
}

// pkg/regex/pcre/prefilter.blood:457
#[inline]
pub fn pcre_lit_pre_ok(mut lit: &PcreLitSpec, mut d: &[u8], mut at: usize) -> bool {
    if !((*lit).pre_ne) {
        return true;
    };
    if (at == 0) {
        return false;
    };
    ByteMask_allows((*lit).pre, (d)[(at - 1)])
}

// pkg/regex/pcre/prefilter.blood:465
#[inline]
pub fn PcreMatcher_line_passes_prefilter(mut m: &PcreMatcher, mut line: &[u8]) -> bool {
    if (line.len() < (*m).plan.min_line_bytes) {
        return false;
    };
    if let PcreBufPf::Lit2 { req2: req2, .. } = ((*m).plan.buf_pf.clone()) {
        let mut at: usize = 0;
        {
            loop {
                let mut hit = pcre_lit_find(&(req2), line, at);
                if (hit >= line.len()) {
                    return false;
                };
                if (!((*m).plan.anchor.use_lit) || pcre_lit_pre_ok(&(req2), line, hit)) {
                    break;
                };
                at = (hit + 1);
            }
        };
    };
    true
}

// pkg/regex/pcre/prefilter.blood:481
#[inline]
pub fn pcre_pset_mask(mut s: &PcreSet) -> ByteMask {
    ByteMask {
        lo: (*s).ascii_lo,
        hi: (*s).ascii_hi,
        wide: (((*s).wide).len() > 0),
    }
}

// pkg/regex/pcre/prefilter.blood:487
pub fn pcre_pset_has_wide_scalars(mut s: &PcreSet) -> bool {
    for i in 0..((*s).wide).len() {
        if ((((*s).wide)[i]).lo < PAT_SCALARS) {
            return true;
        };
    }
    false
}

// pkg/regex/pcre/prefilter.blood:495
pub fn pcre_pset_has_raw_bytes(mut s: &PcreSet) -> bool {
    let mut n: usize = ((*s).wide).len();
    ((n > 0) && ((((*s).wide)[(n - 1)]).hi > PAT_SCALARS))
}

// pkg/regex/pcre/prefilter.blood:501
pub fn pcre_pset_disjoint(mut a: &PcreSet, mut b: &PcreSet) -> bool {
    if ((((*a).ascii_lo & (*b).ascii_lo) != 0) || (((*a).ascii_hi & (*b).ascii_hi) != 0)) {
        return false;
    };
    if ((pcre_pset_has_wide_scalars(&(*a)) && pcre_pset_has_raw_bytes(&(*b)))
        || (pcre_pset_has_raw_bytes(&(*a)) && pcre_pset_has_wide_scalars(&(*b))))
    {
        return false;
    };
    let mut i: usize = 0;
    let mut j: usize = 0;
    while (i < ((*a).wide).len()) && (j < ((*b).wide).len()) {
        let mut ra: Chars = ((*a).wide)[i];
        let mut rb: Chars = ((*b).wide)[j];
        if (ra.hi <= rb.lo) {
            i += 1;
        } else if (rb.hi <= ra.lo) {
            j += 1;
        } else {
            return false;
        };
    }
    true
}

// pkg/regex/pcre/prefilter.blood:527
pub fn pcre_run_start(mut s: &PcreSet, mut hay: &[u8], mut end: usize) -> usize {
    let mut p: usize = end;
    {
        loop {
            let mut w: usize = pcre_set_prev_unit(&(*s), hay, p);
            if (w == 0) {
                break;
            };
            p -= w;
        }
    };
    p
}

// pkg/regex/pcre/prefilter.blood:538
pub fn pcre_run_end(mut s: &PcreSet, mut hay: &[u8], mut from: usize) -> usize {
    let mut p: usize = from;
    while (p < hay.len()) {
        let mut w: usize = pcre_set_unit(&(*s), hay, p);
        if (w == 0) {
            break;
        };
        p += w;
    }
    p
}

// pkg/regex/pcre/prefilter.blood:549
pub fn pcre_gap_start(
    mut s: &PcreSet,
    mut hay: &[u8],
    mut end: usize,
    mut max_units: usize,
) -> usize {
    let mut p: usize = end;
    let mut n: usize = 0;
    while (n < max_units) {
        let mut w: usize = pcre_set_prev_unit(&(*s), hay, p);
        if (w == 0) {
            break;
        };
        p -= w;
        n += 1;
    }
    p
}

// pkg/regex/pcre/prefilter.blood:563
pub fn pcre_op_first_mask(
    mut op: PcreOp,
    mut lits: &Vec<u8>,
    mut sets: &Vec<PcreSet>,
) -> (ByteMask, bool) {
    match op {
        PcreOp::Byte { b: b } => (mask_from_byte(b), true),
        PcreOp::Bytes { off: off, len: _ } => (mask_from_byte((*lits)[(off as usize)]), true),
        PcreOp::Char { ch: ch } => (
            if (ch < 128u32) {
                mask_from_byte((ch as u8))
            } else {
                MASK_ANY
            },
            true,
        ),
        PcreOp::Set { id: id } => (pcre_pset_mask(&((*sets)[(id as usize)])), true),
        PcreOp::RepSet {
            set_id: set_id,
            min: min,
            ..
        } => (pcre_pset_mask(&((*sets)[(set_id as usize)])), (min >= 1)),
        PcreOp::RepSetLazy {
            set_id: set_id,
            min: min,
            ..
        } => (pcre_pset_mask(&((*sets)[(set_id as usize)])), (min >= 1)),
        _ => (MASK_ANY, false),
    }
}

// pkg/regex/pcre/prefilter.blood:576
pub fn pcre_extract_run_anchor(
    mut ops: &Vec<PcreOp>,
    mut lits: &Vec<u8>,
    mut sets: &Vec<PcreSet>,
) -> PcreRunAnchor {
    let mut i: usize = 0;
    while (i < (*ops).len()) {
        match (*ops)[i] {
            PcreOp::CapOpen { .. }
            | PcreOp::CapClose { .. }
            | PcreOp::Save { .. }
            | PcreOp::Anchor { .. }
            | PcreOp::WordBound { .. } => i += 1,
            _ => break,
        };
    }
    if (i >= (*ops).len()) {
        return pcre_run_anchor_none();
    };
    let mut x_set: u32 = 0;
    if let PcreOp::RepSet {
        set_id: xs,
        min: xmin,
        ..
    } = ((*ops)[i])
    {
        if (xmin < 1) {
            return pcre_run_anchor_none();
        };
        x_set = xs;
    } else {
        return pcre_run_anchor_none();
    };
    let mut xset: PcreSet = (*sets)[(x_set as usize)].clone();
    let mut xmask: ByteMask = pcre_pset_mask(&(xset));
    i += 1;
    while (i < (*ops).len()) {
        match (*ops)[i] {
            PcreOp::CapOpen { .. } | PcreOp::CapClose { .. } | PcreOp::Save { .. } => i += 1,
            _ => break,
        };
    }
    if (i >= (*ops).len()) {
        return pcre_run_anchor_none();
    };
    let mut has_gap: bool = false;
    let mut gap_set: u32 = 0;
    if let PcreOp::RepSet {
        set_id: ys,
        min: ymin,
        max: ymax,
        ..
    } = ((*ops)[i])
    {
        if (ymin == 0) && (ymax == u32::MAX) {
            let mut yset: PcreSet = (*sets)[(ys as usize)].clone();
            if pcre_pset_disjoint(&(xset), &(yset)) {
                has_gap = true;
                gap_set = ys;
                i += 1;
                while (i < (*ops).len()) {
                    match (*ops)[i] {
                        PcreOp::CapOpen { .. } | PcreOp::CapClose { .. } | PcreOp::Save { .. } => {
                            i += 1
                        }
                        _ => break,
                    };
                }
            };
        };
    };
    if (i >= (*ops).len()) {
        return pcre_run_anchor_none();
    };
    let mut direct_lit: bool =
        (matches!((*ops)[i], PcreOp::Byte { .. }) || matches!((*ops)[i], PcreOp::Bytes { .. }));
    if direct_lit {
        let mut lb: Vec<u8> = Vec::<u8>::new();
        match (*ops)[i] {
            PcreOp::Byte { b: b } => (lb).push(b),
            PcreOp::Bytes { off: off, len: len } => {
                let mut o: usize = (off as usize);
                let mut l: usize = (len as usize);
                for k in 0..l {
                    (lb).push((*lits)[(o + k)]);
                }
            }
            _ => (),
        };
        let mut lit: PcreLitSpec = pcre_lit_finish(lb.clone(), 0);
        if (((lit.bytes).len() == 0) || ((lit.bytes)[0] >= 128u8)) {
            return pcre_run_anchor_none();
        };
        if ByteMask_allows(xmask, (lit.bytes)[0]) {
            return pcre_run_anchor_none();
        };
        let mut gap_holds_lit: bool = (has_gap
            && ByteMask_allows(
                pcre_pset_mask(&((*sets)[(gap_set as usize)])),
                (lit.bytes)[0],
            ));
        if !(gap_holds_lit) {
            return PcreRunAnchor {
                ok: true,
                use_lit: true,
                lit: lit.clone(),
                x_set: x_set,
                has_gap: has_gap,
                gap_set: gap_set,
                follow_mask: MASK_ANY,
                run_skip_ok: false,
            };
        };
    };
    let (fm0, skip_ok): (ByteMask, bool) = pcre_op_first_mask((*ops)[i], &(*lits), &(*sets));
    let mut fm: ByteMask = if has_gap {
        mask_union(fm0, pcre_pset_mask(&((*sets)[(gap_set as usize)])))
    } else {
        fm0
    };
    let mut disjoint_follow: bool = true;
    let mut j: usize = 0;
    while (j < 256) {
        if ByteMask_allows(fm, (j as u8)) && ByteMask_allows(xmask, (j as u8)) {
            disjoint_follow = false;
            break;
        };
        j += 1;
    }
    PcreRunAnchor {
        ok: true,
        use_lit: false,
        lit: pcre_lit_finish(Vec::<u8>::new(), 0),
        x_set: x_set,
        has_gap: has_gap,
        gap_set: gap_set,
        follow_mask: fm,
        run_skip_ok: (skip_ok && disjoint_follow),
    }
}
