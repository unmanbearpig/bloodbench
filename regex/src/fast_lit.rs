// Ported from pkg/regex/fast_lit.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/fast_lit.blood:10
pub const FAST_SPARE_LIMIT: usize = 4_194_304usize;

// pkg/regex/fast_lit.blood:14
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FastLitPair {
    pub k1: usize,
    pub k2: usize,
    pub q0: usize,
    pub q1: usize,
    pub m: usize,
    pub k3: u8,
    pub tail: u8,
    pub c1: u8,
    pub c2: u8,
    pub c3: u8,
}

// pkg/regex/fast_lit.blood:39
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FastLitRepl {
    pub rq0: usize,
    pub rq1: usize,
    pub tail: usize,
    pub r01: u16,
    pub r2: u8,
}

// pkg/regex/fast_lit.blood:55
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FastIcasePair {
    pub k1: usize,
    pub k2: usize,
    pub q0: usize,
    pub q1: usize,
    pub fm0: usize,
    pub fm1: usize,
    pub m: usize,
    pub k3: u8,
    pub tail: u8,
    pub c1: u8,
    pub m1: u8,
    pub c2: u8,
    pub m2: u8,
    pub c3: u8,
    pub m3: u8,
}

// pkg/regex/fast_lit.blood:91
#[inline(always)]
pub fn fast_lit_pair_from(
    mut needle: &[u8],
    mut k1: usize,
    mut k2: usize,
    mut c1: u8,
    mut c2: u8,
) -> FastLitPair {
    let mut m: usize = needle.len();
    if (m == 0usize) {
        return FastLitPair {
            k1: 0usize,
            k2: 0usize,
            q0: 0usize,
            q1: 0usize,
            m: 0usize,
            k3: 0u8,
            tail: 0u8,
            c1: 0u8,
            c2: 0u8,
            c3: 0u8,
        };
    };
    if (m == 1usize) {
        return FastLitPair {
            m: 1usize,
            c1: c1,
            k1: 0usize,
            k2: 0usize,
            q0: 0usize,
            q1: 0usize,
            k3: 0u8,
            tail: 0u8,
            c2: 0u8,
            c3: 0u8,
        };
    };
    let mut valid3: bool = ((((m == 3usize) && (k1 < 3usize)) && (k2 < 3usize)) && (k1 != k2));
    let mut k3: u8 = if valid3 {
        (((3usize - k1) - k2) as u8)
    } else if (m == 3usize) {
        3u8
    } else {
        0u8
    };
    let mut c3: u8 = if valid3 { (needle)[(k3 as usize)] } else { 0u8 };
    let mut tail: usize = if (m >= 4usize) && (m <= 8usize) {
        (m - 4usize)
    } else if (m >= 9usize) && (m <= 16usize) {
        (m - 8usize)
    } else {
        0usize
    };
    let mut q0: usize = if (m >= 4usize) && (m <= 8usize) {
        (std_bytes_load_u32_le(needle, 0usize) as usize)
    } else if (m >= 9usize) && (m <= 16usize) {
        std_bytes_load_u64_le(needle, 0usize)
    } else {
        0usize
    };
    let mut q1: usize = if (m >= 4usize) && (m <= 8usize) {
        (std_bytes_load_u32_le(needle, tail) as usize)
    } else if (m >= 9usize) && (m <= 16usize) {
        std_bytes_load_u64_le(needle, tail)
    } else {
        0usize
    };
    FastLitPair {
        k1: k1,
        k2: k2,
        q0: q0,
        q1: q1,
        m: m,
        k3: k3,
        tail: (tail as u8),
        c1: c1,
        c2: c2,
        c3: c3,
    }
}

// pkg/regex/fast_lit.blood:107
#[inline]
pub fn fast_lit_pair_new(mut needle: &[u8]) -> FastLitPair {
    let mut m: usize = needle.len();
    if (m == 0usize) {
        return FastLitPair {
            k1: 0usize,
            k2: 0usize,
            q0: 0usize,
            q1: 0usize,
            m: 0usize,
            k3: 0u8,
            tail: 0u8,
            c1: 0u8,
            c2: 0u8,
            c3: 0u8,
        };
    };
    if (m == 1usize) {
        return FastLitPair {
            m: 1usize,
            c1: (needle)[0],
            k1: 0usize,
            k2: 0usize,
            q0: 0usize,
            q1: 0usize,
            k3: 0u8,
            tail: 0u8,
            c2: 0u8,
            c3: 0u8,
        };
    };
    let (k1, k2) = std_bytes_find_pair_offsets(needle);
    fast_lit_pair_from(needle, k1, k2, (needle)[k1], (needle)[k2])
}

