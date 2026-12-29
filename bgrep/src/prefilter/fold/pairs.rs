// Ported from apps/bgrep/prefilter/fold/pairs.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/prefilter/fold/pairs.blood:5
#[inline(always)]
pub fn sk_twin_ends_at(mut data: &[u8], mut j: usize, mut lo_byte: u8) -> bool {
    let mut n: usize = (data).len();
    if (j >= n) {
        return false;
    };
    if (lo_byte == 107u8) {
        ((((j >= 2usize) && ((data)[j] == 0xAAu8)) && ((data)[(j - 1usize)] == 0x84u8))
            && ((data)[(j - 2usize)] == 0xE2u8))
    } else if (lo_byte == 115u8) {
        (((j >= 1usize) && ((data)[j] == 0xBFu8)) && ((data)[(j - 1usize)] == 0xC5u8))
    } else {
        false
    }
}

// apps/bgrep/prefilter/fold/pairs.blood:18
#[inline(always)]
pub fn sk_twin_starts_at(mut data: &[u8], mut j: usize, mut lo_byte: u8) -> bool {
    let mut n: usize = (data).len();
    if (lo_byte == 107u8) {
        (((((n > 2usize) && (j < (n - 2usize))) && ((data)[j] == 0xE2u8))
            && ((data)[(j + 1usize)] == 0x84u8))
            && ((data)[(j + 2usize)] == 0xAAu8))
    } else if (lo_byte == 115u8) {
        ((((n > 1usize) && (j < (n - 1usize))) && ((data)[j] == 0xC5u8))
            && ((data)[(j + 1usize)] == 0xBFu8))
    } else {
        false
    }
}

// apps/bgrep/prefilter/fold/pairs.blood:33
#[inline(always)]
pub fn dot_pair_ok_back(mut data: &[u8], mut p2: usize, mut dp: DotPair) -> bool {
    if (((dp.dots == 0usize) || (dp.dots > 8usize)) || (p2 >= (data).len())) {
        return false;
    };
    let mut gap: usize = (dp.dots + 1usize);
    if (p2 < gap) {
        return false;
    };
    let mut has_hi: bool = false;
    let mut k: usize = (p2 - dp.dots);
    while (k < p2) {
        let mut ch: u8 = (data)[k];
        if (ch == NL) {
            return false;
        };
        if (ch >= 128u8) {
            has_hi = true;
            break;
        };
        k += 1usize;
    }
    if !(has_hi) {
        let mut prev: u8 = (data)[(p2 - gap)];
        if ((prev | dp.m1) == dp.b1) {
            return true;
        };
        return ((dp.b1_sk && (prev >= 128u8)) && sk_twin_ends_at(data, (p2 - gap), dp.b1));
    };
    let mut cur: usize = p2;
    let mut rem: usize = dp.dots;
    while (rem > 0usize) {
        let mut dec: DecodedScalar = decode_utf8_before(data, cur);
        if ((dec.width == 0usize) || (dec.scalar == 10u32)) {
            return false;
        };
        cur -= dec.width;
        rem -= 1usize;
    }
    if (cur == 0usize) {
        return false;
    };
    let mut prev: u8 = (data)[(cur - 1usize)];
    if ((prev | dp.m1) == dp.b1) {
        return true;
    };
    ((dp.b1_sk && (prev >= 128u8)) && sk_twin_ends_at(data, (cur - 1usize), dp.b1))
}

