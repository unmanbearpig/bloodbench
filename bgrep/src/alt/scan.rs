// Ported from apps/bgrep/alt/scan.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/alt/scan.blood:5
#[inline]
pub fn alt_holds(mut data: &[u8], mut at: usize, mut h: &[u8], mut fold: bool) -> bool {
    (((at + h.len()) <= data.len())
        && (if fold {
            fold_holds(data, at, h)
        } else {
            lit_holds(data, at, h)
        }))
}

// apps/bgrep/alt/scan.blood:10
#[inline]
pub fn alt_at(
    mut data: &[u8],
    mut at: usize,
    mut plan: &AltPlan,
    mut slot: &[u8],
    mut word: bool,
) -> Option<Submatch> {
    if word && !(word_left_ok(data, at)) {
        return None;
    };
    let mut b: u8 = (data)[at];
    let mut tag: usize = ((slot)[(b as usize)] as usize);
    if (tag == 0) {
        return None;
    };
    if (tag < 255) {
        let mut h: &[u8] = (((*plan).needles)[(tag - 1)]).as_slice();
        let mut end: usize = (at + h.len());
        return if alt_holds(data, at, h, (*plan).fold) && (!(word) || word_right_ok(data, end)) {
            Some(Submatch {
                start: at,
                end: end,
            })
        } else {
            None
        };
    };
    let mut bu: usize = (b as usize);
    let mut lo: usize = (((*plan).by_first_off)[bu] as usize);
    let mut hi: usize = (((*plan).by_first_off)[(bu + 1)] as usize);
    for p in lo..hi {
        let mut h: &[u8] = (((*plan).needles)[(((*plan).by_first_idx)[p] as usize)]).as_slice();
        if alt_holds(data, at, h, (*plan).fold) {
            let mut end: usize = (at + h.len());
            if (!(word) || word_right_ok(data, end)) {
                return Some(Submatch {
                    start: at,
                    end: end,
                });
            };
        };
    }
    None
}

// apps/bgrep/alt/scan.blood:38
#[inline]
pub fn alt_drain_swar(
    mut data: &[u8],
    mut base: usize,
    mut last: usize,
    mut mask: usize,
    mut plan: &AltPlan,
    mut slot: &[u8],
    mut word: bool,
) -> Option<Submatch> {
    let mut hit: usize = mask;
    while (hit != 0) {
        let mut pos: usize = (base + (((hit).trailing_zeros() as usize) >> 3));
        if (pos > last) {
            return None;
        };
        if ((slot)[((data)[pos] as usize)] != 0) {
            if let Some(sm) = (alt_at(data, pos, &(*plan), slot, word)) {
                return Some(sm);
            };
        };
        hit = (hit & (hit - 1));
    }
    None
}

// apps/bgrep/alt/scan.blood:52
#[inline]
pub fn alt_scan_scalar(
    mut data: &[u8],
    mut from: usize,
    mut stop: usize,
    mut plan: &AltPlan,
    mut slot: &[u8],
    mut word: bool,
) -> Option<Submatch> {
    for at in from..stop {
        if ((slot)[((data)[at] as usize)] != 0) {
            if let Some(sm) = (alt_at(data, at, &(*plan), slot, word)) {
                return Some(sm);
            };
        };
    }
    None
}

// apps/bgrep/alt/scan.blood:63
#[inline]
pub fn drain_alt_mask(
    mut data: &[u8],
    mut base: usize,
    mut mask: usize,
    mut plan: &AltPlan,
    mut slot: &[u8],
    mut word: bool,
) -> Option<Submatch> {
    let mut m: usize = mask;
    while (m != 0) {
        let mut pos: usize = (base + ((m).trailing_zeros() as usize));
        if ((slot)[((data)[pos] as usize)] != 0) {
            if let Some(sm) = (alt_at(data, pos, &(*plan), slot, word)) {
                return Some(sm);
            };
        };
        m = (m & (m - 1));
    }
    None
}

// apps/bgrep/alt/scan.blood:78
pub fn alt_next_wide(
    mut data: &[u8],
    mut from: usize,
    mut plan: &AltPlan,
    mut word: bool,
) -> Option<Submatch> {
    let mut slot: &[u8] = ((*plan).slot).as_slice();
    let mut at: usize = from;
    if let Some(ac) = ((*plan).wide.as_ref()) {
        while (at < data.len()) {
            match rx_AhoCorasick_find_bytes_at(&(ac), data, at) {
                None => return None,
                Some(sp) => {
                    let mut lo: usize = sp.lo;
                    let mut hi: usize = sp.hi;
                    if !(word) {
                        return Some(Submatch { start: lo, end: hi });
                    };
                    if word_left_ok(data, lo) {
                        if word_right_ok(data, hi) {
                            return Some(Submatch { start: lo, end: hi });
                        };
                        if let Some(sm) = (alt_at(data, lo, &(*plan), slot, true)) {
                            return Some(sm);
                        };
                    };
                    at = (lo + 1);
                }
            };
        }
        return None;
    };
    alt_next(data, from, &(*plan), word)
}

// apps/bgrep/alt/scan.blood:104
pub fn alt_next_teddy_word(
    mut data: &[u8],
    mut from: usize,
    mut td: &rx_Teddy,
    mut plan: &AltPlan,
) -> Option<Submatch> {
    let mut slot: &[u8] = ((*plan).slot).as_slice();
    let mut at: usize = from;
    while (at < data.len()) {
        match rx_Teddy_find_at(&(*td), data, at) {
            None => return None,
            Some(mm) => {
                if word_left_ok(data, mm.lo) {
                    if word_right_ok(data, mm.hi) {
                        return Some(Submatch {
                            start: mm.lo,
                            end: mm.hi,
                        });
                    };
                    if let Some(sm) = (alt_at(data, mm.lo, &(*plan), slot, true)) {
                        return Some(sm);
                    };
                };
                at = (mm.lo + 1);
            }
        };
    }
    None
}

// apps/bgrep/alt/scan.blood:129
#[inline]
pub fn alt_next_teddy(
    mut data: &[u8],
    mut from: usize,
    mut td: &rx_Teddy,
    mut plan: &AltPlan,
    mut word: bool,
) -> Option<Submatch> {
    if !(word) {
        return match rx_Teddy_find_at(&(*td), data, from) {
            Some(mm) => Some(Submatch {
                start: mm.lo,
                end: mm.hi,
            }),
            None => None,
        };
    };
    alt_next_teddy_word(data, from, &(*td), &(*plan))
}