// pkg/regex/fast_lit.blood:117
#[cold]
pub fn fast_lit_eq_slow(mut src: &[u8], mut cand: usize, mut needle: &[u8], mut m: usize) -> bool {
    (((cand <= src.len()) && ((src.len() - cand) >= m))
        && std_bytes_eq(&(&(src)[cand..(cand + m)]), needle))
}

// pkg/regex/fast_lit.blood:125
#[inline(always)]
pub fn fast_lit_verify(
    mut src: &[u8],
    mut cand: usize,
    mut needle: &[u8],
    mut lp: FastLitPair,
) -> bool {
    let mut m: usize = needle.len();
    if (m == 2usize) {
        true
    } else if (m == 3usize) {
        let mut k3: usize = (lp.k3 as usize);
        ((((k3 < 3usize) && (cand <= src.len())) && ((src.len() - cand) > k3))
            && ((src)[(cand + k3)] == lp.c3))
    } else if (m >= 4usize) && (m <= 8usize) {
        (((cand <= src.len()) && ((src.len() - cand) >= m))
            && ((((std_bytes_load_u32_le(src, cand) as usize) ^ lp.q0)
                | ((std_bytes_load_u32_le(src, (cand + (lp.tail as usize))) as usize) ^ lp.q1))
                == 0usize))
    } else if (m >= 9usize) && (m <= 16usize) {
        (((cand <= src.len()) && ((src.len() - cand) >= m))
            && (((std_bytes_load_u64_le(src, cand) ^ lp.q0)
                | (std_bytes_load_u64_le(src, (cand + (lp.tail as usize))) ^ lp.q1))
                == 0usize))
    } else {
        fast_lit_eq_slow(src, cand, needle, m)
    }
}

// pkg/regex/fast_lit.blood:142
#[cold]
pub fn fast_lit_store_slow(
    mut dst: &mut [u8],
    mut cand: usize,
    mut repl: &[u8],
    mut m: usize,
) -> () {
    let mut j: usize = 0usize;
    while ((j + 8usize) <= m) {
        std_bytes_store_u64_le_slice(&mut (dst), (cand + j), std_bytes_load_u64_le(repl, j));
        j = (j + 8usize);
    }
    while (j < m) {
        (dst)[(cand + j)] = (repl)[j];
        j = (j + 1usize);
    }
}

// pkg/regex/fast_lit.blood:158
#[inline(always)]
pub fn fast_lit_repl_from(mut repl: &[u8], mut m: usize) -> FastLitRepl {
    let mut r01: u16 = if (m >= 2usize) {
        std_bytes_load_u16_le(repl, 0usize)
    } else {
        0u16
    };
    let mut r2: u8 = if (m == 3usize) { (repl)[2usize] } else { 0u8 };
    let mut tail: usize = if (m >= 4usize) && (m <= 8usize) {
        (m - 4usize)
    } else if (m >= 9usize) && (m <= 16usize) {
        (m - 8usize)
    } else {
        0usize
    };
    let mut rq0: usize = if (m >= 4usize) && (m <= 8usize) {
        (std_bytes_load_u32_le(repl, 0usize) as usize)
    } else if (m >= 9usize) && (m <= 16usize) {
        std_bytes_load_u64_le(repl, 0usize)
    } else {
        0usize
    };
    let mut rq1: usize = if (m >= 4usize) && (m <= 8usize) {
        (std_bytes_load_u32_le(repl, tail) as usize)
    } else if (m >= 9usize) && (m <= 16usize) {
        std_bytes_load_u64_le(repl, tail)
    } else {
        0usize
    };
    FastLitRepl {
        rq0: rq0,
        rq1: rq1,
        tail: tail,
        r01: r01,
        r2: r2,
    }
}

