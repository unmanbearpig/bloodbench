// Ported from apps/bgrep/prefilter.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/prefilter.blood:9
#[inline]
pub fn unfold_byte(mut c: u8) -> u8 {
    std_text_ascii_upper(&(c))
}

// apps/bgrep/prefilter.blood:13
#[inline]
pub fn fold_mask(mut c: u8) -> u8 {
    if (c >= b'a') && (c <= b'z') {
        32u8
    } else {
        0u8
    }
}

// apps/bgrep/prefilter.blood:16
pub fn freq_fold(mut c: u8) -> usize {
    let mut lo: u8 = std_text_ascii_lower(c);
    let mut f: usize = ((rx_BYTE_FREQ)[(lo as usize)] as usize);
    if (lo >= 97u8) && (lo <= 122u8) {
        (f + ((rx_BYTE_FREQ)[((lo - 32u8) as usize)] as usize))
    } else {
        f
    }
}

// apps/bgrep/prefilter.blood:24
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct LitPair {
    pub first: usize,
    pub second: usize,
}

// apps/bgrep/prefilter.blood:28
pub fn lit_probe_fold(mut needle: &[u8]) -> Option<LitPair> {
    let mut probe: usize = 0;
    for i in 1..needle.len() {
        if (freq_fold((needle)[i]) < freq_fold((needle)[probe])) {
            probe = i;
        };
    }
    let mut pf: u8 = std_text_ascii_lower((needle)[probe]);
    let mut other: usize = needle.len();
    let mut best: usize = 0;
    for i in 0..needle.len() {
        if (std_text_ascii_lower((needle)[i]) == pf) {
            continue;
        };
        let mut gap: usize = if (i > probe) {
            (i - probe)
        } else {
            (probe - i)
        };
        let mut score: usize =
            ((freq_fold((needle)[i]) * 4usize) / (if (gap < 4usize) { gap } else { 4usize }));
        if ((other == needle.len()) || (score < best)) {
            other = i;
            best = score;
        };
    }
    if (other == needle.len()) {
        return None;
    };
    let (a, b) = if (probe < other) {
        (probe, other)
    } else {
        (other, probe)
    };
    Some(LitPair {
        first: a,
        second: b,
    })
}

// apps/bgrep/prefilter.blood:49
pub fn find_nul_range(mut data: &[u8], mut from: usize, mut to: usize) -> usize {
    if ((from >= to) || (to > data.len())) {
        return if (to <= data.len()) { to } else { data.len() };
    };
    let mut s: &[u8] = (&(data)[from..to]);
    let mut n: usize = s.len();
    let mut at: usize = 0;
    if (n >= 256) {
        let mut limit256: usize = (n - 256);
        while (at <= limit256) {
            let mut v0: Lane<32> = Lane::<32>::load(s, at);
            let mut v1: Lane<32> = Lane::<32>::load(s, (at + 32));
            let mut v2: Lane<32> = Lane::<32>::load(s, (at + 64));
            let mut v3: Lane<32> = Lane::<32>::load(s, (at + 96));
            let mut v4: Lane<32> = Lane::<32>::load(s, (at + 128));
            let mut v5: Lane<32> = Lane::<32>::load(s, (at + 160));
            let mut v6: Lane<32> = Lane::<32>::load(s, (at + 192));
            let mut v7: Lane<32> = Lane::<32>::load(s, (at + 224));
            let mut m01: Lane<32> = (v0).min(v1);
            let mut m23: Lane<32> = (v2).min(v3);
            let mut m45: Lane<32> = (v4).min(v5);
            let mut m67: Lane<32> = (v6).min(v7);
            if m01.min(m23).min(m45.min(m67)).eqv(Lane::splat(0)).bitmask() != 0 {
                let mut lo0: usize = ((((v0).eqv(Lane::splat(0u8))).bitmask() as usize)
                    | ((((v1).eqv(Lane::splat(0u8))).bitmask() as usize) << 32));
                if (lo0 != 0) {
                    return ((from + at) + ((lo0).trailing_zeros() as usize));
                };
                let mut lo1: usize = ((((v2).eqv(Lane::splat(0u8))).bitmask() as usize)
                    | ((((v3).eqv(Lane::splat(0u8))).bitmask() as usize) << 32));
                if (lo1 != 0) {
                    return (((from + at) + 64) + ((lo1).trailing_zeros() as usize));
                };
                let mut hi0: usize = ((((v4).eqv(Lane::splat(0u8))).bitmask() as usize)
                    | ((((v5).eqv(Lane::splat(0u8))).bitmask() as usize) << 32));
                if (hi0 != 0) {
                    return (((from + at) + 128) + ((hi0).trailing_zeros() as usize));
                };
                let mut hi1: usize = ((((v6).eqv(Lane::splat(0u8))).bitmask() as usize)
                    | ((((v7).eqv(Lane::splat(0u8))).bitmask() as usize) << 32));
                return (((from + at) + 192) + ((hi1).trailing_zeros() as usize));
            };
            at += 256;
        }
    };
    while ((n - at) >= 32) {
        let mut pm: u32 = ((Lane::<32>::load(s, at)).eqv(Lane::splat(0u8))).bitmask();
        if (pm != 0) {
            return ((from + at) + ((pm as usize).trailing_zeros() as usize));
        };
        at += 32;
    }
    while (at < n) {
        if ((s)[at] == 0u8) {
            return (from + at);
        };
        at += 1;
    }
    to
}

