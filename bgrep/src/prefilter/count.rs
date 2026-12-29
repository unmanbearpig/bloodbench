// Ported from apps/bgrep/prefilter/count.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/prefilter/count.blood:10
#[inline(always)]
pub fn accum_line_mask(mut nl_mask: usize, mut match_mask: usize, mut borrow: &mut usize) -> usize {
    let mut d1: usize = (nl_mask - match_mask);
    let mut b1: usize = if (nl_mask < match_mask) {
        1usize
    } else {
        0usize
    };
    let mut d2: usize = (d1 - (*borrow));
    (*borrow) = (b1 | (if (d1 < (*borrow)) { 1usize } else { 0usize }));
    ((d2 & match_mask).count_ones() as usize)
}

// apps/bgrep/prefilter/count.blood:20
#[inline]
pub fn sum_u8x32(mut v: Lane<32>) -> usize {
    let mut arr: [u8; 32] = std_simd_u8x32_to_array(v);
    let mut s: usize = 0usize;
    let mut i: usize = 0usize;
    while (i < 32usize) {
        s += ((arr)[i] as usize);
        i += 1usize;
    }
    s
}

// apps/bgrep/prefilter/count.blood:34
pub fn count_byte_avx2(mut data: &[u8], mut c: u8) -> usize {
    let mut n: usize = (data).len();
    let mut at: usize = 0usize;
    let mut total: usize = 0usize;
    if (n < 32usize) {
        while (at < n) {
            if ((data)[at] == c) {
                total += 1usize;
            };
            at += 1usize;
        }
        return total;
    };
    let mut vc: Lane<32> = Lane::<32>::splat(c);
    if (n >= 8192usize) {
        let mut vzero: Lane<32> = Lane::<32>::splat(0u8);
        let mut vone: Lane<32> = Lane::<32>::splat(1u8);
        while ((n - at) >= 256usize) {
            let mut rem_steps: usize = ((n - at) >> 8usize);
            let mut steps: usize = if (rem_steps < 255usize) {
                rem_steps
            } else {
                255usize
            };
            let mut span: usize = (steps << 8usize);
            let mut blk: &[u8] = (&(data)[at..(at + span)]);
            let mut blen: usize = (blk).len();
            if (blen >= 256usize) {
                let mut acc0: Lane<32> = vzero;
                let mut acc1: Lane<32> = vzero;
                let mut acc2: Lane<32> = vzero;
                let mut acc3: Lane<32> = vzero;
                let mut acc4: Lane<32> = vzero;
                let mut acc5: Lane<32> = vzero;
                let mut acc6: Lane<32> = vzero;
                let mut acc7: Lane<32> = vzero;
                let mut j: usize = 0usize;
                let mut limit256: usize = (blen - 256usize);
                while (j <= limit256) {
                    acc0 = (acc0
                        + std_simd_u8x32_select((Lane::<32>::load(blk, j)).eqv(vc), vone, vzero));
                    acc1 = (acc1
                        + std_simd_u8x32_select(
                            (Lane::<32>::load(blk, (j + 32usize))).eqv(vc),
                            vone,
                            vzero,
                        ));
                    acc2 = (acc2
                        + std_simd_u8x32_select(
                            (Lane::<32>::load(blk, (j + 64usize))).eqv(vc),
                            vone,
                            vzero,
                        ));
                    acc3 = (acc3
                        + std_simd_u8x32_select(
                            (Lane::<32>::load(blk, (j + 96usize))).eqv(vc),
                            vone,
                            vzero,
                        ));
                    acc4 = (acc4
                        + std_simd_u8x32_select(
                            (Lane::<32>::load(blk, (j + 128usize))).eqv(vc),
                            vone,
                            vzero,
                        ));
                    acc5 = (acc5
                        + std_simd_u8x32_select(
                            (Lane::<32>::load(blk, (j + 160usize))).eqv(vc),
                            vone,
                            vzero,
                        ));
                    acc6 = (acc6
                        + std_simd_u8x32_select(
                            (Lane::<32>::load(blk, (j + 192usize))).eqv(vc),
                            vone,
                            vzero,
                        ));
                    acc7 = (acc7
                        + std_simd_u8x32_select(
                            (Lane::<32>::load(blk, (j + 224usize))).eqv(vc),
                            vone,
                            vzero,
                        ));
                    j += 256usize;
                }
                total +=
                    (((sum_u8x32(acc0) + sum_u8x32(acc1)) + sum_u8x32(acc2)) + sum_u8x32(acc3));
                total +=
                    (((sum_u8x32(acc4) + sum_u8x32(acc5)) + sum_u8x32(acc6)) + sum_u8x32(acc7));
            };
            at += span;
        }
    };
    if (n >= 64usize) && (at <= (n - 64usize)) {
        let mut limit64: usize = (n - 64usize);
        while (at <= limit64) {
            let mut m0: u32 = ((Lane::<32>::load(data, at)).eqv(vc)).bitmask();
            let mut m1: u32 = ((Lane::<32>::load(data, (at + 32usize))).eqv(vc)).bitmask();
            total += (((m0 as usize) | ((m1 as usize) << 32usize)).count_ones() as usize);
            at += 64usize;
        }
    };
    if ((n - at) >= 32usize) {
        total += ((((Lane::<32>::load(data, at)).eqv(vc)).bitmask()).count_ones() as usize);
        at += 32usize;
    };
    if (at < n) {
        let mut base: usize = (n - 32usize);
        let mut m: usize = (((Lane::<32>::load(data, base)).eqv(vc)).bitmask() as usize);
        total += ((m >> (at - base)).count_ones() as usize);
    };
    total
}