// pkg/regex/fast_lit.blood:170
#[inline(always)]
pub fn fast_lit_store_repl(
    mut dst: &mut [u8],
    mut cand: usize,
    mut repl: &[u8],
    mut m: usize,
    mut lr: FastLitRepl,
) -> () {
    if (m == 2usize) {
        std_bytes_store_u16_le_slice(&mut (dst), cand, lr.r01);
    } else if (m == 3usize) {
        std_bytes_store_u16_le_slice(&mut (dst), cand, lr.r01);
        (dst)[(cand + 2usize)] = lr.r2;
    } else if (m >= 4usize) && (m <= 8usize) {
        std_bytes_store_u32_le_slice(&mut (dst), cand, (lr.rq0 as u32));
        std_bytes_store_u32_le_slice(&mut (dst), (cand + lr.tail), (lr.rq1 as u32));
    } else if (m >= 9usize) && (m <= 16usize) {
        std_bytes_store_u64_le_slice(&mut (dst), cand, lr.rq0);
        std_bytes_store_u64_le_slice(&mut (dst), (cand + lr.tail), lr.rq1);
    } else {
        fast_lit_store_slow(dst, cand, repl, m);
    };
}

// pkg/regex/fast_lit.blood:183
#[inline(always)]
pub fn fast_pair_mask128_m(
    mut a: &[u8],
    mut b: &[u8],
    mut at: usize,
    mut v1: Lane<32>,
    mut vm1: Lane<32>,
    mut v2: Lane<32>,
    mut vm2: Lane<32>,
) -> (bool, usize, usize) {
    let mut wa: &[u8] = (&(a)[at..(at + 128usize)]);
    let mut e0: Lane<32> = (Lane::<32>::load(wa, 0usize) | vm1).eqv(v1);
    let mut e1: Lane<32> = (Lane::<32>::load(wa, 32usize) | vm1).eqv(v1);
    let mut e2: Lane<32> = (Lane::<32>::load(wa, 64usize) | vm1).eqv(v1);
    let mut e3: Lane<32> = (Lane::<32>::load(wa, 96usize) | vm1).eqv(v1);
    if (((e0 | e1) | (e2 | e3)).bitmask() == 0u32) {
        return (false, 0usize, 0usize);
    };
    let mut wb: &[u8] = (&(b)[at..(at + 128usize)]);
    let mut h0: Lane<32> = (e0 & ((Lane::<32>::load(wb, 0usize) | vm2).eqv(v2)));
    let mut h1: Lane<32> = (e1 & ((Lane::<32>::load(wb, 32usize) | vm2).eqv(v2)));
    let mut h2: Lane<32> = (e2 & ((Lane::<32>::load(wb, 64usize) | vm2).eqv(v2)));
    let mut h3: Lane<32> = (e3 & ((Lane::<32>::load(wb, 96usize) | vm2).eqv(v2)));
    if (((h0 | h1) | (h2 | h3)).bitmask() == 0u32) {
        return (false, 0usize, 0usize);
    };
    (
        true,
        (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize)),
        (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32usize)),
    )
}

// pkg/regex/fast_lit.blood:201
#[inline(always)]
pub fn fast_pair_mask128(
    mut a: &[u8],
    mut b: &[u8],
    mut at: usize,
    mut v1: Lane<32>,
    mut v2: Lane<32>,
) -> (bool, usize, usize) {
    let mut z: Lane<32> = Lane::<32>::splat(0u8);
    fast_pair_mask128_m(a, b, at, v1, z, v2, z)
}