// apps/bgrep/alt/scan.blood:139
pub fn alt_next(
    mut data: &[u8],
    mut from: usize,
    mut plan: &AltPlan,
    mut word: bool,
) -> Option<Submatch> {
    let mut set: &[u8] = ((*plan).set).as_slice();
    let mut slot: &[u8] = ((*plan).slot).as_slice();
    let mut at: usize = from;
    while ((at + 64) <= data.len()) {
        let mut m: usize = mask64_set(data, at, set);
        while (m != 0) {
            match alt_at(
                data,
                (at + ((m).trailing_zeros() as usize)),
                &(*plan),
                slot,
                word,
            ) {
                Some(sm) => return Some(sm),
                None => m = (m & (m - 1)),
            };
        }
        at = (at + 64);
    }
    alt_scan_scalar(data, at, data.len(), &(*plan), slot, word)
}

// apps/bgrep/alt/scan.blood:157
pub fn alt_next_range_one(
    mut data: &[u8],
    mut from: usize,
    mut r0: AltSpan,
    mut plan: &AltPlan,
    mut word: bool,
) -> Option<Submatch> {
    if (from >= data.len()) {
        return None;
    };
    let mut sr: SwarRange = swar_range(r0.lo, r0.span, r0.fold_mask);
    let mut sr_exact: SwarRange = SwarRange {
        below: sr.below,
        above: sr.above,
        fm: 0usize,
    };
    let mut slot: &[u8] = ((*plan).slot).as_slice();
    let mut last: usize = (data.len() - 1);
    let mut at: usize = from;
    if (r0.fold_mask == 0u8) {
        while ((at + 256) <= data.len()) {
            if block_range_one(&(&(data)[at..(at + 256)]), r0.lo, r0.span) {
                let mut r: usize = at;
                while (r < (at + 256)) {
                    let mut hit: usize = swar_in_range(std_bytes_load_u64_le(data, r), sr_exact);
                    if let Some(sm) = (alt_drain_swar(data, r, last, hit, &(*plan), slot, word)) {
                        return Some(sm);
                    };
                    r = (r + 8);
                }
            };
            at = (at + 256);
        }
    };
    while ((at + 8) <= data.len()) {
        let mut hit: usize = swar_in_range(std_bytes_load_u64_le(data, at), sr);
        if let Some(sm) = (alt_drain_swar(data, at, last, hit, &(*plan), slot, word)) {
            return Some(sm);
        };
        at = (at + 8);
    }
    alt_scan_scalar(data, at, data.len(), &(*plan), slot, word)
}

// apps/bgrep/alt/scan.blood:186
pub fn alt_next_range_pair(
    mut data: &[u8],
    mut from: usize,
    mut r0: AltSpan,
    mut r1: AltSpan,
    mut col1: usize,
    mut plan: &AltPlan,
    mut word: bool,
) -> Option<Submatch> {
    if ((data.len() < (*plan).min_len) || (from > (data.len() - (*plan).min_len))) {
        return None;
    };
    let mut last: usize = (data.len() - (*plan).min_len);
    let mut sr0: SwarRange = swar_range(r0.lo, r0.span, r0.fold_mask);
    let mut sr1: SwarRange = swar_range(r1.lo, r1.span, r1.fold_mask);
    let mut slot: &[u8] = ((*plan).slot).as_slice();
    let mut at: usize = from;
    let mut sparse_skip: bool = true;
    while (at <= last) && (((at + 256) + col1) <= data.len()) {
        if sparse_skip {
            let mut any: bool = if (r0.fold_mask == 0u8) && (r1.fold_mask == 0u8) {
                block_range_pair(
                    &(&(data)[at..(at + 256)]),
                    &(&(data)[(at + col1)..((at + col1) + 256)]),
                    r0.lo,
                    r0.span,
                    r1.lo,
                    r1.span,
                )
            } else {
                block_range_pair_fold(
                    &(&(data)[at..(at + 256)]),
                    &(&(data)[(at + col1)..((at + col1) + 256)]),
                    r0.lo,
                    r0.span,
                    r0.fold_mask,
                    r1.lo,
                    r1.span,
                    r1.fold_mask,
                )
            };
            if !(any) {
                at = (at + 256);
                continue;
            };
        };
        let mut r: usize = at;
        let mut had_hit: bool = false;
        while (r < (at + 256)) {
            let mut hit: usize = (swar_in_range(std_bytes_load_u64_le(data, r), sr0)
                & swar_in_range(std_bytes_load_u64_le(data, (r + col1)), sr1));
            if (hit != 0) {
                had_hit = true;
                if let Some(sm) = (alt_drain_swar(data, r, last, hit, &(*plan), slot, word)) {
                    return Some(sm);
                };
            };
            r = (r + 8);
        }
        sparse_skip = !(had_hit);
        at = (at + 256);
    }
    while (at <= last) && (((at + 8) + col1) <= data.len()) {
        let mut hit: usize = (swar_in_range(std_bytes_load_u64_le(data, at), sr0)
            & swar_in_range(std_bytes_load_u64_le(data, (at + col1)), sr1));
        if let Some(sm) = (alt_drain_swar(data, at, last, hit, &(*plan), slot, word)) {
            return Some(sm);
        };
        at = (at + 8);
    }
    alt_scan_scalar(data, at, (last + 1), &(*plan), slot, word)
}

// apps/bgrep/alt/scan.blood:228
#[inline]
pub fn alt_drain_block(
    mut data: &[u8],
    mut at: usize,
    mut stop: usize,
    mut use_swar: bool,
    mut sr0: SwarRange,
    mut plan: &AltPlan,
    mut slot: &[u8],
    mut word: bool,
) -> Option<Submatch> {
    let mut r: usize = at;
    if use_swar {
        while ((r + 8) <= stop) {
            let mut hit: usize = swar_in_range(std_bytes_load_u64_le(data, r), sr0);
            if let Some(sm) = (alt_drain_swar(data, r, (stop - 1), hit, &(*plan), slot, word)) {
                return Some(sm);
            };
            r = (r + 8);
        }
    };
    alt_scan_scalar(data, r, stop, &(*plan), slot, word)
}

// apps/bgrep/alt/scan.blood:241
#[inline]
pub fn plan_swar0(mut plan: &AltPlan, mut sr0: &mut SwarRange) -> bool {
    match (*plan).range0 {
        Some(r0) => {
            (*sr0) = swar_range(r0.lo, r0.span, r0.fold_mask);
            true
        }
        None => false,
    }
}

