// Ported from apps/bgrep/prefilter/fold.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/prefilter/fold.blood:7
pub fn next_fold_byte_hit256(mut a: &[u8], mut from: usize, mut c: u8, mut m: u8) -> usize {
    if (m == 0u8) {
        return next_byte_hit256(a, from, c);
    };
    let mut n: usize = (a).len();
    if (from >= n) {
        return n;
    };
    let mut at: usize = from;
    let mut vc: Lane<32> = Lane::<32>::splat(c);
    let mut vm: Lane<32> = Lane::<32>::splat(m);
    if (n >= 256usize) && (at <= (n - 256usize)) {
        let mut limit256: usize = (n - 256usize);
        while (at <= limit256) {
            let mut h0: Lane<32> = (Lane::<32>::load(a, at) | vm).eqv(vc);
            let mut h1: Lane<32> = (Lane::<32>::load(a, (at + 32usize)) | vm).eqv(vc);
            let mut h2: Lane<32> = (Lane::<32>::load(a, (at + 64usize)) | vm).eqv(vc);
            let mut h3: Lane<32> = (Lane::<32>::load(a, (at + 96usize)) | vm).eqv(vc);
            let mut h4: Lane<32> = (Lane::<32>::load(a, (at + 128usize)) | vm).eqv(vc);
            let mut h5: Lane<32> = (Lane::<32>::load(a, (at + 160usize)) | vm).eqv(vc);
            let mut h6: Lane<32> = (Lane::<32>::load(a, (at + 192usize)) | vm).eqv(vc);
            let mut h7: Lane<32> = (Lane::<32>::load(a, (at + 224usize)) | vm).eqv(vc);
            if ((((h0 | h1) | (h2 | h3)) | ((h4 | h5) | (h6 | h7))).bitmask() != 0u32) {
                let mut lo0: usize =
                    (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
                if (lo0 != 0usize) {
                    return (at + ((lo0).trailing_zeros() as usize));
                };
                let mut lo1: usize =
                    (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32usize));
                if (lo1 != 0usize) {
                    return ((at + 64usize) + ((lo1).trailing_zeros() as usize));
                };
                let mut hi0: usize =
                    (((h4).bitmask() as usize) | (((h5).bitmask() as usize) << 32usize));
                if (hi0 != 0usize) {
                    return ((at + 128usize) + ((hi0).trailing_zeros() as usize));
                };
                let mut hi1: usize =
                    (((h6).bitmask() as usize) | (((h7).bitmask() as usize) << 32usize));
                return ((at + 192usize) + ((hi1).trailing_zeros() as usize));
            };
            at += 256usize;
        }
    };
    while ((n - at) >= 32usize) {
        let mut pm: u32 = ((Lane::<32>::load(a, at) | vm).eqv(vc)).bitmask();
        if (pm != 0u32) {
            return (at + ((pm as usize).trailing_zeros() as usize));
        };
        at += 32usize;
    }
    while (at < n) {
        if (((a)[at] | m) == c) {
            return at;
        };
        at += 1usize;
    }
    n
}

// apps/bgrep/prefilter/fold.blood:52
pub fn next_fold_pair_hit128(
    mut a: &[u8],
    mut b: &[u8],
    mut from: usize,
    mut c1: u8,
    mut m1: u8,
    mut c2: u8,
    mut m2: u8,
) -> usize {
    let mut n: usize = (a).len();
    if (((b).len() != n) || (from >= n)) {
        return n;
    };
    let mut at: usize = from;
    let mut vc1: Lane<32> = Lane::<32>::splat(c1);
    let mut vm1: Lane<32> = Lane::<32>::splat(m1);
    let mut vc2: Lane<32> = Lane::<32>::splat(c2);
    let mut vm2: Lane<32> = Lane::<32>::splat(m2);
    if (n >= 128usize) && (at <= (n - 128usize)) {
        let mut limit128: usize = (n - 128usize);
        while (at <= limit128) {
            let mut h0: Lane<32> = (((Lane::<32>::load(a, at) | vm1).eqv(vc1))
                & ((Lane::<32>::load(b, at) | vm2).eqv(vc2)));
            let mut h1: Lane<32> = (((Lane::<32>::load(a, (at + 32usize)) | vm1).eqv(vc1))
                & ((Lane::<32>::load(b, (at + 32usize)) | vm2).eqv(vc2)));
            let mut h2: Lane<32> = (((Lane::<32>::load(a, (at + 64usize)) | vm1).eqv(vc1))
                & ((Lane::<32>::load(b, (at + 64usize)) | vm2).eqv(vc2)));
            let mut h3: Lane<32> = (((Lane::<32>::load(a, (at + 96usize)) | vm1).eqv(vc1))
                & ((Lane::<32>::load(b, (at + 96usize)) | vm2).eqv(vc2)));
            if (((h0 | h1) | (h2 | h3)).bitmask() != 0u32) {
                let mut lo: usize =
                    (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
                if (lo != 0usize) {
                    return (at + ((lo).trailing_zeros() as usize));
                };
                let mut hi: usize =
                    (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32usize));
                return ((at + 64usize) + ((hi).trailing_zeros() as usize));
            };
            at += 128usize;
        }
    };
    while ((n - at) >= 32usize) {
        let mut pm: u32 = (((Lane::<32>::load(a, at) | vm1).eqv(vc1))
            & ((Lane::<32>::load(b, at) | vm2).eqv(vc2)))
        .bitmask();
        if (pm != 0u32) {
            return (at + ((pm as usize).trailing_zeros() as usize));
        };
        at += 32usize;
    }
    while (at < n) {
        if (((a)[at] | m1) == c1) && (((b)[at] | m2) == c2) {
            return at;
        };
        at += 1usize;
    }
    n
}