// pkg/regex/fast_lit.blood:210
pub fn fast_lit_find_from(
    mut src: &[u8],
    mut from: usize,
    mut starts: usize,
    mut needle: &[u8],
    mut lp: FastLitPair,
) -> usize {
    let mut m: usize = needle.len();
    if ((((from >= starts) || (m == 0usize)) || (starts > src.len()))
        || ((m - 1usize) > (src.len() - starts)))
    {
        return starts;
    };
    if (m == 1usize) {
        return std_bytes_find_byte(&(src), from, starts, lp.c1);
    };
    if (((lp.k1 >= m) || (lp.k2 >= m)) || (lp.k1 == lp.k2)) {
        return starts;
    };
    let mut a: &[u8] = (&(src)[lp.k1..(lp.k1 + starts)]);
    let mut b: &[u8] = (&(src)[lp.k2..(lp.k2 + starts)]);
    let mut c1: u8 = lp.c1;
    let mut c2: u8 = lp.c2;
    let mut v1: Lane<32> = Lane::<32>::splat(c1);
    let mut v2: Lane<32> = Lane::<32>::splat(c2);
    let mut at: usize = from;
    if (starts >= 128usize) {
        let mut lim128: usize = (starts - 128usize);
        let mut has256: bool = (starts >= 256usize);
        let mut lim256: usize = if has256 { (starts - 256usize) } else { 0usize };
        while (at <= lim128) {
            let mut wa: &[u8] = (&(a)[at..(at + 128usize)]);
            let mut e0: Lane<32> = (Lane::<32>::load(wa, 0usize)).eqv(v1);
            let mut e1: Lane<32> = (Lane::<32>::load(wa, 32usize)).eqv(v1);
            let mut e2: Lane<32> = (Lane::<32>::load(wa, 64usize)).eqv(v1);
            let mut e3: Lane<32> = (Lane::<32>::load(wa, 96usize)).eqv(v1);
            if (((e0 | e1) | (e2 | e3)).bitmask() == 0u32) {
                at = (at + 128usize);
                if has256 {
                    while (at <= lim256) {
                        let mut w2: &[u8] = (&(a)[at..(at + 256usize)]);
                        let mut lo128: Lane<32> = ((((Lane::<32>::load(w2, 0usize)).eqv(v1))
                            | ((Lane::<32>::load(w2, 32usize)).eqv(v1)))
                            | (((Lane::<32>::load(w2, 64usize)).eqv(v1))
                                | ((Lane::<32>::load(w2, 96usize)).eqv(v1))));
                        let mut hi128: Lane<32> = ((((Lane::<32>::load(w2, 128usize)).eqv(v1))
                            | ((Lane::<32>::load(w2, 160usize)).eqv(v1)))
                            | (((Lane::<32>::load(w2, 192usize)).eqv(v1))
                                | ((Lane::<32>::load(w2, 224usize)).eqv(v1))));
                        if ((lo128 | hi128).bitmask() != 0u32) {
                            if ((lo128).bitmask() == 0u32) {
                                at = (at + 128usize);
                            };
                            break;
                        };
                        at = (at + 256usize);
                    }
                };
                continue;
            };
            let mut wb: &[u8] = (&(b)[at..(at + 128usize)]);
            let mut h0: Lane<32> = (e0 & ((Lane::<32>::load(wb, 0usize)).eqv(v2)));
            let mut h1: Lane<32> = (e1 & ((Lane::<32>::load(wb, 32usize)).eqv(v2)));
            let mut h2: Lane<32> = (e2 & ((Lane::<32>::load(wb, 64usize)).eqv(v2)));
            let mut h3: Lane<32> = (e3 & ((Lane::<32>::load(wb, 96usize)).eqv(v2)));
            if (((h0 | h1) | (h2 | h3)).bitmask() != 0u32) {
                let mut lo: usize =
                    (((h0).bitmask() as usize) | (((h1).bitmask() as usize) << 32usize));
                while (lo != 0usize) {
                    let mut c: usize = (at + ((lo).trailing_zeros() as usize));
                    lo = (lo).clear_lowest();
                    if fast_lit_verify(src, c, needle, lp) {
                        return c;
                    };
                }
                let mut hi: usize =
                    (((h2).bitmask() as usize) | (((h3).bitmask() as usize) << 32usize));
                while (hi != 0usize) {
                    let mut c: usize = ((at + 64usize) + ((hi).trailing_zeros() as usize));
                    hi = (hi).clear_lowest();
                    if fast_lit_verify(src, c, needle, lp) {
                        return c;
                    };
                }
            };
            at = (at + 128usize);
        }
    };
    if (starts >= 32usize) {
        let mut lim32: usize = (starts - 32usize);
        while (at <= lim32) {
            let mut mask: usize = ((((Lane::<32>::load(a, at)).eqv(v1))
                & ((Lane::<32>::load(b, at)).eqv(v2)))
            .bitmask() as usize);
            while (mask != 0usize) {
                let mut c: usize = (at + ((mask).trailing_zeros() as usize));
                mask = (mask).clear_lowest();
                if fast_lit_verify(src, c, needle, lp) {
                    return c;
                };
            }
            at = (at + 32usize);
        }
    };
    while (at < starts) {
        if ((a)[at] == c1) && ((b)[at] == c2) && fast_lit_verify(src, at, needle, lp) {
            return at;
        };
        at = (at + 1usize);
    }
    starts
}

// pkg/regex/fast_lit.blood:278
#[inline]
pub fn fast_lit_spare_cap_lim(mut n: usize) -> usize {
    if (n < (FAST_SPARE_LIMIT / 8usize)) {
        let mut scaled: usize = ((n * 8usize) + 65536usize);
        if (scaled < FAST_SPARE_LIMIT) {
            scaled
        } else {
            FAST_SPARE_LIMIT
        }
    } else {
        FAST_SPARE_LIMIT
    }
}