// apps/bgrep/prefilter/fold/pairs.blood:66
#[inline(always)]
pub fn dot_pair_ok_fwd(mut data: &[u8], mut p1: usize, mut dp: DotPair) -> bool {
    if ((dp.dots == 0usize) || (dp.dots > 8usize)) {
        return false;
    };
    let mut gap: usize = (dp.dots + 1usize);
    let mut n: usize = (data).len();
    if ((gap >= n) || (p1 >= (n - gap))) {
        return false;
    };
    let mut has_hi: bool = false;
    let mut k: usize = (p1 + 1usize);
    let mut end: usize = (p1 + gap);
    while (k < end) {
        let mut ch: u8 = (data)[k];
        if (ch == NL) {
            return false;
        };
        if (ch >= 128u8) {
            has_hi = true;
            break;
        };
        k += 1usize;
    }
    if !(has_hi) {
        let mut nxt: u8 = (data)[(p1 + gap)];
        if ((nxt | dp.m2) == dp.b2) {
            return true;
        };
        return ((dp.b2_sk && (nxt >= 128u8)) && sk_twin_starts_at(data, (p1 + gap), dp.b2));
    };
    let mut cur: usize = (p1 + 1usize);
    let mut rem: usize = dp.dots;
    while (rem > 0usize) {
        if (cur >= n) {
            return false;
        };
        let mut dec: DecodedScalar = decode_utf8_at(data, cur);
        if ((dec.width == 0usize) || (dec.scalar == 10u32)) {
            return false;
        };
        cur += dec.width;
        rem -= 1usize;
    }
    if (cur >= n) {
        return false;
    };
    let mut nxt: u8 = (data)[cur];
    if ((nxt | dp.m2) == dp.b2) {
        return true;
    };
    ((dp.b2_sk && (nxt >= 128u8)) && sk_twin_starts_at(data, cur, dp.b2))
}

// apps/bgrep/prefilter/fold/pairs.blood:105
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct AnchorBlkSpec {
    pub bc: u8,
    pub bm: u8,
    pub p1: u8,
    pub p2: u8,
    pub is_range: bool,
}

// apps/bgrep/prefilter/fold/pairs.blood:115
#[inline(always)]
pub fn confirm_anchor_blk64(
    mut anc: &[u8],
    mut adj: &[u8],
    mut off: usize,
    mut e0: Lane<32>,
    mut e1: Lane<32>,
    mut spec: AnchorBlkSpec,
) -> bool {
    if spec.is_range {
        let mut vlo: Lane<32> = Lane::<32>::splat(spec.p1);
        let mut vspan: Lane<32> = Lane::<32>::splat(spec.p2);
        let mut vz: Lane<32> = Lane::<32>::splat(0u8);
        let mut r0: Lane<32> =
            (std_simd_u8x32_sat_sub((Lane::<32>::load(adj, off) - vlo), vspan).eqv(vz));
        let mut r1: Lane<32> =
            (std_simd_u8x32_sat_sub((Lane::<32>::load(adj, (off + 32usize)) - vlo), vspan).eqv(vz));
        return (((e0 & r0) | (e1 & r1)).bitmask() != 0u32);
    };
    let mut vc1: Lane<32> = Lane::<32>::splat(spec.p1);
    let mut vm1: Lane<32> = Lane::<32>::splat(spec.p2);
    let mut v80: Lane<32> = Lane::<32>::splat(128u8);
    let mut a0: Lane<32> = Lane::<32>::load(adj, off);
    let mut a1: Lane<32> = Lane::<32>::load(adj, (off + 32usize));
    let mut hi: Lane<32> =
        ((a0 | a1) | (Lane::<32>::load(anc, off) | Lane::<32>::load(anc, (off + 32usize))));
    let mut pa: Lane<32> = if (spec.p2 != 0u8) {
        ((((a0 | vm1).eqv(vc1)) & e0) | (((a1 | vm1).eqv(vc1)) & e1))
    } else {
        ((((a0).eqv(vc1)) & e0) | (((a1).eqv(vc1)) & e1))
    };
    ((pa | ((hi & v80).eqv(v80))).bitmask() != 0u32)
}

