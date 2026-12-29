// Ported from apps/bgrep/prefilter/uni_fold.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/prefilter/uni_fold.blood:6
#[inline]
pub fn masked_holds(mut data: &[u8], mut at: usize, mut vals: &[u8], mut masks: &[u8]) -> bool {
    for i in 0..vals.len() {
        if (((data)[(at + i)] | (masks)[i]) != (vals)[i]) {
            return false;
        };
    }
    true
}

// apps/bgrep/prefilter/uni_fold.blood:14
#[inline]
pub fn first_masked_pair(
    mut data: &[u8],
    mut base: usize,
    mut last: usize,
    mut to: usize,
    mut mask: usize,
    mut vals: &[u8],
    mut masks: &[u8],
) -> usize {
    let mut m: usize = mask;
    while (m != 0) {
        let mut start: usize = (base + ((m).trailing_zeros() as usize));
        if (start > last) {
            return to;
        };
        if masked_holds(data, start, vals, masks) {
            return start;
        };
        m = (m & (m - 1));
    }
    to
}

// apps/bgrep/prefilter/uni_fold.blood:26
pub fn find_masked_pair(
    mut data: &[u8],
    mut from: usize,
    mut to: usize,
    mut vals: &[u8],
    mut masks: &[u8],
    mut p1: usize,
    mut p2: usize,
) -> usize {
    let mut m: usize = vals.len();
    if ((((m == 0) || (from >= to)) || (to > data.len())) || ((to - from) < m)) {
        return to;
    };
    let mut c1: u8 = (vals)[p1];
    let mut m1: u8 = (masks)[p1];
    let mut c2: u8 = (vals)[p2];
    let mut m2: u8 = (masks)[p2];
    let mut starts: usize = (((to - from) - m) + 1);
    let mut last: usize = (to - m);
    let mut a: &[u8] = (&(data)[(from + p1)..((from + p1) + starts)]);
    let mut b: &[u8] = (&(data)[(from + p2)..((from + p2) + starts)]);
    let mut at: usize = 0;
    if (a.len() == starts) && (b.len() == starts) {
        if (starts >= 128) {
            let mut limit128: usize = (starts - 128);
            while (at <= limit128) {
                let mut h0: Lane<32> = (((Lane::<32>::load(a, at) | m1).eqv(Lane::splat(c1)))
                    & ((Lane::<32>::load(b, at) | m2).eqv(Lane::splat(c2))));
                let mut h1: Lane<32> = (((Lane::<32>::load(a, (at + 32)) | m1)
                    .eqv(Lane::splat(c1)))
                    & ((Lane::<32>::load(b, (at + 32)) | m2).eqv(Lane::splat(c2))));
                let mut h2: Lane<32> = (((Lane::<32>::load(a, (at + 64)) | m1)
                    .eqv(Lane::splat(c1)))
                    & ((Lane::<32>::load(b, (at + 64)) | m2).eqv(Lane::splat(c2))));
                let mut h3: Lane<32> = (((Lane::<32>::load(a, (at + 96)) | m1)
                    .eqv(Lane::splat(c1)))
                    & ((Lane::<32>::load(b, (at + 96)) | m2).eqv(Lane::splat(c2))));
                if (((h0 | h1) | (h2 | h3)).bitmask() != 0) {
                    let mut base: usize = (from + at);
                    let mut lo: usize =
                        (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32));
                    let mut hit_lo: usize =
                        first_masked_pair(data, base, last, to, lo, vals, masks);
                    if (hit_lo < to) {
                        return hit_lo;
                    };
                    let mut hi: usize =
                        (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32));
                    let mut hit_hi: usize =
                        first_masked_pair(data, (base + 64), last, to, hi, vals, masks);
                    if (hit_hi < to) {
                        return hit_hi;
                    };
                };
                at += 128;
            }
        };
        while ((starts - at) >= 32) {
            let mut pm: usize = ((((Lane::<32>::load(a, at) | m1).eqv(Lane::splat(c1)))
                & ((Lane::<32>::load(b, at) | m2).eqv(Lane::splat(c2))))
            .bitmask() as usize);
            let mut hit: usize = first_masked_pair(data, (from + at), last, to, pm, vals, masks);
            if (hit < to) {
                return hit;
            };
            at = (at + 32);
        }
        while (at < starts) {
            if (((a)[at] | m1) == c1)
                && (((b)[at] | m2) == c2)
                && masked_holds(data, (from + at), vals, masks)
            {
                return (from + at);
            };
            at = (at + 1);
        }
    };
    to
}