// pkg/regex/fast_lit.blood:291
#[inline]
pub fn fast_lit_spare_max(
    mut n: usize,
    mut starts: usize,
    mut hit: usize,
    mut m: usize,
    mut repl_len: usize,
) -> Option<usize> {
    if (n == 0usize) {
        return Some(0usize);
    };
    if (repl_len <= m) {
        return if (n <= FAST_SPARE_LIMIT) {
            Some(n)
        } else {
            None
        };
    };
    let mut cap_lim: usize = fast_lit_spare_cap_lim(n);
    if ((((n >= cap_lim) || (m == 0usize)) || (hit >= starts)) || (starts > n)) {
        return None;
    };
    let mut max_hits: usize = ((((starts - 1usize) - hit) / m) + 1usize);
    let mut extra: usize = (repl_len - m);
    if (extra > ((cap_lim - n) / max_hits)) {
        None
    } else {
        Some((n + (max_hits * extra)))
    }
}

// pkg/regex/fast_lit.blood:307
pub fn fast_lit_replace_inplace(
    mut dst: &mut [u8],
    mut starts: usize,
    mut hit: usize,
    mut needle: &[u8],
    mut repl: &[u8],
    mut lp: FastLitPair,
) -> (usize, usize) {
    let mut m: usize = needle.len();
    let mut n: usize = dst.len();
    if ((((((((((m < 2usize) || (repl.len() != m)) || (starts == 0usize)) || (starts > n))
        || ((n - starts) < (m - 1usize)))
        || (hit >= starts))
        || (lp.k1 >= m))
        || (lp.k2 >= m))
        || (lp.k1 == lp.k2))
        || ((m == 3usize) && (lp.k3 >= 3u8)))
    {
        return (0usize, 0usize);
    };
    let mut lr: FastLitRepl = fast_lit_repl_from(repl, m);
    fast_lit_store_repl(dst, hit, repl, m, lr);
    let mut cnt: usize = 1usize;
    let mut pos: usize = (hit + m);
    if (pos >= starts) {
        return (cnt, pos);
    };
    let mut k1: usize = lp.k1;
    let mut k2: usize = lp.k2;
    let mut c1: u8 = lp.c1;
    let mut c2: u8 = lp.c2;
    let mut v1: Lane<32> = Lane::<32>::splat(c1);
    let mut v2: Lane<32> = Lane::<32>::splat(c2);
    let mut at: usize = pos;
    if (starts >= 128usize) {
        let mut lim128: usize = (starts - 128usize);
        while (at <= lim128) {
            let (any_hit, lo_i, hi_i) = fast_pair_mask128(
                &(&(dst)[k1..(k1 + starts)]),
                &(&(dst)[k2..(k2 + starts)]),
                at,
                v1,
                v2,
            );
            if any_hit {
                let mut lo: usize = lo_i;
                while (lo != 0usize) {
                    let mut c: usize = (at + ((lo).trailing_zeros() as usize));
                    lo = (lo).clear_lowest();
                    if (c >= pos) && fast_lit_verify(dst, c, needle, lp) {
                        fast_lit_store_repl(dst, c, repl, m, lr);
                        pos = (c + m);
                        cnt = (cnt + 1usize);
                    };
                }
                let mut hi: usize = hi_i;
                while (hi != 0usize) {
                    let mut c: usize = ((at + 64usize) + ((hi).trailing_zeros() as usize));
                    hi = (hi).clear_lowest();
                    if (c >= pos) && fast_lit_verify(dst, c, needle, lp) {
                        fast_lit_store_repl(dst, c, repl, m, lr);
                        pos = (c + m);
                        cnt = (cnt + 1usize);
                    };
                }
            };
            at = (at + 128usize);
            if (pos > at) {
                at = pos;
            };
        }
    };
    if (starts >= 32usize) {
        let mut lim32: usize = (starts - 32usize);
        while (at <= lim32) {
            let mut mask: usize = ((((Lane::<32>::load(dst, (at + k1))).eqv(v1))
                & ((Lane::<32>::load(dst, (at + k2))).eqv(v2)))
            .bitmask() as usize);
            while (mask != 0usize) {
                let mut cand: usize = (at + ((mask).trailing_zeros() as usize));
                mask = (mask).clear_lowest();
                if (cand >= pos) && (cand < starts) && fast_lit_verify(dst, cand, needle, lp) {
                    fast_lit_store_repl(dst, cand, repl, m, lr);
                    pos = (cand + m);
                    cnt = (cnt + 1usize);
                };
            }
            at = (at + 32usize);
            if (pos > at) {
                at = pos;
            };
        }
    };
    while (at < starts) {
        if (at >= pos)
            && ((dst)[(at + k1)] == c1)
            && ((dst)[(at + k2)] == c2)
            && fast_lit_verify(dst, at, needle, lp)
        {
            fast_lit_store_repl(dst, at, repl, m, lr);
            pos = (at + m);
            cnt = (cnt + 1usize);
            at = pos;
        } else {
            at = (at + 1usize);
        };
    }
    (cnt, pos)
}