// apps/bgrep/prefilter.blood:95
pub fn lit_holds_long(mut hay: &[u8], mut at: usize, mut needle: &[u8]) -> bool {
    let mut m: usize = (needle).len();
    if (std_bytes_load_u64_le(hay, ((at + m) - 8)) != std_bytes_load_u64_le(needle, (m - 8))) {
        return false;
    };
    let mut j: usize = 0;
    while ((j + 8) <= m) {
        if (std_bytes_load_u64_le(hay, (at + j)) != std_bytes_load_u64_le(needle, j)) {
            return false;
        };
        j = (j + 8);
    }
    true
}

// apps/bgrep/prefilter.blood:108
#[inline(always)]
pub fn lit_holds(mut hay: &[u8], mut at: usize, mut needle: &[u8]) -> bool {
    let mut m: usize = needle.len();
    if (m == 0usize) {
        return true;
    };
    if (m == 1usize) {
        return ((hay)[at] == (needle)[0]);
    };
    if (m == 2usize) {
        return (((hay)[at] == (needle)[0]) && ((hay)[(at + 1)] == (needle)[1]));
    };
    if (m == 3usize) {
        return ((((hay)[at] == (needle)[0]) && ((hay)[(at + 1)] == (needle)[1]))
            && ((hay)[(at + 2)] == (needle)[2]));
    };
    if (m <= 8) {
        ((std_bytes_load_u32_le(hay, at) == std_bytes_load_u32_le(needle, 0))
            && (std_bytes_load_u32_le(hay, ((at + m) - 4))
                == std_bytes_load_u32_le(needle, (m - 4))))
    } else if (m <= 16) {
        ((std_bytes_load_u64_le(hay, at) == std_bytes_load_u64_le(needle, 0))
            && (std_bytes_load_u64_le(hay, ((at + m) - 8))
                == std_bytes_load_u64_le(needle, (m - 8))))
    } else {
        lit_holds_long(hay, at, needle)
    }
}

// apps/bgrep/prefilter.blood:126
#[inline]
pub fn fold_holds(mut hay: &[u8], mut at: usize, mut needle: &[u8]) -> bool {
    for i in 0..needle.len() {
        if (std_text_ascii_lower((hay)[(at + i)]) != std_text_ascii_lower((needle)[i])) {
            return false;
        };
    }
    true
}

// apps/bgrep/prefilter.blood:135
#[inline]
pub fn find_lit(
    mut data: &[u8],
    mut from: usize,
    mut to: usize,
    mut needle: &[u8],
    mut fold: bool,
) -> usize {
    if (from >= to) {
        to
    } else if fold {
        find_fold(data, from, to, needle)
    } else {
        std_bytes_find(data, from, to, needle)
    }
}

// apps/bgrep/prefilter.blood:140
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct BlockMatch {
    pub c1: u8,
    pub m1: u8,
    pub c2: u8,
    pub m2: u8,
    pub pair: bool,
    pub fold: bool,
}

// apps/bgrep/prefilter.blood:151
#[inline(always)]
pub fn block_has_match(mut a: &[u8], mut b: &[u8], mut spec: BlockMatch) -> bool {
    let mut n: usize = if spec.pair && ((b).len() < (a).len()) {
        (b).len()
    } else {
        (a).len()
    };
    let mut sa: &[u8] = if spec.pair { (&(a)[0usize..n]) } else { a };
    let mut sb: &[u8] = if spec.pair { (&(b)[0usize..n]) } else { a };
    if ((sa).len() == n) && ((sb).len() == n) {
        let mut vc1: Lane<32> = Lane::<32>::splat(spec.c1);
        let mut vm1: Lane<32> = Lane::<32>::splat(spec.m1);
        let mut vc2: Lane<32> = Lane::<32>::splat(spec.c2);
        let mut vm2: Lane<32> = Lane::<32>::splat(spec.m2);
        let mut at: usize = 0usize;
        while ((n - at) >= 128usize) {
            let mut h0: Lane<32> = (if spec.fold {
                (Lane::<32>::load(sa, at) | vm1).eqv(vc1)
            } else {
                (Lane::<32>::load(sa, at)).eqv(vc1)
            });
            let mut m0: Lane<32> = if spec.pair {
                (h0 & (if spec.fold {
                    (Lane::<32>::load(sb, at) | vm2).eqv(vc2)
                } else {
                    (Lane::<32>::load(sb, at)).eqv(vc2)
                }))
            } else {
                h0
            };
            let mut h1: Lane<32> = (if spec.fold {
                (Lane::<32>::load(sa, (at + 32usize)) | vm1).eqv(vc1)
            } else {
                (Lane::<32>::load(sa, (at + 32usize))).eqv(vc1)
            });
            let mut m1: Lane<32> = if spec.pair {
                (h1 & (if spec.fold {
                    (Lane::<32>::load(sb, (at + 32usize)) | vm2).eqv(vc2)
                } else {
                    (Lane::<32>::load(sb, (at + 32usize))).eqv(vc2)
                }))
            } else {
                h1
            };
            let mut h2: Lane<32> = (if spec.fold {
                (Lane::<32>::load(sa, (at + 64usize)) | vm1).eqv(vc1)
            } else {
                (Lane::<32>::load(sa, (at + 64usize))).eqv(vc1)
            });
            let mut m2: Lane<32> = if spec.pair {
                (h2 & (if spec.fold {
                    (Lane::<32>::load(sb, (at + 64usize)) | vm2).eqv(vc2)
                } else {
                    (Lane::<32>::load(sb, (at + 64usize))).eqv(vc2)
                }))
            } else {
                h2
            };
            let mut h3: Lane<32> = (if spec.fold {
                (Lane::<32>::load(sa, (at + 96usize)) | vm1).eqv(vc1)
            } else {
                (Lane::<32>::load(sa, (at + 96usize))).eqv(vc1)
            });
            let mut m3: Lane<32> = if spec.pair {
                (h3 & (if spec.fold {
                    (Lane::<32>::load(sb, (at + 96usize)) | vm2).eqv(vc2)
                } else {
                    (Lane::<32>::load(sb, (at + 96usize))).eqv(vc2)
                }))
            } else {
                h3
            };
            if (((m0 | m1) | (m2 | m3)).bitmask() != 0u32) {
                return true;
            };
            at += 128usize;
        }
        while ((n - at) >= 32usize) {
            let mut h0: Lane<32> = if spec.fold {
                (Lane::<32>::load(sa, at) | vm1).eqv(vc1)
            } else {
                (Lane::<32>::load(sa, at)).eqv(vc1)
            };
            let mut m0: Lane<32> = if spec.pair {
                (h0 & (if spec.fold {
                    (Lane::<32>::load(sb, at) | vm2).eqv(vc2)
                } else {
                    (Lane::<32>::load(sb, at)).eqv(vc2)
                }))
            } else {
                h0
            };
            if ((m0).bitmask() != 0u32) {
                return true;
            };
            at += 32usize;
        }
        while (at < n) {
            let mut ok1: bool = if spec.fold {
                (((sa)[at] | spec.m1) == spec.c1)
            } else {
                ((sa)[at] == spec.c1)
            };
            let mut ok: bool = if spec.pair {
                (ok1 && (if spec.fold {
                    (((sb)[at] | spec.m2) == spec.c2)
                } else {
                    ((sb)[at] == spec.c2)
                }))
            } else {
                ok1
            };
            if ok {
                return true;
            };
            at += 1usize;
        }
    };
    false
}