// apps/bgrep/alt/scan.blood:250
pub fn alt_next_set_range(
    mut data: &[u8],
    mut from: usize,
    mut sr: SetRange,
    mut plan: &AltPlan,
    mut word: bool,
    mut mode: &mut u8,
    mut has_alt: bool,
    mut fp_streak: &mut usize,
) -> Option<Submatch> {
    if ((data.len() < (*plan).min_len) || (from > (data.len() - (*plan).min_len))) {
        return None;
    };
    let mut last: usize = (data.len() - (*plan).min_len);
    let mut slot: &[u8] = ((*plan).slot).as_slice();
    let mut at: usize = from;
    let mut sr0: SwarRange = SwarRange {
        below: 0,
        above: 0,
        fm: 0,
    };
    let mut use_swar: bool = plan_swar0(&(*plan), &mut (sr0));
    while (at <= last) && (((at + 256) + sr.max_col) <= data.len()) {
        let mut blk_hit: bool = if sr.has_rng2 {
            block_set5_range2(
                &(&(data)[(at + sr.set_col)..((at + sr.set_col) + 256)]),
                &(&(data)[(at + sr.rng_col)..((at + sr.rng_col) + 256)]),
                &(&(data)[(at + sr.rng2_col)..((at + sr.rng2_col) + 256)]),
                sr.sa,
                sr.lo,
                sr.span,
                sr.lo2,
                sr.span2,
            )
        } else {
            block_set5_range(
                &(&(data)[(at + sr.set_col)..((at + sr.set_col) + 256)]),
                &(&(data)[(at + sr.rng_col)..((at + sr.rng_col) + 256)]),
                sr.sa,
                sr.lo,
                sr.span,
            )
        };
        if blk_hit {
            let mut stop: usize = if ((at + 256) <= last) {
                (at + 256)
            } else {
                (last + 1)
            };
            if let Some(sm) = (alt_drain_block(data, at, stop, use_swar, sr0, &(*plan), slot, word))
            {
                (*fp_streak) = 0;
                return Some(sm);
            };
            (*fp_streak) = ((*fp_streak) + 2);
            if ((*fp_streak) >= 8) {
                (*fp_streak) = 0;
                (*mode) = if ((*mode) == 0u8) && has_alt {
                    1u8
                } else {
                    2u8
                };
                return alt_next_dispatch(
                    data,
                    (at + 256),
                    &(*plan),
                    word,
                    &mut (*mode),
                    &mut (*fp_streak),
                );
            };
        } else if ((*fp_streak) > 0) {
            (*fp_streak) = ((*fp_streak) - 1);
        };
        at = (at + 256);
    }
    alt_scan_scalar(data, at, (last + 1), &(*plan), slot, word)
}

// apps/bgrep/alt/scan.blood:272
pub fn alt_next_pair_set(
    mut data: &[u8],
    mut from: usize,
    mut ps: PairSet,
    mut plan: &AltPlan,
    mut word: bool,
    mut mode: &mut u8,
    mut fp_streak: &mut usize,
) -> Option<Submatch> {
    if ((data.len() < (*plan).min_len) || (from > (data.len() - (*plan).min_len))) {
        return None;
    };
    let mut last: usize = (data.len() - (*plan).min_len);
    let mut slot: &[u8] = ((*plan).slot).as_slice();
    let mut at: usize = from;
    let mut sr0: SwarRange = SwarRange {
        below: 0,
        above: 0,
        fm: 0,
    };
    let mut use_swar: bool = plan_swar0(&(*plan), &mut (sr0));
    let mut six: bool = (ps.n_set <= 6u8);
    let mut exact: bool = ((ps.fm0 == 0u8) && (ps.fm1 == 0u8));
    let mut alt_t: bool = false;
    let mut t_fp: usize = 0;
    while (at <= last) && (((at + 256) + ps.max_col) <= data.len()) {
        let mut sa_sl: &[u8] = (&(data)[(at + ps.c0)..((at + ps.c0) + 256)]);
        let mut sb_sl: &[u8] = (&(data)[(at + ps.c1)..((at + ps.c1) + 256)]);
        let mut blk_hit: bool = (!(ps.has_fast)
            || (if six {
                block_set_range_ex(sa_sl, sb_sl, ps.sa, ps.lo, ps.span, true)
            } else {
                block_set_range_ex(sa_sl, sb_sl, ps.sa, ps.lo, ps.span, false)
            }));
        if blk_hit && ps.has_trip {
            let mut sc_sl: &[u8] = (&(data)[(at + ps.c2)..((at + ps.c2) + 256)]);
            let mut sd_sl: &[u8] = (&(data)[(at + ps.c3)..((at + ps.c3) + 256)]);
            let mut s1: bool = block_trip8(
                &(if alt_t { sd_sl } else { sa_sl }),
                sb_sl,
                sc_sl,
                if alt_t { ps.pd } else { ps.pa },
                ps.pb,
                ps.pc,
                ps.fm0,
            );
            blk_hit = (s1
                && ((ps.c3 == ps.c2)
                    || block_trip8(
                        &(if alt_t { sa_sl } else { sd_sl }),
                        sb_sl,
                        sc_sl,
                        if alt_t { ps.pa } else { ps.pd },
                        ps.pb,
                        ps.pc,
                        ps.fm0,
                    )));
            if s1 && !(blk_hit) {
                t_fp = (t_fp + 2);
                if (t_fp >= 8) {
                    alt_t = !(alt_t);
                    t_fp = 0;
                };
            } else if (t_fp > 0) {
                t_fp = (t_fp - 1);
            };
        } else if blk_hit && ps.has_pair {
            blk_hit = if exact {
                block_pair8(sa_sl, sb_sl, ps.pa, ps.pb, 0u8, 0u8, false)
            } else {
                block_pair8(sa_sl, sb_sl, ps.pa, ps.pb, ps.fm0, ps.fm1, true)
            };
        };
        if blk_hit {
            let mut stop: usize = if ((at + 256) <= last) {
                (at + 256)
            } else {
                (last + 1)
            };
            if let Some(sm) = (alt_drain_block(data, at, stop, use_swar, sr0, &(*plan), slot, word))
            {
                (*fp_streak) = 0;
                return Some(sm);
            };
            (*fp_streak) = ((*fp_streak) + 2);
            if ((*fp_streak) >= 8)
                && ((matches!((*plan).range0, Some(_))) || (((*plan).set).len() <= 6))
            {
                (*fp_streak) = 0;
                (*mode) = 2u8;
                return alt_next_dispatch(
                    data,
                    (at + 256),
                    &(*plan),
                    word,
                    &mut (*mode),
                    &mut (*fp_streak),
                );
            };
        } else if ((*fp_streak) > 0) {
            (*fp_streak) = ((*fp_streak) - 1);
        };
        at = (at + 256);
    }
    alt_scan_scalar(data, at, (last + 1), &(*plan), slot, word)
}

// apps/bgrep/alt/scan.blood:301
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct AltPairLaneSpec {
    pub a0: u8,
    pub b0: u8,
    pub a1: u8,
    pub b1: u8,
    pub a2: u8,
    pub b2: u8,
    pub a3: u8,
    pub b3: u8,
    pub fm0: u8,
    pub fm1: u8,
    pub nbranch: u8,
}