// apps/bgrep/prefilter/fold.blood:90
#[inline]
pub fn fold_pack_u32(mut needle: &[u8], mut off: usize) -> (u32, u32) {
    let mut lo: u32 = 0u32;
    let mut mk: u32 = 0u32;
    let mut i: usize = 0usize;
    while (i < 4usize) {
        let mut c: u8 = std_text_ascii_lower((needle)[(off + i)]);
        let mut m: u8 = fold_mask(c);
        let mut sh: u32 = ((i * 8usize) as u32);
        lo = (lo | ((c as u32) << sh));
        mk = (mk | ((m as u32) << sh));
        i += 1usize;
    }
    (lo, mk)
}

// apps/bgrep/prefilter/fold.blood:107
#[inline(always)]
pub fn accum_cand64_fold_u32(
    mut s0: &[u8],
    mut d_hi: &[u8],
    mut data: &[u8],
    mut at: usize,
    mut cand: usize,
    mut vnl: Lane<32>,
    mut c_lo: u32,
    mut m_lo: u32,
    mut c_hi: u32,
    mut m_hi: u32,
    mut borrow: &mut usize,
) -> usize {
    let mut nl_m: usize = nl_mask64_32(s0, at, vnl);
    let mut rem: usize = begin_cand_borrow(cand, nl_m, &mut (*borrow));
    let mut hits: usize = 0usize;
    while (rem != 0usize) {
        let mut bit: usize = ((rem).trailing_zeros() as usize);
        let mut pos: usize = (at + bit);
        if ((std_bytes_load_u32_le(data, pos) | m_lo) == c_lo)
            && ((std_bytes_load_u32_le(d_hi, pos) | m_hi) == c_hi)
        {
            hits += 1usize;
            rem = advance_after_match(rem, bit, nl_m, &mut (*borrow));
        } else {
            rem = (rem & (rem - 1usize));
        };
    }
    hits
}

// apps/bgrep/prefilter/fold.blood:127
pub fn accum_cand64_fold_gen(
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
        if fold_holds(data, (at + bit), needle) {
            hits += 1usize;
            rem = advance_after_match(rem, bit, nl_m, &mut (*borrow));
        } else {
            rem = (rem & (rem - 1usize));
        };
    }
    hits
}

// apps/bgrep/prefilter/fold.blood:147
pub fn count_lit_fold_tail(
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
        } else if (borrow == 0usize) && fold_holds(data, at, needle) {
            count += 1usize;
            borrow = 1usize;
        };
        at += 1usize;
    }
    count
}

// apps/bgrep/prefilter/fold.blood:169
pub fn count_lit_fold_rare_prefix(
    mut data: &[u8],
    mut needle: &[u8],
    mut k1: usize,
    mut c1: u8,
    mut m1: u8,
) -> (usize, usize) {
    count_lit_rare_prefix_inner(data, needle, k1, c1, m1, true)
}