// pkg/regex/fast_lit.blood:373
#[inline(always)]
pub fn fast_icase_mask(mut b: u8) -> u8 {
    if (((b >= b'A') && (b <= b'Z')) || ((b >= b'a') && (b <= b'z'))) {
        32u8
    } else {
        0u8
    }
}

// pkg/regex/fast_lit.blood:379
#[inline(always)]
pub fn fast_icase_word8(mut needle: &[u8], mut off: usize, mut len: usize) -> (usize, usize) {
    let mut w: usize = 0usize;
    let mut fm: usize = 0usize;
    let mut i: usize = 0usize;
    while (i < len) {
        let mut b: u8 = (needle)[(off + i)];
        let mut mk: u8 = fast_icase_mask(b);
        let mut sh: usize = (i * 8usize);
        w = (w | (((b | mk) as usize) << sh));
        fm = (fm | ((mk as usize) << sh));
        i = (i + 1usize);
    }
    (w, fm)
}

// pkg/regex/fast_lit.blood:398
#[inline(always)]
pub fn fast_icase_pair_from(
    mut needle: &[u8],
    mut k1: usize,
    mut k2: usize,
    mut c1: u8,
    mut m1: u8,
    mut c2: u8,
    mut m2: u8,
) -> FastIcasePair {
    let mut m: usize = needle.len();
    if (m == 0usize) {
        return FastIcasePair {
            k1: 0usize,
            k2: 0usize,
            q0: 0usize,
            q1: 0usize,
            fm0: 0usize,
            fm1: 0usize,
            m: 0usize,
            k3: 0u8,
            tail: 0u8,
            c1: 0u8,
            m1: 0u8,
            c2: 0u8,
            m2: 0u8,
            c3: 0u8,
            m3: 0u8,
        };
    };
    if (m == 1usize) {
        return FastIcasePair {
            m: 1usize,
            c1: c1,
            m1: m1,
            k1: 0usize,
            k2: 0usize,
            q0: 0usize,
            q1: 0usize,
            fm0: 0usize,
            fm1: 0usize,
            k3: 0u8,
            tail: 0u8,
            c2: 0u8,
            m2: 0u8,
            c3: 0u8,
            m3: 0u8,
        };
    };
    let mut valid3: bool = ((((m == 3usize) && (k1 < 3usize)) && (k2 < 3usize)) && (k1 != k2));
    let mut k3: u8 = if valid3 {
        (((3usize - k1) - k2) as u8)
    } else if (m == 3usize) {
        3u8
    } else {
        0u8
    };
    let mut m3: u8 = if valid3 {
        fast_icase_mask((needle)[(k3 as usize)])
    } else {
        0u8
    };
    let mut c3: u8 = if valid3 {
        ((needle)[(k3 as usize)] | m3)
    } else {
        0u8
    };
    let mut tail: usize = if (m >= 4usize) && (m <= 8usize) {
        (m - 4usize)
    } else if (m >= 9usize) && (m <= 16usize) {
        (m - 8usize)
    } else {
        0usize
    };
    let mut wl: usize = if (m <= 8usize) { 4usize } else { 8usize };
    let (q0, fm0) = if (m >= 4usize) && (m <= 16usize) {
        fast_icase_word8(needle, 0usize, wl)
    } else {
        (0usize, 0usize)
    };
    let (q1, fm1) = if (m >= 4usize) && (m <= 16usize) {
        fast_icase_word8(needle, tail, wl)
    } else {
        (0usize, 0usize)
    };
    FastIcasePair {
        k1: k1,
        k2: k2,
        q0: q0,
        q1: q1,
        fm0: fm0,
        fm1: fm1,
        m: m,
        k3: k3,
        tail: (tail as u8),
        c1: c1,
        m1: m1,
        c2: c2,
        m2: m2,
        c3: c3,
        m3: m3,
    }
}