// apps/bgrep/prefilter.blood:191
#[inline]
pub fn block_has_byte(mut a: &[u8], mut c: u8) -> bool {
    block_has_match(
        a,
        a,
        BlockMatch {
            c1: c,
            m1: 0u8,
            c2: 0u8,
            m2: 0u8,
            pair: false,
            fold: false,
        },
    )
}

// apps/bgrep/prefilter.blood:197
#[inline]
pub fn block_has_byte_fold(mut a: &[u8], mut c: u8, mut m: u8) -> bool {
    block_has_match(
        a,
        a,
        BlockMatch {
            c1: c,
            m1: m,
            c2: 0u8,
            m2: 0u8,
            pair: false,
            fold: true,
        },
    )
}

// apps/bgrep/prefilter.blood:203
#[inline]
pub fn lit_block_pair(mut a: &[u8], mut b: &[u8], mut c1: u8, mut c2: u8) -> bool {
    block_has_match(
        a,
        b,
        BlockMatch {
            c1: c1,
            m1: 0u8,
            c2: c2,
            m2: 0u8,
            pair: true,
            fold: false,
        },
    )
}

// apps/bgrep/prefilter.blood:209
#[inline]
pub fn lit_block_pair_fold(
    mut a: &[u8],
    mut b: &[u8],
    mut c1: u8,
    mut m1: u8,
    mut c2: u8,
    mut m2: u8,
) -> bool {
    block_has_match(
        a,
        b,
        BlockMatch {
            c1: c1,
            m1: m1,
            c2: c2,
            m2: m2,
            pair: true,
            fold: true,
        },
    )
}

// apps/bgrep/prefilter.blood:215
#[inline]
pub fn mask64_fold(mut d: &[u8], mut at: usize, mut c: u8, mut m: u8) -> usize {
    let mut m0: u32 = ((Lane::<32>::load(d, at) | m).eqv(Lane::splat(c))).bitmask();
    let mut m1: u32 = ((Lane::<32>::load(d, (at + 32)) | m).eqv(Lane::splat(c))).bitmask();
    ((m0 as usize) | ((m1 as usize) << 32))
}

// apps/bgrep/prefilter.blood:223
#[inline]
pub fn mask64_set(mut data: &[u8], mut at: usize, mut set: &[u8]) -> usize {
    let mut m: usize = 0;
    let mut k: usize = 0;
    while ((k + 3) <= set.len()) {
        m = (m | std_bytes_mask64_3(&(data), at, (set)[k], (set)[(k + 1)], (set)[(k + 2)]));
        k = (k + 3);
    }
    if ((k + 2) <= set.len()) {
        m = (m | std_bytes_mask64_2(&(data), at, (set)[k], (set)[(k + 1)]));
    } else if (k < set.len()) {
        m = (m | std_bytes_mask64(&(data), at, (set)[k]));
    };
    m
}

// apps/bgrep/prefilter.blood:237
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct SwarRange {
    pub below: usize,
    pub above: usize,
    pub fm: usize,
}

