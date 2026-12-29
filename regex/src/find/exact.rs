// Ported from pkg/regex/find/exact.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/find/exact.blood:8
#[inline]
pub fn lead_exact_eq(mut d: &[u8], mut cand: usize, mut lit: &[u8]) -> bool {
    let mut n: usize = lit.len();
    if (n >= 8usize) {
        if (std_bytes_load_u64_le(d, cand) != std_bytes_load_u64_le(lit, 0)) {
            return false;
        };
        if (n <= 16usize) {
            return (std_bytes_load_u64_le(d, ((cand + n) - 8usize))
                == std_bytes_load_u64_le(lit, (n - 8usize)));
        };
        return std_bytes_eq(&(&(d)[(cand + 8usize)..(cand + n)]), &(&(lit)[8usize..n]));
    };
    if (n >= 4usize) {
        return ((std_bytes_load_u32_le(d, cand) == std_bytes_load_u32_le(lit, 0))
            && (std_bytes_load_u32_le(d, ((cand + n) - 4usize))
                == std_bytes_load_u32_le(lit, (n - 4usize))));
    };
    let mut k: usize = 0;
    while (k < n) {
        if ((d)[(cand + k)] != (lit)[k]) {
            return false;
        };
        k = (k + 1);
    }
    true
}

// pkg/regex/find/exact.blood:37
#[inline]
pub fn lead_exact_find_rare(
    mut d: &[u8],
    mut from: usize,
    mut lit: &[u8],
    mut o1: usize,
    mut b1: u8,
    mut o2: usize,
    mut b2: u8,
    mut false_hits: &mut usize,
) -> usize {
    let mut n: usize = lit.len();
    if ((d.len() - from) < n) {
        return d.len();
    };
    if ((*false_hits) >= 32usize) {
        let mut hit: usize = std_bytes_find(d, from, d.len(), lit);
        if (hit < d.len()) {
            (*false_hits) = ((*false_hits) >> 1usize);
        };
        return hit;
    };
    let mut lim: usize = ((d.len() - (n - o1)) + 1usize);
    let mut at: usize = from;
    while ((at + o1) < lim) {
        let mut hit: usize = std_bytes_find_byte(&(d), (at + o1), lim, b1);
        if (hit >= lim) {
            return d.len();
        };
        let mut cand: usize = (hit - o1);
        if ((d)[(cand + o2)] == b2) && lead_exact_eq(d, cand, lit) {
            if ((*false_hits) > 0usize) {
                (*false_hits) = ((*false_hits) >> 1usize);
            };
            return cand;
        };
        (*false_hits) = ((*false_hits) + 1usize);
        at = (cand + 1usize);
        if ((*false_hits) >= 32usize) {
            let mut fb: usize = std_bytes_find(d, at, d.len(), lit);
            if (fb < d.len()) {
                (*false_hits) = ((*false_hits) >> 1usize);
            };
            return fb;
        };
    }
    d.len()
}

// pkg/regex/find/exact.blood:71
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct LeadPrestep {
    pub st: u32,
    pub e: u32,
    pub bail: bool,
}

// pkg/regex/find/exact.blood:74
pub fn lead_prestep_state(
    mut m: &Matcher,
    mut trans: &[u32],
    mut tmask: usize,
    mut shift: u32,
    mut lit: &[u8],
    mut init_st: u32,
) -> LeadPrestep {
    let mut st: u32 = ((init_st << shift) & STATE_MASK);
    let mut last_e: u32 = 0u32;
    let mut k: usize = 0usize;
    while (k < lit.len()) {
        let mut lb: u8 = (lit)[k];
        if (lb >= 128u8) {
            return LeadPrestep {
                st: 0u32,
                e: 0u32,
                bail: true,
            };
        };
        let mut e: u32 =
            (trans)[(((st as usize) + (((*m).alphabet.ascii)[(lb as usize)] as usize)) & tmask)];
        if (e == 0u32) {
            return LeadPrestep {
                st: 0u32,
                e: 0u32,
                bail: false,
            };
        };
        if ((k + 1usize) < lit.len()) && (e >= PURE_MATCH_BIT) {
            return LeadPrestep {
                st: 0u32,
                e: 0u32,
                bail: true,
            };
        };
        last_e = e;
        st = (e & STATE_MASK);
        k = (k + 1usize);
    }
    LeadPrestep {
        st: st,
        e: last_e,
        bail: false,
    }
}

// pkg/regex/find/exact.blood:92
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct LeadExactStep {
    pub status: u8,
    pub next: usize,
}

// pkg/regex/find/exact.blood:101
#[inline(always)]
pub fn lead_exact_step(
    mut m: &Matcher,
    mut d: &[u8],
    mut cand: usize,
    mut lit_len: usize,
    mut has_w: bool,
    mut ps1: LeadPrestep,
    mut ps2: LeadPrestep,
    mut shift: u32,
    mut trans: &[u32],
    mut accepts: &[usize],
    mut tmask: usize,
    mut amask: usize,
    mut out: &mut Vec<Span>,
) -> LeadExactStep {
    let mut use_w: bool = ((has_w && (cand > 0usize)) && match_prev_word_bytes(&(*m), d, cand));
    let mut st: u32 = if use_w { ps2.st } else { ps1.st };
    if (st == 0u32) {
        return LeadExactStep {
            status: 0u8,
            next: (cand + 1usize),
        };
    };
    let mut le: u32 = if use_w { ps2.e } else { ps1.e };
    let mut p: usize = (cand + lit_len);
    let mut best: Option<usize> = if ((le & PURE_MATCH_BIT) != 0u32) {
        Some(p)
    } else if (le >= PURE_MATCH_BIT) {
        let mut lidx: usize = (((st >> shift) as usize) & amask);
        if match_accept(&(*m), (accepts)[lidx], lidx, false, d, p) {
            Some(p)
        } else {
            None
        }
    } else {
        None
    };
    let mut spec_base: usize = p;
    while (p < d.len()) {
        let mut b: u8 = (d)[p];
        if (b < 128u8) {
            let mut e: u32 =
                (trans)[(((st as usize) + (((*m).alphabet.ascii)[(b as usize)] as usize)) & tmask)];
            if (e == 0u32) {
                break;
            };
            p = (p + 1usize);
            if (e < PURE_MATCH_BIT) {
                st = e;
                if ((p - spec_base) >= 256usize) {
                    return LeadExactStep {
                        status: 2u8,
                        next: cand,
                    };
                };
                continue;
            };
            st = (e & STATE_MASK);
            if (((e & PURE_MATCH_BIT) != 0u32)
                || match_accept(
                    &(*m),
                    (accepts)[(((st >> shift) as usize) & amask)],
                    ((st >> shift) as usize),
                    false,
                    d,
                    p,
                ))
            {
                best = Some(p);
                spec_base = p;
            } else if ((p - spec_base) >= 256usize) {
                return LeadExactStep {
                    status: 2u8,
                    next: cand,
                };
            };
        } else {
            let mut ws: WideStep = match_wide_step(&(*m), d, p);
            if (ws.width == 0usize) {
                break;
            };
            let mut e: u32 = (trans)[(((st as usize) + ws.cls) & tmask)];
            if (e == 0u32) {
                break;
            };
            st = (e & STATE_MASK);
            p = (p + ws.width);
            if (e >= PURE_MATCH_BIT)
                && (((e & PURE_MATCH_BIT) != 0u32)
                    || match_accept(
                        &(*m),
                        (accepts)[(((st >> shift) as usize) & amask)],
                        ((st >> shift) as usize),
                        false,
                        d,
                        p,
                    ))
            {
                best = Some(p);
                spec_base = p;
            } else if ((p - spec_base) >= 256usize) {
                return LeadExactStep {
                    status: 2u8,
                    next: cand,
                };
            };
        };
    }
    if let Some(hi) = (best) {
        (*out).push(Span { lo: cand, hi: hi });
        return LeadExactStep {
            status: 1u8,
            next: hi,
        };
    };
    LeadExactStep {
        status: 0u8,
        next: (cand + 1usize),
    }
}

// pkg/regex/find/exact.blood:163
#[inline(always)]
pub fn lead_exact_drain_hits(
    mut m: &Matcher,
    mut d: &[u8],
    mut lit: &[u8],
    mut lit_len: usize,
    mut has_w: bool,
    mut o2: usize,
    mut b2: u8,
    mut ps1: LeadPrestep,
    mut ps2: LeadPrestep,
    mut shift: u32,
    mut trans: &[u32],
    mut accepts: &[usize],
    mut tmask: usize,
    mut amask: usize,
    mut base: usize,
    mut hits_in: usize,
    mut min_start: &mut usize,
    mut out: &mut Vec<Span>,
) -> Option<usize> {
    let mut hits: usize = hits_in;
    while (hits != 0usize) {
        let mut cand: usize = (base + ((hits).trailing_zeros() as usize));
        hits = (hits).clear_lowest();
        if (cand < (*min_start)) {
            continue;
        };
        if ((d)[(cand + o2)] == b2) && lead_exact_eq(d, cand, lit) {
            let mut stp: LeadExactStep = lead_exact_step(
                &(*m),
                d,
                cand,
                lit_len,
                has_w,
                ps1,
                ps2,
                shift,
                &(trans),
                &(accepts),
                tmask,
                amask,
                &mut (*out),
            );
            if (stp.status == 2u8) {
                return Some(cand);
            };
            (*min_start) = stp.next;
        };
    }
    None
}