// pkg/regex/fast_lit.blood:416
#[inline]
pub fn fast_icase_pair_new(mut needle: &[u8]) -> FastIcasePair {
    let mut m: usize = needle.len();
    if (m == 0usize) {
        return FastIcasePair {
            k1: 0usize,
            k2: 0usize,
            q0: 0usize,
            q1: 0usize,
            fm0: 0usize,
            fm1: 0usize,
            m: 0usize,
            k3: 0u8,
            tail: 0u8,
            c1: 0u8,
            m1: 0u8,
            c2: 0u8,
            m2: 0u8,
            c3: 0u8,
            m3: 0u8,
        };
    };
    if (m == 1usize) {
        let mut b: u8 = (needle)[0];
        let mut mk: u8 = fast_icase_mask(b);
        return FastIcasePair {
            m: 1usize,
            c1: (b | mk),
            m1: mk,
            k1: 0usize,
            k2: 0usize,
            q0: 0usize,
            q1: 0usize,
            fm0: 0usize,
            fm1: 0usize,
            k3: 0u8,
            tail: 0u8,
            c2: 0u8,
            m2: 0u8,
            c3: 0u8,
            m3: 0u8,
        };
    };
    let mut lo_buf: [u8; 64] = [0u8; 64];
    let (k1, k2) = if (m <= 64usize) {
        let mut i: usize = 0usize;
        while (i < m) {
            (lo_buf)[i] = std_text_ascii_lower((needle)[i]);
            i = (i + 1usize);
        }
        std_bytes_find_pair_offsets(&(&(lo_buf)[0..m]))
    } else {
        std_bytes_find_pair_offsets(needle)
    };
    let mut m1: u8 = fast_icase_mask((needle)[k1]);
    let mut m2: u8 = fast_icase_mask((needle)[k2]);
    fast_icase_pair_from(
        needle,
        k1,
        k2,
        ((needle)[k1] | m1),
        m1,
        ((needle)[k2] | m2),
        m2,
    )
}

// pkg/regex/fast_lit.blood:439
#[cold]
pub fn fast_icase_eq_slow(
    mut src: &[u8],
    mut cand: usize,
    mut needle: &[u8],
    mut m: usize,
) -> bool {
    if (((cand > src.len()) || (m > (src.len() - cand))) || (needle.len() < m)) {
        return false;
    };
    let mut sub: &[u8] = (&(src)[cand..(cand + m)]);
    let mut i: usize = 0usize;
    if (m >= 64usize) {
        let mut lim64: usize = (m - 64usize);
        while (i <= lim64) {
            let mut a0: Lane<32> = Lane::<32>::load(sub, i).lower();
            let mut b0: Lane<32> = Lane::<32>::load(needle, i).lower();
            let mut a1: Lane<32> = Lane::<32>::load(sub, (i + 32usize)).lower();
            let mut b1: Lane<32> = Lane::<32>::load(needle, (i + 32usize)).lower();
            if (((a0).nev(b0)) | ((a1).nev(b1))).any() {
                return false;
            };
            i = (i + 64usize);
        }
    };
    if ((m - i) >= 32usize) {
        let mut a: Lane<32> = Lane::<32>::load(sub, i).lower();
        let mut b: Lane<32> = Lane::<32>::load(needle, i).lower();
        if ((a).nev(b)).any() {
            return false;
        };
        i = (i + 32usize);
    };
    if ((m - i) >= 16usize) {
        let mut a: Lane<16> = Lane::<16>::load(sub, i).lower();
        let mut b: Lane<16> = Lane::<16>::load(needle, i).lower();
        if ((a).nev(b)).any() {
            return false;
        };
        i = (i + 16usize);
    };
    while (i < m) {
        if (std_text_ascii_lower((sub)[i]) != std_text_ascii_lower((needle)[i])) {
            return false;
        };
        i = (i + 1usize);
    }
    true
}