// apps/bgrep/prefilter/uni_fold.blood:74
#[inline]
pub fn uni_fold_end_at(
    mut data: &[u8],
    mut at: usize,
    mut to: usize,
    mut scalars: &[u32],
) -> usize {
    let mut p: usize = at;
    for k in 0..scalars.len() {
        if (p >= to) {
            return NO_POS;
        };
        let mut dec: DecodedScalar = decode_utf8_at(data, p);
        if ((dec.width == 0) || ((p + dec.width) > to)) {
            return NO_POS;
        };
        if (fold_u32(dec.scalar) != (scalars)[k]) {
            return NO_POS;
        };
        p = (p + dec.width);
    }
    p
}

// apps/bgrep/prefilter/uni_fold.blood:90
pub fn find_uni_fold(
    mut data: &[u8],
    mut from: usize,
    mut to: usize,
    mut fn_: &FoldNeedle,
) -> Option<Submatch> {
    let mut scalars: &[u32] = ((*fn_).scalars).as_slice();
    if ((from >= to) || (scalars.len() == 0)) {
        return None;
    };
    if (((*fn_).ascii).len() > 0) {
        let mut raw: &[u8] = ((*fn_).ascii).as_slice();
        if !(needs_uni_fold(raw)) {
            let mut asc: usize = find_fold(data, from, to, raw);
            return if (asc < to) {
                Some(Submatch {
                    start: asc,
                    end: (asc + raw.len()),
                })
            } else {
                None
            };
        };
        let mut cur: usize = from;
        while (cur < to) {
            let mut hit: usize = next_ascii_fold_twin(data, cur, to);
            let mut scan_from: usize = if (hit >= to) {
                to
            } else {
                (cur + line_begin(&(&(data)[cur..to]), (hit - cur)))
            };
            if (scan_from > cur) {
                let mut asc: usize = find_fold(data, cur, scan_from, raw);
                if (asc < scan_from) {
                    return Some(Submatch {
                        start: asc,
                        end: (asc + raw.len()),
                    });
                };
            };
            if (hit >= to) {
                return None;
            };
            let mut le: usize = std_bytes_find_byte(&(data), hit, to, NL);
            let mut p: usize = scan_from;
            while (p < le) {
                let mut end: usize = uni_fold_end_at(data, p, le, &(scalars));
                if (end != NO_POS) {
                    return Some(Submatch { start: p, end: end });
                };
                let mut dec: DecodedScalar = decode_utf8_at(data, p);
                p = (p + (if (dec.width > 0) { dec.width } else { 1 }));
            }
            if (le >= to) {
                return None;
            };
            cur = (le + 1);
        }
        return None;
    };
    if (*fn_).has_anchor {
        let mut vals: &[u8] = ((*fn_).exact_val).as_slice();
        let mut single: bool = ((*fn_).anchor_b0 == (*fn_).anchor_b1);
        if (vals.len() > 0) {
            let mut masks: &[u8] = ((*fn_).exact_mask).as_slice();
            if ((to - from) < vals.len()) {
                return None;
            };
            if (*fn_).has_pair {
                let mut hit: usize = find_masked_pair(
                    data,
                    from,
                    to,
                    vals,
                    masks,
                    (*fn_).pair_first,
                    (*fn_).pair_second,
                );
                return if (hit < to) {
                    Some(Submatch {
                        start: hit,
                        end: (hit + vals.len()),
                    })
                } else {
                    None
                };
            };
            let mut off: usize = (*fn_).anchor_min_off;
            let mut limit: usize = (to - ((vals.len() - off) - 1));
            let mut cur: usize = (from + off);
            while (cur < limit) {
                let mut hit: usize = if single {
                    std_bytes_find_byte(&(data), cur, limit, (*fn_).anchor_b0)
                } else {
                    std_bytes_find_byte2(&(data), cur, limit, (*fn_).anchor_b0, (*fn_).anchor_b1)
                };
                if (hit >= limit) {
                    return None;
                };
                let mut cand: usize = (hit - off);
                if masked_holds(data, cand, vals, masks) {
                    return Some(Submatch {
                        start: cand,
                        end: (cand + vals.len()),
                    });
                };
                cur = (hit + 1);
            }
            return None;
        };
        let mut min_off: usize = (*fn_).anchor_min_off;
        let mut max_off: usize = (*fn_).anchor_max_off;
        if (((to - from) < (*fn_).min_len) || ((to - from) <= min_off)) {
            return None;
        };
        if (*fn_).has_sec && (min_off == max_off) {
            let mut starts: usize = (((to - from) - (*fn_).min_len) + 1);
            let mut a: &[u8] = (&(data)[(from + min_off)..((from + min_off) + starts)]);
            let mut b: &[u8] =
                (&(data)[(from + (*fn_).sec_off)..((from + (*fn_).sec_off) + starts)]);
            let mut at: usize = 0;
            let mut ab0: u8 = (*fn_).anchor_b0;
            let mut ab1: u8 = (*fn_).anchor_b1;
            let mut sb0: u8 = (*fn_).sec_b0;
            let mut sb1: u8 = (*fn_).sec_b1;
            if (a.len() == starts) && (b.len() == starts) {
                while ((starts - at) >= 64) {
                    let mut h0: Lane<32> = (eq_pair32(Lane::<32>::load(a, at), ab0, ab1)
                        & eq_pair32(Lane::<32>::load(b, at), sb0, sb1));
                    let mut h1: Lane<32> = (eq_pair32(Lane::<32>::load(a, (at + 32)), ab0, ab1)
                        & eq_pair32(Lane::<32>::load(b, (at + 32)), sb0, sb1));
                    if ((h0 | h1).bitmask() != 0u32) {
                        let mut m: usize =
                            (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32));
                        while (m != 0) {
                            let mut cand: usize = ((from + at) + ((m).trailing_zeros() as usize));
                            let mut end: usize = uni_fold_end_at(data, cand, to, &(scalars));
                            if (end != NO_POS) {
                                return Some(Submatch {
                                    start: cand,
                                    end: end,
                                });
                            };
                            m = (m & (m - 1));
                        }
                    };
                    at += 64;
                }
                while (at < starts) {
                    if (((a)[at] == ab0) || ((a)[at] == ab1))
                        && (((b)[at] == sb0) || ((b)[at] == sb1))
                    {
                        let mut end: usize = uni_fold_end_at(data, (from + at), to, &(scalars));
                        if (end != NO_POS) {
                            return Some(Submatch {
                                start: (from + at),
                                end: end,
                            });
                        };
                    };
                    at += 1;
                }
            };
            return None;
        };
        let mut cur: usize = (from + min_off);
        let mut tested_to: usize = from;
        while (cur < to) {
            let mut hit: usize = if single {
                std_bytes_find_byte(&(data), cur, to, (*fn_).anchor_b0)
            } else {
                std_bytes_find_byte2(&(data), cur, to, (*fn_).anchor_b0, (*fn_).anchor_b1)
            };
            if (hit >= to) {
                return None;
            };
            let mut hi: usize = (hit - min_off);
            let mut raw_lo: usize = if (hit > max_off) { (hit - max_off) } else { 0 };
            let mut p: usize = if (raw_lo > tested_to) {
                raw_lo
            } else {
                tested_to
            };
            while (p <= hi) {
                if ((p + (*fn_).min_len) <= to) {
                    let mut end: usize = uni_fold_end_at(data, p, to, &(scalars));
                    if (end != NO_POS) {
                        return Some(Submatch { start: p, end: end });
                    };
                };
                p = (p + 1);
            }
            if ((hi + 1) > tested_to) {
                tested_to = (hi + 1);
            };
            cur = (hit + 1);
        }
        return None;
    };
    let mut p: usize = from;
    while (p < to) {
        let mut end: usize = uni_fold_end_at(data, p, to, &(scalars));
        if (end != NO_POS) {
            return Some(Submatch { start: p, end: end });
        };
        let mut dec: DecodedScalar = decode_utf8_at(data, p);
        p = (p + (if (dec.width > 0) { dec.width } else { 1 }));
    }
    None
}