// apps/bgrep/prefilter/fold.blood:174
pub fn count_lit_fold_pair_u32(
    mut data: &[u8],
    mut needle: &[u8],
    mut k1: usize,
    mut k2: usize,
    mut c1: u8,
    mut m1: u8,
    mut c2: u8,
    mut m2: u8,
) -> usize {
    count_lit_pair_word(
        data,
        needle,
        k1,
        k2,
        PairWordMode::FoldU32 {
            c1: c1,
            m1: m1,
            c2: c2,
            m2: m2,
        },
    )
}

// apps/bgrep/prefilter/fold.blood:179
pub fn count_lit_fold_pair_gen(
    mut data: &[u8],
    mut needle: &[u8],
    mut k1: usize,
    mut k2: usize,
    mut c1: u8,
    mut m1: u8,
    mut c2: u8,
    mut m2: u8,
) -> usize {
    count_lit_pair_scan(
        data,
        needle,
        k1,
        k2,
        PairScanMode::Fold {
            c1: c1,
            m1: m1,
            c2: c2,
            m2: m2,
        },
    )
}

// apps/bgrep/prefilter/fold.blood:185
pub fn count_lit_fold_lines_simd(
    mut data: &[u8],
    mut needle: &[u8],
    mut pr: LitScanProbe,
) -> usize {
    let mut n: usize = (data).len();
    let mut m: usize = (needle).len();
    if ((m == 0usize) || (n < m)) {
        return 0usize;
    };
    let mut ok_pr: bool = (((((((((m >= 2usize) && pr.has_pair) && (pr.k1 < m))
        && (pr.k2 < m))
        && (pr.k1 != pr.k2))
        && (std_text_ascii_lower((needle)[pr.k1]) == pr.c1))
        && (fold_mask(pr.c1) == pr.m1))
        && (std_text_ascii_lower((needle)[pr.k2]) == pr.c2))
        && (fold_mask(pr.c2) == pr.m2));
    let mut k1: usize = if ok_pr { pr.k1 } else { 0usize };
    let mut k2: usize = if ok_pr {
        pr.k2
    } else if (m >= 2usize) {
        (m - 1usize)
    } else {
        0usize
    };
    let mut c1: u8 = if ok_pr {
        pr.c1
    } else {
        std_text_ascii_lower((needle)[k1])
    };
    let mut m1: u8 = if ok_pr { pr.m1 } else { fold_mask(c1) };
    let mut c2: u8 = if ok_pr {
        pr.c2
    } else {
        std_text_ascii_lower((needle)[k2])
    };
    let mut m2: u8 = if ok_pr { pr.m2 } else { fold_mask(c2) };
    let mut starts: usize = ((n - m) + 1usize);
    let mut pre_cnt: usize = 0usize;
    let mut off: usize = 0usize;
    if (starts >= 256usize) {
        let mut pick2: bool = ((m >= 2usize) && (freq_fold(c2) < freq_fold(c1)));
        let mut rk: usize = if pick2 { k2 } else { k1 };
        let mut rc: u8 = if pick2 { c2 } else { c1 };
        let mut rm: u8 = if pick2 { m2 } else { m1 };
        if (freq_fold(rc) <= 100usize) {
            let (pc, done_at) = count_lit_fold_rare_prefix(data, needle, rk, rc, rm);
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
    let mut rest: usize = if (m >= 4usize) && (m <= 8usize) {
        count_lit_fold_pair_u32(rem, needle, k1, k2, c1, m1, c2, m2)
    } else {
        count_lit_fold_pair_gen(rem, needle, k1, k2, c1, m1, c2, m2)
    };
    (pre_cnt + rest)
}

// apps/bgrep/prefilter/fold.blood:226
pub fn find_fold_with_probe(
    mut data: &[u8],
    mut from: usize,
    mut to: usize,
    mut needle: &[u8],
    mut pr: LitScanProbe,
) -> usize {
    let mut m: usize = (needle).len();
    if ((((m == 0usize) || (from >= to)) || (to > (data).len())) || ((to - from) < m)) {
        return to;
    };
    if !(pr.has_pair) {
        let mut lim_s: &[u8] = (&(data)[0usize..to]);
        let mut p: usize = from;
        let mut c0: u8 = std_text_ascii_lower((needle)[0usize]);
        let mut m0: u8 = fold_mask(c0);
        while ((p + m) <= to) {
            let mut at: usize = next_fold_byte_hit256(lim_s, p, c0, m0);
            if ((at + m) > to) {
                return to;
            };
            if fold_holds(data, at, needle) {
                return at;
            };
            p = (at + 1usize);
        }
        return to;
    };
    let mut c1: u8 = pr.c1;
    let mut m1: u8 = pr.m1;
    let mut c2: u8 = pr.c2;
    let mut m2: u8 = pr.m2;
    let mut starts: usize = (((to - from) - m) + 1usize);
    let mut a: &[u8] = (&(data)[(from + pr.k1)..((from + pr.k1) + starts)]);
    let mut b: &[u8] = (&(data)[(from + pr.k2)..((from + pr.k2) + starts)]);
    if ((a).len() == starts) && ((b).len() == starts) {
        let mut at: usize = 0usize;
        if (starts >= 256usize) {
            let mut pick2: bool = (freq_fold(c2) < freq_fold(c1));
            let mut rc: u8 = if pick2 { c2 } else { c1 };
            let mut rm: u8 = if pick2 { m2 } else { m1 };
            if (freq_fold(rc) <= 100usize) {
                let mut fp: usize = 0usize;
                while (at < starts) {
                    let mut hit: usize = if pick2 {
                        next_fold_byte_hit256(b, at, rc, rm)
                    } else {
                        next_fold_byte_hit256(a, at, rc, rm)
                    };
                    if (hit >= starts) {
                        return to;
                    };
                    if fold_holds(data, (from + hit), needle) {
                        return (from + hit);
                    };
                    fp += 1usize;
                    at = (hit + 1usize);
                    if ((at >> 11usize) < fp) {
                        break;
                    };
                }
            };
        };
        while (at < starts) {
            let mut hit: usize = next_fold_pair_hit128(a, b, at, c1, m1, c2, m2);
            if (hit >= starts) {
                return to;
            };
            if fold_holds(data, (from + hit), needle) {
                return (from + hit);
            };
            at = (hit + 1usize);
        }
    };
    to
}

// apps/bgrep/prefilter/fold.blood:276
#[inline]
pub fn find_lit_probe(
    mut data: &[u8],
    mut from: usize,
    mut to: usize,
    mut needle: &[u8],
    mut fold: bool,
    mut pr: LitScanProbe,
) -> usize {
    if ((from >= to) || (to > data.len())) {
        if (to <= data.len()) { to } else { data.len() }
    } else if fold {
        find_fold_with_probe(data, from, to, needle, pr)
    } else if pr.has_pair {
        let mut lp: LitScanProbe = pr;
        find_exact_adaptive(data, from, to, needle, &mut (lp))
    } else if (needle.len() == 1) {
        std_bytes_find_byte(&(data), from, to, pr.c1)
    } else {
        from
    }
}

// apps/bgrep/prefilter/fold.blood:286
pub fn find_fold(mut data: &[u8], mut from: usize, mut to: usize, mut needle: &[u8]) -> usize {
    if (((needle.len() == 0) || (from >= to)) || ((to - from) < needle.len())) {
        return to;
    };
    find_fold_with_probe(data, from, to, needle, make_lit_probe(needle, true))
}

// apps/bgrep/prefilter/fold.blood:292
#[inline]
pub fn byte_ctx_ok(mut data: &[u8], mut p: usize, mut anchor: rx_ReqByte) -> bool {
    (((anchor.min_before == 0) || rx_ByteMask_allows(anchor.prev, (data)[(p - 1)]))
        && ((anchor.min_after == 0) || rx_ByteMask_allows(anchor.next, (data)[(p + 1)])))
}

// apps/bgrep/prefilter/fold.blood:298
#[inline]
pub fn pair_ctx_ok(
    mut data: &[u8],
    mut p: usize,
    mut first: rx_ReqByte,
    mut gap: usize,
    mut min_after2: usize,
    mut prev2: rx_ByteMask,
    mut next2: rx_ByteMask,
) -> bool {
    if (first.min_before > 0) && !(rx_ByteMask_allows(first.prev, (data)[(p - 1)])) {
        return false;
    };
    if (min_after2 > 0) && !(rx_ByteMask_allows(next2, (data)[((p + gap) + 1)])) {
        return false;
    };
    ((gap <= 1)
        || (rx_ByteMask_allows(first.next, (data)[(p + 1)])
            && rx_ByteMask_allows(prev2, (data)[((p + gap) - 1)])))
}

// apps/bgrep/prefilter/fold.blood:305
#[inline]
pub fn byte_mask64(mut data: &[u8], mut at: usize, mut c: u8, mut fold: bool) -> usize {
    if fold {
        mask64_fold(data, at, c, 32u8)
    } else {
        std_bytes_mask64(&(data), at, c)
    }
}

// apps/bgrep/prefilter/fold.blood:310
#[inline]
pub fn first_byte_mask(
    mut data: &[u8],
    mut base: usize,
    mut last_p: usize,
    mut mask: usize,
    mut anchor: rx_ReqByte,
) -> usize {
    let mut m: usize = mask;
    while (m != 0) {
        let mut p: usize = (base + ((m).trailing_zeros() as usize));
        if (p > last_p) {
            return data.len();
        };
        if byte_ctx_ok(data, p, anchor) {
            return p;
        };
        m = (m & (m - 1));
    }
    data.len()
}

// apps/bgrep/prefilter/fold.blood:324
#[inline]
pub fn scan_byte_hit(
    mut data: &[u8],
    mut from: usize,
    mut last_p: usize,
    mut anchor: rx_ReqByte,
    mut fold: bool,
) -> usize {
    let mut c: u8 = anchor.b;
    let mut fm: u8 = if fold { 32u8 } else { 0u8 };
    let mut at: usize = from;
    if (at <= last_p) && ((at + 64) <= data.len()) {
        let mut hit: usize =
            first_byte_mask(data, at, last_p, byte_mask64(data, at, c, fold), anchor);
        if (hit < data.len()) {
            return hit;
        };
        at = (at + 64);
    };
    while (at <= last_p) && ((at + 256) <= data.len()) {
        let mut any: bool = if fold {
            block_has_byte_fold(&(&(data)[at..(at + 256)]), c, 32u8)
        } else {
            block_has_byte(&(&(data)[at..(at + 256)]), c)
        };
        if any {
            let mut r: usize = at;
            while (r < (at + 256)) {
                let mut hit: usize =
                    first_byte_mask(data, r, last_p, byte_mask64(data, r, c, fold), anchor);
                if (hit < data.len()) {
                    return hit;
                };
                r = (r + 64);
            }
        };
        at = (at + 256);
    }
    while (at <= last_p) && ((at + 64) <= data.len()) {
        let mut hit: usize =
            first_byte_mask(data, at, last_p, byte_mask64(data, at, c, fold), anchor);
        if (hit < data.len()) {
            return hit;
        };
        at = (at + 64);
    }
    while (at <= last_p) {
        if (((data)[at] | fm) == c) && byte_ctx_ok(data, at, anchor) {
            return at;
        };
        at = (at + 1);
    }
    data.len()
}

// apps/bgrep/prefilter/fold.blood:358
pub fn next_byte_hit(
    mut data: &[u8],
    mut from: usize,
    mut last_p: usize,
    mut anchor: rx_ReqByte,
) -> usize {
    if anchor.fold {
        scan_byte_hit(data, from, last_p, anchor, true)
    } else {
        scan_byte_hit(data, from, last_p, anchor, false)
    }
}

// apps/bgrep/prefilter/fold.blood:364
#[inline]
pub fn pair_mask64(
    mut data: &[u8],
    mut at: usize,
    mut gap: usize,
    mut c1: u8,
    mut m1: u8,
    mut c2: u8,
    mut m2: u8,
    mut folded: bool,
) -> usize {
    let mut a: &[u8] = (&(data)[at..(at + 64usize)]);
    let mut b: &[u8] = (&(data)[(at + gap)..((at + gap) + 64usize)]);
    let mut v1: Lane<32> = Lane::<32>::splat(c1);
    let mut v2: Lane<32> = Lane::<32>::splat(c2);
    if folded {
        let mut k1: Lane<32> = Lane::<32>::splat(m1);
        let mut k2: Lane<32> = Lane::<32>::splat(m2);
        let mut lo: u32 = (((Lane::<32>::load(a, 0usize) | k1).eqv(v1))
            & ((Lane::<32>::load(b, 0usize) | k2).eqv(v2)))
        .bitmask();
        let mut hi: u32 = (((Lane::<32>::load(a, 32usize) | k1).eqv(v1))
            & ((Lane::<32>::load(b, 32usize) | k2).eqv(v2)))
        .bitmask();
        ((lo as usize) | ((hi as usize) << 32usize))
    } else {
        let mut lo: u32 = (((Lane::<32>::load(a, 0usize)).eqv(v1))
            & ((Lane::<32>::load(b, 0usize)).eqv(v2)))
        .bitmask();
        let mut hi: u32 = (((Lane::<32>::load(a, 32usize)).eqv(v1))
            & ((Lane::<32>::load(b, 32usize)).eqv(v2)))
        .bitmask();
        ((lo as usize) | ((hi as usize) << 32usize))
    }
}

// apps/bgrep/prefilter/fold.blood:386
#[inline]
pub fn first_pair_mask(
    mut data: &[u8],
    mut base: usize,
    mut last_p: usize,
    mut mask: usize,
    mut first: rx_ReqByte,
    mut gap: usize,
    mut min_after2: usize,
    mut prev2: rx_ByteMask,
    mut next2: rx_ByteMask,
) -> usize {
    let mut m: usize = mask;
    while (m != 0) {
        let mut p: usize = (base + ((m).trailing_zeros() as usize));
        if (p > last_p) {
            return data.len();
        };
        if pair_ctx_ok(data, p, first, gap, min_after2, prev2, next2) {
            return p;
        };
        m = (m & (m - 1));
    }
    data.len()
}

// apps/bgrep/prefilter/fold.blood:399
#[inline]
pub fn scan_pair_hit(
    mut data: &[u8],
    mut from: usize,
    mut last_p: usize,
    mut first: rx_ReqByte,
    mut b2: u8,
    mut fold2: bool,
    mut gap: usize,
    mut min_after2: usize,
    mut prev2: rx_ByteMask,
    mut next2: rx_ByteMask,
    mut folded: bool,
) -> usize {
    let mut c1: u8 = first.b;
    let mut m1: u8 = if folded && first.fold { 32u8 } else { 0u8 };
    let mut m2: u8 = if folded && fold2 { 32u8 } else { 0u8 };
    let mut at: usize = from;
    if (at <= last_p) && (((at + 64) + gap) <= data.len()) {
        let mut m: usize = pair_mask64(data, at, gap, c1, m1, b2, m2, folded);
        let mut hit: usize =
            first_pair_mask(data, at, last_p, m, first, gap, min_after2, prev2, next2);
        if (hit < data.len()) {
            return hit;
        };
        at = (at + 64);
    };
    while (at <= last_p) && (((at + 256) + gap) <= data.len()) {
        let mut any: bool = if folded {
            lit_block_pair_fold(
                &(&(data)[at..(at + 256)]),
                &(&(data)[(at + gap)..((at + gap) + 256)]),
                c1,
                m1,
                b2,
                m2,
            )
        } else {
            lit_block_pair(
                &(&(data)[at..(at + 256)]),
                &(&(data)[(at + gap)..((at + gap) + 256)]),
                c1,
                b2,
            )
        };
        if any {
            let mut r: usize = at;
            while (r < (at + 256)) {
                let mut m: usize = pair_mask64(data, r, gap, c1, m1, b2, m2, folded);
                let mut hit: usize =
                    first_pair_mask(data, r, last_p, m, first, gap, min_after2, prev2, next2);
                if (hit < data.len()) {
                    return hit;
                };
                r = (r + 64);
            }
        };
        at = (at + 256);
    }
    while (at <= last_p) && (((at + 64) + gap) <= data.len()) {
        let mut m: usize = pair_mask64(data, at, gap, c1, m1, b2, m2, folded);
        let mut hit: usize =
            first_pair_mask(data, at, last_p, m, first, gap, min_after2, prev2, next2);
        if (hit < data.len()) {
            return hit;
        };
        at = (at + 64);
    }
    while (at <= last_p) {
        if (((data)[at] | m1) == c1)
            && (((data)[(at + gap)] | m2) == b2)
            && pair_ctx_ok(data, at, first, gap, min_after2, prev2, next2)
        {
            return at;
        };
        at = (at + 1);
    }
    data.len()
}

// apps/bgrep/prefilter/fold.blood:442
pub fn next_pair_hit(
    mut data: &[u8],
    mut from: usize,
    mut last_p: usize,
    mut first: rx_ReqByte,
    mut b2: u8,
    mut fold2: bool,
    mut gap: usize,
    mut min_after2: usize,
    mut prev2: rx_ByteMask,
    mut next2: rx_ByteMask,
) -> usize {
    if !(first.fold) && !(fold2) {
        scan_pair_hit(
            data, from, last_p, first, b2, false, gap, min_after2, prev2, next2, false,
        )
    } else {
        scan_pair_hit(
            data, from, last_p, first, b2, fold2, gap, min_after2, prev2, next2, true,
        )
    }
}