// apps/bgrep/alt/scan.blood:308
#[inline(always)]
pub fn alt_pair_mask32(
    mut a: &[u8],
    mut b: &[u8],
    mut at: usize,
    mut sp: AltPairLaneSpec,
) -> Lane<32> {
    let mut raw_x: Lane<32> = Lane::<32>::load(a, at);
    let mut raw_y: Lane<32> = Lane::<32>::load(b, at);
    let mut x: Lane<32> = if (sp.fm0 != 0u8) {
        (raw_x | Lane::<32>::splat(sp.fm0))
    } else {
        raw_x
    };
    let mut y: Lane<32> = if (sp.fm1 != 0u8) {
        (raw_y | Lane::<32>::splat(sp.fm1))
    } else {
        raw_y
    };
    let mut m: Lane<32> = ((((x).eqv(Lane::<32>::splat(sp.a0)))
        & ((y).eqv(Lane::<32>::splat(sp.b0))))
        | (((x).eqv(Lane::<32>::splat(sp.a1))) & ((y).eqv(Lane::<32>::splat(sp.b1)))));
    if (sp.nbranch == 3u8) {
        (m | (((x).eqv(Lane::<32>::splat(sp.a2))) & ((y).eqv(Lane::<32>::splat(sp.b2)))))
    } else if (sp.nbranch == 4u8) {
        (m | ((((x).eqv(Lane::<32>::splat(sp.a2))) & ((y).eqv(Lane::<32>::splat(sp.b2))))
            | (((x).eqv(Lane::<32>::splat(sp.a3))) & ((y).eqv(Lane::<32>::splat(sp.b3))))))
    } else {
        m
    }
}

// apps/bgrep/alt/scan.blood:329
#[inline(always)]
pub fn alt_next_pair_hit(
    mut a: &[u8],
    mut b: &[u8],
    mut at: &mut usize,
    mut step: &mut usize,
    mut sp: AltPairLaneSpec,
) -> usize {
    let mut n: usize = (a).len();
    if (((b).len() != n) || ((*at) >= n)) {
        return 0usize;
    };
    if (n >= 64usize) && ((*at) <= (n - 64usize)) {
        let mut limit64: usize = (n - 64usize);
        while ((*at) <= limit64) {
            let mut ma: Lane<32> = alt_pair_mask32(a, b, (*at), sp);
            let mut mb: Lane<32> = alt_pair_mask32(a, b, ((*at) + 32usize), sp);
            if ((ma | mb).bitmask() != 0u32) {
                (*step) = 64usize;
                return (((ma).bitmask() as usize) | (((mb).bitmask() as usize) << 32usize));
            };
            (*at) += 64usize;
        }
    };
    while ((n - (*at)) >= 32usize) {
        let mut pm: usize = ((alt_pair_mask32(a, b, (*at), sp)).bitmask() as usize);
        if (pm != 0usize) {
            (*step) = 32usize;
            return pm;
        };
        (*at) += 32usize;
    }
    0usize
}

// apps/bgrep/alt/scan.blood:354
#[inline(always)]
pub fn alt_next_pair(
    mut data: &[u8],
    mut from: usize,
    mut sp: SmallPair,
    mut plan: &AltPlan,
    mut word: bool,
    mut ls: AltPairLaneSpec,
) -> Option<Submatch> {
    if ((data.len() < (*plan).min_len) || (from > (data.len() - (*plan).min_len))) {
        return None;
    };
    let mut starts: usize = (((data.len() - from) - (*plan).min_len) + 1);
    let mut slot: &[u8] = ((*plan).slot).as_slice();
    let mut a: &[u8] = (&(data)[(from + sp.c0)..((from + sp.c0) + starts)]);
    let mut b: &[u8] = (&(data)[(from + sp.c1)..((from + sp.c1) + starts)]);
    let mut at: usize = 0usize;
    let mut step: usize = 0usize;
    {
        loop {
            let mut mask: usize = alt_next_pair_hit(a, b, &mut (at), &mut (step), ls);
            if (mask == 0usize) {
                break;
            };
            if let Some(sm) = (drain_alt_mask(data, (from + at), mask, &(*plan), slot, word)) {
                return Some(sm);
            };
            at += step;
        }
    };
    alt_scan_scalar(data, (from + at), (from + starts), &(*plan), slot, word)
}

// apps/bgrep/alt/scan.blood:372
pub fn alt_next_pair2_exact(
    mut data: &[u8],
    mut from: usize,
    mut sp: SmallPair,
    mut plan: &AltPlan,
    mut word: bool,
) -> Option<Submatch> {
    alt_next_pair(
        data,
        from,
        sp,
        &(*plan),
        word,
        AltPairLaneSpec {
            a0: sp.a0,
            b0: sp.b0,
            a1: sp.a1,
            b1: sp.b1,
            a2: 0u8,
            b2: 0u8,
            a3: 0u8,
            b3: 0u8,
            fm0: 0u8,
            fm1: 0u8,
            nbranch: 2u8,
        },
    )
}

// apps/bgrep/alt/scan.blood:380
#[inline]
pub fn trip3_c2_first_bit(
    mut a: &[u8],
    mut b: &[u8],
    mut d: &[u8],
    mut at: usize,
    mut mask: usize,
    mut sp: SmallPair,
) -> usize {
    let mut n: usize = (a).len();
    if ((((mask == 0usize) || ((b).len() != n)) || ((d).len() != n)) || (at >= n)) {
        return 64usize;
    };
    let mut m: usize = mask;
    while (m != 0usize) {
        let mut bit: usize = ((m).trailing_zeros() as usize);
        if (bit < (n - at)) {
            let mut p: usize = (at + bit);
            let mut xa: u8 = (a)[p];
            let mut xb: u8 = (b)[p];
            let mut xd: u8 = (d)[p];
            if (((((xa == sp.a0) && (xb == sp.b0)) && (xd == sp.d0))
                || (((xa == sp.a1) && (xb == sp.b1)) && (xd == sp.d1)))
                || (((xa == sp.a2) && (xb == sp.b2)) && (xd == sp.d2)))
            {
                return bit;
            };
        };
        m = (m & (m - 1usize));
    }
    64usize
}