// apps/bgrep/prefilter/fold/pairs.blood:140
#[inline(always)]
pub fn next_blk_anchor(
    mut anc: &[u8],
    mut adj: &[u8],
    mut from: usize,
    mut spec: AnchorBlkSpec,
) -> usize {
    let mut n: usize = (anc).len();
    if ((((adj).len() != n) || (n < 64usize)) || (from > (n - 64usize))) {
        return from;
    };
    let mut folded: bool = (spec.bm != 0u8);
    let mut vbc: Lane<32> = Lane::<32>::splat(spec.bc);
    let mut vbm: Lane<32> = Lane::<32>::splat(spec.bm);
    let mut at: usize = from;
    if (n >= 128usize) {
        let mut limit128: usize = (n - 128usize);
        while (at <= limit128) {
            let mut e0: Lane<32> = if folded {
                (Lane::<32>::load(anc, at) | vbm).eqv(vbc)
            } else {
                (Lane::<32>::load(anc, at)).eqv(vbc)
            };
            let mut e1: Lane<32> = if folded {
                (Lane::<32>::load(anc, (at + 32usize)) | vbm).eqv(vbc)
            } else {
                (Lane::<32>::load(anc, (at + 32usize))).eqv(vbc)
            };
            let mut e2: Lane<32> = if folded {
                (Lane::<32>::load(anc, (at + 64usize)) | vbm).eqv(vbc)
            } else {
                (Lane::<32>::load(anc, (at + 64usize))).eqv(vbc)
            };
            let mut e3: Lane<32> = if folded {
                (Lane::<32>::load(anc, (at + 96usize)) | vbm).eqv(vbc)
            } else {
                (Lane::<32>::load(anc, (at + 96usize))).eqv(vbc)
            };
            let mut e_lo: Lane<32> = (e0 | e1);
            let mut e_hi: Lane<32> = (e2 | e3);
            if ((e_lo | e_hi).bitmask() != 0u32) {
                if ((e_lo).bitmask() != 0u32) && confirm_anchor_blk64(anc, adj, at, e0, e1, spec) {
                    return at;
                };
                if ((e_hi).bitmask() != 0u32)
                    && confirm_anchor_blk64(anc, adj, (at + 64usize), e2, e3, spec)
                {
                    return (at + 64usize);
                };
            };
            at += 128usize;
        }
    };
    if (at <= (n - 64usize)) {
        let mut e0: Lane<32> = if folded {
            (Lane::<32>::load(anc, at) | vbm).eqv(vbc)
        } else {
            (Lane::<32>::load(anc, at)).eqv(vbc)
        };
        let mut e1: Lane<32> = if folded {
            (Lane::<32>::load(anc, (at + 32usize)) | vbm).eqv(vbc)
        } else {
            (Lane::<32>::load(anc, (at + 32usize))).eqv(vbc)
        };
        if ((e0 | e1).bitmask() != 0u32) && confirm_anchor_blk64(anc, adj, at, e0, e1, spec) {
            return at;
        };
        at += 64usize;
    };
    at
}

// apps/bgrep/prefilter/fold/pairs.blood:173
pub fn next_dot_blk_exact_b2(
    mut a: &[u8],
    mut b: &[u8],
    mut from: usize,
    mut c1: u8,
    mut c2: u8,
) -> usize {
    next_blk_anchor(
        b,
        a,
        from,
        AnchorBlkSpec {
            bc: c2,
            bm: 0u8,
            p1: c1,
            p2: 0u8,
            is_range: false,
        },
    )
}

// apps/bgrep/prefilter/fold/pairs.blood:178
pub fn next_dot_blk_fold_b2(
    mut a: &[u8],
    mut b: &[u8],
    mut from: usize,
    mut c1: u8,
    mut m1: u8,
    mut c2: u8,
    mut m2: u8,
) -> usize {
    next_blk_anchor(
        b,
        a,
        from,
        AnchorBlkSpec {
            bc: c2,
            bm: m2,
            p1: c1,
            p2: m1,
            is_range: false,
        },
    )
}