// apps/bgrep/prefilter/uni_fold.blood:209
#[inline]
pub fn eq_pair32(mut v: Lane<32>, mut b0: u8, mut b1: u8) -> Lane<32> {
    if (b0 == b1) {
        (v).eqv(Lane::splat(b0))
    } else {
        let mut diff: u8 = (b0 ^ b1);
        if ((diff & (diff - 1u8)) == 0u8) {
            (v | diff).eqv(Lane::splat((b0 | diff)))
        } else {
            (((v).eqv(Lane::splat(b0))) | ((v).eqv(Lane::splat(b1))))
        }
    }
}

// apps/bgrep/prefilter/uni_fold.blood:223
#[inline]
pub fn verify_fold_at_hit(
    mut data: &[u8],
    mut min_start: usize,
    mut to: usize,
    mut hit: usize,
    mut fn_: &FoldNeedle,
    mut word: bool,
) -> Option<Submatch> {
    if (hit < (*fn_).anchor_min_off) {
        return None;
    };
    let mut vals: &[u8] = ((*fn_).exact_val).as_slice();
    if (vals.len() > 0) {
        let mut cand: usize = (hit - (*fn_).anchor_min_off);
        if ((cand < min_start) || ((cand + vals.len()) > to)) {
            return None;
        };
        if masked_holds(data, cand, vals, &(((*fn_).exact_mask).as_slice()))
            && (!(word) || word_ok(data, cand, (cand + vals.len())))
        {
            return Some(Submatch {
                start: cand,
                end: (cand + vals.len()),
            });
        };
        return None;
    };
    if (*fn_).has_sec && ((*fn_).anchor_min_off == (*fn_).anchor_max_off) {
        let mut cand: usize = (hit - (*fn_).anchor_min_off);
        if ((cand < min_start) || ((cand + (*fn_).min_len) > to)) {
            return None;
        };
        let mut sb: u8 = (data)[(cand + (*fn_).sec_off)];
        if (sb != (*fn_).sec_b0) && (sb != (*fn_).sec_b1) {
            return None;
        };
        let mut end: usize = uni_fold_end_at(data, cand, to, &(((*fn_).scalars).as_slice()));
        if (end != NO_POS) && (!(word) || word_ok(data, cand, end)) {
            return Some(Submatch {
                start: cand,
                end: end,
            });
        };
        return None;
    };
    let mut hi: usize = (hit - (*fn_).anchor_min_off);
    if (hi < min_start) {
        return None;
    };
    let mut raw_lo: usize = if (hit > (*fn_).anchor_max_off) {
        (hit - (*fn_).anchor_max_off)
    } else {
        0
    };
    let mut p: usize = if (raw_lo > min_start) {
        raw_lo
    } else {
        min_start
    };
    let mut scalars: &[u32] = ((*fn_).scalars).as_slice();
    while (p <= hi) {
        if ((p + (*fn_).min_len) <= to) {
            let mut end: usize = uni_fold_end_at(data, p, to, &(scalars));
            if (end != NO_POS) && (!(word) || word_ok(data, p, end)) {
                return Some(Submatch { start: p, end: end });
            };
        };
        p += 1;
    }
    None
}