// apps/bgrep/prefilter/count.blood:103
#[inline(always)]
pub fn clear_borrow_nl64(mut s0: &[u8], mut at: usize, mut vnl: Lane<32>) -> usize {
    if ((((Lane::<32>::load(s0, at)).eqv(vnl)) | ((Lane::<32>::load(s0, (at + 32usize))).eqv(vnl)))
        .bitmask()
        != 0u32)
    {
        0usize
    } else {
        1usize
    }
}

// apps/bgrep/prefilter/count.blood:113
#[inline(always)]
pub fn nl_mask64_32(mut s: &[u8], mut at: usize, mut vnl: Lane<32>) -> usize {
    let mut m0: u32 = ((Lane::<32>::load(s, at)).eqv(vnl)).bitmask();
    let mut m1: u32 = ((Lane::<32>::load(s, (at + 32usize))).eqv(vnl)).bitmask();
    ((m0 as usize) | ((m1 as usize) << 32usize))
}

// apps/bgrep/prefilter/count.blood:121
#[inline(always)]
pub fn begin_cand_borrow(mut cand: usize, mut nl_m: usize, mut borrow: &mut usize) -> usize {
    if ((*borrow) == 0usize) {
        cand
    } else if (nl_m == 0usize) {
        0usize
    } else {
        (*borrow) = 0usize;
        let mut cursor: usize = (((nl_m).trailing_zeros() as usize) + 1usize);
        if (cursor >= 64usize) {
            0usize
        } else {
            (cand & (0xffff_ffff_ffff_ffffusize << cursor))
        }
    }
}

// apps/bgrep/prefilter/count.blood:135
#[inline(always)]
pub fn advance_after_match(
    mut rem: usize,
    mut bit: usize,
    mut nl_m: usize,
    mut borrow: &mut usize,
) -> usize {
    let mut after: usize = if ((bit + 1usize) >= 64usize) {
        0usize
    } else {
        (nl_m >> (bit + 1usize))
    };
    if (after == 0usize) {
        (*borrow) = 1usize;
        return 0usize;
    };
    let mut next_start: usize = ((bit + 2usize) + ((after).trailing_zeros() as usize));
    if (next_start >= 64usize) {
        0usize
    } else {
        (rem & (0xffff_ffff_ffff_ffffusize << next_start))
    }
}

// apps/bgrep/prefilter/count.blood:147
#[inline(always)]
pub fn accum_cand64_u32(
    mut s0: &[u8],
    mut d_hi: &[u8],
    mut data: &[u8],
    mut at: usize,
    mut cand: usize,
    mut vnl: Lane<32>,
    mut n_lo: u32,
    mut n_hi: u32,
    mut borrow: &mut usize,
) -> usize {
    let mut nl_m: usize = nl_mask64_32(s0, at, vnl);
    let mut rem: usize = begin_cand_borrow(cand, nl_m, &mut (*borrow));
    let mut hits: usize = 0usize;
    while (rem != 0usize) {
        let mut bit: usize = ((rem).trailing_zeros() as usize);
        let mut pos: usize = (at + bit);
        if (std_bytes_load_u32_le(data, pos) == n_lo) && (std_bytes_load_u32_le(d_hi, pos) == n_hi)
        {
            hits += 1usize;
            rem = advance_after_match(rem, bit, nl_m, &mut (*borrow));
        } else {
            rem = (rem & (rem - 1usize));
        };
    }
    hits
}

// apps/bgrep/prefilter/count.blood:168
#[inline(always)]
pub fn accum_cand64_u64(
    mut s0: &[u8],
    mut d_hi: &[u8],
    mut data: &[u8],
    mut at: usize,
    mut cand: usize,
    mut vnl: Lane<32>,
    mut n_lo: usize,
    mut n_hi: usize,
    mut borrow: &mut usize,
) -> usize {
    let mut nl_m: usize = nl_mask64_32(s0, at, vnl);
    let mut rem: usize = begin_cand_borrow(cand, nl_m, &mut (*borrow));
    let mut hits: usize = 0usize;
    while (rem != 0usize) {
        let mut bit: usize = ((rem).trailing_zeros() as usize);
        let mut pos: usize = (at + bit);
        if (std_bytes_load_u64_le(data, pos) == n_lo) && (std_bytes_load_u64_le(d_hi, pos) == n_hi)
        {
            hits += 1usize;
            rem = advance_after_match(rem, bit, nl_m, &mut (*borrow));
        } else {
            rem = (rem & (rem - 1usize));
        };
    }
    hits
}

// apps/bgrep/prefilter/count.blood:188
pub fn accum_cand64_long(
    mut s0: &[u8],
    mut data: &[u8],
    mut at: usize,
    mut cand: usize,
    mut needle: &[u8],
    mut borrow: &mut usize,
) -> usize {
    let mut vnl: Lane<32> = Lane::<32>::splat(NL);
    let mut nl_m: usize = nl_mask64_32(s0, at, vnl);
    let mut rem: usize = begin_cand_borrow(cand, nl_m, &mut (*borrow));
    let mut hits: usize = 0usize;
    while (rem != 0usize) {
        let mut bit: usize = ((rem).trailing_zeros() as usize);
        if lit_holds_long(data, (at + bit), needle) {
            hits += 1usize;
            rem = advance_after_match(rem, bit, nl_m, &mut (*borrow));
        } else {
            rem = (rem & (rem - 1usize));
        };
    }
    hits
}

// apps/bgrep/prefilter/count.blood:210
#[inline]
pub fn count_lit_tail(
    mut data: &[u8],
    mut needle: &[u8],
    mut at_in: usize,
    mut starts: usize,
    mut borrow_in: usize,
) -> usize {
    let mut m: usize = (needle).len();
    let mut n: usize = (data).len();
    if ((m == 0usize) || (n < m)) {
        return 0usize;
    };
    let mut lim: usize = ((n - m) + 1usize);
    let mut stop: usize = if (starts < lim) { starts } else { lim };
    let mut at: usize = at_in;
    let mut borrow: usize = if (borrow_in != 0usize) {
        1usize
    } else {
        0usize
    };
    let mut count: usize = 0usize;
    while (at < stop) {
        if ((data)[at] == NL) {
            borrow = 0usize;
        } else if (borrow == 0usize) && lit_holds(data, at, needle) {
            count += 1usize;
            borrow = 1usize;
        };
        at += 1usize;
    }
    count
}