// apps/bgrep/prefilter/fold/pairs.blood:185
pub fn drain_dot_blk64(
    mut data: &[u8],
    mut a: &[u8],
    mut b: &[u8],
    mut at: usize,
    mut dp: DotPair,
    mut folded: bool,
) -> usize {
    let mut n: usize = (data).len();
    if ((dp.dots == 0usize) || (dp.dots > 8usize)) {
        return n;
    };
    let mut gap: usize = (dp.dots + 1usize);
    if ((((((a).len() != (b).len()) || (at > (a).len())) || (((a).len() - at) < 64usize))
        || (n < gap))
        || ((a).len() > (n - gap)))
    {
        return n;
    };
    let mut a0: Lane<32> = Lane::<32>::load(a, at);
    let mut a1: Lane<32> = Lane::<32>::load(a, (at + 32usize));
    let mut b0: Lane<32> = Lane::<32>::load(b, at);
    let mut b1: Lane<32> = Lane::<32>::load(b, (at + 32usize));
    let mut hi: Lane<32> = ((a0 | a1) | (b0 | b1));
    let mut v80: Lane<32> = Lane::<32>::splat(128u8);
    let mut vc1: Lane<32> = Lane::<32>::splat(dp.b1);
    let mut vc2: Lane<32> = Lane::<32>::splat(dp.b2);
    let mut vm1: Lane<32> = Lane::<32>::splat(dp.m1);
    let mut vm2: Lane<32> = Lane::<32>::splat(dp.m2);
    let mut anchor_second: bool = dp.anchor_second;
    if (((hi & v80).eqv(v80)).bitmask() == 0u32) {
        let mut p0: u32 = if folded {
            (((a0 | vm1).eqv(vc1)) & ((b0 | vm2).eqv(vc2))).bitmask()
        } else {
            (((a0).eqv(vc1)) & ((b0).eqv(vc2))).bitmask()
        };
        let mut p1: u32 = if folded {
            (((a1 | vm1).eqv(vc1)) & ((b1 | vm2).eqv(vc2))).bitmask()
        } else {
            (((a1).eqv(vc1)) & ((b1).eqv(vc2))).bitmask()
        };
        let mut pmask: usize = ((p0 as usize) | ((p1 as usize) << 32usize));
        while (pmask != 0usize) {
            let mut off: usize = (at + ((pmask).trailing_zeros() as usize));
            let mut k: usize = (off + 1usize);
            let mut end_k: usize = (off + gap);
            let mut ok_nl: bool = true;
            while (k < end_k) {
                if ((data)[k] == NL) {
                    ok_nl = false;
                    break;
                };
                k += 1usize;
            }
            if ok_nl {
                return if anchor_second { end_k } else { off };
            };
            pmask = (pmask & (pmask - 1usize));
        }
        return n;
    };
    let mut m0: u32 = if anchor_second {
        if folded {
            ((b0 | vm2).eqv(vc2)).bitmask()
        } else {
            ((b0).eqv(vc2)).bitmask()
        }
    } else if folded {
        ((a0 | vm1).eqv(vc1)).bitmask()
    } else {
        ((a0).eqv(vc1)).bitmask()
    };
    let mut m1: u32 = if anchor_second {
        if folded {
            ((b1 | vm2).eqv(vc2)).bitmask()
        } else {
            ((b1).eqv(vc2)).bitmask()
        }
    } else if folded {
        ((a1 | vm1).eqv(vc1)).bitmask()
    } else {
        ((a1).eqv(vc1)).bitmask()
    };
    let mut mask: usize = ((m0 as usize) | ((m1 as usize) << 32usize));
    while (mask != 0usize) {
        let mut off: usize = (at + ((mask).trailing_zeros() as usize));
        if anchor_second {
            let mut p2: usize = (off + gap);
            if dot_pair_ok_back(data, p2, dp) {
                return p2;
            };
        } else if dot_pair_ok_fwd(data, off, dp) {
            return off;
        };
        mask = (mask & (mask - 1usize));
    }
    n
}