// apps/bgrep/prefilter.blood:241
#[inline]
pub fn swar_range(mut lo: u8, mut span: u8, mut fold_m: u8) -> SwarRange {
    let mut ones: usize = 0x0101_0101_0101_0101;
    SwarRange {
        below: (128usize - (lo as usize)).wrapping_mul(ones),
        above: (127usize - ((lo as usize) + (span as usize))).wrapping_mul(ones),
        fm: (fold_m as usize).wrapping_mul(ones),
    }
}

// apps/bgrep/prefilter.blood:252
#[inline]
pub fn swar_in_range(mut w: usize, mut r: SwarRange) -> usize {
    let mut low: usize = ((w | r.fm) & 0x7f7f_7f7f_7f7f_7f7f);
    ((((low).wrapping_add(r.below) & !((low).wrapping_add(r.above))) & !(w))
        & 0x8080_8080_8080_8080)
}

// apps/bgrep/prefilter.blood:258
pub fn block_range_one(mut a: &[u8], mut lo: u8, mut span: u8) -> bool {
    let mut any: u8 = 0;
    for i in 0..a.len() {
        any = (any
            | (if (((a)[i]).wrapping_sub(lo) <= span) {
                1u8
            } else {
                0u8
            }));
    }
    (any != 0)
}

// apps/bgrep/prefilter.blood:265
pub fn block_range_pair(
    mut a: &[u8],
    mut b: &[u8],
    mut lo0: u8,
    mut span0: u8,
    mut lo1: u8,
    mut span1: u8,
) -> bool {
    let mut any: u8 = 0;
    for i in 0..a.len() {
        any = (any
            | ((if (((a)[i]).wrapping_sub(lo0) <= span0) {
                1u8
            } else {
                0u8
            }) & (if (((b)[i]).wrapping_sub(lo1) <= span1) {
                1u8
            } else {
                0u8
            })));
    }
    (any != 0)
}

// apps/bgrep/prefilter.blood:274
pub fn block_range_pair_fold(
    mut a: &[u8],
    mut b: &[u8],
    mut lo0: u8,
    mut span0: u8,
    mut fm0: u8,
    mut lo1: u8,
    mut span1: u8,
    mut fm1: u8,
) -> bool {
    let mut any: u8 = 0;
    for i in 0..a.len() {
        any = (any
            | ((if (((a)[i] | fm0).wrapping_sub(lo0) <= span0) {
                1u8
            } else {
                0u8
            }) & (if (((b)[i] | fm1).wrapping_sub(lo1) <= span1) {
                1u8
            } else {
                0u8
            })));
    }
    (any != 0)
}

// apps/bgrep/prefilter.blood:283
#[inline]
pub fn lane_set5(mut v: u8, mut a0: u8, mut a1: u8, mut a2: u8, mut a3: u8, mut a4: u8) -> u8 {
    (((((if (v == a0) { 1u8 } else { 0u8 }) | (if (v == a1) { 1u8 } else { 0u8 }))
        | (if (v == a2) { 1u8 } else { 0u8 }))
        | (if (v == a3) { 1u8 } else { 0u8 }))
        | (if (v == a4) { 1u8 } else { 0u8 }))
}

// apps/bgrep/prefilter.blood:291
pub fn block_set5_range(
    mut a: &[u8],
    mut b: &[u8],
    mut sa: [u8; 5],
    mut lo: u8,
    mut span: u8,
) -> bool {
    let mut a0: u8 = (sa)[0];
    let mut a1: u8 = (sa)[1];
    let mut a2: u8 = (sa)[2];
    let mut a3: u8 = (sa)[3];
    let mut a4: u8 = (sa)[4];
    let mut any: u8 = 0;
    for i in 0..a.len() {
        any = (any
            | (lane_set5((a)[i], a0, a1, a2, a3, a4)
                & (if (((b)[i]).wrapping_sub(lo) <= span) {
                    1u8
                } else {
                    0u8
                })));
    }
    (any != 0)
}

// apps/bgrep/prefilter.blood:302
pub fn block_set5_range2(
    mut a: &[u8],
    mut b: &[u8],
    mut c: &[u8],
    mut sa: [u8; 5],
    mut lo1: u8,
    mut sp1: u8,
    mut lo2: u8,
    mut sp2: u8,
) -> bool {
    let mut a0: u8 = (sa)[0];
    let mut a1: u8 = (sa)[1];
    let mut a2: u8 = (sa)[2];
    let mut a3: u8 = (sa)[3];
    let mut a4: u8 = (sa)[4];
    let mut any: u8 = 0;
    for i in 0..a.len() {
        any = (any
            | ((lane_set5((a)[i], a0, a1, a2, a3, a4)
                & (if (((b)[i]).wrapping_sub(lo1) <= sp1) {
                    1u8
                } else {
                    0u8
                }))
                & (if (((c)[i]).wrapping_sub(lo2) <= sp2) {
                    1u8
                } else {
                    0u8
                })));
    }
    (any != 0)
}