// apps/bgrep/prefilter/count.blood:233
#[inline]
pub fn count_lit_rare_prefix_inner(
    mut data: &[u8],
    mut needle: &[u8],
    mut k1: usize,
    mut c1: u8,
    mut m1: u8,
    mut fold: bool,
) -> (usize, usize) {
    let mut n: usize = (data).len();
    let mut m: usize = (needle).len();
    if (((((m == 0usize) || (n < m)) || (k1 >= m)) || (((needle)[k1] | m1) != c1)) || (c1 == NL)) {
        return (0usize, 0usize);
    };
    let mut starts: usize = ((n - m) + 1usize);
    if (starts < 256usize) {
        return (0usize, 0usize);
    };
    let mut a: &[u8] = (&(data)[k1..(k1 + starts)]);
    if ((a).len() != starts) {
        return (0usize, 0usize);
    };
    let mut at: usize = 0usize;
    let mut count: usize = 0usize;
    let mut events: usize = 0usize;
    let mut shift: usize = if (m == 1usize) { 10usize } else { 11usize };
    while (at < starts) {
        let mut hit: usize = if fold {
            next_fold_byte_hit256(a, at, c1, m1)
        } else {
            next_byte_hit256(a, at, c1)
        };
        if (hit >= starts) {
            return (count, starts);
        };
        events += 1usize;
        let mut matched: bool = if (m == 1usize) {
            true
        } else if fold {
            fold_holds(data, hit, needle)
        } else {
            lit_holds(data, hit, needle)
        };
        if matched {
            count += 1usize;
            let mut nl: usize = std_bytes_find_byte(&(data), (hit + m), n, NL);
            if ((nl >= n) || ((nl + 1usize) >= starts)) {
                return (count, starts);
            };
            at = (nl + 1usize);
        } else {
            at = (hit + 1usize);
        };
        if (events >= 4usize) && ((at >> shift) < events) {
            return (count, at);
        };
    }
    (count, starts)
}

// apps/bgrep/prefilter/count.blood:268
pub fn count_lit_rare_prefix(
    mut data: &[u8],
    mut needle: &[u8],
    mut k1: usize,
    mut c1: u8,
) -> (usize, usize) {
    count_lit_rare_prefix_inner(data, needle, k1, c1, 0u8, false)
}