// apps/bgrep/prefilter/fold/pairs.blood:248
pub fn scan_dot_pair_hit(mut data: &[u8], mut from: usize, mut dp: DotPair) -> usize {
    let mut n: usize = (data).len();
    if ((dp.dots == 0usize) || (dp.dots > 8usize)) {
        return n;
    };
    let mut gap: usize = (dp.dots + 1usize);
    if ((n <= gap) || (from >= (n - gap))) {
        return n;
    };
    let mut starts: usize = (n - gap);
    let mut a: &[u8] = (&(data)[0usize..starts]);
    let mut b: &[u8] = (&(data)[gap..n]);
    let mut folded: bool = ((dp.m1 != 0u8) || (dp.m2 != 0u8));
    let mut at: usize = from;
    if ((a).len() == starts) && ((b).len() == starts) && (starts >= 64usize) {
        let mut limit64: usize = (starts - 64usize);
        while (at <= limit64) {
            let mut blk: usize = if !(folded) {
                if dp.anchor_second {
                    next_dot_blk_exact_b2(a, b, at, dp.b1, dp.b2)
                } else {
                    next_dot_blk_exact_b2(b, a, at, dp.b2, dp.b1)
                }
            } else if dp.anchor_second {
                next_dot_blk_fold_b2(a, b, at, dp.b1, dp.m1, dp.b2, dp.m2)
            } else {
                next_dot_blk_fold_b2(b, a, at, dp.b2, dp.m2, dp.b1, dp.m1)
            };
            if (blk > limit64) {
                at = blk;
                break;
            };
            let mut hit: usize = drain_dot_blk64(data, a, b, blk, dp, folded);
            if (hit < n) {
                return hit;
            };
            at = (blk + 64usize);
        }
    };
    while (at < starts) {
        if dp.anchor_second {
            let mut p2: usize = (at + gap);
            if (((data)[p2] | dp.m2) == dp.b2) && dot_pair_ok_back(data, p2, dp) {
                return p2;
            };
        } else {
            if (((data)[at] | dp.m1) == dp.b1) && dot_pair_ok_fwd(data, at, dp) {
                return at;
            };
        };
        at += 1usize;
    }
    n
}

// apps/bgrep/prefilter/fold/pairs.blood:296
#[inline(always)]
pub fn cp_allows_byte(mut cp: ClassPair, mut ch: u8) -> bool {
    if cp.has_range {
        ((ch - cp.cls_lo) <= cp.cls_span)
    } else {
        ByteSet256_allows(cp.cls, ch)
    }
}

// apps/bgrep/prefilter/fold/pairs.blood:303
#[inline(always)]
pub fn class_pair_ok_back(
    mut data: &[u8],
    mut p2: usize,
    mut floor: usize,
    mut cp: ClassPair,
) -> bool {
    if (cp.cls.wide || (p2 >= (data).len())) {
        return false;
    };
    let mut min_r: usize = (cp.min_rep as usize);
    if (p2 <= min_r) {
        return false;
    };
    let mut steps: usize = 0usize;
    let mut j: usize = p2;
    while (j > 0usize) {
        j -= 1usize;
        let mut ch: u8 = (data)[j];
        if (steps >= min_r) {
            if ((ch | cp.m1) == cp.b1) {
                return true;
            };
            if cp.b1_sk && (ch >= 128u8) && sk_twin_ends_at(data, j, cp.b1) {
                return true;
            };
            if (j <= floor) {
                return false;
            };
        };
        if !(cp_allows_byte(cp, ch)) {
            return false;
        };
        steps += 1usize;
    }
    false
}

// apps/bgrep/prefilter/fold/pairs.blood:327
#[inline(always)]
pub fn class_pair_ok_fwd(mut data: &[u8], mut p1: usize, mut cp: ClassPair) -> (bool, usize) {
    let mut n: usize = (data).len();
    if cp.cls.wide {
        return (false, n);
    };
    let mut min_r: usize = (cp.min_rep as usize);
    if ((n <= min_r) || (p1 >= ((n - min_r) - 1usize))) {
        return (false, n);
    };
    let mut steps: usize = 0usize;
    let mut j: usize = (p1 + 1usize);
    while (j < n) {
        let mut ch: u8 = (data)[j];
        if (steps >= min_r) {
            if ((ch | cp.m2) == cp.b2) {
                return (true, p1);
            };
            if cp.b2_sk && (ch >= 128u8) && sk_twin_starts_at(data, j, cp.b2) {
                return (true, p1);
            };
        };
        if !(cp_allows_byte(cp, ch)) {
            return (false, j);
        };
        steps += 1usize;
        j += 1usize;
    }
    (false, n)
}