// apps/bgrep/prefilter.blood:316
#[inline]
pub fn block_set_range_ex(
    mut a: &[u8],
    mut b: &[u8],
    mut sa: [u8; 8],
    mut lo: u8,
    mut span: u8,
    mut six: bool,
) -> bool {
    let mut a0: u8 = (sa)[0];
    let mut a1: u8 = (sa)[1];
    let mut a2: u8 = (sa)[2];
    let mut a3: u8 = (sa)[3];
    let mut a4: u8 = (sa)[4];
    let mut a5: u8 = (sa)[5];
    let mut a6: u8 = (sa)[6];
    let mut a7: u8 = (sa)[7];
    let mut any: u8 = 0;
    for i in 0..a.len() {
        let mut v: u8 = (a)[i];
        let mut m6: u8 = (lane_set5(v, a0, a1, a2, a3, a4) | (if (v == a5) { 1u8 } else { 0u8 }));
        let mut m: u8 = if six {
            m6
        } else {
            ((m6 | (if (v == a6) { 1u8 } else { 0u8 })) | (if (v == a7) { 1u8 } else { 0u8 }))
        };
        any = (any
            | (m & (if (((b)[i]).wrapping_sub(lo) <= span) {
                1u8
            } else {
                0u8
            })));
    }
    (any != 0)
}

// apps/bgrep/prefilter.blood:330
#[inline]
pub fn lane_pair4(
    mut x: u8,
    mut y: u8,
    mut a0: u8,
    mut b0: u8,
    mut a1: u8,
    mut b1: u8,
    mut a2: u8,
    mut b2: u8,
    mut a3: u8,
    mut b3: u8,
) -> u8 {
    (((((if (x == a0) { 1u8 } else { 0u8 }) & (if (y == b0) { 1u8 } else { 0u8 }))
        | ((if (x == a1) { 1u8 } else { 0u8 }) & (if (y == b1) { 1u8 } else { 0u8 })))
        | ((if (x == a2) { 1u8 } else { 0u8 }) & (if (y == b2) { 1u8 } else { 0u8 })))
        | ((if (x == a3) { 1u8 } else { 0u8 }) & (if (y == b3) { 1u8 } else { 0u8 })))
}

// apps/bgrep/prefilter.blood:340
#[inline]
pub fn block_pair8(
    mut a: &[u8],
    mut b: &[u8],
    mut pa: [u8; 8],
    mut pb: [u8; 8],
    mut fm0: u8,
    mut fm1: u8,
    mut folded: bool,
) -> bool {
    let mut a0: u8 = (pa)[0];
    let mut a1: u8 = (pa)[1];
    let mut a2: u8 = (pa)[2];
    let mut a3: u8 = (pa)[3];
    let mut a4: u8 = (pa)[4];
    let mut a5: u8 = (pa)[5];
    let mut a6: u8 = (pa)[6];
    let mut a7: u8 = (pa)[7];
    let mut b0: u8 = (pb)[0];
    let mut b1: u8 = (pb)[1];
    let mut b2: u8 = (pb)[2];
    let mut b3: u8 = (pb)[3];
    let mut b4: u8 = (pb)[4];
    let mut b5: u8 = (pb)[5];
    let mut b6: u8 = (pb)[6];
    let mut b7: u8 = (pb)[7];
    let mut any: u8 = 0;
    for i in 0..a.len() {
        let mut x: u8 = if folded { ((a)[i] | fm0) } else { (a)[i] };
        let mut y: u8 = if folded { ((b)[i] | fm1) } else { (b)[i] };
        any = ((any | lane_pair4(x, y, a0, b0, a1, b1, a2, b2, a3, b3))
            | lane_pair4(x, y, a4, b4, a5, b5, a6, b6, a7, b7));
    }
    (any != 0)
}

// apps/bgrep/prefilter.blood:355
#[inline]
pub fn lane_trip4(
    mut x: u8,
    mut y: u8,
    mut z: u8,
    mut a0: u8,
    mut b0: u8,
    mut c0: u8,
    mut a1: u8,
    mut b1: u8,
    mut c1: u8,
    mut a2: u8,
    mut b2: u8,
    mut c2: u8,
    mut a3: u8,
    mut b3: u8,
    mut c3: u8,
) -> u8 {
    ((((((if (x == a0) { 1u8 } else { 0u8 }) & (if (y == b0) { 1u8 } else { 0u8 }))
        & (if (z == c0) { 1u8 } else { 0u8 }))
        | (((if (x == a1) { 1u8 } else { 0u8 }) & (if (y == b1) { 1u8 } else { 0u8 }))
            & (if (z == c1) { 1u8 } else { 0u8 })))
        | (((if (x == a2) { 1u8 } else { 0u8 }) & (if (y == b2) { 1u8 } else { 0u8 }))
            & (if (z == c2) { 1u8 } else { 0u8 })))
        | (((if (x == a3) { 1u8 } else { 0u8 }) & (if (y == b3) { 1u8 } else { 0u8 }))
            & (if (z == c3) { 1u8 } else { 0u8 })))
}

// apps/bgrep/prefilter.blood:362
pub fn block_trip8(
    mut a: &[u8],
    mut b: &[u8],
    mut c: &[u8],
    mut pa: [u8; 8],
    mut pb: [u8; 8],
    mut pc: [u8; 8],
    mut fm: u8,
) -> bool {
    let mut any: u8 = 0;
    for i in 0..a.len() {
        let mut x: u8 = ((a)[i] | fm);
        let mut y: u8 = ((b)[i] | fm);
        let mut z: u8 = ((c)[i] | fm);
        any = ((any
            | lane_trip4(
                x,
                y,
                z,
                (pa)[0],
                (pb)[0],
                (pc)[0],
                (pa)[1],
                (pb)[1],
                (pc)[1],
                (pa)[2],
                (pb)[2],
                (pc)[2],
                (pa)[3],
                (pb)[3],
                (pc)[3],
            ))
            | lane_trip4(
                x,
                y,
                z,
                (pa)[4],
                (pb)[4],
                (pc)[4],
                (pa)[5],
                (pb)[5],
                (pc)[5],
                (pa)[6],
                (pb)[6],
                (pc)[6],
                (pa)[7],
                (pb)[7],
                (pc)[7],
            ));
    }
    (any != 0)
}