// apps/bgrep/prefilter/uni_fold.blood:262
pub fn refine_fold_leftmost(
    mut data: &[u8],
    mut min_start: usize,
    mut to: usize,
    mut fns: &[FoldNeedle],
    mut word: bool,
    mut init_start: usize,
    mut init_end: usize,
    mut init_idx: usize,
    mut checked_to: usize,
) -> Submatch {
    let mut best_start: usize = init_start;
    let mut best_end: usize = init_end;
    let mut best_idx: usize = init_idx;
    for k in 0..fns.len() {
        let mut fn_: FoldNeedle = (fns)[k].clone();
        let mut lim: usize = if (((best_start + fn_.anchor_max_off) + 1) < to) {
            ((best_start + fn_.anchor_max_off) + 1)
        } else {
            to
        };
        let mut lo_h: usize = if (checked_to > (min_start + fn_.anchor_min_off)) {
            checked_to
        } else {
            (min_start + fn_.anchor_min_off)
        };
        let mut ab0: u8 = fn_.anchor_b0;
        let mut ab1: u8 = fn_.anchor_b1;
        let mut h: usize = lo_h;
        while (h < lim) {
            let mut b: u8 = (data)[h];
            if ((b == ab0) || (b == ab1)) {
                if let Some(sm) = (verify_fold_at_hit(data, min_start, to, h, &(fn_), word)) {
                    if ((sm.start < best_start) || ((sm.start == best_start) && (k < best_idx))) {
                        best_start = sm.start;
                        best_end = sm.end;
                        best_idx = k;
                    };
                };
            };
            h += 1;
        }
    }
    Submatch {
        start: best_start,
        end: best_end,
    }
}