// pkg/regex/fast_lit.blood:477
#[inline(always)]
pub fn fast_icase_verify(
    mut src: &[u8],
    mut cand: usize,
    mut needle: &[u8],
    mut ip: FastIcasePair,
) -> bool {
    let mut m: usize = needle.len();
    if (m == 2usize) {
        true
    } else if (m == 3usize) {
        let mut k3: usize = (ip.k3 as usize);
        ((((k3 < 3usize) && (cand <= src.len())) && ((src.len() - cand) > k3))
            && (((src)[(cand + k3)] | ip.m3) == ip.c3))
    } else if (m >= 4usize) && (m <= 8usize) {
        (((cand <= src.len()) && ((src.len() - cand) >= m))
            && (((((std_bytes_load_u32_le(src, cand) as usize) | ip.fm0) ^ ip.q0)
                | (((std_bytes_load_u32_le(src, (cand + (ip.tail as usize))) as usize) | ip.fm1)
                    ^ ip.q1))
                == 0usize))
    } else if (m >= 9usize) && (m <= 16usize) {
        (((cand <= src.len()) && ((src.len() - cand) >= m))
            && ((((std_bytes_load_u64_le(src, cand) | ip.fm0) ^ ip.q0)
                | ((std_bytes_load_u64_le(src, (cand + (ip.tail as usize))) | ip.fm1) ^ ip.q1))
                == 0usize))
    } else {
        fast_icase_eq_slow(src, cand, needle, m)
    }
}

// pkg/regex/fast_lit.blood:495
pub fn fast_icase_find_from(
    mut src: &[u8],
    mut from: usize,
    mut starts: usize,
    mut needle: &[u8],
    mut ip: FastIcasePair,
) -> usize {
    let mut m: usize = needle.len();
    if ((((from >= starts) || (m == 0usize)) || (starts > src.len()))
        || ((m - 1usize) > (src.len() - starts)))
    {
        return starts;
    };
    if (m == 1usize) {
        return if (ip.m1 == 0u8) {
            std_bytes_find_byte(&(src), from, starts, ip.c1)
        } else {
            std_bytes_find_byte2(&(src), from, starts, ip.c1, (ip.c1 ^ ip.m1))
        };
    };
    if (((ip.k1 >= m) || (ip.k2 >= m)) || (ip.k1 == ip.k2)) {
        return starts;
    };
    let mut a: &[u8] = (&(src)[ip.k1..(ip.k1 + starts)]);
    let mut b: &[u8] = (&(src)[ip.k2..(ip.k2 + starts)]);
    let mut c1: u8 = ip.c1;
    let mut c2: u8 = ip.c2;
    let mut m1: u8 = ip.m1;
    let mut m2: u8 = ip.m2;
    let mut v1: Lane<32> = Lane::<32>::splat(c1);
    let mut v2: Lane<32> = Lane::<32>::splat(c2);
    let mut vm1: Lane<32> = Lane::<32>::splat(m1);
    let mut vm2: Lane<32> = Lane::<32>::splat(m2);
    let mut at: usize = from;
    if (starts >= 128usize) {
        let mut lim128: usize = (starts - 128usize);
        while (at <= lim128) {
            let (any_hit, lo_i, hi_i) = fast_pair_mask128_m(a, b, at, v1, vm1, v2, vm2);
            if any_hit {
                let mut lo: usize = lo_i;
                while (lo != 0usize) {
                    let mut c: usize = (at + ((lo).trailing_zeros() as usize));
                    lo = (lo).clear_lowest();
                    if fast_icase_verify(src, c, needle, ip) {
                        return c;
                    };
                }
                let mut hi: usize = hi_i;
                while (hi != 0usize) {
                    let mut c: usize = ((at + 64usize) + ((hi).trailing_zeros() as usize));
                    hi = (hi).clear_lowest();
                    if fast_icase_verify(src, c, needle, ip) {
                        return c;
                    };
                }
            };
            at = (at + 128usize);
        }
    };
    if (starts >= 32usize) {
        let mut lim32: usize = (starts - 32usize);
        while (at <= lim32) {
            let mut pm: usize = ((((Lane::<32>::load(a, at) | vm1).eqv(v1))
                & ((Lane::<32>::load(b, at) | vm2).eqv(v2)))
            .bitmask() as usize);
            while (pm != 0usize) {
                let mut c: usize = (at + ((pm).trailing_zeros() as usize));
                pm = (pm).clear_lowest();
                if fast_icase_verify(src, c, needle, ip) {
                    return c;
                };
            }
            at = (at + 32usize);
        }
    };
    while (at < starts) {
        if (((a)[at] | m1) == c1)
            && (((b)[at] | m2) == c2)
            && fast_icase_verify(src, at, needle, ip)
        {
            return at;
        };
        at = (at + 1usize);
    }
    starts
}