// apps/bgrep/prefilter.blood:373
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct LitScanProbe {
    pub has_pair: bool,
    pub k1: usize,
    pub k2: usize,
    pub c1: u8,
    pub m1: u8,
    pub c2: u8,
    pub m2: u8,
}

// apps/bgrep/prefilter.blood:383
pub fn make_lit_probe(mut needle: &[u8], mut fold: bool) -> LitScanProbe {
    if (needle.len() == 0) {
        return LitScanProbe {
            has_pair: false,
            k1: 0,
            k2: 0,
            c1: 0u8,
            m1: 0u8,
            c2: 0u8,
            m2: 0u8,
        };
    };
    if fold {
        if (needle.len() >= 2) {
            if let Some(pr) = (lit_probe_fold(needle)) {
                let mut c1: u8 = std_text_ascii_lower((needle)[pr.first]);
                let mut c2: u8 = std_text_ascii_lower((needle)[pr.second]);
                return LitScanProbe {
                    has_pair: true,
                    k1: pr.first,
                    k2: pr.second,
                    c1: c1,
                    m1: fold_mask(c1),
                    c2: c2,
                    m2: fold_mask(c2),
                };
            };
        };
        let mut first: u8 = std_text_ascii_lower((needle)[0]);
        return LitScanProbe {
            has_pair: false,
            k1: 0,
            k2: 0,
            c1: first,
            m1: fold_mask(first),
            c2: unfold_byte(first),
            m2: 0u8,
        };
    };
    if (needle.len() >= 2) {
        let (k1, k2) = std_bytes_find_pair_offsets(needle);
        return LitScanProbe {
            has_pair: true,
            k1: k1,
            k2: k2,
            c1: (needle)[k1],
            m1: 0u8,
            c2: (needle)[k2],
            m2: 0u8,
        };
    };
    LitScanProbe {
        has_pair: false,
        k1: 0,
        k2: 0,
        c1: (needle)[0],
        m1: 0u8,
        c2: (needle)[0],
        m2: 0u8,
    }
}

// apps/bgrep/prefilter.blood:405
pub fn verify_exact_pair128(
    mut data: &[u8],
    mut base: usize,
    mut needle: &[u8],
    mut m0: u32,
    mut m1: u32,
    mut m2: u32,
    mut m3: u32,
) -> usize {
    let mut lo: usize = ((m0 as usize) | ((m1 as usize) << 32));
    while (lo != 0) {
        let mut cand: usize = (base + ((lo).trailing_zeros() as usize));
        if lit_holds(data, cand, needle) {
            return cand;
        };
        lo = (lo).clear_lowest();
    }
    let mut hi: usize = ((m2 as usize) | ((m3 as usize) << 32));
    while (hi != 0) {
        let mut cand: usize = ((base + 64) + ((hi).trailing_zeros() as usize));
        if lit_holds(data, cand, needle) {
            return cand;
        };
        hi = (hi).clear_lowest();
    }
    data.len()
}