// apps/bgrep/alt/scan.blood:407
pub fn next_trip3_hit64(
    mut a: &[u8],
    mut b: &[u8],
    mut d: &[u8],
    mut from: usize,
    mut sp: SmallPair,
) -> usize {
    let mut n: usize = (a).len();
    if ((((b).len() != n) || ((d).len() != n)) || (from >= n)) {
        return n;
    };
    let mut ls = AltPairLaneSpec {
        a0: sp.a0,
        b0: sp.b0,
        a1: sp.a1,
        b1: sp.b1,
        a2: sp.a2,
        b2: sp.b2,
        a3: 0u8,
        b3: 0u8,
        fm0: 0u8,
        fm1: 0u8,
        nbranch: 3u8,
    };
    let mut at: usize = from;
    let mut step: usize = 0usize;
    {
        loop {
            let mut mask: usize = alt_next_pair_hit(a, b, &mut (at), &mut (step), ls);
            if (mask == 0usize) {
                return at;
            };
            let mut off: usize = trip3_c2_first_bit(a, b, d, at, mask, sp);
            if (off < 64usize) {
                return (at + off);
            };
            at += step;
        }
    }
}

// apps/bgrep/alt/scan.blood:425
pub fn next_quad1_hit128(mut a: &[u8], mut from: usize, mut sq: SmallQuad) -> usize {
    let mut n: usize = (a).len();
    if (from >= n) {
        return n;
    };
    let mut va0: Lane<32> = Lane::<32>::splat(sq.a0);
    let mut va1: Lane<32> = Lane::<32>::splat(sq.a1);
    let mut va2: Lane<32> = Lane::<32>::splat(sq.a2);
    let mut va3: Lane<32> = Lane::<32>::splat(sq.a3);
    let mut at: usize = from;
    if (n >= 128usize) && (at <= (n - 128usize)) {
        let mut limit128: usize = (n - 128usize);
        while (at <= limit128) {
            let mut x0: Lane<32> = Lane::<32>::load(a, at);
            let mut m0: Lane<32> =
                ((((x0).eqv(va0)) | ((x0).eqv(va1))) | (((x0).eqv(va2)) | ((x0).eqv(va3))));
            let mut x1: Lane<32> = Lane::<32>::load(a, (at + 32usize));
            let mut m1: Lane<32> =
                ((((x1).eqv(va0)) | ((x1).eqv(va1))) | (((x1).eqv(va2)) | ((x1).eqv(va3))));
            let mut x2: Lane<32> = Lane::<32>::load(a, (at + 64usize));
            let mut m2: Lane<32> =
                ((((x2).eqv(va0)) | ((x2).eqv(va1))) | (((x2).eqv(va2)) | ((x2).eqv(va3))));
            let mut x3: Lane<32> = Lane::<32>::load(a, (at + 96usize));
            let mut m3: Lane<32> =
                ((((x3).eqv(va0)) | ((x3).eqv(va1))) | (((x3).eqv(va2)) | ((x3).eqv(va3))));
            if (((m0 | m1) | (m2 | m3)).bitmask() != 0u32) {
                let mut lo: usize =
                    (((m0).bitmask() as usize) | (((m1).bitmask() as usize) << 32usize));
                if (lo != 0usize) {
                    return (at + ((lo).trailing_zeros() as usize));
                };
                let mut hi: usize =
                    (((m2).bitmask() as usize) | (((m3).bitmask() as usize) << 32usize));
                return ((at + 64usize) + ((hi).trailing_zeros() as usize));
            };
            at += 128usize;
        }
    };
    while ((n - at) >= 32usize) {
        let mut x: Lane<32> = Lane::<32>::load(a, at);
        let mut pm: u32 =
            ((((x).eqv(va0)) | ((x).eqv(va1))) | (((x).eqv(va2)) | ((x).eqv(va3)))).bitmask();
        if (pm != 0u32) {
            return (at + ((pm as usize).trailing_zeros() as usize));
        };
        at += 32usize;
    }
    at
}

// apps/bgrep/alt/scan.blood:467
#[inline]
pub fn quad_c2_first_bit(
    mut a: &[u8],
    mut b: &[u8],
    mut d: &[u8],
    mut at: usize,
    mut mask: usize,
    mut sq: SmallQuad,
) -> usize {
    let mut n: usize = (a).len();
    if (((((mask == 0usize) || !(sq.has_c2)) || ((b).len() != n)) || ((d).len() != n)) || (at >= n))
    {
        return 64usize;
    };
    let mut m: usize = mask;
    while (m != 0usize) {
        let mut bit: usize = ((m).trailing_zeros() as usize);
        if (bit < (n - at)) {
            let mut p: usize = (at + bit);
            let mut xa: u8 = (a)[p];
            let mut xb: u8 = (b)[p];
            let mut xd: u8 = (d)[p];
            if ((((((xa == sq.a0) && (xb == sq.b0)) && (xd == sq.d0))
                || (((xa == sq.a1) && (xb == sq.b1)) && (xd == sq.d1)))
                || (((xa == sq.a2) && (xb == sq.b2)) && (xd == sq.d2)))
                || (((xa == sq.a3) && (xb == sq.b3)) && (xd == sq.d3)))
            {
                return bit;
            };
        };
        m = (m & (m - 1usize));
    }
    64usize
}

// apps/bgrep/alt/scan.blood:495
pub fn next_quad2_hit64(
    mut a: &[u8],
    mut b: &[u8],
    mut d: &[u8],
    mut from: usize,
    mut sq: SmallQuad,
) -> usize {
    let mut n: usize = (a).len();
    if ((((b).len() != n) || (sq.has_c2 && ((d).len() != n))) || (from >= n)) {
        return n;
    };
    let mut ls = AltPairLaneSpec {
        a0: sq.a0,
        b0: sq.b0,
        a1: sq.a1,
        b1: sq.b1,
        a2: sq.a2,
        b2: sq.b2,
        a3: sq.a3,
        b3: sq.b3,
        fm0: 0u8,
        fm1: 0u8,
        nbranch: 4u8,
    };
    let mut at: usize = from;
    let mut step: usize = 0usize;
    {
        loop {
            let mut mask: usize = alt_next_pair_hit(a, b, &mut (at), &mut (step), ls);
            if (mask == 0usize) {
                return at;
            };
            if ((step == 32usize) || !(sq.has_c2)) {
                return (at + ((mask).trailing_zeros() as usize));
            };
            let mut off: usize = quad_c2_first_bit(a, b, d, at, mask, sq);
            if (off < 64usize) {
                return (at + off);
            };
            at += step;
        }
    }
}

// apps/bgrep/alt/scan.blood:512
#[inline]
pub fn quad_teddy_add(mut lo: &mut [u8; 32], mut hi: &mut [u8; 32], mut b: u8, mut bit: u8) -> () {
    let mut l: usize = ((b & 15u8) as usize);
    let mut h: usize = ((b >> 4u8) as usize);
    (*lo)[l] = ((*lo)[l] | bit);
    (*lo)[(l + 16usize)] = ((*lo)[(l + 16usize)] | bit);
    (*hi)[h] = ((*hi)[h] | bit);
    (*hi)[(h + 16usize)] = ((*hi)[(h + 16usize)] | bit);
}