// apps/bgrep/prefilter/uni_fold.blood:287
pub fn check_fold_scalar_range(
    mut data: &[u8],
    mut min_start: usize,
    mut to: usize,
    mut h_from: usize,
    mut h_to: usize,
    mut fns: &[FoldNeedle],
    mut word: bool,
) -> Option<Submatch> {
    let mut best_start: usize = to;
    let mut best_end: usize = 0;
    let mut best_idx: usize = fns.len();
    let mut h: usize = h_from;
    while (h < h_to) {
        let mut b: u8 = (data)[h];
        for k in 0..fns.len() {
            let mut fn_: FoldNeedle = (fns)[k].clone();
            if ((b == fn_.anchor_b0) || (b == fn_.anchor_b1)) {
                if let Some(sm) = (verify_fold_at_hit(data, min_start, to, h, &(fn_), word)) {
                    if ((sm.start < best_start) || ((sm.start == best_start) && (k < best_idx))) {
                        best_start = sm.start;
                        best_end = sm.end;
                        best_idx = k;
                    };
                };
            };
        }
        if (best_start < to) {
            return Some(refine_fold_leftmost(
                data,
                min_start,
                to,
                &(fns),
                word,
                best_start,
                best_end,
                best_idx,
                (h + 1),
            ));
        };
        h += 1;
    }
    None
}