// apps/bgrep/prefilter.blood:423
pub fn find_exact_pair(
    mut data: &[u8],
    mut from: usize,
    mut to: usize,
    mut needle: &[u8],
    mut pr: &mut LitScanProbe,
) -> usize {
    let mut m: usize = needle.len();
    if ((((m < 2) || (from >= to)) || (to > data.len())) || ((to - from) < m)) {
        return to;
    };
    let mut starts: usize = (((to - from) - m) + 1);
    let mut a: &[u8] = (&(data)[(from + (*pr).k1)..((from + (*pr).k1) + starts)]);
    let mut b: &[u8] = (&(data)[(from + (*pr).k2)..((from + (*pr).k2) + starts)]);
    let mut at: usize = 0;
    if (a.len() == starts) && (b.len() == starts) {
        let mut vc1: Lane<32> = Lane::<32>::splat((*pr).c1);
        let mut vc2: Lane<32> = Lane::<32>::splat((*pr).c2);
        if (starts >= 128) {
            let mut limit128: usize = (starts - 128);
            let mut fp: usize = 0usize;
            let mut reprobes: u8 = 0u8;
            while (at <= limit128) {
                let mut h0: Lane<32> =
                    (((Lane::<32>::load(a, at)).eqv(vc1)) & ((Lane::<32>::load(b, at)).eqv(vc2)));
                let mut h1: Lane<32> = (((Lane::<32>::load(a, (at + 32))).eqv(vc1))
                    & ((Lane::<32>::load(b, (at + 32))).eqv(vc2)));
                let mut h2: Lane<32> = (((Lane::<32>::load(a, (at + 64))).eqv(vc1))
                    & ((Lane::<32>::load(b, (at + 64))).eqv(vc2)));
                let mut h3: Lane<32> = (((Lane::<32>::load(a, (at + 96))).eqv(vc1))
                    & ((Lane::<32>::load(b, (at + 96))).eqv(vc2)));
                if (((h0 | h1) | (h2 | h3)).bitmask() != 0) {
                    let mut m0: u32 = (h0).bitmask();
                    let mut m1: u32 = (h1).bitmask();
                    let mut m2: u32 = (h2).bitmask();
                    let mut m3: u32 = (h3).bitmask();
                    let mut hit: usize =
                        verify_exact_pair128(data, (from + at), needle, m0, m1, m2, m3);
                    if (hit < data.len()) {
                        return hit;
                    };
                    fp += 1usize;
                    if (m >= 3usize)
                        && (((reprobes == 0u8) && (fp >= 16usize))
                            || ((reprobes == 1u8) && (fp >= 64usize)))
                    {
                        let mut lo: usize = ((m0 as usize) | ((m1 as usize) << 32usize));
                        let mut cand: usize = ((from + at)
                            + (if (lo != 0usize) {
                                ((lo).trailing_zeros() as usize)
                            } else {
                                (64usize
                                    + (((m2 as usize) | ((m3 as usize) << 32usize)).trailing_zeros()
                                        as usize))
                            }));
                        let mut mm: usize = m;
                        while (mm > 0usize) {
                            mm -= 1usize;
                            if (mm != (*pr).k1)
                                && (mm != (*pr).k2)
                                && ((data)[(cand + mm)] != (needle)[mm])
                            {
                                if (reprobes == 0u8) {
                                    (*pr).k2 = mm;
                                    (*pr).c2 = (needle)[mm];
                                    b = (&(data)[(from + mm)..((from + mm) + starts)]);
                                    vc2 = Lane::<32>::splat((*pr).c2);
                                } else {
                                    (*pr).k1 = mm;
                                    (*pr).c1 = (needle)[mm];
                                    a = (&(data)[(from + mm)..((from + mm) + starts)]);
                                    vc1 = Lane::<32>::splat((*pr).c1);
                                };
                                break;
                            };
                        }
                        reprobes += 1u8;
                    };
                };
                at += 128;
            }
        };
        while ((starts - at) >= 32) {
            let mut pm: usize = ((((Lane::<32>::load(a, at)).eqv(vc1))
                & ((Lane::<32>::load(b, at)).eqv(vc2)))
            .bitmask() as usize);
            while (pm != 0) {
                let mut cand: usize = ((from + at) + ((pm).trailing_zeros() as usize));
                if lit_holds(data, cand, needle) {
                    return cand;
                };
                pm = (pm & (pm - 1));
            }
            at = (at + 32);
        }
        while (at < starts) {
            if ((a)[at] == (*pr).c1)
                && ((b)[at] == (*pr).c2)
                && lit_holds(data, (from + at), needle)
            {
                return (from + at);
            };
            at = (at + 1);
        }
    };
    to
}