// apps/bgrep/alt/scan.blood:523
pub fn next_quad_teddy3_hit64(
    mut s_buf: &[u8],
    mut from: usize,
    mut lo0: Lane<32>,
    mut hi0: Lane<32>,
    mut lo1: Lane<32>,
    mut hi1: Lane<32>,
    mut lo2: Lane<32>,
    mut hi2: Lane<32>,
) -> usize {
    let mut n: usize = (s_buf).len();
    if ((n < 32usize) || (from > (n - 32usize))) {
        return from;
    };
    let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
    let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
    let mut zero: Lane<32> = Lane::<32>::splat(0u8);
    let mut prev0: Lane<32> = zero;
    let mut prev1: Lane<32> = zero;
    let mut pos: usize = from;
    if (n >= 64usize) && (pos <= (n - 64usize)) {
        let mut limit64: usize = (n - 64usize);
        while (pos <= limit64) {
            let mut va: Lane<32> = Lane::<32>::load(s_buf, pos);
            let mut la: Lane<32> = (va & m0f);
            let mut ha: Lane<32> = (va >> sh4);
            let mut r0a: Lane<32> = ((lo0).swizzle(la) & (hi0).swizzle(ha));
            let mut r1a: Lane<32> = ((lo1).swizzle(la) & (hi1).swizzle(ha));
            let mut r2a: Lane<32> = ((lo2).swizzle(la) & (hi2).swizzle(ha));
            let mut ca: Lane<32> = ((r2a & std_simd_u8x32_alignr(prev1, r1a, 31u32))
                & std_simd_u8x32_alignr(prev0, r0a, 30u32));
            let mut vb: Lane<32> = Lane::<32>::load(s_buf, (pos + 32usize));
            let mut lb: Lane<32> = (vb & m0f);
            let mut hb: Lane<32> = (vb >> sh4);
            let mut r0b: Lane<32> = ((lo0).swizzle(lb) & (hi0).swizzle(hb));
            let mut r1b: Lane<32> = ((lo1).swizzle(lb) & (hi1).swizzle(hb));
            let mut r2b: Lane<32> = ((lo2).swizzle(lb) & (hi2).swizzle(hb));
            let mut cb: Lane<32> = ((r2b & std_simd_u8x32_alignr(r1a, r1b, 31u32))
                & std_simd_u8x32_alignr(r0a, r0b, 30u32));
            if (((ca | cb).nev(zero)).bitmask() != 0u32) {
                let mut ma: u32 = ((ca).nev(zero)).bitmask();
                if (ma != 0u32) {
                    return ((pos + ((ma as usize).trailing_zeros() as usize)) - 2usize);
                };
                return (((pos + 32usize)
                    + ((((cb).nev(zero)).bitmask() as usize).trailing_zeros() as usize))
                    - 2usize);
            };
            prev0 = r0b;
            prev1 = r1b;
            pos += 64usize;
        }
    };
    if ((n - pos) >= 32usize) {
        let mut v: Lane<32> = Lane::<32>::load(s_buf, pos);
        let mut l: Lane<32> = (v & m0f);
        let mut h: Lane<32> = (v >> sh4);
        let mut r0: Lane<32> = ((lo0).swizzle(l) & (hi0).swizzle(h));
        let mut r1: Lane<32> = ((lo1).swizzle(l) & (hi1).swizzle(h));
        let mut r2: Lane<32> = ((lo2).swizzle(l) & (hi2).swizzle(h));
        let mut cc: Lane<32> = ((r2 & std_simd_u8x32_alignr(prev1, r1, 31u32))
            & std_simd_u8x32_alignr(prev0, r0, 30u32));
        let mut mc: u32 = ((cc).nev(zero)).bitmask();
        if (mc != 0u32) {
            return ((pos + ((mc as usize).trailing_zeros() as usize)) - 2usize);
        };
        pos += 32usize;
    };
    if (pos > from) { (pos - 2usize) } else { from }
}