// pkg/regex/find/exact.blood:191
pub fn find_all_lead_exact_into(
    mut m: &Matcher,
    mut d: &[u8],
    mut o1: usize,
    mut b1: u8,
    mut o2: usize,
    mut b2: u8,
    mut out: &mut Vec<Span>,
) -> usize {
    let mut lit: &[u8] = ((*m).prog.lead_lit).as_bytes();
    let mut lit_len: usize = lit.len();
    let mut need: usize = if ((*m).prog.min_bytes > lit_len) {
        (*m).prog.min_bytes
    } else {
        lit_len
    };
    if ((lit_len < 2usize) || (d.len() < need)) {
        return (d.len() + 1usize);
    };
    if ((o1 >= lit_len) || (o2 >= lit_len)) {
        return 0usize;
    };
    let mut trans: &[u32] = (&((*m).fwd.trans)[0..((*m).fwd.trans).len()]);
    let mut accepts: &[usize] = (&((*m).fwd.accepts)[0..((*m).fwd.accepts).len()]);
    let mut tmask: usize = (trans.len() - 1usize);
    let mut amask: usize = (accepts.len() - 1usize);
    if ((((trans.len() == 0usize) || (accepts.len() < 2usize))
        || ((trans.len() & tmask) != 0usize))
        || ((accepts.len() & amask) != 0usize))
    {
        return 0usize;
    };
    let mut has_w: bool = ((*m).word_start != 1usize);
    if has_w && (((*m).word_start != 2usize) || (accepts.len() < 3usize)) {
        return 0usize;
    };
    if (((accepts)[(1usize & amask)] != 0usize)
        || (has_w && ((accepts)[(2usize & amask)] != 0usize)))
    {
        return 0usize;
    };
    let mut shift: u32 = (((*m).fwd.shift as u32) & 31u32);
    let mut ps1: LeadPrestep = lead_prestep_state(&(*m), &(trans), tmask, shift, lit, 1u32);
    if ps1.bail {
        return 0usize;
    };
    let mut ps2: LeadPrestep = if has_w {
        lead_prestep_state(&(*m), &(trans), tmask, shift, lit, 2u32)
    } else {
        ps1
    };
    if ps2.bail {
        return 0usize;
    };
    if (ps1.st == 0u32) && (!(has_w) || (ps2.st == 0u32)) {
        return 0usize;
    };
    let mut at: usize = 0usize;
    let mut min_start: usize = 0usize;
    let mut stop: usize = (d.len() - need);
    let mut starts: usize = (stop + 1usize);
    let mut false_hits: usize = 0usize;
    if (starts >= 64usize) {
        let mut s1: &[u8] = (&(d)[o1..(o1 + starts)]);
        let mut s2: &[u8] = (&(d)[o2..(o2 + starts)]);
        if (s1.len() == starts) && (s2.len() == starts) {
            let mut vb1: Lane<32> = Lane::<32>::splat(b1);
            let mut vb2: Lane<32> = Lane::<32>::splat(b2);
            if (starts >= 128usize) {
                let mut lim128: usize = (starts - 128usize);
                while (at <= lim128) {
                    let mut c0 = (Lane::<32>::load(s1, at)).eqv(vb1);
                    let mut c1 = (Lane::<32>::load(s1, (at + 32usize))).eqv(vb1);
                    let mut c2 = (Lane::<32>::load(s1, (at + 64usize))).eqv(vb1);
                    let mut c3 = (Lane::<32>::load(s1, (at + 96usize))).eqv(vb1);
                    if (((c0 | c1) | (c2 | c3)).bitmask() != 0u32) {
                        let mut ha: usize = (((c0 & ((Lane::<32>::load(s2, at)).eqv(vb2))).bitmask()
                            as usize)
                            | (((c1 & ((Lane::<32>::load(s2, (at + 32usize))).eqv(vb2))).bitmask()
                                as usize)
                                << 32usize));
                        if (ha != 0usize) {
                            if let Some(bail) = (lead_exact_drain_hits(
                                &(*m),
                                d,
                                lit,
                                lit_len,
                                has_w,
                                o2,
                                b2,
                                ps1,
                                ps2,
                                shift,
                                &(trans),
                                &(accepts),
                                tmask,
                                amask,
                                at,
                                ha,
                                &mut (min_start),
                                &mut (*out),
                            )) {
                                return bail;
                            };
                        };
                        if (min_start < (at + 128usize)) {
                            let mut hb: usize = (((c2
                                & ((Lane::<32>::load(s2, (at + 64usize))).eqv(vb2)))
                            .bitmask() as usize)
                                | (((c3 & ((Lane::<32>::load(s2, (at + 96usize))).eqv(vb2)))
                                    .bitmask() as usize)
                                    << 32usize));
                            if (hb != 0usize) {
                                if let Some(bail) = (lead_exact_drain_hits(
                                    &(*m),
                                    d,
                                    lit,
                                    lit_len,
                                    has_w,
                                    o2,
                                    b2,
                                    ps1,
                                    ps2,
                                    shift,
                                    &(trans),
                                    &(accepts),
                                    tmask,
                                    amask,
                                    (at + 64usize),
                                    hb,
                                    &mut (min_start),
                                    &mut (*out),
                                )) {
                                    return bail;
                                };
                            };
                        };
                        if (min_start > (at + 128usize)) {
                            at = (min_start - 128usize);
                        };
                    };
                    at = (at + 128usize);
                }
            };
            if ((at + 64usize) <= starts) {
                let mut c0 = (Lane::<32>::load(s1, at)).eqv(vb1);
                let mut c1 = (Lane::<32>::load(s1, (at + 32usize))).eqv(vb1);
                if ((c0 | c1).bitmask() != 0u32) {
                    let mut h0: usize = if ((c0).bitmask() != 0u32) {
                        ((c0 & ((Lane::<32>::load(s2, at)).eqv(vb2))).bitmask() as usize)
                    } else {
                        0usize
                    };
                    let mut h1: usize = if ((c1).bitmask() != 0u32) {
                        ((c1 & ((Lane::<32>::load(s2, (at + 32usize))).eqv(vb2))).bitmask()
                            as usize)
                    } else {
                        0usize
                    };
                    let mut h: usize = (h0 | (h1 << 32usize));
                    if (h != 0usize) {
                        if let Some(bail) = (lead_exact_drain_hits(
                            &(*m),
                            d,
                            lit,
                            lit_len,
                            has_w,
                            o2,
                            b2,
                            ps1,
                            ps2,
                            shift,
                            &(trans),
                            &(accepts),
                            tmask,
                            amask,
                            at,
                            h,
                            &mut (min_start),
                            &mut (*out),
                        )) {
                            return bail;
                        };
                    };
                };
                at = if (min_start > (at + 64usize)) {
                    min_start
                } else {
                    (at + 64usize)
                };
            };
        };
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    while (tail <= stop) {
        let mut cand: usize = lead_exact_find_rare(d, tail, lit, o1, b1, o2, b2, &mut (false_hits));
        if (cand > stop) {
            return (d.len() + 1usize);
        };
        let mut stp: LeadExactStep = lead_exact_step(
            &(*m),
            d,
            cand,
            lit_len,
            has_w,
            ps1,
            ps2,
            shift,
            &(trans),
            &(accepts),
            tmask,
            amask,
            &mut (*out),
        );
        if (stp.status == 2u8) {
            return cand;
        };
        tail = stp.next;
    }
    (d.len() + 1usize)
}

// pkg/regex/find/exact.blood:279
#[cold]
pub fn exact_first_in_mask(
    mut d: &[u8],
    mut lit: &[u8],
    mut base: usize,
    mut hits_in: usize,
) -> usize {
    let mut n: usize = lit.len();
    let mut h: usize = hits_in;
    while (h != 0usize) {
        let mut cand: usize = (base + ((h).trailing_zeros() as usize));
        if (cand <= (d.len() - n)) && lead_exact_eq(d, cand, lit) {
            return cand;
        };
        h = (h).clear_lowest();
    }
    d.len()
}

// pkg/regex/find/exact.blood:294
#[inline(always)]
pub fn exact_drain_hits(
    mut d: &[u8],
    mut lit: &[u8],
    mut base: usize,
    mut hits_in: usize,
    mut min_start: &mut usize,
    mut out: &mut Vec<Span>,
) -> () {
    let mut n: usize = lit.len();
    let mut hits: usize = hits_in;
    while (hits != 0usize) {
        let mut cand: usize = (base + ((hits).trailing_zeros() as usize));
        if (cand >= (*min_start)) && (cand <= (d.len() - n)) && lead_exact_eq(d, cand, lit) {
            (*out).push(Span {
                lo: cand,
                hi: (cand + n),
            });
            (*min_start) = (cand + n);
        };
        hits = (hits).clear_lowest();
    }
}

// pkg/regex/find/exact.blood:313
pub fn find_exact_rare_simd(
    mut d: &[u8],
    mut from: usize,
    mut lit: &[u8],
    mut o1: usize,
    mut b1: u8,
    mut o2: usize,
    mut b2: u8,
) -> usize {
    let mut n: usize = lit.len();
    if ((d.len() - from) < n) {
        return d.len();
    };
    let mut starts: usize = (((d.len() - from) - n) + 1usize);
    let mut at: usize = 0usize;
    if (starts >= 64usize) {
        let mut s1: &[u8] = (&(d)[(from + o1)..((from + o1) + starts)]);
        let mut s2: &[u8] = (&(d)[(from + o2)..((from + o2) + starts)]);
        if (s1.len() == starts) && (s2.len() == starts) {
            let mut vb1: Lane<32> = Lane::<32>::splat(b1);
            let mut vb2: Lane<32> = Lane::<32>::splat(b2);
            if (starts >= 128usize) {
                let mut lim128: usize = (starts - 128usize);
                while (at <= lim128) {
                    let mut c0 = (Lane::<32>::load(s1, at)).eqv(vb1);
                    let mut c1 = (Lane::<32>::load(s1, (at + 32usize))).eqv(vb1);
                    let mut c2 = (Lane::<32>::load(s1, (at + 64usize))).eqv(vb1);
                    let mut c3 = (Lane::<32>::load(s1, (at + 96usize))).eqv(vb1);
                    if (((c0 | c1) | (c2 | c3)).bitmask() != 0u32) {
                        let mut ha: usize = (((c0 & ((Lane::<32>::load(s2, at)).eqv(vb2))).bitmask()
                            as usize)
                            | (((c1 & ((Lane::<32>::load(s2, (at + 32usize))).eqv(vb2))).bitmask()
                                as usize)
                                << 32usize));
                        if (ha != 0usize) {
                            let mut hit: usize = exact_first_in_mask(d, lit, (from + at), ha);
                            if (hit < d.len()) {
                                return hit;
                            };
                        };
                        let mut hb: usize = (((c2
                            & ((Lane::<32>::load(s2, (at + 64usize))).eqv(vb2)))
                        .bitmask() as usize)
                            | (((c3 & ((Lane::<32>::load(s2, (at + 96usize))).eqv(vb2))).bitmask()
                                as usize)
                                << 32usize));
                        if (hb != 0usize) {
                            let mut hit: usize =
                                exact_first_in_mask(d, lit, ((from + at) + 64usize), hb);
                            if (hit < d.len()) {
                                return hit;
                            };
                        };
                    };
                    at = (at + 128usize);
                }
            };
            if (at >= starts) {
                return d.len();
            };
            if ((starts - at) >= 64usize) {
                let mut c0 = (Lane::<32>::load(s1, at)).eqv(vb1);
                let mut c1 = (Lane::<32>::load(s1, (at + 32usize))).eqv(vb1);
                if ((c0 | c1).bitmask() != 0u32) {
                    let mut h: usize = (((c0 & ((Lane::<32>::load(s2, at)).eqv(vb2))).bitmask()
                        as usize)
                        | (((c1 & ((Lane::<32>::load(s2, (at + 32usize))).eqv(vb2))).bitmask()
                            as usize)
                            << 32usize));
                    if (h != 0usize) {
                        let mut hit: usize = exact_first_in_mask(d, lit, (from + at), h);
                        if (hit < d.len()) {
                            return hit;
                        };
                    };
                };
                at = (at + 64usize);
                if (at >= starts) {
                    return d.len();
                };
            };
            if ((starts - at) > 0usize) {
                let mut base32: usize = (starts - 32usize);
                if ((starts - at) > 32usize) {
                    let mut c0 = (Lane::<32>::load(s1, at)).eqv(vb1);
                    if ((c0).bitmask() != 0u32) {
                        let mut h: usize =
                            ((c0 & ((Lane::<32>::load(s2, at)).eqv(vb2))).bitmask() as usize);
                        if (h != 0usize) {
                            let mut hit: usize = exact_first_in_mask(d, lit, (from + at), h);
                            if (hit < d.len()) {
                                return hit;
                            };
                        };
                    };
                };
                let mut ct = (Lane::<32>::load(s1, base32)).eqv(vb1);
                if ((ct).bitmask() != 0u32) {
                    let mut h: usize =
                        ((ct & ((Lane::<32>::load(s2, base32)).eqv(vb2))).bitmask() as usize);
                    if (h != 0usize) {
                        let mut hit: usize = exact_first_in_mask(d, lit, (from + base32), h);
                        if (hit < d.len()) {
                            return hit;
                        };
                    };
                };
                return d.len();
            };
        };
    };
    let mut fh: usize = 0usize;
    lead_exact_find_rare(d, (from + at), lit, o1, b1, o2, b2, &mut (fh))
}

// pkg/regex/find/exact.blood:396
pub fn find_all_exact_rare_into(
    mut d: &[u8],
    mut lit: &[u8],
    mut o1: usize,
    mut b1: u8,
    mut o2: usize,
    mut b2: u8,
    mut out: &mut Vec<Span>,
) -> () {
    let mut n: usize = lit.len();
    let mut starts: usize = ((d.len() - n) + 1usize);
    let mut stop: usize = (d.len() - n);
    let mut at: usize = 0usize;
    let mut min_start: usize = 0usize;
    if (starts >= 64usize) {
        let mut s1: &[u8] = (&(d)[o1..(o1 + starts)]);
        let mut s2: &[u8] = (&(d)[o2..(o2 + starts)]);
        if (s1.len() == starts) && (s2.len() == starts) {
            let mut vb1: Lane<32> = Lane::<32>::splat(b1);
            let mut vb2: Lane<32> = Lane::<32>::splat(b2);
            if (starts >= 128usize) {
                let mut lim128: usize = (starts - 128usize);
                while (at <= lim128) {
                    let mut c0 = (Lane::<32>::load(s1, at)).eqv(vb1);
                    let mut c1 = (Lane::<32>::load(s1, (at + 32usize))).eqv(vb1);
                    let mut c2 = (Lane::<32>::load(s1, (at + 64usize))).eqv(vb1);
                    let mut c3 = (Lane::<32>::load(s1, (at + 96usize))).eqv(vb1);
                    if (((c0 | c1) | (c2 | c3)).bitmask() != 0u32) {
                        let mut ha: usize = (((c0 & ((Lane::<32>::load(s2, at)).eqv(vb2))).bitmask()
                            as usize)
                            | (((c1 & ((Lane::<32>::load(s2, (at + 32usize))).eqv(vb2))).bitmask()
                                as usize)
                                << 32usize));
                        if (ha != 0usize) {
                            exact_drain_hits(d, lit, at, ha, &mut (min_start), &mut (*out));
                        };
                        if (min_start < (at + 128usize)) {
                            let mut hb: usize = (((c2
                                & ((Lane::<32>::load(s2, (at + 64usize))).eqv(vb2)))
                            .bitmask() as usize)
                                | (((c3 & ((Lane::<32>::load(s2, (at + 96usize))).eqv(vb2)))
                                    .bitmask() as usize)
                                    << 32usize));
                            if (hb != 0usize) {
                                exact_drain_hits(
                                    d,
                                    lit,
                                    (at + 64usize),
                                    hb,
                                    &mut (min_start),
                                    &mut (*out),
                                );
                            };
                        };
                        if (min_start > (at + 128usize)) {
                            at = (min_start - 128usize);
                        };
                    };
                    at = (at + 128usize);
                }
            };
            if (at >= starts) {
                return ();
            };
            if ((starts - at) >= 64usize) {
                let mut c0 = (Lane::<32>::load(s1, at)).eqv(vb1);
                let mut c1 = (Lane::<32>::load(s1, (at + 32usize))).eqv(vb1);
                if ((c0 | c1).bitmask() != 0u32) {
                    let mut h: usize = (((c0 & ((Lane::<32>::load(s2, at)).eqv(vb2))).bitmask()
                        as usize)
                        | (((c1 & ((Lane::<32>::load(s2, (at + 32usize))).eqv(vb2))).bitmask()
                            as usize)
                            << 32usize));
                    if (h != 0usize) {
                        exact_drain_hits(d, lit, at, h, &mut (min_start), &mut (*out));
                    };
                };
                at = (at + 64usize);
                if (at >= starts) {
                    return ();
                };
            };
        };
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    let mut false_hits: usize = 0usize;
    while (tail <= stop) {
        let mut hit: usize = lead_exact_find_rare(d, tail, lit, o1, b1, o2, b2, &mut (false_hits));
        if (hit > stop) {
            break;
        };
        (*out).push(Span {
            lo: hit,
            hi: (hit + n),
        });
        tail = (hit + n);
    }
}

// pkg/regex/find/exact.blood:454
pub const ASCII_NIB_HI: [u8; 32] = [
    1u8, 2u8, 4u8, 8u8, 16u8, 32u8, 64u8, 128u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 1u8, 2u8,
    4u8, 8u8, 16u8, 32u8, 64u8, 128u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
];

// pkg/regex/find/exact.blood:460
#[inline]
pub fn ascii_nib_add(mut lo: &mut [u8; 32], mut b: u8) -> () {
    if (b >= 128u8) {
        return ();
    };
    let mut idx: usize = ((b & 15u8) as usize);
    let mut bit: u8 = (1u8 << (b >> 4u8));
    (*lo)[idx] = ((*lo)[idx] | bit);
    (*lo)[(idx + 16usize)] = ((*lo)[(idx + 16usize)] | bit);
}

// pkg/regex/find/exact.blood:467
#[inline]
pub fn ascii_nib_hit(mut lo: [u8; 32], mut b: u8) -> bool {
    ((b < 128u8) && (((lo)[((b & 15u8) as usize)] & (1u8 << (b >> 4u8))) != 0u8))
}

// pkg/regex/find/exact.blood:473
pub fn skip_idle_nib_wide(mut d: &[u8], mut from: usize, mut lo: [u8; 32]) -> usize {
    let mut p: usize = from;
    if ((d.len() - p) >= 32usize) {
        let mut lv: Lane<32> = Lane::<32>(lo);
        let mut hv: Lane<32> = Lane::<32>(ASCII_NIB_HI);
        let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
        let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
        let mut z: Lane<32> = Lane::<32>::splat(0u8);
        let mut wb: Lane<32> = Lane::<32>::splat(128u8);
        while ((d.len() - p) >= 32usize) {
            let mut v: Lane<32> = Lane::<32>::load(d, p);
            let mut pm: u32 = ((((lv).swizzle((v & m0f)) & (hv).swizzle((v >> sh4))) | (v & wb))
                .nev(z))
            .bitmask();
            if (pm != 0u32) {
                return (p + ((pm as usize).trailing_zeros() as usize));
            };
            p += 32usize;
        }
    };
    while (p < d.len()) && ((d)[p] < 128u8) && !(ascii_nib_hit(lo, (d)[p])) {
        p += 1usize;
    }
    p
}

// pkg/regex/find/exact.blood:495
#[inline(always)]
pub fn find_all_ascii_run_range_into(
    mut d: &[u8],
    mut from: usize,
    mut lo_a: [u8; 32],
    mut lo_b: [u8; 32],
    mut same_ab: bool,
    mut min_run: usize,
    mut max_run: usize,
    mut hi_bail: bool,
    mut out: &mut Vec<Span>,
) -> usize {
    let mut open: usize = usize::MAX;
    let mut at: usize = from;
    if ((d.len() - at) >= 32usize) {
        let mut la: Lane<32> = Lane::<32>(lo_a);
        let mut lb: Lane<32> = Lane::<32>(lo_b);
        let mut hv: Lane<32> = Lane::<32>(ASCII_NIB_HI);
        let mut wb: Lane<32> = Lane::<32>::splat(128u8);
        let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
        let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
        let mut z: Lane<32> = Lane::<32>::splat(0u8);
        let mut lim32: usize = (d.len() - 32usize);
        while (at <= lim32) {
            let mut v: Lane<32> = Lane::<32>::load(d, at);
            if hi_bail && (((v & wb).nev(z)).bitmask() != 0u32) {
                return if (open != usize::MAX) { open } else { at };
            };
            let mut ln: Lane<32> = (v & m0f);
            let mut hb: Lane<32> = (hv).swizzle((v >> sh4));
            let mut ma: usize = ((((la).swizzle(ln) & hb).nev(z)).bitmask() as usize);
            let mut mb: usize = if same_ab {
                ma
            } else {
                ((((lb).swizzle(ln) & hb).nev(z)).bitmask() as usize)
            };
            let mut not_b: usize = ((!(mb)) & 0xffff_ffffusize);
            if (open != usize::MAX) {
                if (not_b == 0usize) {
                    at += 32usize;
                    continue;
                };
                let mut end: usize = ((not_b).trailing_zeros() as usize);
                let mut rlen: usize = ((at + end) - open);
                if (rlen >= min_run) && (rlen <= max_run) {
                    (*out).push(Span {
                        lo: open,
                        hi: (at + end),
                    });
                };
                open = usize::MAX;
                ma = (ma & (0xffff_ffffusize << end));
            };
            while (ma != 0usize) {
                let mut tz: usize = ((ma).trailing_zeros() as usize);
                let mut tail_nb: usize = (not_b & (0xffff_ffffusize << (tz + 1usize)));
                if (tail_nb == 0usize) {
                    open = (at + tz);
                    break;
                };
                let mut end: usize = ((tail_nb).trailing_zeros() as usize);
                let mut rlen: usize = (end - tz);
                if (rlen >= min_run) && (rlen <= max_run) {
                    (*out).push(Span {
                        lo: (at + tz),
                        hi: (at + end),
                    });
                };
                ma = (ma & (0xffff_ffffusize << end));
            }
            at += 32usize;
        }
    };
    while (at < d.len()) {
        let mut b: u8 = (d)[at];
        if hi_bail && (b >= 128u8) {
            return if (open != usize::MAX) { open } else { at };
        };
        let mut in_a: bool = ascii_nib_hit(lo_a, b);
        let mut in_b: bool = if same_ab {
            in_a
        } else {
            ascii_nib_hit(lo_b, b)
        };
        if (open != usize::MAX) {
            if !(in_b) {
                let mut rlen: usize = (at - open);
                if (rlen >= min_run) && (rlen <= max_run) {
                    (*out).push(Span { lo: open, hi: at });
                };
                open = if in_a { at } else { usize::MAX };
            };
        } else if in_a {
            open = at;
        };
        at += 1usize;
    }
    if (open != usize::MAX) && ((d.len() - open) >= min_run) && ((d.len() - open) <= max_run) {
        (*out).push(Span {
            lo: open,
            hi: d.len(),
        });
    };
    (d.len() + 1usize)
}

// pkg/regex/find/exact.blood:546
pub fn find_all_ascii_run_masks_into(
    mut d: &[u8],
    mut lo_a: [u8; 32],
    mut lo_b: [u8; 32],
    mut same_ab: bool,
    mut min_run: usize,
    mut out: &mut Vec<Span>,
) -> () {
    let _ = find_all_ascii_run_range_into(
        d,
        0usize,
        lo_a,
        lo_b,
        same_ab,
        min_run,
        usize::MAX,
        false,
        &mut (*out),
    );
}

// pkg/regex/find/exact.blood:553
pub fn run_ascii_simd_into(
    mut m: &Matcher,
    mut d: &[u8],
    mut lo_a: [u8; 32],
    mut lo_b: [u8; 32],
    mut same_ab: bool,
    mut min_run: usize,
    mut max_run: usize,
    mut hi_bail: bool,
    mut can_direct: bool,
    mut byte_step: bool,
    mut out: &mut Vec<Span>,
) -> usize {
    if !(hi_bail) && (max_run == usize::MAX) {
        find_all_ascii_run_masks_into(d, lo_a, lo_b, same_ab, min_run, &mut (*out));
        return (d.len() + 1usize);
    };
    let mut at: usize = 0usize;
    let mut simd_after: usize = 0usize;
    let mut bails: usize = 0usize;
    while (at < d.len()) {
        let mut nxt: usize = find_all_ascii_run_range_into(
            d,
            at,
            lo_a,
            lo_b,
            same_ab,
            min_run,
            max_run,
            hi_bail,
            &mut (*out),
        );
        if (nxt > d.len()) {
            return nxt;
        };
        if ((nxt - at) < 64usize) {
            bails += 1usize;
            if can_direct && (bails >= 2usize) {
                return nxt;
            };
            simd_after = (nxt + 128usize);
        } else {
            bails = 0usize;
        };
        at = nxt;
        while (at < d.len()) {
            let Some(sp) = (search_at(&(*m), d, at, byte_step)) else {
                return (d.len() + 1usize);
            };
            (*out).push(sp);
            at = sp.hi;
            if (at >= simd_after)
                && (at < d.len())
                && ((d)[at] < 128u8)
                && !(ascii_nib_hit(lo_a, (d)[at]))
                && (same_ab || !(ascii_nib_hit(lo_b, (d)[at])))
                && ((d.len() - at) > 64usize)
            {
                at += 1usize;
                break;
            };
        }
    }
    (d.len() + 1usize)
}

// pkg/regex/find/exact.blood:576
pub fn ascii_run_chain_ok(
    mut f_dtrans: &[u16],
    mut lo: [u8; 32],
    mut s0: usize,
    mut s1: usize,
    mut first_acc: usize,
    mut acc_tag: u16,
    mut e_last: u16,
) -> bool {
    for st in s0..s1 {
        let mut wt: u16 = if ((st + 1usize) < s1) {
            ((((st + 1usize) << 8usize) as u16)
                | (if ((st + 1usize) >= first_acc) {
                    acc_tag
                } else {
                    0u16
                }))
        } else {
            e_last
        };
        for b in 0..128 {
            if ((f_dtrans)[((st * 256usize) + b)]
                != (if ascii_nib_hit(lo, (b as u8)) {
                    wt
                } else {
                    DDEAD_ENTRY
                }))
            {
                return false;
            };
        }
    }
    true
}

// pkg/regex/find/exact.blood:587
pub fn try_find_all_ascii_run_into(
    mut m: &Matcher,
    mut d: &[u8],
    mut f_dtrans: &[u16],
    mut can_direct: bool,
    mut byte_step: bool,
    mut out: &mut Vec<Span>,
) -> usize {
    let mut ns: usize = ((*m).accepts).len();
    if ((((((((((d.len() < 32usize) || (ns < 3usize)) || (ns > DIRECT_MAX_STATES))
        || (*m).ill_prev_word)
        || (*m).wrap_word)
        || (*m).has_uni_nwb)
        || (f_dtrans.len() < (ns * 256usize)))
        || (((*m).next).len() < (ns * (*m).stride)))
        || (((*m).accepts)[1] != 0usize))
        || inv_allows(&((*m).inv), 1usize))
    {
        return 0usize;
    };
    let mut lo_a: [u8; 32] = [0u8; 32];
    let mut lo_b: [u8; 32] = [0u8; 32];
    if ((*m).word_mask != 0usize) {
        if (((((*m).word_start != 2usize) || (ns < 4usize)) || (((*m).accepts)[2] != 0usize))
            || inv_allows(&((*m).inv), 2usize))
        {
            return 0usize;
        };
        let mut all: usize = if (((*m).stride + 1usize) >= 64usize) {
            usize::MAX
        } else {
            ((1usize << ((*m).stride + 1usize)) - 1usize)
        };
        let mut want_acc: usize = (all ^ ((*m).word_mask & all));
        let mut first_acc: usize = 0usize;
        for st in 3..ns {
            let mut acc: usize = ((*m).accepts)[st];
            if (first_acc == 0usize) {
                if (acc == 0usize) {
                    continue;
                };
                first_acc = st;
            };
            if (acc != want_acc) {
                return 0usize;
            };
        }
        if (first_acc == 0usize) {
            return 0usize;
        };
        let mut any: bool = false;
        let mut sample: usize = 0usize;
        let mut w3: u16 = (0x0300u16
            | (if (first_acc == 3usize) {
                0x8000u16
            } else {
                0u16
            }));
        for b in 0..128 {
            let mut is_w: bool =
                ((((*m).word_mask >> (((*m).alphabet.ascii)[b] as usize)) & 1usize) != 0usize);
            if (((f_dtrans)[(512usize + b)] != DDEAD_ENTRY)
                || ((f_dtrans)[(256usize + b)] != (if is_w { w3 } else { DDEAD_ENTRY })))
            {
                return 0usize;
            };
            if is_w {
                ascii_nib_add(&mut (lo_a), (b as u8));
                any = true;
                sample = b;
            };
        }
        if !(any) {
            return 0usize;
        };
        let mut e_last: u16 = (f_dtrans)[(((ns - 1usize) * 256usize) + sample)];
        if (((e_last != DDEAD_ENTRY)
            && (e_last != (0x8000u16 | (((ns - 1usize) << 8usize) as u16))))
            || !(ascii_run_chain_ok(&(f_dtrans), lo_a, 3usize, ns, first_acc, 0x8000u16, e_last)))
        {
            return 0usize;
        };
        return run_ascii_simd_into(
            &(*m),
            d,
            lo_a,
            lo_a,
            true,
            (first_acc - 2usize),
            if (e_last == DDEAD_ENTRY) {
                (ns - 3usize)
            } else {
                usize::MAX
            },
            true,
            can_direct,
            byte_step,
            &mut (*out),
        );
    };
    if ((*m).word_start != 1usize) {
        return 0usize;
    };
    for st in 2..(ns - 1usize) {
        if ((((*m).accepts)[st] != 0usize) || inv_allows(&((*m).inv), st)) {
            return 0usize;
        };
    }
    let mut hi_bail: bool =
        ((((*m).alphabet.pages).len() != 0usize) || (((*m).alphabet.cells).len() != 1usize));
    if !(hi_bail) {
        let mut wc: usize = (((*m).alphabet.cells)[0] as usize);
        if (wc < (*m).stride) {
            for st in 1..ns {
                if (((*m).next)[((st * (*m).stride) + wc)] != 0u16) {
                    hi_bail = true;
                    break;
                };
            }
        };
    };
    let mut same_ab: bool = true;
    let mut want_a: u16 = if (ns == 3usize) { 0xc200u16 } else { 0x0200u16 };
    if (ns <= 4usize) {
        let mut want_b: u16 = if (ns == 3usize) { 0xc200u16 } else { 0xc300u16 };
        for b in 0..128 {
            let mut ea: u16 = (f_dtrans)[(256usize + b)];
            let mut eb: u16 = (f_dtrans)[(512usize + b)];
            if ((((ea != DDEAD_ENTRY) && (ea != want_a))
                || ((eb != DDEAD_ENTRY) && (eb != want_b)))
                || ((ns == 4usize) && ((f_dtrans)[(768usize + b)] != eb)))
            {
                return 0usize;
            };
            if ((ea == want_a) != (eb == want_b)) {
                same_ab = false;
            };
            if (ea == want_a) {
                ascii_nib_add(&mut (lo_a), (b as u8));
            };
            if (eb == want_b) {
                ascii_nib_add(&mut (lo_b), (b as u8));
            };
        }
    } else {
        for b in 0..128 {
            let mut ea: u16 = (f_dtrans)[(256usize + b)];
            if (ea != DDEAD_ENTRY) && (ea != want_a) {
                return 0usize;
            };
            if (ea == want_a) {
                ascii_nib_add(&mut (lo_a), (b as u8));
            };
        }
        if !(ascii_run_chain_ok(
            &(f_dtrans),
            lo_a,
            2usize,
            ns,
            (ns - 1usize),
            0xc000u16,
            (0xc000u16 | (((ns - 1usize) << 8usize) as u16)),
        )) {
            return 0usize;
        };
        lo_b = lo_a;
    };
    run_ascii_simd_into(
        &(*m),
        d,
        lo_a,
        lo_b,
        same_ab,
        (ns - 2usize),
        usize::MAX,
        hi_bail,
        can_direct,
        byte_step,
        &mut (*out),
    )
}

// pkg/regex/find/exact.blood:645
#[inline(always)]
pub fn fwd_direct_step_cand(
    mut m: &Matcher,
    mut d: &[u8],
    mut f_dtrans: &[u16],
    mut f_acc: &[usize],
    mut f_dmask: usize,
    mut f_amask: usize,
    mut has_w: bool,
    mut cand: usize,
    mut out: &mut Vec<Span>,
) -> usize {
    let mut dst: usize = if has_w && (cand > 0usize) && match_prev_word_bytes(&(*m), d, cand) {
        512usize
    } else {
        256usize
    };
    let mut dp: usize = cand;
    let mut best: usize = usize::MAX;
    let mut spec_base: usize = cand;
    while (dp < d.len()) {
        let mut fe: u32 = ((f_dtrans)[((dst + ((d)[dp] as usize)) & f_dmask)] as u32);
        if (fe < DPURE_MATCH_BIT) {
            dst = (fe as usize);
            dp = (dp + 1usize);
            if ((dp - spec_base) >= DEAD_CK_TRIGGER) {
                return usize::MAX;
            };
            continue;
        };
        if (fe >= DDEAD_U32) {
            if (fe == DDEAD_U32) {
                break;
            };
            let mut wr: FwdWideRes = match_fwd_direct_wide(&(*m), d, dp, (dst >> 8usize));
            if (wr.e == 0u32) {
                break;
            };
            dst = wr.st;
            dp = wr.i;
            if (wr.e >= PURE_MATCH_BIT)
                && (((wr.e & PURE_MATCH_BIT) != 0u32)
                    || match_accept(
                        &(*m),
                        (f_acc)[((dst >> 8usize) & f_amask)],
                        (dst >> 8usize),
                        false,
                        d,
                        dp,
                    ))
            {
                best = dp;
                spec_base = dp;
            } else if ((dp - spec_base) >= DEAD_CK_TRIGGER) {
                return usize::MAX;
            };
            continue;
        };
        dst = ((fe & DSTATE_MASK) as usize);
        dp = (dp + 1usize);
        if (((fe & DPURE_MATCH_BIT) != 0u32)
            || match_accept(
                &(*m),
                (f_acc)[((dst >> 8usize) & f_amask)],
                (dst >> 8usize),
                false,
                d,
                dp,
            ))
        {
            best = dp;
            spec_base = dp;
        } else if ((dp - spec_base) >= DEAD_CK_TRIGGER) {
            return usize::MAX;
        };
    }
    if (best != usize::MAX) && (best > cand) {
        (*out).push(Span { lo: cand, hi: best });
        best
    } else {
        (cand + 1usize)
    }
}

// pkg/regex/find/exact.blood:669
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum SingleLead {
    None,
    Empty,
    Exact { byte: u8 },
    Fold { lower: u8 },
}

// pkg/regex/find/exact.blood:677
pub fn match_single_lead(
    mut alphabet: &Alphabet,
    mut fwd: &Dfa,
    mut accepts: &Vec<usize>,
    mut inv: &Vec<usize>,
    mut next: &Vec<u16>,
    mut stride: usize,
    mut word_start: usize,
    mut has_uni_nwb: bool,
) -> SingleLead {
    if ((((*accepts).len() < 2usize) || ((*accepts)[1] != 0usize)) || inv_allows(&(*inv), 1usize)) {
        return SingleLead::None;
    };
    if (((((*alphabet).pages).len() != 0usize) || (((*alphabet).cells).len() != 1usize))
        || has_uni_nwb)
    {
        return SingleLead::None;
    };
    let mut has_w: bool = (word_start != 1usize);
    if has_w
        && ((((word_start != 2usize) || ((*accepts).len() < 3usize)) || ((*accepts)[2] != 0usize))
            || inv_allows(&(*inv), 2usize))
    {
        return SingleLead::None;
    };
    let mut f_dtrans: &[u16] = (&((*fwd).direct)[0..((*fwd).direct).len()]);
    let mut f_acc: &[usize] = (&((*fwd).accepts)[0..((*fwd).accepts).len()]);
    if ((f_dtrans.len() < (if has_w { 768usize } else { 512usize })) || (f_acc.len() < 2usize)) {
        return SingleLead::None;
    };
    let mut f_dmask: usize = (f_dtrans.len() - 1usize);
    let mut f_amask: usize = (f_acc.len() - 1usize);
    if !(un_direct_ok(
        &(f_dtrans),
        &(f_acc),
        f_dmask,
        f_amask,
        if has_w { 3usize } else { 2usize },
    )) {
        return SingleLead::None;
    };
    let mut wc: usize = (((*alphabet).cells)[0] as usize);
    if (wc < stride)
        && (((*next)[(stride + wc)] != 0u16)
            || (has_w && ((*next)[((2usize * stride) + wc)] != 0u16)))
    {
        return SingleLead::None;
    };
    let mut cnt: usize = 0usize;
    let mut b0: u8 = 0u8;
    let mut b1: u8 = 0u8;
    for b in 0..128 {
        if (((f_dtrans)[(256usize + b)] != DDEAD_ENTRY)
            || (has_w && ((f_dtrans)[(512usize + b)] != DDEAD_ENTRY)))
        {
            if (cnt == 0usize) {
                b0 = (b as u8);
            } else if (cnt == 1usize) {
                b1 = (b as u8);
            } else {
                return SingleLead::None;
            };
            cnt += 1usize;
        };
    }
    if (cnt == 0usize) {
        return SingleLead::Empty;
    };
    if (cnt == 1usize) {
        return SingleLead::Exact { byte: b0 };
    };
    let mut fold: bool = ((((b0 ^ b1) == 32u8) && ((b0 | 32u8) >= b'a')) && ((b0 | 32u8) <= b'z'));
    if fold {
        SingleLead::Fold { lower: (b0 | 32u8) }
    } else {
        SingleLead::None
    }
}

// pkg/regex/find/exact.blood:710
pub fn find_all_lead_byte_into(mut m: &Matcher, mut d: &[u8], mut out: &mut Vec<Span>) -> usize {
    let (needle, fold): (u8, bool) = match (*m).single_lead {
        SingleLead::None => return 0usize,
        SingleLead::Empty => return (d.len() + 1usize),
        SingleLead::Exact { byte: byte } => (byte, false),
        SingleLead::Fold { lower: lower } => (lower, true),
    };
    let mut has_w: bool = ((*m).word_start != 1usize);
    let mut f_dtrans: &[u16] = (&((*m).fwd.direct)[0..((*m).fwd.direct).len()]);
    let mut f_acc: &[usize] = (&((*m).fwd.accepts)[0..((*m).fwd.accepts).len()]);
    let mut f_dmask: usize = (f_dtrans.len() - 1usize);
    let mut f_amask: usize = (f_acc.len() - 1usize);
    if !(un_direct_ok(
        &(f_dtrans),
        &(f_acc),
        f_dmask,
        f_amask,
        if has_w { 3usize } else { 2usize },
    )) {
        return 0usize;
    };
    let mut at: usize = 0usize;
    let mut need: usize = (*m).prog.min_bytes;
    while (at < d.len()) && ((d.len() - at) >= need) {
        let mut cand: usize = pf_scan_byte(d, at, d.len(), needle, fold);
        if ((cand >= d.len()) || ((d.len() - cand) < need)) {
            break;
        };
        let mut nxt: usize = fwd_direct_step_cand(
            &(*m),
            d,
            &(f_dtrans),
            &(f_acc),
            f_dmask,
            f_amask,
            has_w,
            cand,
            &mut (*out),
        );
        if (nxt == usize::MAX) {
            return cand;
        };
        at = nxt;
    }
    (d.len() + 1usize)
}

// pkg/regex/find/exact.blood:733
pub fn find_all_lead_fold_into(
    mut m: &Matcher,
    mut d: &[u8],
    mut o1: usize,
    mut c1: u8,
    mut m1: u8,
    mut o2: usize,
    mut c2: u8,
    mut m2: u8,
    mut fmask: usize,
    mut out: &mut Vec<Span>,
) -> usize {
    let mut has_w: bool = ((*m).word_start != 1usize);
    let mut f_dtrans: &[u16] = (&((*m).fwd.direct)[0..((*m).fwd.direct).len()]);
    let mut f_acc: &[usize] = (&((*m).fwd.accepts)[0..((*m).fwd.accepts).len()]);
    let mut f_dmask: usize = (f_dtrans.len() - 1usize);
    let mut f_amask: usize = (f_acc.len() - 1usize);
    if ((!(un_direct_ok(
        &(f_dtrans),
        &(f_acc),
        f_dmask,
        f_amask,
        if has_w { 3usize } else { 2usize },
    )) || ((f_acc)[1] != 0usize))
        || (has_w && ((f_acc)[2] != 0usize)))
    {
        return 0usize;
    };
    let mut lit: &[u8] = ((*m).prog.lead_lit).as_bytes();
    let mut need: usize = (*m).prog.min_bytes;
    let mut at: usize = 0usize;
    while (at < d.len()) && ((d.len() - at) >= need) {
        let mut cand: usize = lead_fold_next(d, at, lit, o1, c1, m1, o2, c2, m2, fmask);
        if ((cand >= d.len()) || ((d.len() - cand) < need)) {
            break;
        };
        let mut nxt: usize = fwd_direct_step_cand(
            &(*m),
            d,
            &(f_dtrans),
            &(f_acc),
            f_dmask,
            f_amask,
            has_w,
            cand,
            &mut (*out),
        );
        if (nxt == usize::MAX) {
            return cand;
        };
        at = nxt;
    }
    (d.len() + 1usize)
}

// pkg/regex/find/exact.blood:753
pub fn find_all_direct_into(
    mut m: &Matcher,
    mut d: &[u8],
    mut start_at: usize,
    mut out: &mut Vec<Span>,
) -> usize {
    let mut use_inner: bool =
        (!(matches!((*m).inner, InnerSkip::None)) && inner_ready((*m).inner, d, start_at));
    let mut r_lo: u8 = 0u8;
    let mut r_span: u8 = 0u8;
    let mut mode: u8 = 0u8;
    if use_inner {
        mode = 2u8;
    } else if let LeadSkip::None = ((*m).lead) {
        match (*m).skip {
            SkipKind::None => {
                mode = 0u8;
            }
            SkipKind::Range { lo: lo, span: span } => {
                mode = 1u8;
                r_lo = lo;
                r_span = span;
            }
            _ => return start_at,
        };
    } else {
        return start_at;
    };
    let mut u_dtrans: &[u16] = (&((*m).un.direct)[0..((*m).un.direct).len()]);
    let mut u_acc: &[usize] = (&((*m).un.accepts)[0..((*m).un.accepts).len()]);
    let mut f_dtrans: &[u16] = (&((*m).fwd.direct)[0..((*m).fwd.direct).len()]);
    let mut f_acc: &[usize] = (&((*m).fwd.accepts)[0..((*m).fwd.accepts).len()]);
    let mut u_dmask: usize = (u_dtrans.len() - 1usize);
    let mut u_amask: usize = (u_acc.len() - 1usize);
    let mut f_dmask: usize = (f_dtrans.len() - 1usize);
    let mut f_amask: usize = (f_acc.len() - 1usize);
    let mut two_starts: bool = (((*m).word_mask != 0usize) && (u_acc.len() > 2usize));
    let mut has_w: bool = ((*m).word_start != 1usize);
    if !(un_direct_ok(
        &(u_dtrans),
        &(u_acc),
        u_dmask,
        u_amask,
        if two_starts { 3usize } else { 2usize },
    )) {
        return start_at;
    };
    if !(un_direct_ok(
        &(f_dtrans),
        &(f_acc),
        f_dmask,
        f_amask,
        if has_w { 3usize } else { 2usize },
    )) {
        return start_at;
    };
    if has_w && ((*m).word_start != 2usize) {
        return start_at;
    };
    if (((((u_acc)[1] != 0usize) || (two_starts && ((u_acc)[2] != 0usize)))
        || ((f_acc)[1] != 0usize))
        || (has_w && ((f_acc)[2] != 0usize)))
    {
        return start_at;
    };
    let mut idle_lim: usize = if two_starts { 512usize } else { 256usize };
    let mut idle_lo: [u8; 32] = [0u8; 32];
    if (mode == 0u8) && !(two_starts) && (d.len() >= 64usize) {
        let mut esc: usize = 0usize;
        for b in 0..128 {
            if ((u_dtrans)[((256usize + b) & u_dmask)] != 256u16) {
                ascii_nib_add(&mut (idle_lo), (b as u8));
                esc += 1usize;
            };
        }
        if (esc <= 40usize) {
            mode = 3u8;
        };
    };
    let mut min_b: usize = if (mode == 2u8) {
        inner_min_before((*m).inner)
    } else {
        0usize
    };
    let mut scan_lim: usize = 0usize;
    let mut at: usize = start_at;
    while (at < d.len()) {
        let mut s: usize = (un_init_direct(&(*m), d, at, two_starts) << 8usize);
        let mut win_lo: usize = at;
        let mut i: usize = at;
        let mut found_win: usize = usize::MAX;
        while (i < d.len()) {
            if (s <= idle_lim) {
                if (mode == 1u8) && (((d)[i] - r_lo) > r_span) {
                    let mut hit: usize = un_range_hit(d, i, r_lo, r_span);
                    if (hit >= d.len()) {
                        return (d.len() + 1usize);
                    };
                    un_jump_direct(&(*m), d, hit, two_starts, &mut (s), &mut (i), &mut (win_lo));
                } else if (mode == 2u8) && (i >= scan_lim) {
                    let mut hit: usize = inner_find_hit((*m).inner, d, i);
                    if (hit >= d.len()) {
                        return (d.len() + 1usize);
                    };
                    scan_lim = if (hit < min_b) {
                        0usize
                    } else if ((hit - min_b) < d.len()) {
                        ((hit - min_b) + 1usize)
                    } else {
                        d.len()
                    };
                    let mut floor: usize = inner_start_floor((*m).inner, d, i, hit);
                    if (floor > i) {
                        un_jump_direct(
                            &(*m),
                            d,
                            floor,
                            two_starts,
                            &mut (s),
                            &mut (i),
                            &mut (win_lo),
                        );
                    };
                } else if (mode == 3u8) && ((d)[i] < 128u8) && !(ascii_nib_hit(idle_lo, (d)[i])) {
                    let mut p: usize = skip_idle_nib_wide(d, (i + 1usize), idle_lo);
                    if (p >= d.len()) {
                        return (d.len() + 1usize);
                    };
                    i = p;
                    win_lo = p;
                };
            };
            let mut e: u32 = ((u_dtrans)[((s + ((d)[i] as usize)) & u_dmask)] as u32);
            if (e < DPURE_MATCH_BIT) {
                s = (e as usize);
                i = (i + 1usize);
                if (s <= idle_lim) {
                    win_lo = i;
                };
                continue;
            };
            if (e >= DDEAD_U32) {
                if (e == DDEAD_U32) {
                    return (d.len() + 1usize);
                };
                match match_un_direct_wide(&(*m), d, i, (s >> 8usize), win_lo, two_starts, &(u_acc))
                {
                    UnWideStep::Matched { value: pos } => {
                        found_win = pos;
                        break;
                    }
                    UnWideStep::Dead => return (d.len() + 1usize),
                    UnWideStep::Cont {
                        s: ns,
                        i: ni,
                        win_lo: nw,
                    } => {
                        s = ns;
                        i = ni;
                        win_lo = nw;
                        continue;
                    }
                };
            };
            s = ((e & DSTATE_MASK) as usize);
            i = (i + 1usize);
            if (s <= idle_lim) {
                win_lo = i;
            };
            let mut idx: usize = (s >> 8usize);
            if (((e & DPURE_MATCH_BIT) != 0u32)
                || match_accept(&(*m), (u_acc)[(idx & u_amask)], idx, true, d, i))
            {
                found_win = win_lo;
                break;
            };
        }
        if (found_win == usize::MAX) {
            return (d.len() + 1usize);
        };
        let mut dst: usize =
            if has_w && (found_win > 0usize) && match_prev_word_bytes(&(*m), d, found_win) {
                512usize
            } else {
                256usize
            };
        let mut dp: usize = found_win;
        let mut best: usize = usize::MAX;
        let mut spec_base: usize = found_win;
        while (dp < d.len()) {
            let mut fe: u32 = ((f_dtrans)[((dst + ((d)[dp] as usize)) & f_dmask)] as u32);
            if (fe < DPURE_MATCH_BIT) {
                dst = (fe as usize);
                dp = (dp + 1usize);
                if ((dp - spec_base) >= DEAD_CK_TRIGGER) {
                    return found_win;
                };
                continue;
            };
            if (fe >= DDEAD_U32) {
                if (fe == DDEAD_U32) {
                    break;
                };
                let mut wr: FwdWideRes = match_fwd_direct_wide(&(*m), d, dp, (dst >> 8usize));
                if (wr.e == 0u32) {
                    break;
                };
                dst = wr.st;
                dp = wr.i;
                if (wr.e >= PURE_MATCH_BIT)
                    && (((wr.e & PURE_MATCH_BIT) != 0u32)
                        || match_accept(
                            &(*m),
                            (f_acc)[((dst >> 8usize) & f_amask)],
                            (dst >> 8usize),
                            false,
                            d,
                            dp,
                        ))
                {
                    best = dp;
                    spec_base = dp;
                } else if ((dp - spec_base) >= DEAD_CK_TRIGGER) {
                    return found_win;
                };
                continue;
            };
            dst = ((fe & DSTATE_MASK) as usize);
            dp = (dp + 1usize);
            if (((fe & DPURE_MATCH_BIT) != 0u32)
                || match_accept(
                    &(*m),
                    (f_acc)[((dst >> 8usize) & f_amask)],
                    (dst >> 8usize),
                    false,
                    d,
                    dp,
                ))
            {
                best = dp;
                spec_base = dp;
            } else if ((dp - spec_base) >= DEAD_CK_TRIGGER) {
                return found_win;
            };
        }
        if ((best == usize::MAX) || (best <= found_win)) {
            return found_win;
        };
        (*out).push(Span {
            lo: found_win,
            hi: best,
        });
        at = best;
    }
    (d.len() + 1usize)
}

// pkg/regex/find/exact.blood:867
pub fn find_all_dfa_into(
    mut m: &Matcher,
    mut d: &[u8],
    mut byte_step: bool,
    mut out: &mut Vec<Span>,
) -> () {
    if (d.len() < (*m).prog.min_bytes) {
        return ();
    };
    if !((*m).anchored) && !((*m).use_pike) && (d.len() >= 32usize) {
        if let Some(CountedRun {
            atom: atom,
            min: min,
            max: max,
            lazy: false,
            ..
        }) = ((*m).prog.run.clone())
            && (min >= 1usize)
            && (max == usize::MAX)
        {
            let mut ok_run: bool = false;
            let mut hi_bail: bool = false;
            let mut lo_a: [u8; 32] = [0u8; 32];
            match atom.clone() {
                RunAtom::Bytes { set: set } => {
                    ok_run = true;
                    for b in 128..256 {
                        if (set).contains((b as u8)) {
                            ok_run = false;
                            break;
                        };
                    }
                    if ok_run {
                        for b in 0..128 {
                            if (set).contains((b as u8)) {
                                ascii_nib_add(&mut (lo_a), (b as u8));
                            };
                        }
                    };
                }
                RunAtom::Scalars { ascii: ascii, .. } => {
                    ok_run = true;
                    hi_bail = true;
                    for b in 0..128 {
                        if (ascii).contains((b as u8)) {
                            ascii_nib_add(&mut (lo_a), (b as u8));
                        };
                    }
                }
                _ => (),
            };
            if ok_run {
                let _ = run_ascii_simd_into(
                    &(*m),
                    d,
                    lo_a,
                    lo_a,
                    true,
                    min,
                    usize::MAX,
                    hi_bail,
                    false,
                    byte_step,
                    &mut (*out),
                );
                return ();
            };
        };
    };
    if (*m).teddy_full {
        if let Some(td) = ((*m).teddy.clone()) {
            teddy_find_all_spans_into(&(td), d, true, &mut (*out));
            return ();
        };
    };
    let mut resume_at: usize = 0usize;
    if !((*m).anchored)
        && !((*m).teddy_full)
        && !((*m).has_uni_nwb)
        && (matches!((*m).prog.run, None))
        && (((*m).fwd.trans).len() > 0usize)
        && (((*m).fwd.accepts).len() >= 2usize)
    {
        if let Some(td) = ((*m).teddy.clone()) {
            resume_at = teddy_find_all_pf_into(&(*m), &(td), d, &mut (*out));
            if (resume_at > d.len()) {
                return ();
            };
        };
    };
    let mut eff_lead: LeadSkip = if !(matches!((*m).lead, LeadSkip::None)) {
        (*m).lead
    } else if !((*m).anchored)
        && !((*m).use_pike)
        && (((*m).un.trans).len() == 0usize)
        && (((*m).fwd.trans).len() > 0usize)
        && (((*m).fwd.accepts).len() > 1usize)
        && (((*m).fwd.accepts)[1] == 0usize)
        && (((*m).word_start != 2usize)
            || ((((*m).fwd.accepts).len() > 2usize) && (((*m).fwd.accepts)[2] == 0usize)))
        && ((matches!((*m).prog.lead, LeadSkip::Exact { full: false, .. }))
            || (matches!((*m).prog.lead, LeadSkip::Fold { full: false, .. })))
    {
        (*m).prog.lead
    } else {
        LeadSkip::None
    };
    match eff_lead {
        LeadSkip::Exact {
            full: true,
            o1: o1,
            c1: c1,
            o2: o2,
            c2: c2,
        } => {
            let mut lit: &[u8] = ((*m).prog.lead_lit).as_bytes();
            let mut n: usize = lit.len();
            if ((n == 0usize) || (n > d.len())) {
                return ();
            };
            let mut at: usize = 0usize;
            let mut stop: usize = (d.len() - n);
            if (n == 1usize) {
                let mut b0: u8 = (lit)[0];
                while (at <= stop) {
                    let mut hit: usize = std_bytes_find_byte(&(d), at, d.len(), b0);
                    if (hit > stop) {
                        break;
                    };
                    (*out).push(Span {
                        lo: hit,
                        hi: (hit + 1usize),
                    });
                    at = (hit + 1usize);
                }
            } else if (o1 < n) && (o2 < n) {
                if (((d.len() - n) + 1usize) >= 64usize) {
                    find_all_exact_rare_into(d, lit, o1, c1, o2, c2, &mut (*out));
                } else {
                    let mut false_hits: usize = 0usize;
                    while (at <= stop) {
                        let mut hit: usize =
                            lead_exact_find_rare(d, at, lit, o1, c1, o2, c2, &mut (false_hits));
                        if (hit > stop) {
                            break;
                        };
                        (*out).push(Span {
                            lo: hit,
                            hi: (hit + n),
                        });
                        at = (hit + n);
                    }
                };
            } else {
                while (at <= stop) {
                    let mut hit: usize = std_bytes_find(d, at, d.len(), lit);
                    if (hit > stop) {
                        break;
                    };
                    (*out).push(Span {
                        lo: hit,
                        hi: (hit + n),
                    });
                    at = (hit + n);
                }
            };
            return ();
        }
        LeadSkip::Exact {
            full: false,
            o1: o1,
            c1: c1,
            o2: o2,
            c2: c2,
        } => {
            if (resume_at == 0usize)
                && !((*m).anchored)
                && !((*m).has_uni_nwb)
                && (((*m).word_start == 1usize)
                    || (((*m).word_start == 2usize) && (((*m).fwd.accepts).len() >= 3usize)))
                && let None = ((*m).prog.run.clone())
                && let None = ((*m).teddy.clone())
                && (((*m).fwd.trans).len() > 0usize)
                && (((*m).fwd.accepts).len() >= 2usize)
                && ((*m).prog.lead_lit.len() >= 2usize)
                && (d.len() >= (*m).prog.lead_lit.len())
            {
                resume_at = find_all_lead_exact_into(&(*m), d, o1, c1, o2, c2, &mut (*out));
                if (resume_at > d.len()) {
                    return ();
                };
            };
        }
        LeadSkip::Fold {
            full: false,
            o1: o1,
            c1: c1,
            m1: m1,
            o2: o2,
            c2: c2,
            m2: m2,
            fmask: fmask,
        } => {
            if (resume_at == 0usize)
                && !((*m).anchored)
                && !((*m).use_pike)
                && !((*m).has_uni_nwb)
                && (((*m).word_start == 1usize)
                    || (((*m).word_start == 2usize) && (((*m).fwd.accepts).len() >= 3usize)))
                && (matches!((*m).prog.run, None))
                && (matches!((*m).teddy, None))
                && (matches!((*m).wide, None))
                && ((*m).prog.min_bytes >= 1usize)
                && (((*m).fwd.direct).len() >= 512usize)
            {
                resume_at =
                    find_all_lead_fold_into(&(*m), d, o1, c1, m1, o2, c2, m2, fmask, &mut (*out));
                if (resume_at > d.len()) {
                    return ();
                };
            };
        }
        LeadSkip::Fold {
            full: true,
            o1: o1,
            c1: c1,
            m1: m1,
            o2: o2,
            c2: c2,
            m2: m2,
            fmask: fmask,
        } => {
            let mut lit: &[u8] = ((*m).prog.lead_lit).as_bytes();
            let mut n: usize = lit.len();
            let mut at: usize = 0;
            while (at <= d.len()) {
                let mut hit: usize = lead_fold_next(d, at, lit, o1, c1, m1, o2, c2, m2, fmask);
                if (hit >= d.len()) {
                    break;
                };
                (*out).push(Span {
                    lo: hit,
                    hi: (hit + n),
                });
                at = (hit + n);
            }
            return ();
        }
        _ => (),
    };
    if (resume_at == 0usize)
        && !((*m).anchored)
        && !((*m).use_pike)
        && !((*m).teddy_full)
        && (matches!((*m).teddy, None))
        && (matches!((*m).prog.run, None))
        && (matches!((*m).wide, None))
        && ((*m).prog.min_bytes >= 1usize)
        && (((*m).fwd.direct).len() >= 512usize)
    {
        let mut has_un: bool = (((*m).un.direct).len() >= 512usize);
        let mut lead_bailed: bool = false;
        if let LeadSkip::None = (eff_lead) {
            let mut can_dir: bool = (has_un
                && ((matches!((*m).skip, SkipKind::None))
                    || (matches!((*m).skip, SkipKind::Range { .. }))));
            if (matches!((*m).inner, InnerSkip::None)) && (d.len() >= 32usize) {
                resume_at = try_find_all_ascii_run_into(
                    &(*m),
                    d,
                    &(&((*m).fwd.direct)[0..((*m).fwd.direct).len()]),
                    can_dir,
                    byte_step,
                    &mut (*out),
                );
                if (resume_at > d.len()) {
                    return ();
                };
            };
            if (resume_at == 0usize) && !(matches!((*m).single_lead, SingleLead::None)) {
                resume_at = find_all_lead_byte_into(&(*m), d, &mut (*out));
                if (resume_at > d.len()) {
                    return ();
                };
                lead_bailed = (resume_at > 0usize);
            };
        };
        if has_un && !(lead_bailed) {
            resume_at = find_all_direct_into(&(*m), d, resume_at, &mut (*out));
            if (resume_at > d.len()) {
                return ();
            };
        };
    };
    if (resume_at == 0usize)
        && !((*m).anchored)
        && !((*m).use_pike)
        && !((*m).teddy_full)
        && (matches!((*m).teddy, None))
        && (matches!((*m).prog.run, None))
        && (matches!((*m).wide, None))
        && (matches!((*m).lead, LeadSkip::None))
        && (matches!((*m).inner, InnerSkip::None))
        && (((*m).un.trans).len() == 0usize)
        && (((*m).accepts).len() > 64usize)
    {
        find_all_slow_into(&(*m), d, byte_step, &mut (*out));
        return ();
    };
    let mut can_cache_dead: bool = (((((((!((*m).anchored) && !((*m).use_pike))
        && !((*m).teddy_full))
        && (matches!((*m).prog.run, None)))
        && (matches!((*m).wide, None)))
        && (((*m).fwd.trans).len() > 0usize))
        && (((*m).un.trans).len() > 0usize))
        && (d.len() >= DEAD_CK_TRIGGER));
    let mut empty_ck: &[usize] = &([]);
    let mut at: usize = resume_at;
    let mut last_end: Option<usize> = None;
    while (at <= d.len()) {
        let mut saw_dead: bool = false;
        let mut found: Option<Span> = if can_cache_dead {
            let mut start: usize =
                if ((byte_step && !((*m).alphabet.raw_ill)) || (*m).prog.byte_mode) {
                    at
                } else {
                    align_utf8_ceil(d, at)
                };
            if ((d.len() - start) < (*m).prog.min_bytes) {
                None
            } else {
                search_fast_cached(
                    &(*m),
                    d,
                    start,
                    &(empty_ck),
                    DEAD_CK_MIN_SHIFT,
                    &mut (saw_dead),
                )
            }
        } else {
            search_at(&(*m), d, at, byte_step)
        };
        match found {
            Some(sp) => {
                if (sp.lo == sp.hi) && (last_end == Some(sp.hi)) {
                    at = pike_step_empty_mode(d, sp.lo, (byte_step || (*m).prog.byte_mode));
                } else {
                    (*out).push(sp);
                    last_end = Some(sp.hi);
                    at = pike_advance_mode(d, sp, (byte_step || (*m).prog.byte_mode));
                };
                if saw_dead && (at <= d.len()) && ((d.len() - at) >= (*m).prog.min_bytes) {
                    find_all_dfa_cached_tail(
                        &(*m),
                        d,
                        byte_step,
                        at,
                        last_end,
                        sp.lo,
                        sp.hi,
                        &mut (*out),
                    );
                    return ();
                };
            }
            None => break,
        };
    }
}

// pkg/regex/find/exact.blood:1042
#[cold]
pub fn find_all_dfa_cached_tail(
    mut m: &Matcher,
    mut d: &[u8],
    mut byte_step: bool,
    mut start_at: usize,
    mut start_last_end: Option<usize>,
    mut first_lo: usize,
    mut first_best: usize,
    mut out: &mut Vec<Span>,
) -> () {
    let mut ck_shift: u32 = DEAD_CK_MIN_SHIFT;
    while (d.len() > 0usize)
        && (((d.len() - 1usize) >> (ck_shift as usize)) >= DEAD_CK_SLOTS)
        && (ck_shift < DEAD_CK_MAX_SHIFT)
    {
        ck_shift = (ck_shift + 1u32);
    }
    let mut dead_ck: [usize; 1024] = [0usize; 1024];
    dead_tail_record(&(*m), d, first_lo, first_best, ck_shift, &mut (dead_ck));
    let mut at: usize = start_at;
    let mut last_end: Option<usize> = start_last_end;
    while (at <= d.len()) {
        let mut start: usize = if ((byte_step && !((*m).alphabet.raw_ill)) || (*m).prog.byte_mode) {
            at
        } else {
            align_utf8_ceil(d, at)
        };
        if ((d.len() - start) < (*m).prog.min_bytes) {
            break;
        };
        let mut saw_dead: bool = false;
        match search_fast_cached(&(*m), d, start, &(dead_ck), ck_shift, &mut (saw_dead)) {
            Some(sp) => {
                if (sp.lo == sp.hi) && (last_end == Some(sp.hi)) {
                    at = pike_step_empty_mode(d, sp.lo, (byte_step || (*m).prog.byte_mode));
                } else {
                    (*out).push(sp);
                    last_end = Some(sp.hi);
                    at = pike_advance_mode(d, sp, (byte_step || (*m).prog.byte_mode));
                };
                if saw_dead && (at <= d.len()) && ((d.len() - at) >= (*m).prog.min_bytes) {
                    dead_tail_record(&(*m), d, sp.lo, sp.hi, ck_shift, &mut (dead_ck));
                };
            }
            None => break,
        };
    }
}