// apps/bgrep/prefilter/fold/pairs.blood:351
pub fn next_cp_blk_range(
    mut anc: &[u8],
    mut adj: &[u8],
    mut from: usize,
    mut bc: u8,
    mut bm: u8,
    mut cls_lo: u8,
    mut cls_span: u8,
) -> usize {
    next_blk_anchor(
        anc,
        adj,
        from,
        AnchorBlkSpec {
            bc: bc,
            bm: bm,
            p1: cls_lo,
            p2: cls_span,
            is_range: true,
        },
    )
}

// apps/bgrep/prefilter/fold/pairs.blood:355
pub fn drain_cp_blk64_range(
    mut data: &[u8],
    mut anc: &[u8],
    mut adj: &[u8],
    mut at: usize,
    mut anc_base: usize,
    mut state_in: usize,
    mut cp: ClassPair,
) -> (usize, usize) {
    let mut n: usize = (data).len();
    if ((((((anc).len() != (adj).len()) || (at > (anc).len())) || (((anc).len() - at) < 64usize))
        || (anc_base > n))
        || ((n - anc_base) < (at + 64usize)))
    {
        return (n, state_in);
    };
    let mut bc: u8 = if cp.anchor_second { cp.b2 } else { cp.b1 };
    let mut bm: u8 = if cp.anchor_second { cp.m2 } else { cp.m1 };
    let mut folded: bool = (bm != 0u8);
    let mut vbc: Lane<32> = Lane::<32>::splat(bc);
    let mut vbm: Lane<32> = Lane::<32>::splat(bm);
    let mut vlo: Lane<32> = Lane::<32>::splat(cp.cls_lo);
    let mut vspan: Lane<32> = Lane::<32>::splat(cp.cls_span);
    let mut vz: Lane<32> = Lane::<32>::splat(0u8);
    let mut e0: Lane<32> = if folded {
        (Lane::<32>::load(anc, at) | vbm).eqv(vbc)
    } else {
        (Lane::<32>::load(anc, at)).eqv(vbc)
    };
    let mut e1: Lane<32> = if folded {
        (Lane::<32>::load(anc, (at + 32usize)) | vbm).eqv(vbc)
    } else {
        (Lane::<32>::load(anc, (at + 32usize))).eqv(vbc)
    };
    let mut r0: Lane<32> =
        (std_simd_u8x32_sat_sub((Lane::<32>::load(adj, at) - vlo), vspan).eqv(vz));
    let mut r1: Lane<32> =
        (std_simd_u8x32_sat_sub((Lane::<32>::load(adj, (at + 32usize)) - vlo), vspan).eqv(vz));
    let mut mask: usize =
        (((e0 & r0).bitmask() as usize) | (((e1 & r1).bitmask() as usize) << 32usize));
    let mut min_r: usize = (cp.min_rep as usize);
    let mut blk_start: usize = (anc_base + at);
    let mut blk_end: usize = (blk_start + 64usize);
    let mut state: usize = state_in;
    while (mask != 0usize) {
        let mut pos: usize = (blk_start + ((mask).trailing_zeros() as usize));
        if cp.anchor_second {
            if class_pair_ok_back(data, pos, state, cp) {
                return (pos, state);
            };
            if (pos > min_r) {
                let mut nf: usize = (pos - min_r);
                if (nf > state) {
                    state = nf;
                };
            };
            mask = (mask & (mask - 1usize));
        } else {
            let (ok, fail_j) = class_pair_ok_fwd(data, pos, cp);
            if ok {
                return (pos, state);
            };
            if (fail_j >= blk_end) {
                return (n, fail_j);
            };
            if (fail_j > (pos + 1usize)) {
                let mut skip_bit: usize = (fail_j - blk_start);
                mask = (mask & (usize::MAX << skip_bit));
            } else {
                mask = (mask & (mask - 1usize));
            };
        };
    }
    (
        n,
        if cp.anchor_second {
            state
        } else {
            (at + 64usize)
        },
    )
}