// apps/bgrep/alt/scan.blood:572
pub fn drive_quad_teddy3<S: MatchSink>(
    mut data: &[u8],
    mut plan: &AltPlan,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> bool {
    let mut idx: [usize; 4] = [0usize; 4];
    let mut k: usize = 0usize;
    for i in 0usize..((*plan).needles).len() {
        if ((((*plan).needles)[i]).len() > 0usize) {
            if (k >= 4usize) {
                return false;
            };
            (idx)[k] = i;
            k += 1usize;
        };
    }
    if ((k != 4usize) || ((*plan).min_len < 3usize)) {
        return false;
    };
    if ((data).len() < (*plan).min_len) {
        return true;
    };
    let mut h0: &[u8] = (((*plan).needles)[(idx)[0]]).as_slice();
    let mut h1: &[u8] = (((*plan).needles)[(idx)[1]]).as_slice();
    let mut h2: &[u8] = (((*plan).needles)[(idx)[2]]).as_slice();
    let mut h3: &[u8] = (((*plan).needles)[(idx)[3]]).as_slice();
    if (((((h0).len() < (*plan).min_len) || ((h1).len() < (*plan).min_len))
        || ((h2).len() < (*plan).min_len))
        || ((h3).len() < (*plan).min_len))
    {
        return false;
    };
    let mut c: usize = best_quad_trigram_col(h0, h1, h2, h3, (*plan).min_len);
    let mut lo0a: [u8; 32] = [0u8; 32];
    let mut hi0a: [u8; 32] = [0u8; 32];
    let mut lo1a: [u8; 32] = [0u8; 32];
    let mut hi1a: [u8; 32] = [0u8; 32];
    let mut lo2a: [u8; 32] = [0u8; 32];
    let mut hi2a: [u8; 32] = [0u8; 32];
    for j in 0usize..4usize {
        let mut hj: &[u8] = (((*plan).needles)[(idx)[j]]).as_slice();
        let mut bit: u8 = ((1usize << j) as u8);
        quad_teddy_add(&mut (lo0a), &mut (hi0a), (hj)[c], bit);
        quad_teddy_add(&mut (lo1a), &mut (hi1a), (hj)[(c + 1usize)], bit);
        quad_teddy_add(&mut (lo2a), &mut (hi2a), (hj)[(c + 2usize)], bit);
    }
    let mut lo0: Lane<32> = Lane::<32>(lo0a);
    let mut hi0: Lane<32> = Lane::<32>(hi0a);
    let mut lo1: Lane<32> = Lane::<32>(lo1a);
    let mut hi1: Lane<32> = Lane::<32>(hi1a);
    let mut lo2: Lane<32> = Lane::<32>(lo2a);
    let mut hi2: Lane<32> = Lane::<32>(hi2a);
    let mut starts: usize = (((data).len() - (*plan).min_len) + 1usize);
    let mut s_buf: &[u8] = (&(data)[c..((c + starts) + 2usize)]);
    let mut slot: &[u8] = ((*plan).slot).as_slice();
    if ((slot).len() < 256usize) {
        return true;
    };
    let mut p: usize = 0usize;
    while (p < starts) {
        let mut hit: usize = if (((s_buf).len() - p) >= 32usize) {
            next_quad_teddy3_hit64(s_buf, p, lo0, hi0, lo1, hi1, lo2, hi2)
        } else {
            p
        };
        if (hit >= starts) {
            return true;
        };
        if (((s_buf).len() - hit) < 34usize) {
            match alt_scan_scalar(data, hit, starts, &(*plan), slot, flags.word) {
                None => return true,
                Some(sm) => {
                    p = MatchSink::on_span(
                        &mut (*sink),
                        data,
                        sm.start,
                        sm.end,
                        flags.spans,
                        limit,
                    );
                    continue;
                }
            };
        };
        if ((slot)[((data)[hit] as usize)] != 0u8)
            && let Some(sm) = alt_at(data, hit, plan, slot, flags.word)
        {
            p = MatchSink::on_span(&mut (*sink), data, sm.start, sm.end, flags.spans, limit);
        } else {
            p = (hit + 1usize);
        };
    }
    true
}

// apps/bgrep/alt/scan.blood:617
pub fn alt_next_quad_exact(
    mut data: &[u8],
    mut from: usize,
    mut sq: SmallQuad,
    mut plan: &AltPlan,
    mut word: bool,
) -> Option<Submatch> {
    if ((((*plan).min_len < 2usize) || ((data).len() < (*plan).min_len))
        || (from > ((data).len() - (*plan).min_len)))
    {
        return None;
    };
    if (((sq.c0 >= (*plan).min_len) || (sq.c1 >= (*plan).min_len))
        || (sq.has_c2 && (sq.c2 >= (*plan).min_len)))
    {
        return None;
    };
    let mut starts: usize = ((((data).len() - from) - (*plan).min_len) + 1usize);
    let mut slot: &[u8] = ((*plan).slot).as_slice();
    if ((slot).len() < 256usize) {
        return None;
    };
    if !(sq.rare_c0)
        && let Some(td) = (*plan).teddy.as_ref()
    {
        return alt_next_teddy(data, from, &(td), &(*plan), word);
    };
    let mut a: &[u8] = (&(data)[(from + sq.c0)..((from + sq.c0) + starts)]);
    let mut b: &[u8] = (&(data)[(from + sq.c1)..((from + sq.c1) + starts)]);
    let mut d: &[u8] = if sq.has_c2 {
        (&(data)[(from + sq.c2)..((from + sq.c2) + starts)])
    } else {
        a
    };
    if ((((a).len() != starts) || ((b).len() != starts)) || ((d).len() != starts)) {
        return None;
    };
    let mut at: usize = 0usize;
    let mut use_one: bool = (sq.rare_c0 && (starts >= 128usize));
    let mut fp: usize = 0usize;
    while ((starts - at) >= 32usize) {
        let mut hit: usize = if use_one {
            next_quad1_hit128(a, at, sq)
        } else {
            next_quad2_hit64(a, b, d, at, sq)
        };
        if (hit >= starts) {
            return None;
        };
        if ((starts - hit) < 32usize) {
            return alt_scan_scalar(data, (from + hit), (from + starts), &(*plan), slot, word);
        };
        if ((slot)[((data)[(from + hit)] as usize)] != 0u8) {
            if let Some(sm) = (alt_at(data, (from + hit), &(*plan), slot, word)) {
                return Some(sm);
            };
        };
        if use_one {
            fp += 1usize;
            if (fp >= 4usize) && ((hit >> 10usize) < fp) {
                use_one = false;
            };
        };
        at = (hit + 1usize);
    }
    alt_scan_scalar(data, (from + at), (from + starts), &(*plan), slot, word)
}

// apps/bgrep/alt/scan.blood:654
pub fn drive_small_quad<S: MatchSink>(
    mut data: &[u8],
    mut sq: SmallQuad,
    mut plan: &AltPlan,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if ((((*plan).min_len < 2usize) || flags.fold) || budget_spent(limit)) {
        return ();
    };
    if !(sq.rare_c0) {
        if ((*plan).min_len >= 3usize)
            && ((data).len() >= ((*plan).min_len + 32usize))
            && drive_quad_teddy3(data, &(*plan), flags, limit, &mut (*sink))
        {
            return ();
        };
        if let Some(td) = ((*plan).teddy.as_ref()) {
            let mut p: usize = 0usize;
            while (p < (data).len()) {
                match alt_next_teddy(data, p, &(td), &(*plan), flags.word) {
                    None => return (),
                    Some(sm) => {
                        p = MatchSink::on_span(
                            &mut (*sink),
                            data,
                            sm.start,
                            sm.end,
                            flags.spans,
                            limit,
                        )
                    }
                };
            }
            return ();
        };
    };
    let mut p: usize = 0usize;
    while (p < (data).len()) {
        match alt_next_quad_exact(data, p, sq, &(*plan), flags.word) {
            None => return (),
            Some(sm) => {
                p = MatchSink::on_span(&mut (*sink), data, sm.start, sm.end, flags.spans, limit)
            }
        };
    }
}

// apps/bgrep/alt/scan.blood:681
pub fn alt_next_trip3_exact(
    mut data: &[u8],
    mut from: usize,
    mut sp: SmallPair,
    mut plan: &AltPlan,
    mut word: bool,
) -> Option<Submatch> {
    if ((data.len() < (*plan).min_len) || (from > (data.len() - (*plan).min_len))) {
        return None;
    };
    let mut starts: usize = (((data.len() - from) - (*plan).min_len) + 1);
    let mut slot: &[u8] = ((*plan).slot).as_slice();
    let mut a: &[u8] = (&(data)[(from + sp.c0)..((from + sp.c0) + starts)]);
    let mut b: &[u8] = (&(data)[(from + sp.c1)..((from + sp.c1) + starts)]);
    let mut d: &[u8] = (&(data)[(from + sp.c2)..((from + sp.c2) + starts)]);
    let mut at: usize = 0;
    while ((starts - at) >= 32) {
        let mut hit: usize = next_trip3_hit64(a, b, d, at, sp);
        if (hit >= starts) {
            return None;
        };
        if ((starts - hit) < 32) {
            return alt_scan_scalar(data, (from + hit), (from + starts), &(*plan), slot, word);
        };
        if ((slot)[((data)[(from + hit)] as usize)] != 0) {
            if let Some(sm) = (alt_at(data, (from + hit), &(*plan), slot, word)) {
                return Some(sm);
            };
        };
        at = (hit + 1);
    }
    alt_scan_scalar(data, (from + at), (from + starts), &(*plan), slot, word)
}

// apps/bgrep/alt/scan.blood:702
pub fn alt_next_pair23(
    mut data: &[u8],
    mut from: usize,
    mut sp: SmallPair,
    mut plan: &AltPlan,
    mut word: bool,
) -> Option<Submatch> {
    alt_next_pair(
        data,
        from,
        sp,
        &(*plan),
        word,
        AltPairLaneSpec {
            a0: sp.a0,
            b0: sp.b0,
            a1: sp.a1,
            b1: sp.b1,
            a2: sp.a2,
            b2: sp.b2,
            a3: 0u8,
            b3: 0u8,
            fm0: sp.fm0,
            fm1: sp.fm1,
            nbranch: 3u8,
        },
    )
}

// apps/bgrep/alt/scan.blood:707
#[inline]
pub fn alt_next_small_pair(
    mut data: &[u8],
    mut from: usize,
    mut sp: SmallPair,
    mut plan: &AltPlan,
    mut word: bool,
) -> Option<Submatch> {
    let mut folded: bool = ((sp.fm0 != 0u8) || (sp.fm1 != 0u8));
    if !(folded) && sp.two {
        alt_next_pair2_exact(data, from, sp, &(*plan), word)
    } else if !(folded) && sp.has_c2 {
        alt_next_trip3_exact(data, from, sp, &(*plan), word)
    } else {
        alt_next_pair23(data, from, sp, &(*plan), word)
    }
}

// apps/bgrep/alt/scan.blood:722
#[inline]
pub fn common_pair_next(
    mut data: &[u8],
    mut from: usize,
    mut a: &[u8],
    mut b: &[u8],
    mut starts: usize,
    mut cp: AltCommonPair,
    mut plan: &AltPlan,
    mut slot: &[u8],
    mut word: bool,
    mut at: &mut usize,
    mut rare: &mut bool,
    mut fp: &mut usize,
    mut bailed: &mut bool,
) -> Option<Submatch> {
    (*bailed) = false;
    if (*rare) {
        while ((*at) < starts) {
            let mut hit: usize = next_byte_hit256(a, (*at), cp.c1);
            if (hit >= starts) {
                (*at) = starts;
                return None;
            };
            if ((b)[hit] == cp.c2) {
                if let Some(sm) = (alt_at(data, (from + hit), &(*plan), slot, word)) {
                    return Some(sm);
                };
            };
            (*fp) += 1;
            (*at) = (hit + 1);
            if ((*at) < ((*fp) * 2048)) {
                (*rare) = false;
                break;
            };
        }
    };
    while ((*at) < starts) {
        let mut hit: usize = next_pair_hit128(a, b, (*at), cp.c1, cp.c2);
        if (hit >= starts) {
            (*at) = starts;
            return None;
        };
        if let Some(sm) = (alt_at(data, (from + hit), &(*plan), slot, word)) {
            return Some(sm);
        };
        (*fp) += 1;
        (*at) = (hit + 1);
        if ((*fp) >= 32)
            && ((*at) < starts)
            && ((*at) < ((*fp) * 1024))
            && ((matches!((*plan).small_pair, Some(_))) || (matches!((*plan).teddy, Some(_))))
        {
            (*bailed) = true;
            return None;
        };
    }
    None
}

// apps/bgrep/alt/scan.blood:754
pub fn alt_next_common_pair(
    mut data: &[u8],
    mut from: usize,
    mut cp: AltCommonPair,
    mut plan: &AltPlan,
    mut word: bool,
    mut mode: &mut u8,
    mut fp: &mut usize,
) -> Option<Submatch> {
    if ((((*plan).min_len == 0) || (data.len() < (*plan).min_len))
        || (from > (data.len() - (*plan).min_len)))
    {
        return None;
    };
    let mut starts: usize = (((data.len() - from) - (*plan).min_len) + 1);
    let mut slot: &[u8] = ((*plan).slot).as_slice();
    let mut a: &[u8] = (&(data)[(from + cp.k1)..((from + cp.k1) + starts)]);
    let mut b: &[u8] = (&(data)[(from + cp.k2)..((from + cp.k2) + starts)]);
    let mut at: usize = 0;
    let mut rare: bool = (cp.c1_rare && (starts >= 256));
    let mut bailed: bool = false;
    let mut res: Option<Submatch> = common_pair_next(
        data,
        from,
        a,
        b,
        starts,
        cp,
        &(*plan),
        slot,
        word,
        &mut (at),
        &mut (rare),
        &mut (*fp),
        &mut (bailed),
    );
    if (matches!(res, None)) && bailed {
        (*mode) = 3u8;
        let mut m2: u8 = 3u8;
        let mut fp2: usize = 0usize;
        return alt_next_dispatch(data, (from + at), &(*plan), word, &mut (m2), &mut (fp2));
    };
    res
}

// apps/bgrep/alt/scan.blood:772
pub fn drive_common_pair<S: MatchSink>(
    mut data: &[u8],
    mut cp: AltCommonPair,
    mut plan: &AltPlan,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    if (((*plan).min_len == 0) || (data.len() < (*plan).min_len)) {
        return ();
    };
    let mut starts: usize = ((data.len() - (*plan).min_len) + 1);
    let mut slot: &[u8] = ((*plan).slot).as_slice();
    let mut a: &[u8] = (&(data)[cp.k1..(cp.k1 + starts)]);
    let mut b: &[u8] = (&(data)[cp.k2..(cp.k2 + starts)]);
    let mut at: usize = 0;
    let mut rare: bool = (cp.c1_rare && (starts >= 256));
    let mut fp: usize = 0;
    let mut bailed: bool = false;
    while (at < starts) {
        match common_pair_next(
            data,
            0,
            a,
            b,
            starts,
            cp,
            &(*plan),
            slot,
            flags.word,
            &mut (at),
            &mut (rare),
            &mut (fp),
            &mut (bailed),
        ) {
            None => {
                if bailed {
                    let mut mode: u8 = 3u8;
                    let mut fp2: usize = 0usize;
                    while (at < data.len()) {
                        match alt_next_dispatch(
                            data,
                            at,
                            &(*plan),
                            flags.word,
                            &mut (mode),
                            &mut (fp2),
                        ) {
                            None => return (),
                            Some(sm) => {
                                at = MatchSink::on_span(
                                    &mut (*sink),
                                    data,
                                    sm.start,
                                    sm.end,
                                    flags.spans,
                                    limit,
                                )
                            }
                        };
                    }
                };
                return ();
            }
            Some(sm) => {
                at = MatchSink::on_span(&mut (*sink), data, sm.start, sm.end, flags.spans, limit)
            }
        };
    }
}