// apps/bgrep/prefilter/uni_fold.blood:316
pub fn find_uni_fold_small(
    mut data: &[u8],
    mut from: usize,
    mut to: usize,
    mut fns: &[FoldNeedle],
    mut word: bool,
) -> Option<Submatch> {
    if (((from >= to) || (fns.len() < 2)) || (fns.len() > 4)) {
        return None;
    };
    let mut min_off: usize = usize::MAX;
    let mut back_pad: usize = 0;
    let mut fwd_pad: usize = 0;
    for k in 0..fns.len() {
        let mut f: FoldNeedle = (fns)[k].clone();
        if (f.anchor_min_off < min_off) {
            min_off = f.anchor_min_off;
        };
        if f.has_sec {
            if (f.sec_off < f.anchor_min_off) {
                let mut d: usize = (f.anchor_min_off - f.sec_off);
                if (d > back_pad) {
                    back_pad = d;
                };
            } else {
                let mut d: usize = (f.sec_off - f.anchor_min_off);
                if (d > fwd_pad) {
                    fwd_pad = d;
                };
            };
        };
    }
    if ((to - from) <= min_off) {
        return None;
    };
    let mut scan_lo: usize = (from + min_off);
    let mut loop_lo: usize = scan_lo;
    if (loop_lo < back_pad) {
        loop_lo = back_pad;
    };
    if (loop_lo > to) {
        loop_lo = to;
    };
    if (loop_lo > scan_lo) {
        if let Some(sm) = (check_fold_scalar_range(data, from, to, scan_lo, loop_lo, &(fns), word))
        {
            return Some(sm);
        };
    };
    let mut loop_hi: usize = if (to > fwd_pad) { (to - fwd_pad) } else { 0 };
    let mut at: usize = loop_lo;
    if (fns.len() == 2) && (loop_hi >= (loop_lo + 64)) {
        let mut f0: FoldNeedle = (fns)[0].clone();
        let mut f1: FoldNeedle = (fns)[1].clone();
        let mut a00: u8 = f0.anchor_b0;
        let mut a01: u8 = f0.anchor_b1;
        let mut a10: u8 = f1.anchor_b0;
        let mut a11: u8 = f1.anchor_b1;
        let mut d0: u8 = (a00 ^ a01);
        let mut d1: u8 = (a10 ^ a11);
        let mut ok_mask: bool = (((d0 & (d0 - 1u8)) == 0u8) && ((d1 & (d1 - 1u8)) == 0u8));
        let mut hs0: bool = (f0.has_sec && (f0.anchor_min_off == f0.anchor_max_off));
        let mut hs1: bool = (f1.has_sec && (f1.anchor_min_off == f1.anchor_max_off));
        let mut s00: u8 = f0.sec_b0;
        let mut s01: u8 = f0.sec_b1;
        let mut s10: u8 = f1.sec_b0;
        let mut s11: u8 = f1.sec_b1;
        let mut neg0: bool = (hs0 && (f0.sec_off < f0.anchor_min_off));
        let mut off0: usize = if !(hs0) {
            0
        } else if neg0 {
            (f0.anchor_min_off - f0.sec_off)
        } else {
            (f0.sec_off - f0.anchor_min_off)
        };
        let mut neg1: bool = (hs1 && (f1.sec_off < f1.anchor_min_off));
        let mut off1: usize = if !(hs1) {
            0
        } else if neg1 {
            (f1.anchor_min_off - f1.sec_off)
        } else {
            (f1.sec_off - f1.anchor_min_off)
        };
        if ok_mask && (loop_hi >= (loop_lo + 128)) {
            let mut m0: Lane<32> = Lane::<32>::splat(d0);
            let mut c0: Lane<32> = Lane::<32>::splat((a00 | d0));
            let mut m1: Lane<32> = Lane::<32>::splat(d1);
            let mut c1: Lane<32> = Lane::<32>::splat((a10 | d1));
            let mut lim128: usize = (loop_hi - 128);
            while (at <= lim128) {
                let mut v0: Lane<32> = Lane::<32>::load(data, at);
                let mut v1: Lane<32> = Lane::<32>::load(data, (at + 32));
                let mut v2: Lane<32> = Lane::<32>::load(data, (at + 64));
                let mut v3: Lane<32> = Lane::<32>::load(data, (at + 96));
                let mut h0a: Lane<32> = (((v0 | m0).eqv(c0)) | ((v0 | m1).eqv(c1)));
                let mut h1a: Lane<32> = (((v1 | m0).eqv(c0)) | ((v1 | m1).eqv(c1)));
                let mut h2a: Lane<32> = (((v2 | m0).eqv(c0)) | ((v2 | m1).eqv(c1)));
                let mut h3a: Lane<32> = (((v3 | m0).eqv(c0)) | ((v3 | m1).eqv(c1)));
                if (((h0a | h1a) | (h2a | h3a)).bitmask() != 0u32) {
                    let mut best_start: usize = to;
                    let mut best_end: usize = 0;
                    let mut best_idx: usize = 2;
                    let mut lo: usize =
                        (((h0a).bitmask() as usize) | (((h1a).bitmask() as usize) << 32));
                    while (lo != 0) {
                        let mut h: usize = (at + ((lo).trailing_zeros() as usize));
                        let mut b: u8 = (data)[h];
                        if ((b | d0) == (a00 | d0)) {
                            if let Some(sm) = (verify_fold_at_hit(data, from, to, h, &(f0), word)) {
                                if (sm.start < best_start) {
                                    best_start = sm.start;
                                    best_end = sm.end;
                                    best_idx = 0;
                                };
                            };
                        };
                        if ((b | d1) == (a10 | d1)) {
                            if let Some(sm) = (verify_fold_at_hit(data, from, to, h, &(f1), word)) {
                                if ((sm.start < best_start)
                                    || ((sm.start == best_start) && (1 < best_idx)))
                                {
                                    best_start = sm.start;
                                    best_end = sm.end;
                                    best_idx = 1;
                                };
                            };
                        };
                        lo = (lo & (lo - 1));
                    }
                    if (best_start < to) {
                        return Some(refine_fold_leftmost(
                            data,
                            from,
                            to,
                            &(fns),
                            word,
                            best_start,
                            best_end,
                            best_idx,
                            (at + 64),
                        ));
                    };
                    let mut hi: usize =
                        (((h2a).bitmask() as usize) | (((h3a).bitmask() as usize) << 32));
                    while (hi != 0) {
                        let mut h: usize = ((at + 64) + ((hi).trailing_zeros() as usize));
                        let mut b: u8 = (data)[h];
                        if ((b | d0) == (a00 | d0)) {
                            if let Some(sm) = (verify_fold_at_hit(data, from, to, h, &(f0), word)) {
                                if (sm.start < best_start) {
                                    best_start = sm.start;
                                    best_end = sm.end;
                                    best_idx = 0;
                                };
                            };
                        };
                        if ((b | d1) == (a10 | d1)) {
                            if let Some(sm) = (verify_fold_at_hit(data, from, to, h, &(f1), word)) {
                                if ((sm.start < best_start)
                                    || ((sm.start == best_start) && (1 < best_idx)))
                                {
                                    best_start = sm.start;
                                    best_end = sm.end;
                                    best_idx = 1;
                                };
                            };
                        };
                        hi = (hi & (hi - 1));
                    }
                    if (best_start < to) {
                        return Some(refine_fold_leftmost(
                            data,
                            from,
                            to,
                            &(fns),
                            word,
                            best_start,
                            best_end,
                            best_idx,
                            (at + 128),
                        ));
                    };
                };
                at += 128;
            }
        };
        let mut lim64: usize = (loop_hi - 64);
        while (at <= lim64) {
            let mut va: Lane<32> = Lane::<32>::load(data, at);
            let mut vb: Lane<32> = Lane::<32>::load(data, (at + 32));
            let mut m0a: Lane<32> = eq_pair32(va, a00, a01);
            let mut m0b: Lane<32> = eq_pair32(vb, a00, a01);
            if hs0 {
                let mut p0: usize = if neg0 { (at - off0) } else { (at + off0) };
                m0a = (m0a & eq_pair32(Lane::<32>::load(data, p0), s00, s01));
                m0b = (m0b & eq_pair32(Lane::<32>::load(data, (p0 + 32)), s00, s01));
            };
            let mut m1a: Lane<32> = eq_pair32(va, a10, a11);
            let mut m1b: Lane<32> = eq_pair32(vb, a10, a11);
            if hs1 {
                let mut p1: usize = if neg1 { (at - off1) } else { (at + off1) };
                m1a = (m1a & eq_pair32(Lane::<32>::load(data, p1), s10, s11));
                m1b = (m1b & eq_pair32(Lane::<32>::load(data, (p1 + 32)), s10, s11));
            };
            if (((m0a | m1a) | (m0b | m1b)).bitmask() != 0u32) {
                let mut best_start: usize = to;
                let mut best_end: usize = 0;
                let mut best_idx: usize = 2;
                let mut mk0: usize =
                    (((m0a).bitmask() as usize) | (((m0b).bitmask() as usize) << 32));
                while (mk0 != 0) {
                    let mut h: usize = (at + ((mk0).trailing_zeros() as usize));
                    if let Some(sm) = (verify_fold_at_hit(data, from, to, h, &(f0), word)) {
                        if (sm.start < best_start) {
                            best_start = sm.start;
                            best_end = sm.end;
                            best_idx = 0;
                        };
                        break;
                    };
                    mk0 = (mk0 & (mk0 - 1));
                }
                let mut mk1: usize =
                    (((m1a).bitmask() as usize) | (((m1b).bitmask() as usize) << 32));
                while (mk1 != 0) {
                    let mut h: usize = (at + ((mk1).trailing_zeros() as usize));
                    if let Some(sm) = (verify_fold_at_hit(data, from, to, h, &(f1), word)) {
                        if (sm.start < best_start) {
                            best_start = sm.start;
                            best_end = sm.end;
                            best_idx = 1;
                        };
                        break;
                    };
                    mk1 = (mk1 & (mk1 - 1));
                }
                if (best_start < to) {
                    return Some(refine_fold_leftmost(
                        data,
                        from,
                        to,
                        &(fns),
                        word,
                        best_start,
                        best_end,
                        best_idx,
                        (at + 64),
                    ));
                };
            };
            at += 64;
        }
    } else if ((fns).len() >= 3) && ((to - at) >= 64) {
        let mut lim64: usize = (to - 64);
        let mut n_fn: usize = fns.len();
        let mut f0: FoldNeedle = (fns)[0].clone();
        let mut f1: FoldNeedle = (fns)[1].clone();
        let mut f2: FoldNeedle = (fns)[2].clone();
        let mut f3: FoldNeedle = if (n_fn == 4) {
            (fns)[3].clone()
        } else {
            (fns)[2].clone()
        };
        while (at <= lim64) {
            let mut va: Lane<32> = Lane::<32>::load(data, at);
            let mut vb: Lane<32> = Lane::<32>::load(data, (at + 32));
            let mut ha: Lane<32> = ((eq_pair32(va, f0.anchor_b0, f0.anchor_b1)
                | eq_pair32(va, f1.anchor_b0, f1.anchor_b1))
                | eq_pair32(va, f2.anchor_b0, f2.anchor_b1));
            let mut hb: Lane<32> = ((eq_pair32(vb, f0.anchor_b0, f0.anchor_b1)
                | eq_pair32(vb, f1.anchor_b0, f1.anchor_b1))
                | eq_pair32(vb, f2.anchor_b0, f2.anchor_b1));
            if (n_fn == 4) {
                ha = (ha | eq_pair32(va, f3.anchor_b0, f3.anchor_b1));
                hb = (hb | eq_pair32(vb, f3.anchor_b0, f3.anchor_b1));
            };
            if ((ha | hb).bitmask() != 0u32) {
                let mut m: usize = (((ha).bitmask() as usize) | (((hb).bitmask() as usize) << 32));
                let mut best_start: usize = to;
                let mut best_end: usize = 0;
                let mut best_idx: usize = n_fn;
                while (m != 0) {
                    let mut h: usize = (at + ((m).trailing_zeros() as usize));
                    let mut b: u8 = (data)[h];
                    for k in 0..n_fn {
                        let mut fk: FoldNeedle = (fns)[k].clone();
                        if ((b == fk.anchor_b0) || (b == fk.anchor_b1)) {
                            if let Some(sm) = (verify_fold_at_hit(data, from, to, h, &(fk), word)) {
                                if ((sm.start < best_start)
                                    || ((sm.start == best_start) && (k < best_idx)))
                                {
                                    best_start = sm.start;
                                    best_end = sm.end;
                                    best_idx = k;
                                };
                            };
                        };
                    }
                    m = (m & (m - 1));
                }
                if (best_start < to) {
                    return Some(refine_fold_leftmost(
                        data,
                        from,
                        to,
                        &(fns),
                        word,
                        best_start,
                        best_end,
                        best_idx,
                        (at + 64),
                    ));
                };
            };
            at += 64;
        }
    };
    check_fold_scalar_range(data, from, to, at, to, &(fns), word)
}