// apps/bgrep/prefilter/fold/pairs.blood:404
pub fn scan_class_pair_hit(mut data: &[u8], mut from: usize, mut cp: ClassPair) -> usize {
    let mut n: usize = (data).len();
    if (cp.cls.wide || (cp.min_rep > 1u8)) {
        return n;
    };
    let mut min_r: usize = (cp.min_rep as usize);
    let mut need: usize = (min_r + 1usize);
    if ((n <= need) || (from >= (n - need))) {
        return n;
    };
    let mut bc: u8 = if cp.anchor_second { cp.b2 } else { cp.b1 };
    let mut bm: u8 = if cp.anchor_second { cp.m2 } else { cp.m1 };
    let mut folded: bool = (bm != 0u8);
    if cp.anchor_second {
        let mut floor: usize = 0usize;
        let mut at: usize = (from + min_r);
        let mut anc: &[u8] = (&(data)[1usize..n]);
        let mut adj: &[u8] = (&(data)[0usize..(n - 1usize)]);
        let mut span_n: usize = (n - 1usize);
        if cp.has_range
            && (min_r >= 1usize)
            && ((anc).len() == span_n)
            && ((adj).len() == span_n)
            && (span_n >= 64usize)
        {
            let mut limit64: usize = (span_n - 64usize);
            while (at <= limit64) {
                let mut blk: usize =
                    next_cp_blk_range(anc, adj, at, bc, bm, cp.cls_lo, cp.cls_span);
                if (blk > limit64) {
                    at = blk;
                    break;
                };
                let (hit, next_floor) =
                    drain_cp_blk64_range(data, anc, adj, blk, 1usize, floor, cp);
                if (hit < n) {
                    return hit;
                };
                floor = next_floor;
                at = (blk + 64usize);
            }
        };
        let mut p: usize = (at + 1usize);
        while (p < n) {
            let mut q: usize = if folded {
                std_bytes_find_byte2(&(data), p, n, bc, (bc ^ bm))
            } else {
                std_bytes_find_byte(&(data), p, n, bc)
            };
            if (q >= n) {
                return n;
            };
            if class_pair_ok_back(data, q, floor, cp) {
                return q;
            };
            if (q > min_r) {
                let mut nf: usize = (q - min_r);
                if (nf > floor) {
                    floor = nf;
                };
            };
            p = (q + 1usize);
        }
        return n;
    };
    let mut end_ex: usize = (n - need);
    let mut at: usize = from;
    let mut anc: &[u8] = (&(data)[0usize..end_ex]);
    let mut adj: &[u8] = (&(data)[1usize..(end_ex + 1usize)]);
    if cp.has_range
        && (min_r >= 1usize)
        && ((anc).len() == end_ex)
        && ((adj).len() == end_ex)
        && (end_ex >= 64usize)
    {
        let mut limit64: usize = (end_ex - 64usize);
        while (at <= limit64) {
            let mut blk: usize = next_cp_blk_range(anc, adj, at, bc, bm, cp.cls_lo, cp.cls_span);
            if (blk > limit64) {
                at = blk;
                break;
            };
            let (hit, next_at) = drain_cp_blk64_range(data, anc, adj, blk, 0usize, 0usize, cp);
            if (hit < n) {
                return hit;
            };
            at = if (next_at > (blk + 64usize)) {
                next_at
            } else {
                (blk + 64usize)
            };
        }
    };
    let mut p: usize = at;
    while (p < end_ex) {
        let mut q: usize = if folded {
            std_bytes_find_byte2(&(data), p, end_ex, bc, (bc ^ bm))
        } else {
            std_bytes_find_byte(&(data), p, end_ex, bc)
        };
        if (q >= end_ex) {
            return n;
        };
        let (ok, fail_j) = class_pair_ok_fwd(data, q, cp);
        if ok {
            return q;
        };
        p = if (fail_j > (q + 1usize)) {
            fail_j
        } else {
            (q + 1usize)
        };
    }
    n
}