// apps/bgrep/prefilter.blood:483
pub fn next_byte_hit256(mut a: &[u8], mut from: usize, mut c: u8) -> usize {
    let mut n: usize = a.len();
    let mut at: usize = from;
    let mut vc: Lane<32> = Lane::<32>::splat(c);
    if (n >= 256) && (at <= (n - 256)) {
        let mut limit256: usize = (n - 256);
        while (at <= limit256) {
            let mut h0: Lane<32> = (Lane::<32>::load(a, at)).eqv(vc);
            let mut h1: Lane<32> = (Lane::<32>::load(a, (at + 32))).eqv(vc);
            let mut h2: Lane<32> = (Lane::<32>::load(a, (at + 64))).eqv(vc);
            let mut h3: Lane<32> = (Lane::<32>::load(a, (at + 96))).eqv(vc);
            let mut h4: Lane<32> = (Lane::<32>::load(a, (at + 128))).eqv(vc);
            let mut h5: Lane<32> = (Lane::<32>::load(a, (at + 160))).eqv(vc);
            let mut h6: Lane<32> = (Lane::<32>::load(a, (at + 192))).eqv(vc);
            let mut h7: Lane<32> = (Lane::<32>::load(a, (at + 224))).eqv(vc);
            let mut u0: Lane<32> = ((h0 | h1) | (h2 | h3));
            let mut u1: Lane<32> = ((h4 | h5) | (h6 | h7));
            if ((u0 | u1).bitmask() != 0) {
                let mut lo0: usize =
                    (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32));
                if (lo0 != 0) {
                    return (at + ((lo0).trailing_zeros() as usize));
                };
                let mut lo1: usize =
                    (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32));
                if (lo1 != 0) {
                    return ((at + 64) + ((lo1).trailing_zeros() as usize));
                };
                let mut hi0: usize =
                    (((h4).bitmask() as usize) | (((h5).bitmask() as usize) << 32));
                if (hi0 != 0) {
                    return ((at + 128) + ((hi0).trailing_zeros() as usize));
                };
                let mut hi1: usize =
                    (((h6).bitmask() as usize) | (((h7).bitmask() as usize) << 32));
                return ((at + 192) + ((hi1).trailing_zeros() as usize));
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

// apps/bgrep/prefilter.blood:530
#[inline]
pub fn next_pair_hit128(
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
    if (n >= 64) && (at <= (n - 64)) {
        let mut limit64: usize = (n - 64);
        while (at <= limit64) {
            let mut h0: Lane<32> =
                (((Lane::<32>::load(a, at)).eqv(vc1)) & ((Lane::<32>::load(b, at)).eqv(vc2)));
            let mut h1: Lane<32> = (((Lane::<32>::load(a, (at + 32))).eqv(vc1))
                & ((Lane::<32>::load(b, (at + 32))).eqv(vc2)));
            if ((h0 | h1).bitmask() != 0) {
                let mut lo: usize = (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32));
                return (at + ((lo).trailing_zeros() as usize));
            };
            at += 64;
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

// apps/bgrep/prefilter.blood:564
pub fn find_exact_adaptive(
    mut data: &[u8],
    mut from: usize,
    mut to: usize,
    mut needle: &[u8],
    mut pr: &mut LitScanProbe,
) -> usize {
    let mut m: usize = needle.len();
    if ((((m < 2) || (from >= to)) || (to > data.len())) || ((to - from) < m)) {
        return to;
    };
    let mut starts: usize = (((to - from) - m) + 1);
    if (starts >= 256) && (((rx_BYTE_FREQ)[((*pr).c1 as usize)] as usize) <= 64usize) {
        let mut a: &[u8] = (&(data)[(from + (*pr).k1)..((from + (*pr).k1) + starts)]);
        if (a.len() == starts) {
            let mut at: usize = 0;
            let mut false_pos: usize = 0;
            while (at < starts) {
                let mut hit: usize = next_byte_hit256(a, at, (*pr).c1);
                if (hit >= starts) {
                    return to;
                };
                if lit_holds(data, (from + hit), needle) {
                    return (from + hit);
                };
                false_pos += 1;
                at = (hit + 1);
                if (at < (false_pos * 2048)) {
                    return find_exact_pair(data, (from + at), to, needle, &mut (*pr));
                };
            }
            return to;
        };
    };
    find_exact_pair(data, from, to, needle, &mut (*pr))
}

// apps/bgrep/prefilter.blood:595
pub fn drive_exact_pair_plan<S: MatchSink>(
    mut data: &[u8],
    mut needle: &[u8],
    mut pr: LitScanProbe,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
    mut sink: &mut S,
) -> () {
    let mut m: usize = needle.len();
    if (data.len() < m) {
        return ();
    };
    let mut starts: usize = ((data.len() - m) + 1);
    let mut a: &[u8] = (&(data)[pr.k1..(pr.k1 + starts)]);
    let mut b: &[u8] = (&(data)[pr.k2..(pr.k2 + starts)]);
    let mut lp: LitScanProbe = pr;
    let mut at: usize = 0;
    if (a.len() == starts) && (b.len() == starts) {
        if (starts >= 256) {
            let mut c1_rare: bool = (((rx_BYTE_FREQ)[pr.c1 as usize] as usize) <= 64usize);
            if c1_rare {
                let mut false_pos: usize = 0;
                while (at < starts) {
                    let mut hit: usize = next_byte_hit256(a, at, pr.c1);
                    if (hit >= starts) {
                        return ();
                    };
                    if lit_holds(data, hit, needle) {
                        if flags.word && !(word_ok(data, hit, (hit + m))) {
                            false_pos += 1;
                            at = (hit + 1);
                            if (false_pos >= 1) && (at < (false_pos * 2048)) {
                                break;
                            };
                        } else {
                            at = MatchSink::on_span(
                                &mut (*sink),
                                data,
                                hit,
                                (hit + m),
                                flags.spans,
                                limit,
                            );
                        };
                    } else {
                        false_pos += 1;
                        at = (hit + 1);
                        if (false_pos >= 1) && (at < (false_pos * 2048)) {
                            break;
                        };
                    };
                }
            };
            if (at < starts)
                && (pr.c2 != pr.c1)
                && (((rx_BYTE_FREQ)[pr.c2 as usize] as usize) <= 64usize)
            {
                let mut fp2: usize = 0;
                let mut base2: usize = at;
                while (at < starts) {
                    let mut hit: usize = next_byte_hit256(b, at, pr.c2);
                    if (hit >= starts) {
                        return ();
                    };
                    if lit_holds(data, hit, needle) {
                        if flags.word && !(word_ok(data, hit, (hit + m))) {
                            fp2 += 1;
                            at = (hit + 1);
                            if (fp2 >= 1) && ((at - base2) < (fp2 * 2048)) {
                                break;
                            };
                        } else {
                            at = MatchSink::on_span(
                                &mut (*sink),
                                data,
                                hit,
                                (hit + m),
                                flags.spans,
                                limit,
                            );
                        };
                    } else {
                        fp2 += 1;
                        at = (hit + 1);
                        if (fp2 >= 1) && ((at - base2) < (fp2 * 2048)) {
                            break;
                        };
                    };
                }
            };
        };
        while (at < starts) {
            let mut hit: usize = next_pair_hit128(a, b, at, pr.c1, pr.c2);
            if (hit >= starts) {
                return ();
            };
            if lit_holds(data, hit, needle) {
                if flags.word && !(word_ok(data, hit, (hit + m))) {
                    at = (hit + 1);
                } else {
                    at = MatchSink::on_span(&mut (*sink), data, hit, (hit + m), flags.spans, limit);
                };
            } else {
                at = (hit + 1);
            };
        }
        return ();
    };
    while (at < starts) {
        let mut hit: usize = find_exact_pair(data, at, data.len(), needle, &mut (lp));
        if (hit >= data.len()) {
            break;
        };
        if flags.word && !(word_ok(data, hit, (hit + m))) {
            at = (hit + 1);
            continue;
        };
        at = MatchSink::on_span(&mut (*sink), data, hit, (hit + m), flags.spans, limit);
    }
}