// apps/bgrep/prefilter/count.blood:273
pub fn count_lit_m1(mut data: &[u8], mut needle: &[u8], mut b0: u8) -> usize {
    let mut n: usize = (data).len();
    if (((n == 0usize) || ((needle).len() != 1usize)) || ((needle)[0] != b0)) {
        return 0usize;
    };
    let mut at: usize = 0usize;
    let mut count: usize = 0usize;
    let mut borrow: usize = 0usize;
    let mut vnl: Lane<32> = Lane::<32>::splat(NL);
    let mut vc0: Lane<32> = Lane::<32>::splat(b0);
    let mut s0: &[u8] = (&(data)[0usize..n]);
    if (n >= 64usize) && ((s0).len() == n) {
        if (n >= 128usize) {
            let mut limit128: usize = (n - 128usize);
            while (at <= limit128) {
                let mut v0: Lane<32> = Lane::<32>::load(s0, at);
                let mut v1: Lane<32> = Lane::<32>::load(s0, (at + 32usize));
                let mut v2: Lane<32> = Lane::<32>::load(s0, (at + 64usize));
                let mut v3: Lane<32> = Lane::<32>::load(s0, (at + 96usize));
                let mut h0: Lane<32> = (v0).eqv(vc0);
                let mut h1: Lane<32> = (v1).eqv(vc0);
                let mut h2: Lane<32> = (v2).eqv(vc0);
                let mut h3: Lane<32> = (v3).eqv(vc0);
                if (((h0 | h1) | (h2 | h3)).bitmask() != 0u32) {
                    let mut mm0: usize =
                        (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
                    if (mm0 != 0usize) {
                        let mut nl0: usize = ((((v0).eqv(vnl)).bitmask() as usize)
                            | ((((v1).eqv(vnl)).bitmask() as usize) << 32usize));
                        count += accum_line_mask(nl0, mm0, &mut (borrow));
                    } else if (borrow != 0usize) {
                        if ((((v0).eqv(vnl)) | ((v1).eqv(vnl))).bitmask() != 0u32) {
                            borrow = 0usize;
                        };
                    };
                    let mut mm1: usize =
                        (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32usize));
                    if (mm1 != 0usize) {
                        let mut nl1: usize = ((((v2).eqv(vnl)).bitmask() as usize)
                            | ((((v3).eqv(vnl)).bitmask() as usize) << 32usize));
                        count += accum_line_mask(nl1, mm1, &mut (borrow));
                    } else if (borrow != 0usize) {
                        if ((((v2).eqv(vnl)) | ((v3).eqv(vnl))).bitmask() != 0u32) {
                            borrow = 0usize;
                        };
                    };
                } else if (borrow != 0usize) {
                    if (((((v0).eqv(vnl)) | ((v1).eqv(vnl))) | (((v2).eqv(vnl)) | ((v3).eqv(vnl))))
                        .bitmask()
                        != 0u32)
                    {
                        borrow = 0usize;
                    };
                };
                at += 128usize;
            }
        };
        let mut limit64: usize = (n - 64usize);
        while (at <= limit64) {
            let mut v0: Lane<32> = Lane::<32>::load(s0, at);
            let mut v1: Lane<32> = Lane::<32>::load(s0, (at + 32usize));
            let mut h0: Lane<32> = (v0).eqv(vc0);
            let mut h1: Lane<32> = (v1).eqv(vc0);
            if (((h0 | h1).bitmask() != 0u32) || (borrow != 0usize)) {
                let mut mm: usize =
                    (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
                let mut nl: usize = ((((v0).eqv(vnl)).bitmask() as usize)
                    | ((((v1).eqv(vnl)).bitmask() as usize) << 32usize));
                count += accum_line_mask(nl, mm, &mut (borrow));
            };
            at += 64usize;
        }
    };
    (count + count_lit_tail(data, needle, at, n, borrow))
}

// apps/bgrep/prefilter/count.blood:333
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct LitSmallSpec {
    pub k1: usize,
    pub k2: usize,
    pub kr1: usize,
    pub kr2: usize,
    pub b1: u8,
    pub b2: u8,
    pub extra: u8,
}

// apps/bgrep/prefilter/count.blood:345
#[inline(always)]
pub fn step_lit_half64(
    mut s0: &[u8],
    mut at: usize,
    mut mm: usize,
    mut borrow: &mut usize,
) -> usize {
    let mut vnl: Lane<32> = Lane::<32>::splat(NL);
    if (mm != 0usize) {
        accum_line_mask(nl_mask64_32(s0, at, vnl), mm, &mut (*borrow))
    } else if ((*borrow) != 0usize) {
        (*borrow) = clear_borrow_nl64(s0, at, vnl);
        0usize
    } else {
        0usize
    }
}

// apps/bgrep/prefilter/count.blood:359
#[inline(always)]
pub fn refine_lit_mask64(
    mut sr1: &[u8],
    mut sr2: &[u8],
    mut at: usize,
    mut h0: Lane<32>,
    mut h1: Lane<32>,
    mut spec: LitSmallSpec,
) -> usize {
    if ((h0 | h1).bitmask() == 0u32) {
        return 0usize;
    };
    let mut m0: Lane<32> = h0;
    let mut m1: Lane<32> = h1;
    if (spec.extra >= 1u8) {
        let mut vcr1: Lane<32> = Lane::<32>::splat(spec.b1);
        m0 = (m0 & ((Lane::<32>::load(sr1, at)).eqv(vcr1)));
        m1 = (m1 & ((Lane::<32>::load(sr1, (at + 32usize))).eqv(vcr1)));
    };
    if (spec.extra >= 2u8) {
        let mut vcr2: Lane<32> = Lane::<32>::splat(spec.b2);
        m0 = (m0 & ((Lane::<32>::load(sr2, at)).eqv(vcr2)));
        m1 = (m1 & ((Lane::<32>::load(sr2, (at + 32usize))).eqv(vcr2)));
    };
    (((m0).bitmask() as usize) | (((m1).bitmask() as usize) << 32usize))
}

// apps/bgrep/prefilter/count.blood:378
#[inline(always)]
pub fn count_lit_pair_small(mut data: &[u8], mut needle: &[u8], mut spec: LitSmallSpec) -> usize {
    let mut starts: usize = ((data).len() - ((needle).len() - 1usize));
    let mut at: usize = 0usize;
    let mut count: usize = 0usize;
    let mut borrow: usize = 0usize;
    let mut s0: &[u8] = (&(data)[0usize..starts]);
    let mut sa: &[u8] = (&(data)[spec.k1..(spec.k1 + starts)]);
    let mut sb: &[u8] = (&(data)[spec.k2..(spec.k2 + starts)]);
    let mut sr1: &[u8] = (&(data)[spec.kr1..(spec.kr1 + starts)]);
    let mut sr2: &[u8] = (&(data)[spec.kr2..(spec.kr2 + starts)]);
    if (starts >= 64usize)
        && ((s0).len() == starts)
        && ((sa).len() == starts)
        && ((sb).len() == starts)
        && ((sr1).len() == starts)
        && ((sr2).len() == starts)
    {
        let mut vca: Lane<32> = Lane::<32>::splat((needle)[spec.k1]);
        let mut vcb: Lane<32> = Lane::<32>::splat((needle)[spec.k2]);
        if (starts >= 128usize) {
            let mut limit128: usize = (starts - 128usize);
            while (at <= limit128) {
                let mut h0: Lane<32> =
                    (((Lane::<32>::load(sa, at)).eqv(vca)) & ((Lane::<32>::load(sb, at)).eqv(vcb)));
                let mut h1: Lane<32> = (((Lane::<32>::load(sa, (at + 32usize))).eqv(vca))
                    & ((Lane::<32>::load(sb, (at + 32usize))).eqv(vcb)));
                let mut h2: Lane<32> = (((Lane::<32>::load(sa, (at + 64usize))).eqv(vca))
                    & ((Lane::<32>::load(sb, (at + 64usize))).eqv(vcb)));
                let mut h3: Lane<32> = (((Lane::<32>::load(sa, (at + 96usize))).eqv(vca))
                    & ((Lane::<32>::load(sb, (at + 96usize))).eqv(vcb)));
                if ((((h0 | h1) | (h2 | h3)).bitmask() != 0u32) || (borrow != 0usize)) {
                    let mut mm0: usize = refine_lit_mask64(sr1, sr2, at, h0, h1, spec);
                    count += step_lit_half64(s0, at, mm0, &mut (borrow));
                    let mut mm1: usize = refine_lit_mask64(sr1, sr2, (at + 64usize), h2, h3, spec);
                    count += step_lit_half64(s0, (at + 64usize), mm1, &mut (borrow));
                };
                at += 128usize;
            }
        };
        let mut limit64: usize = (starts - 64usize);
        while (at <= limit64) {
            let mut h0: Lane<32> =
                (((Lane::<32>::load(sa, at)).eqv(vca)) & ((Lane::<32>::load(sb, at)).eqv(vcb)));
            let mut h1: Lane<32> = (((Lane::<32>::load(sa, (at + 32usize))).eqv(vca))
                & ((Lane::<32>::load(sb, (at + 32usize))).eqv(vcb)));
            if (((h0 | h1).bitmask() != 0u32) || (borrow != 0usize)) {
                let mut mm: usize = refine_lit_mask64(sr1, sr2, at, h0, h1, spec);
                count += step_lit_half64(s0, at, mm, &mut (borrow));
            };
            at += 64usize;
        }
    };
    (count + count_lit_tail(data, needle, at, starts, borrow))
}

// apps/bgrep/prefilter/count.blood:422
pub fn count_lit_m2(mut data: &[u8], mut needle: &[u8]) -> usize {
    if (((data).len() < 2usize) || ((needle).len() != 2usize)) {
        return 0usize;
    };
    count_lit_pair_small(
        data,
        needle,
        LitSmallSpec {
            k1: 0usize,
            k2: 1usize,
            kr1: 0usize,
            kr2: 0usize,
            b1: 0u8,
            b2: 0u8,
            extra: 0u8,
        },
    )
}

// apps/bgrep/prefilter/count.blood:428
pub fn count_lit_m3(mut data: &[u8], mut needle: &[u8], mut k1: usize, mut k2: usize) -> usize {
    if ((((((data).len() < 3usize) || ((needle).len() != 3usize)) || (k1 >= 3usize))
        || (k2 >= 3usize))
        || (k1 == k2))
    {
        return 0usize;
    };
    let mut kr: usize = ((3usize - k1) - k2);
    count_lit_pair_small(
        data,
        needle,
        LitSmallSpec {
            k1: k1,
            k2: k2,
            kr1: kr,
            kr2: kr,
            b1: (needle)[kr],
            b2: 0u8,
            extra: 1u8,
        },
    )
}

// apps/bgrep/prefilter/count.blood:435
pub fn count_lit_m4(mut data: &[u8], mut needle: &[u8], mut k1: usize, mut k2: usize) -> usize {
    if ((((((data).len() < 4usize) || ((needle).len() != 4usize)) || (k1 >= 4usize))
        || (k2 >= 4usize))
        || (k1 == k2))
    {
        return 0usize;
    };
    let mut kr1: usize = 0usize;
    while ((kr1 == k1) || (kr1 == k2)) {
        kr1 += 1usize;
    }
    let mut kr2: usize = (((6usize - k1) - k2) - kr1);
    count_lit_pair_small(
        data,
        needle,
        LitSmallSpec {
            k1: k1,
            k2: k2,
            kr1: kr1,
            kr2: kr2,
            b1: (needle)[kr1],
            b2: (needle)[kr2],
            extra: 2u8,
        },
    )
}

// apps/bgrep/prefilter/count.blood:443
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum PairWordMode {
    U32,
    U64,
    FoldU32 { c1: u8, m1: u8, c2: u8, m2: u8 },
}

// apps/bgrep/prefilter/count.blood:453
#[inline(always)]
pub fn count_lit_pair_word(
    mut data: &[u8],
    mut needle: &[u8],
    mut k1: usize,
    mut k2: usize,
    mut mode: PairWordMode,
) -> usize {
    let mut n: usize = (data).len();
    let mut m: usize = (needle).len();
    let mut is_u64: bool = matches!(mode, PairWordMode::U64);
    let mut is_fold: bool = matches!(mode, PairWordMode::FoldU32 { .. });
    let mut min_m: usize = if is_u64 { 8usize } else { 4usize };
    let mut max_m: usize = if is_u64 { 16usize } else { 8usize };
    if (((((m < min_m) || (m > max_m)) || (n < m)) || (k1 >= m)) || (k2 >= m)) {
        return 0usize;
    };
    let mut starts: usize = ((n - m) + 1usize);
    let mut at: usize = 0usize;
    let mut count: usize = 0usize;
    let mut borrow: usize = 0usize;
    let mut s0: &[u8] = (&(data)[0usize..starts]);
    let mut a: &[u8] = (&(data)[k1..(k1 + starts)]);
    let mut b: &[u8] = (&(data)[k2..(k2 + starts)]);
    let mut d_hi: &[u8] = (&(data)[(m - min_m)..n]);
    let mut need_hi: usize = ((starts + min_m) - 1usize);
    if (starts >= 64usize)
        && ((s0).len() == starts)
        && ((a).len() == starts)
        && ((b).len() == starts)
        && ((data).len() >= need_hi)
        && ((d_hi).len() >= need_hi)
    {
        let mut vnl: Lane<32> = Lane::<32>::splat(NL);
        let (b1, b2, m1b, m2b): (u8, u8, u8, u8) = match mode {
            PairWordMode::FoldU32 {
                c1: c1,
                m1: m1,
                c2: c2,
                m2: m2,
            } => (c1, c2, m1, m2),
            _ => ((needle)[k1], (needle)[k2], 0u8, 0u8),
        };
        let mut vc1: Lane<32> = Lane::<32>::splat(b1);
        let mut vc2: Lane<32> = Lane::<32>::splat(b2);
        let mut vm1: Lane<32> = Lane::<32>::splat(m1b);
        let mut vm2: Lane<32> = Lane::<32>::splat(m2b);
        let mut n_lo32: u32 = if is_u64 {
            0u32
        } else {
            std_bytes_load_u32_le(needle, 0usize)
        };
        let mut n_hi32: u32 = if is_u64 {
            0u32
        } else {
            std_bytes_load_u32_le(needle, (m - 4usize))
        };
        let mut n_lo64: usize = if is_u64 {
            std_bytes_load_u64_le(needle, 0usize)
        } else {
            0usize
        };
        let mut n_hi64: usize = if is_u64 {
            std_bytes_load_u64_le(needle, (m - 8usize))
        } else {
            0usize
        };
        let (c_lo, m_lo): (u32, u32) = if is_fold {
            fold_pack_u32(needle, 0usize)
        } else {
            (0u32, 0u32)
        };
        let (c_hi, m_hi): (u32, u32) = if is_fold {
            fold_pack_u32(needle, (m - 4usize))
        } else {
            (0u32, 0u32)
        };
        if (starts >= 128usize) {
            let mut limit128: usize = (starts - 128usize);
            while (at <= limit128) {
                let mut h0: Lane<32> = if is_fold {
                    (((Lane::<32>::load(a, at) | vm1).eqv(vc1))
                        & ((Lane::<32>::load(b, at) | vm2).eqv(vc2)))
                } else {
                    (((Lane::<32>::load(a, at)).eqv(vc1)) & ((Lane::<32>::load(b, at)).eqv(vc2)))
                };
                let mut h1: Lane<32> = if is_fold {
                    (((Lane::<32>::load(a, (at + 32usize)) | vm1).eqv(vc1))
                        & ((Lane::<32>::load(b, (at + 32usize)) | vm2).eqv(vc2)))
                } else {
                    (((Lane::<32>::load(a, (at + 32usize))).eqv(vc1))
                        & ((Lane::<32>::load(b, (at + 32usize))).eqv(vc2)))
                };
                let mut h2: Lane<32> = if is_fold {
                    (((Lane::<32>::load(a, (at + 64usize)) | vm1).eqv(vc1))
                        & ((Lane::<32>::load(b, (at + 64usize)) | vm2).eqv(vc2)))
                } else {
                    (((Lane::<32>::load(a, (at + 64usize))).eqv(vc1))
                        & ((Lane::<32>::load(b, (at + 64usize))).eqv(vc2)))
                };
                let mut h3: Lane<32> = if is_fold {
                    (((Lane::<32>::load(a, (at + 96usize)) | vm1).eqv(vc1))
                        & ((Lane::<32>::load(b, (at + 96usize)) | vm2).eqv(vc2)))
                } else {
                    (((Lane::<32>::load(a, (at + 96usize))).eqv(vc1))
                        & ((Lane::<32>::load(b, (at + 96usize))).eqv(vc2)))
                };
                if ((((h0 | h1) | (h2 | h3)).bitmask() != 0u32) || (borrow != 0usize)) {
                    let mut c0: usize =
                        (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
                    if (c0 != 0usize) {
                        count += if is_u64 {
                            accum_cand64_u64(
                                s0,
                                d_hi,
                                data,
                                at,
                                c0,
                                vnl,
                                n_lo64,
                                n_hi64,
                                &mut (borrow),
                            )
                        } else if is_fold {
                            accum_cand64_fold_u32(
                                s0,
                                d_hi,
                                data,
                                at,
                                c0,
                                vnl,
                                c_lo,
                                m_lo,
                                c_hi,
                                m_hi,
                                &mut (borrow),
                            )
                        } else {
                            accum_cand64_u32(
                                s0,
                                d_hi,
                                data,
                                at,
                                c0,
                                vnl,
                                n_lo32,
                                n_hi32,
                                &mut (borrow),
                            )
                        };
                    } else if (borrow != 0usize) {
                        borrow = clear_borrow_nl64(s0, at, vnl);
                    };
                    let mut c1m: usize =
                        (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32usize));
                    if (c1m != 0usize) {
                        count += if is_u64 {
                            accum_cand64_u64(
                                s0,
                                d_hi,
                                data,
                                (at + 64usize),
                                c1m,
                                vnl,
                                n_lo64,
                                n_hi64,
                                &mut (borrow),
                            )
                        } else if is_fold {
                            accum_cand64_fold_u32(
                                s0,
                                d_hi,
                                data,
                                (at + 64usize),
                                c1m,
                                vnl,
                                c_lo,
                                m_lo,
                                c_hi,
                                m_hi,
                                &mut (borrow),
                            )
                        } else {
                            accum_cand64_u32(
                                s0,
                                d_hi,
                                data,
                                (at + 64usize),
                                c1m,
                                vnl,
                                n_lo32,
                                n_hi32,
                                &mut (borrow),
                            )
                        };
                    } else if (borrow != 0usize) {
                        borrow = clear_borrow_nl64(s0, (at + 64usize), vnl);
                    };
                };
                at += 128usize;
            }
        };
        let mut limit64: usize = (starts - 64usize);
        while (at <= limit64) {
            let mut h0: Lane<32> = if is_fold {
                (((Lane::<32>::load(a, at) | vm1).eqv(vc1))
                    & ((Lane::<32>::load(b, at) | vm2).eqv(vc2)))
            } else {
                (((Lane::<32>::load(a, at)).eqv(vc1)) & ((Lane::<32>::load(b, at)).eqv(vc2)))
            };
            let mut h1: Lane<32> = if is_fold {
                (((Lane::<32>::load(a, (at + 32usize)) | vm1).eqv(vc1))
                    & ((Lane::<32>::load(b, (at + 32usize)) | vm2).eqv(vc2)))
            } else {
                (((Lane::<32>::load(a, (at + 32usize))).eqv(vc1))
                    & ((Lane::<32>::load(b, (at + 32usize))).eqv(vc2)))
            };
            if ((h0 | h1).bitmask() != 0u32) {
                let mut cand: usize =
                    (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
                count += if is_u64 {
                    accum_cand64_u64(s0, d_hi, data, at, cand, vnl, n_lo64, n_hi64, &mut (borrow))
                } else if is_fold {
                    accum_cand64_fold_u32(
                        s0,
                        d_hi,
                        data,
                        at,
                        cand,
                        vnl,
                        c_lo,
                        m_lo,
                        c_hi,
                        m_hi,
                        &mut (borrow),
                    )
                } else {
                    accum_cand64_u32(s0, d_hi, data, at, cand, vnl, n_lo32, n_hi32, &mut (borrow))
                };
            } else if (borrow != 0usize) {
                borrow = clear_borrow_nl64(s0, at, vnl);
            };
            at += 64usize;
        }
    };
    (count
        + if is_fold {
            count_lit_fold_tail(data, needle, at, starts, borrow)
        } else {
            count_lit_tail(data, needle, at, starts, borrow)
        })
}

// apps/bgrep/prefilter/count.blood:527
pub fn count_lit_pair_u32(
    mut data: &[u8],
    mut needle: &[u8],
    mut k1: usize,
    mut k2: usize,
) -> usize {
    count_lit_pair_word(data, needle, k1, k2, PairWordMode::U32)
}

// apps/bgrep/prefilter/count.blood:532
pub fn count_lit_pair_u64(
    mut data: &[u8],
    mut needle: &[u8],
    mut k1: usize,
    mut k2: usize,
) -> usize {
    count_lit_pair_word(data, needle, k1, k2, PairWordMode::U64)
}

// apps/bgrep/prefilter/count.blood:537
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum PairScanMode {
    Long,
    Fold { c1: u8, m1: u8, c2: u8, m2: u8 },
}

// apps/bgrep/prefilter/count.blood:546
#[inline(always)]
pub fn count_lit_pair_scan(
    mut data: &[u8],
    mut needle: &[u8],
    mut k1: usize,
    mut k2: usize,
    mut mode: PairScanMode,
) -> usize {
    let mut n: usize = (data).len();
    let mut m: usize = (needle).len();
    let mut is_fold: bool = matches!(mode, PairScanMode::Fold { .. });
    let mut min_m: usize = if is_fold { 1usize } else { 8usize };
    if ((((m < min_m) || (n < m)) || (k1 >= m)) || (k2 >= m)) {
        return 0usize;
    };
    let mut starts: usize = ((n - m) + 1usize);
    let mut at: usize = 0usize;
    let mut count: usize = 0usize;
    let mut borrow: usize = 0usize;
    let mut s0: &[u8] = (&(data)[0usize..starts]);
    let mut a: &[u8] = (&(data)[k1..(k1 + starts)]);
    let mut b: &[u8] = (&(data)[k2..(k2 + starts)]);
    if (starts >= 64usize)
        && ((s0).len() == starts)
        && ((a).len() == starts)
        && ((b).len() == starts)
    {
        let mut vnl: Lane<32> = Lane::<32>::splat(NL);
        let (b1, b2, m1b, m2b): (u8, u8, u8, u8) = match mode {
            PairScanMode::Fold {
                c1: c1,
                m1: m1,
                c2: c2,
                m2: m2,
            } => (c1, c2, m1, m2),
            PairScanMode::Long => ((needle)[k1], (needle)[k2], 0u8, 0u8),
        };
        let mut vc1: Lane<32> = Lane::<32>::splat(b1);
        let mut vc2: Lane<32> = Lane::<32>::splat(b2);
        let mut vm1: Lane<32> = Lane::<32>::splat(m1b);
        let mut vm2: Lane<32> = Lane::<32>::splat(m2b);
        if (starts >= 128usize) {
            let mut limit128: usize = (starts - 128usize);
            while (at <= limit128) {
                let mut c0: usize = 0usize;
                let mut c1m: usize = 0usize;
                while (at <= limit128) {
                    let mut h0: Lane<32> = if is_fold {
                        (((Lane::<32>::load(a, at) | vm1).eqv(vc1))
                            & ((Lane::<32>::load(b, at) | vm2).eqv(vc2)))
                    } else {
                        (((Lane::<32>::load(a, at)).eqv(vc1))
                            & ((Lane::<32>::load(b, at)).eqv(vc2)))
                    };
                    let mut h1: Lane<32> = if is_fold {
                        (((Lane::<32>::load(a, (at + 32usize)) | vm1).eqv(vc1))
                            & ((Lane::<32>::load(b, (at + 32usize)) | vm2).eqv(vc2)))
                    } else {
                        (((Lane::<32>::load(a, (at + 32usize))).eqv(vc1))
                            & ((Lane::<32>::load(b, (at + 32usize))).eqv(vc2)))
                    };
                    let mut h2: Lane<32> = if is_fold {
                        (((Lane::<32>::load(a, (at + 64usize)) | vm1).eqv(vc1))
                            & ((Lane::<32>::load(b, (at + 64usize)) | vm2).eqv(vc2)))
                    } else {
                        (((Lane::<32>::load(a, (at + 64usize))).eqv(vc1))
                            & ((Lane::<32>::load(b, (at + 64usize))).eqv(vc2)))
                    };
                    let mut h3: Lane<32> = if is_fold {
                        (((Lane::<32>::load(a, (at + 96usize)) | vm1).eqv(vc1))
                            & ((Lane::<32>::load(b, (at + 96usize)) | vm2).eqv(vc2)))
                    } else {
                        (((Lane::<32>::load(a, (at + 96usize))).eqv(vc1))
                            & ((Lane::<32>::load(b, (at + 96usize))).eqv(vc2)))
                    };
                    if ((((h0 | h1) | (h2 | h3)).bitmask() != 0u32) || (borrow != 0usize)) {
                        c0 = (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
                        c1m = (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32usize));
                        break;
                    };
                    at += 128usize;
                }
                if (at > limit128) {
                    break;
                };
                if ((c0 | c1m) != 0usize) {
                    if (c0 != 0usize) {
                        count += if is_fold {
                            accum_cand64_fold_gen(s0, data, at, c0, needle, &mut (borrow))
                        } else {
                            accum_cand64_long(s0, data, at, c0, needle, &mut (borrow))
                        };
                    } else if (borrow != 0usize) {
                        borrow = clear_borrow_nl64(s0, at, vnl);
                    };
                    if (c1m != 0usize) {
                        count += if is_fold {
                            accum_cand64_fold_gen(
                                s0,
                                data,
                                (at + 64usize),
                                c1m,
                                needle,
                                &mut (borrow),
                            )
                        } else {
                            accum_cand64_long(s0, data, (at + 64usize), c1m, needle, &mut (borrow))
                        };
                    } else if (borrow != 0usize) {
                        borrow = clear_borrow_nl64(s0, (at + 64usize), vnl);
                    };
                } else if (borrow != 0usize) {
                    let mut nl_any: Lane<32> = ((((Lane::<32>::load(s0, at)).eqv(vnl))
                        | ((Lane::<32>::load(s0, (at + 32usize))).eqv(vnl)))
                        | (((Lane::<32>::load(s0, (at + 64usize))).eqv(vnl))
                            | ((Lane::<32>::load(s0, (at + 96usize))).eqv(vnl))));
                    if ((nl_any).bitmask() != 0u32) {
                        borrow = 0usize;
                    };
                };
                at += 128usize;
            }
        };
        let mut limit64: usize = (starts - 64usize);
        while (at <= limit64) {
            let mut h0: Lane<32> = if is_fold {
                (((Lane::<32>::load(a, at) | vm1).eqv(vc1))
                    & ((Lane::<32>::load(b, at) | vm2).eqv(vc2)))
            } else {
                (((Lane::<32>::load(a, at)).eqv(vc1)) & ((Lane::<32>::load(b, at)).eqv(vc2)))
            };
            let mut h1: Lane<32> = if is_fold {
                (((Lane::<32>::load(a, (at + 32usize)) | vm1).eqv(vc1))
                    & ((Lane::<32>::load(b, (at + 32usize)) | vm2).eqv(vc2)))
            } else {
                (((Lane::<32>::load(a, (at + 32usize))).eqv(vc1))
                    & ((Lane::<32>::load(b, (at + 32usize))).eqv(vc2)))
            };
            if ((h0 | h1).bitmask() != 0u32) {
                let mut cand: usize =
                    (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
                count += if is_fold {
                    accum_cand64_fold_gen(s0, data, at, cand, needle, &mut (borrow))
                } else {
                    accum_cand64_long(s0, data, at, cand, needle, &mut (borrow))
                };
            } else if (borrow != 0usize) {
                borrow = clear_borrow_nl64(s0, at, vnl);
            };
            at += 64usize;
        }
    };
    (count
        + if is_fold {
            count_lit_fold_tail(data, needle, at, starts, borrow)
        } else {
            count_lit_tail(data, needle, at, starts, borrow)
        })
}

// apps/bgrep/prefilter/count.blood:623
pub fn count_lit_pair_long(
    mut data: &[u8],
    mut needle: &[u8],
    mut k1: usize,
    mut k2: usize,
) -> usize {
    count_lit_pair_scan(data, needle, k1, k2, PairScanMode::Long)
}

// apps/bgrep/prefilter/count.blood:633
pub fn count_literal_lines_simd(mut data: &[u8], mut needle: &[u8], mut pr: LitScanProbe) -> usize {
    let mut n: usize = (data).len();
    let mut m: usize = (needle).len();
    if ((m == 0usize) || (n < m)) {
        return 0usize;
    };
    let mut starts: usize = ((n - m) + 1usize);
    let mut ok_pr: bool = (((((((m >= 2usize) && pr.has_pair) && (pr.k1 < m)) && (pr.k2 < m))
        && (pr.k1 != pr.k2))
        && ((needle)[pr.k1] == pr.c1))
        && ((needle)[pr.k2] == pr.c2));
    let mut k1: usize = if ok_pr { pr.k1 } else { 0usize };
    let mut k2: usize = if ok_pr {
        pr.k2
    } else if (m >= 2usize) {
        (m - 1usize)
    } else {
        0usize
    };
    let mut pre_cnt: usize = 0usize;
    let mut off: usize = 0usize;
    if (starts >= 256usize) {
        let mut rk: usize = k1;
        if (m >= 2usize)
            && (((rx_BYTE_FREQ)[((needle)[k2] as usize)] as usize)
                < ((rx_BYTE_FREQ)[((needle)[k1] as usize)] as usize))
        {
            rk = k2;
        };
        let mut rc: u8 = (needle)[rk];
        if (((rx_BYTE_FREQ)[(rc as usize)] as usize) <= 32usize) {
            let (pc, done_at) = count_lit_rare_prefix(data, needle, rk, rc);
            if (done_at >= starts) {
                return pc;
            };
            pre_cnt = pc;
            off = done_at;
        };
    };
    let mut rem: &[u8] = if (off == 0usize) {
        data
    } else {
        (&(data)[off..n])
    };
    if ((rem).len() < m) {
        return pre_cnt;
    };
    let mut rest: usize = if (m == 1usize) {
        count_lit_m1(rem, needle, (needle)[0])
    } else if (m == 2usize) {
        count_lit_m2(rem, needle)
    } else if (m == 3usize) {
        count_lit_m3(rem, needle, k1, k2)
    } else if (m == 4usize) {
        count_lit_m4(rem, needle, k1, k2)
    } else if (m <= 8usize) {
        count_lit_pair_u32(rem, needle, k1, k2)
    } else if (m <= 16usize) {
        count_lit_pair_u64(rem, needle, k1, k2)
    } else {
        count_lit_pair_long(rem, needle, k1, k2)
    };
    (pre_cnt + rest)
}
