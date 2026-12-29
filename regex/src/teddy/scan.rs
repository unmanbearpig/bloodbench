// Ported from pkg/regex/teddy/scan.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/teddy/scan.blood:6
#[inline(always)]
pub fn teddy_eq_at(
    mut data: &[u8],
    mut at: usize,
    mut blob: &[u8],
    mut off: usize,
    mut nlen: usize,
    mut fold: bool,
) -> bool {
    if !(fold) {
        if (nlen >= 8usize) {
            if (std_bytes_load_u64_le(data, at) != std_bytes_load_u64_le(blob, off)) {
                return false;
            };
            if (nlen <= 16usize) {
                return (std_bytes_load_u64_le(data, ((at + nlen) - 8usize))
                    == std_bytes_load_u64_le(blob, ((off + nlen) - 8usize)));
            };
            return std_bytes_eq(
                &(&(data)[(at + 8usize)..(at + nlen)]),
                &(&(blob)[(off + 8usize)..(off + nlen)]),
            );
        };
        if (nlen >= 4usize) {
            return ((std_bytes_load_u32_le(data, at) == std_bytes_load_u32_le(blob, off))
                && (std_bytes_load_u32_le(data, ((at + nlen) - 4usize))
                    == std_bytes_load_u32_le(blob, ((off + nlen) - 4usize))));
        };
        let mut k: usize = 1usize;
        while (k < nlen) {
            if ((data)[(at + k)] != (blob)[(off + k)]) {
                return false;
            };
            k = (k + 1usize);
        }
        true
    } else {
        if (nlen >= 8usize) {
            let mut d0: usize = std_bytes_load_u64_le(data, at);
            let mut b0: usize = std_bytes_load_u64_le(blob, off);
            if (((d0 ^ b0) & 0xdfdf_dfdf_dfdf_dfdfusize) != 0usize) {
                return false;
            };
            if (nlen <= 16usize) {
                let mut d1: usize = std_bytes_load_u64_le(data, ((at + nlen) - 8usize));
                let mut b1: usize = std_bytes_load_u64_le(blob, ((off + nlen) - 8usize));
                if (((d1 ^ b1) & 0xdfdf_dfdf_dfdf_dfdfusize) != 0usize) {
                    return false;
                };
                if (d0 == b0) && (d1 == b1) {
                    return true;
                };
            };
        } else if (nlen >= 4usize) {
            let mut d0: u32 = std_bytes_load_u32_le(data, at);
            let mut b0: u32 = std_bytes_load_u32_le(blob, off);
            let mut d1: u32 = std_bytes_load_u32_le(data, ((at + nlen) - 4usize));
            let mut b1: u32 = std_bytes_load_u32_le(blob, ((off + nlen) - 4usize));
            if ((((d0 ^ b0) | (d1 ^ b1)) & 0xdfdf_dfdfu32) != 0u32) {
                return false;
            };
            if (d0 == b0) && (d1 == b1) {
                return true;
            };
        };
        let mut k: usize = 1usize;
        while (k < nlen) {
            if (std_text_ascii_lower((data)[(at + k)]) != (blob)[(off + k)]) {
                return false;
            };
            k = (k + 1usize);
        }
        true
    }
}

// pkg/regex/teddy/scan.blood:56
pub fn teddy_verify_at(
    mut t: &Teddy,
    mut data: &[u8],
    mut at: usize,
    mut longest: bool,
) -> Option<MultiMatch> {
    let mut b0: usize = ((data)[at] as usize);
    let mut lo_i: usize = (((*t).first_off)[b0] as usize);
    let mut hi_i: usize = (((*t).first_off)[(b0 + 1)] as usize);
    if (lo_i >= hi_i) {
        return None;
    };
    let mut blob: &[u8] = (&((*t).blob)[0..((*t).blob).len()]);
    let mut offs: &[u32] = (&((*t).off)[0..((*t).off).len()]);
    let mut lens: &[u32] = (&((*t).len)[0..((*t).len).len()]);
    let mut idxs: &[u32] = (&((*t).first_idx)[0..((*t).first_idx).len()]);
    let mut rem: usize = (data.len() - at);
    if !(longest) {
        let mut j: usize = lo_i;
        while (j < hi_i) {
            let mut pat: usize = ((idxs)[j] as usize);
            let mut nlen: usize = ((lens)[pat] as usize);
            if (nlen <= rem) && teddy_eq_at(data, at, blob, ((offs)[pat] as usize), nlen, (*t).fold)
            {
                return Some(MultiMatch {
                    pattern: pat,
                    lo: at,
                    hi: (at + nlen),
                });
            };
            j = (j + 1);
        }
        None
    } else {
        let mut found: bool = false;
        let mut best_pat: usize = 0;
        let mut best_len: usize = 0;
        let mut j: usize = lo_i;
        while (j < hi_i) {
            let mut pat: usize = ((idxs)[j] as usize);
            let mut nlen: usize = ((lens)[pat] as usize);
            if (nlen <= rem)
                && (!(found) || (nlen > best_len))
                && teddy_eq_at(data, at, blob, ((offs)[pat] as usize), nlen, (*t).fold)
            {
                found = true;
                best_pat = pat;
                best_len = nlen;
            };
            j = (j + 1);
        }
        if found {
            Some(MultiMatch {
                pattern: best_pat,
                lo: at,
                hi: (at + best_len),
            })
        } else {
            None
        }
    }
}

// pkg/regex/teddy/scan.blood:101
#[inline]
pub fn teddy_drain_mask(
    mut t: &Teddy,
    mut data: &[u8],
    mut base: usize,
    mut mask_in: usize,
    mut longest: bool,
) -> Option<MultiMatch> {
    let mut mask: usize = mask_in;
    while (mask != 0) {
        let mut cand: usize = (base + ((mask).trailing_zeros() as usize));
        if (cand < data.len()) && (((*t).first_mask)[((data)[cand] as usize)] != 0u8) {
            if let Some(mm) = (teddy_verify_at(&(*t), data, cand, longest)) {
                return Some(mm);
            };
        };
        mask = (mask).clear_lowest();
    }
    None
}

// pkg/regex/teddy/scan.blood:113
pub fn teddy_scan_scalar(
    mut t: &Teddy,
    mut data: &[u8],
    mut from: usize,
    mut stop: usize,
    mut longest: bool,
) -> Option<MultiMatch> {
    let mut p: usize = from;
    while (p < stop) {
        if (((*t).first_mask)[((data)[p] as usize)] != 0u8) {
            if let Some(mm) = (teddy_verify_at(&(*t), data, p, longest)) {
                return Some(mm);
            };
        };
        p = (p + 1);
    }
    None
}

// pkg/regex/teddy/scan.blood:127
#[inline]
pub fn lo16(mut a: [u8; 32]) -> Lane<16> {
    Lane::<16>::load(&(a), 0)
}

// pkg/regex/teddy/scan.blood:132
pub fn slim_scan1(
    mut t: &Teddy,
    mut data: &[u8],
    mut from: usize,
    mut longest: bool,
) -> Option<MultiMatch> {
    let mut lo0: Lane<32> = Lane::<32>((*t).tbl.lo0a);
    let mut hi0: Lane<32> = Lane::<32>((*t).tbl.hi0a);
    let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
    let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
    let mut zero: Lane<32> = Lane::<32>::splat(0u8);
    let mut at: usize = from;
    while ((data.len() - at) >= 64) {
        let mut va: Lane<32> = Lane::<32>::load(data, at);
        let mut vb: Lane<32> = Lane::<32>::load(data, (at + 32));
        let mut ma: Lane<32> = ((lo0).swizzle((va & m0f)) & (hi0).swizzle((va >> sh4)));
        let mut mb: Lane<32> = ((lo0).swizzle((vb & m0f)) & (hi0).swizzle((vb >> sh4)));
        if (((ma | mb).nev(zero)).bitmask() != 0u32) {
            let mut mask64: usize = ((((ma).nev(zero)).bitmask() as usize)
                | ((((mb).nev(zero)).bitmask() as usize) << 32));
            if let Some(mm) = (teddy_drain_mask(&(*t), data, at, mask64, longest)) {
                return Some(mm);
            };
        };
        at = (at + 64);
    }
    if ((data.len() - at) >= 32) {
        let mut v: Lane<32> = Lane::<32>::load(data, at);
        let mut m: Lane<32> = ((lo0).swizzle((v & m0f)) & (hi0).swizzle((v >> sh4)));
        let mut pm: usize = (((m).nev(zero)).bitmask() as usize);
        if (pm != 0) {
            if let Some(mm) = (teddy_drain_mask(&(*t), data, at, pm, longest)) {
                return Some(mm);
            };
        };
        at = (at + 32);
    };
    if ((data.len() - at) >= 16) {
        let mut lo16_0: Lane<16> = lo16((*t).tbl.lo0a);
        let mut hi16_0: Lane<16> = lo16((*t).tbl.hi0a);
        let mut m0f16: Lane<16> = Lane::<16>::splat(15u8);
        let mut sh4_16: Lane<16> = Lane::<16>::splat(4u8);
        let mut z16: Lane<16> = Lane::<16>::splat(0u8);
        let mut v: Lane<16> = Lane::<16>::load(data, at);
        let mut m: Lane<16> = ((lo16_0).swizzle((v & m0f16)) & (hi16_0).swizzle((v >> sh4_16)));
        let mut pm: usize = (((m).nev(z16)).bitmask() as usize);
        if (pm != 0) {
            if let Some(mm) = (teddy_drain_mask(&(*t), data, at, pm, longest)) {
                return Some(mm);
            };
        };
        at = (at + 16);
    };
    teddy_scan_scalar(&(*t), data, at, data.len(), longest)
}

// pkg/regex/teddy/scan.blood:180
#[cold]
pub fn verify_slim_chunk64(
    mut t: &Teddy,
    mut data: &[u8],
    mut base: usize,
    mut ma_in: Lane<32>,
    mut mb_in: Lane<32>,
    mut longest: bool,
) -> Option<MultiMatch> {
    let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
    let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
    let mut zero: Lane<32> = Lane::<32>::splat(0u8);
    let mut ma: Lane<32> = ma_in;
    let mut mb: Lane<32> = mb_in;
    if (*t).tbl.has_c2 {
        let mut lo2: Lane<32> = Lane::<32>((*t).tbl.lo2a);
        let mut hi2: Lane<32> = Lane::<32>((*t).tbl.hi2a);
        let mut v2a: Lane<32> = Lane::<32>::load(data, (base + (*t).tbl.c2));
        let mut v2b: Lane<32> = Lane::<32>::load(data, ((base + (*t).tbl.c2) + 32));
        ma = ((ma & (lo2).swizzle((v2a & m0f))) & (hi2).swizzle((v2a >> sh4)));
        mb = ((mb & (lo2).swizzle((v2b & m0f))) & (hi2).swizzle((v2b >> sh4)));
    };
    let mut mask64: usize =
        ((((ma).nev(zero)).bitmask() as usize) | ((((mb).nev(zero)).bitmask() as usize) << 32));
    if (mask64 == 0) {
        return None;
    };
    teddy_drain_mask(&(*t), data, base, mask64, longest)
}

// pkg/regex/teddy/scan.blood:203
pub fn slim_scan2(
    mut t: &Teddy,
    mut data: &[u8],
    mut from: usize,
    mut longest: bool,
) -> Option<MultiMatch> {
    if ((data.len() < (*t).min_len) || (from > (data.len() - (*t).min_len))) {
        return None;
    };
    let mut starts: usize = (((data.len() - from) - (*t).min_len) + 1);
    let mut a: &[u8] = (&(data)[(from + (*t).tbl.c0)..((from + (*t).tbl.c0) + starts)]);
    let mut b: &[u8] = (&(data)[(from + (*t).tbl.c1)..((from + (*t).tbl.c1) + starts)]);
    let mut at: usize = 0;
    if (a.len() == starts) && (b.len() == starts) && (starts >= 32) {
        let mut lo0: Lane<32> = Lane::<32>((*t).tbl.lo0a);
        let mut hi0: Lane<32> = Lane::<32>((*t).tbl.hi0a);
        let mut lo1: Lane<32> = Lane::<32>((*t).tbl.lo1a);
        let mut hi1: Lane<32> = Lane::<32>((*t).tbl.hi1a);
        let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
        let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
        let mut zero: Lane<32> = Lane::<32>::splat(0u8);
        if (starts >= 64) {
            let mut limit64: usize = (starts - 64);
            while (at <= limit64) {
                let mut v0a: Lane<32> = Lane::<32>::load(a, at);
                let mut v1a: Lane<32> = Lane::<32>::load(b, at);
                let mut ma: Lane<32> = (((lo0).swizzle((v0a & m0f)) & (hi0).swizzle((v0a >> sh4)))
                    & ((lo1).swizzle((v1a & m0f)) & (hi1).swizzle((v1a >> sh4))));
                let mut v0b: Lane<32> = Lane::<32>::load(a, (at + 32));
                let mut v1b: Lane<32> = Lane::<32>::load(b, (at + 32));
                let mut mb: Lane<32> = (((lo0).swizzle((v0b & m0f)) & (hi0).swizzle((v0b >> sh4)))
                    & ((lo1).swizzle((v1b & m0f)) & (hi1).swizzle((v1b >> sh4))));
                if (((ma | mb).nev(zero)).bitmask() != 0u32) {
                    if (*t).tbl.has_c2 {
                        if let Some(mm) =
                            (verify_slim_chunk64(&(*t), data, (from + at), ma, mb, longest))
                        {
                            return Some(mm);
                        };
                    } else {
                        let mut pm: usize = ((((ma).nev(zero)).bitmask() as usize)
                            | ((((mb).nev(zero)).bitmask() as usize) << 32usize));
                        if let Some(mm) =
                            (teddy_drain_mask_cold(&(*t), data, (from + at), pm, longest))
                        {
                            return Some(mm);
                        };
                    };
                };
                at = (at + 64);
            }
        };
        if ((starts - at) >= 32) {
            let mut v0: Lane<32> = Lane::<32>::load(a, at);
            let mut v1: Lane<32> = Lane::<32>::load(b, at);
            let mut m: Lane<32> = (((lo0).swizzle((v0 & m0f)) & (hi0).swizzle((v0 >> sh4)))
                & ((lo1).swizzle((v1 & m0f)) & (hi1).swizzle((v1 >> sh4))));
            if (((m).nev(zero)).bitmask() != 0u32) {
                if (*t).tbl.has_c2 {
                    let mut lo2: Lane<32> = Lane::<32>((*t).tbl.lo2a);
                    let mut hi2: Lane<32> = Lane::<32>((*t).tbl.hi2a);
                    let mut v2: Lane<32> = Lane::<32>::load(data, ((from + at) + (*t).tbl.c2));
                    m = ((m & (lo2).swizzle((v2 & m0f))) & (hi2).swizzle((v2 >> sh4)));
                };
                let mut pm: usize = (((m).nev(zero)).bitmask() as usize);
                if (pm != 0) {
                    if let Some(mm) = (teddy_drain_mask(&(*t), data, (from + at), pm, longest)) {
                        return Some(mm);
                    };
                };
            };
            at = (at + 32);
        };
    };
    if (a.len() == starts) && (b.len() == starts) && ((starts - at) >= 16) {
        let mut lo0: Lane<16> = lo16((*t).tbl.lo0a);
        let mut hi0: Lane<16> = lo16((*t).tbl.hi0a);
        let mut lo1: Lane<16> = lo16((*t).tbl.lo1a);
        let mut hi1: Lane<16> = lo16((*t).tbl.hi1a);
        let mut m0f: Lane<16> = Lane::<16>::splat(15u8);
        let mut sh4: Lane<16> = Lane::<16>::splat(4u8);
        let mut z16: Lane<16> = Lane::<16>::splat(0u8);
        let mut v0: Lane<16> = Lane::<16>::load(a, at);
        let mut v1: Lane<16> = Lane::<16>::load(b, at);
        let mut m: Lane<16> = (((lo0).swizzle((v0 & m0f)) & (hi0).swizzle((v0 >> sh4)))
            & ((lo1).swizzle((v1 & m0f)) & (hi1).swizzle((v1 >> sh4))));
        if (((m).nev(z16)).bitmask() != 0u32) {
            if (*t).tbl.has_c2 {
                let mut lo2: Lane<16> = lo16((*t).tbl.lo2a);
                let mut hi2: Lane<16> = lo16((*t).tbl.hi2a);
                let mut v2: Lane<16> = Lane::<16>::load(data, ((from + at) + (*t).tbl.c2));
                m = ((m & (lo2).swizzle((v2 & m0f))) & (hi2).swizzle((v2 >> sh4)));
            };
            let mut pm: usize = (((m).nev(z16)).bitmask() as usize);
            if (pm != 0) {
                if let Some(mm) = (teddy_drain_mask(&(*t), data, (from + at), pm, longest)) {
                    return Some(mm);
                };
            };
        };
        at = (at + 16);
    };
    teddy_scan_scalar(&(*t), data, (from + at), (from + starts), longest)
}

// pkg/regex/teddy/scan.blood:293
pub fn fat_scan1(
    mut t: &Teddy,
    mut data: &[u8],
    mut from: usize,
    mut longest: bool,
) -> Option<MultiMatch> {
    let mut lo0a: Lane<32> = Lane::<32>((*t).tbl.lo0a);
    let mut hi0a: Lane<32> = Lane::<32>((*t).tbl.hi0a);
    let mut lo0b: Lane<32> = Lane::<32>((*t).tbl.lo0b);
    let mut hi0b: Lane<32> = Lane::<32>((*t).tbl.hi0b);
    let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
    let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
    let mut zero: Lane<32> = Lane::<32>::splat(0u8);
    let mut at: usize = from;
    while ((data.len() - at) >= 32) {
        let mut v0: Lane<32> = Lane::<32>::load(data, at);
        let mut l0: Lane<32> = (v0 & m0f);
        let mut h0: Lane<32> = (v0 >> sh4);
        let mut ma: Lane<32> = ((lo0a).swizzle(l0) & (hi0a).swizzle(h0));
        let mut mb: Lane<32> = ((lo0b).swizzle(l0) & (hi0b).swizzle(h0));
        let mut pm: usize = (((ma | mb).nev(zero)).bitmask() as usize);
        if (pm != 0) {
            if let Some(mm) = (teddy_drain_mask(&(*t), data, at, pm, longest)) {
                return Some(mm);
            };
        };
        at = (at + 32);
    }
    if ((data.len() - at) >= 16) {
        let mut lo0a16: Lane<16> = lo16((*t).tbl.lo0a);
        let mut hi0a16: Lane<16> = lo16((*t).tbl.hi0a);
        let mut lo0b16: Lane<16> = lo16((*t).tbl.lo0b);
        let mut hi0b16: Lane<16> = lo16((*t).tbl.hi0b);
        let mut m0f16: Lane<16> = Lane::<16>::splat(15u8);
        let mut sh4_16: Lane<16> = Lane::<16>::splat(4u8);
        let mut z16: Lane<16> = Lane::<16>::splat(0u8);
        let mut v0: Lane<16> = Lane::<16>::load(data, at);
        let mut l0: Lane<16> = (v0 & m0f16);
        let mut h0: Lane<16> = (v0 >> sh4_16);
        let mut ma: Lane<16> = ((lo0a16).swizzle(l0) & (hi0a16).swizzle(h0));
        let mut mb: Lane<16> = ((lo0b16).swizzle(l0) & (hi0b16).swizzle(h0));
        let mut pm: usize = (((ma | mb).nev(z16)).bitmask() as usize);
        if (pm != 0) {
            if let Some(mm) = (teddy_drain_mask(&(*t), data, at, pm, longest)) {
                return Some(mm);
            };
        };
        at = (at + 16);
    };
    teddy_scan_scalar(&(*t), data, at, data.len(), longest)
}

// pkg/regex/teddy/scan.blood:340
#[cold]
pub fn verify_fat_chunk32(
    mut t: &Teddy,
    mut data: &[u8],
    mut base: usize,
    mut ma_in: Lane<32>,
    mut mb_in: Lane<32>,
    mut longest: bool,
) -> Option<MultiMatch> {
    let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
    let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
    let mut zero: Lane<32> = Lane::<32>::splat(0u8);
    let mut ma: Lane<32> = ma_in;
    let mut mb: Lane<32> = mb_in;
    if (*t).tbl.has_c2 && !((*t).tbl.inline_c2) {
        let mut v2: Lane<32> = Lane::<32>::load(data, (base + (*t).tbl.c2));
        let mut l2: Lane<32> = (v2 & m0f);
        let mut h2: Lane<32> = (v2 >> sh4);
        ma = ((ma & (Lane::<32>((*t).tbl.lo2a)).swizzle(l2))
            & (Lane::<32>((*t).tbl.hi2a)).swizzle(h2));
        mb = ((mb & (Lane::<32>((*t).tbl.lo2b)).swizzle(l2))
            & (Lane::<32>((*t).tbl.hi2b)).swizzle(h2));
        if (((ma | mb).nev(zero)).bitmask() == 0u32) {
            return None;
        };
    };
    if (*t).tbl.has_c3 {
        let mut v3: Lane<32> = Lane::<32>::load(data, (base + (*t).tbl.c3));
        let mut l3: Lane<32> = (v3 & m0f);
        let mut h3: Lane<32> = (v3 >> sh4);
        ma = ((ma & (Lane::<32>((*t).tbl.lo3a)).swizzle(l3))
            & (Lane::<32>((*t).tbl.hi3a)).swizzle(h3));
        mb = ((mb & (Lane::<32>((*t).tbl.lo3b)).swizzle(l3))
            & (Lane::<32>((*t).tbl.hi3b)).swizzle(h3));
    };
    let mut pm: usize = (((ma | mb).nev(zero)).bitmask() as usize);
    if (pm == 0) {
        return None;
    };
    teddy_drain_mask(&(*t), data, base, pm, longest)
}

// pkg/regex/teddy/scan.blood:370
pub fn fat_scan2(
    mut t: &Teddy,
    mut data: &[u8],
    mut from: usize,
    mut longest: bool,
) -> Option<MultiMatch> {
    if ((data.len() < (*t).min_len) || (from > (data.len() - (*t).min_len))) {
        return None;
    };
    let mut starts: usize = (((data.len() - from) - (*t).min_len) + 1);
    let mut a: &[u8] = (&(data)[(from + (*t).tbl.c0)..((from + (*t).tbl.c0) + starts)]);
    let mut b: &[u8] = (&(data)[(from + (*t).tbl.c1)..((from + (*t).tbl.c1) + starts)]);
    let mut at: usize = 0;
    if (a.len() == starts) && (b.len() == starts) && (starts >= 32) {
        let mut lim32: usize = (starts - 32);
        let mut lo0a: Lane<32> = Lane::<32>((*t).tbl.lo0a);
        let mut hi0a: Lane<32> = Lane::<32>((*t).tbl.hi0a);
        let mut lo0b: Lane<32> = Lane::<32>((*t).tbl.lo0b);
        let mut hi0b: Lane<32> = Lane::<32>((*t).tbl.hi0b);
        let mut lo1a: Lane<32> = Lane::<32>((*t).tbl.lo1a);
        let mut hi1a: Lane<32> = Lane::<32>((*t).tbl.hi1a);
        let mut lo1b: Lane<32> = Lane::<32>((*t).tbl.lo1b);
        let mut hi1b: Lane<32> = Lane::<32>((*t).tbl.hi1b);
        let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
        let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
        let mut zero: Lane<32> = Lane::<32>::splat(0u8);
        if (*t).tbl.inline_c2 {
            let mut c: &[u8] = (&(data)[(from + (*t).tbl.c2)..((from + (*t).tbl.c2) + starts)]);
            let mut lo2a: Lane<32> = Lane::<32>((*t).tbl.lo2a);
            let mut hi2a: Lane<32> = Lane::<32>((*t).tbl.hi2a);
            let mut lo2b: Lane<32> = Lane::<32>((*t).tbl.lo2b);
            let mut hi2b: Lane<32> = Lane::<32>((*t).tbl.hi2b);
            if (c.len() == starts) {
                while (at <= lim32) {
                    let mut v0: Lane<32> = Lane::<32>::load(a, at);
                    let mut v1: Lane<32> = Lane::<32>::load(b, at);
                    let mut v2: Lane<32> = Lane::<32>::load(c, at);
                    let mut l0: Lane<32> = (v0 & m0f);
                    let mut h0: Lane<32> = (v0 >> sh4);
                    let mut l1: Lane<32> = (v1 & m0f);
                    let mut h1: Lane<32> = (v1 >> sh4);
                    let mut l2: Lane<32> = (v2 & m0f);
                    let mut h2: Lane<32> = (v2 >> sh4);
                    let mut ma: Lane<32> = ((((lo0a).swizzle(l0) & (hi0a).swizzle(h0))
                        & ((lo1a).swizzle(l1) & (hi1a).swizzle(h1)))
                        & ((lo2a).swizzle(l2) & (hi2a).swizzle(h2)));
                    let mut mb: Lane<32> = ((((lo0b).swizzle(l0) & (hi0b).swizzle(h0))
                        & ((lo1b).swizzle(l1) & (hi1b).swizzle(h1)))
                        & ((lo2b).swizzle(l2) & (hi2b).swizzle(h2)));
                    if (((ma | mb).nev(zero)).bitmask() != 0u32) {
                        if let Some(mm) =
                            (verify_fat_chunk32(&(*t), data, (from + at), ma, mb, longest))
                        {
                            return Some(mm);
                        };
                    };
                    at = (at + 32);
                }
            };
        } else {
            while (at <= lim32) {
                let mut v0: Lane<32> = Lane::<32>::load(a, at);
                let mut v1: Lane<32> = Lane::<32>::load(b, at);
                let mut l0: Lane<32> = (v0 & m0f);
                let mut h0: Lane<32> = (v0 >> sh4);
                let mut l1: Lane<32> = (v1 & m0f);
                let mut h1: Lane<32> = (v1 >> sh4);
                let mut ma: Lane<32> = (((lo0a).swizzle(l0) & (hi0a).swizzle(h0))
                    & ((lo1a).swizzle(l1) & (hi1a).swizzle(h1)));
                let mut mb: Lane<32> = (((lo0b).swizzle(l0) & (hi0b).swizzle(h0))
                    & ((lo1b).swizzle(l1) & (hi1b).swizzle(h1)));
                if (((ma | mb).nev(zero)).bitmask() != 0u32) {
                    if let Some(mm) =
                        (verify_fat_chunk32(&(*t), data, (from + at), ma, mb, longest))
                    {
                        return Some(mm);
                    };
                };
                at = (at + 32);
            }
        };
    };
    if (a.len() == starts) && (b.len() == starts) && ((starts - at) >= 16) {
        let mut m0f: Lane<16> = Lane::<16>::splat(15u8);
        let mut sh4: Lane<16> = Lane::<16>::splat(4u8);
        let mut z16: Lane<16> = Lane::<16>::splat(0u8);
        let mut v0: Lane<16> = Lane::<16>::load(a, at);
        let mut v1: Lane<16> = Lane::<16>::load(b, at);
        let mut l0: Lane<16> = (v0 & m0f);
        let mut h0: Lane<16> = (v0 >> sh4);
        let mut l1: Lane<16> = (v1 & m0f);
        let mut h1: Lane<16> = (v1 >> sh4);
        let mut ma: Lane<16> = (((lo16((*t).tbl.lo0a)).swizzle(l0)
            & (lo16((*t).tbl.hi0a)).swizzle(h0))
            & ((lo16((*t).tbl.lo1a)).swizzle(l1) & (lo16((*t).tbl.hi1a)).swizzle(h1)));
        let mut mb: Lane<16> = (((lo16((*t).tbl.lo0b)).swizzle(l0)
            & (lo16((*t).tbl.hi0b)).swizzle(h0))
            & ((lo16((*t).tbl.lo1b)).swizzle(l1) & (lo16((*t).tbl.hi1b)).swizzle(h1)));
        if (((ma | mb).nev(z16)).bitmask() != 0u32) {
            if (*t).tbl.has_c2 {
                let mut v2: Lane<16> = Lane::<16>::load(data, ((from + at) + (*t).tbl.c2));
                let mut l2: Lane<16> = (v2 & m0f);
                let mut h2: Lane<16> = (v2 >> sh4);
                ma = ((ma & (lo16((*t).tbl.lo2a)).swizzle(l2)) & (lo16((*t).tbl.hi2a)).swizzle(h2));
                mb = ((mb & (lo16((*t).tbl.lo2b)).swizzle(l2)) & (lo16((*t).tbl.hi2b)).swizzle(h2));
            };
            if (*t).tbl.has_c3 && (((ma | mb).nev(z16)).bitmask() != 0u32) {
                let mut v3: Lane<16> = Lane::<16>::load(data, ((from + at) + (*t).tbl.c3));
                let mut l3: Lane<16> = (v3 & m0f);
                let mut h3: Lane<16> = (v3 >> sh4);
                ma = ((ma & (lo16((*t).tbl.lo3a)).swizzle(l3)) & (lo16((*t).tbl.hi3a)).swizzle(h3));
                mb = ((mb & (lo16((*t).tbl.lo3b)).swizzle(l3)) & (lo16((*t).tbl.hi3b)).swizzle(h3));
            };
            let mut pm: usize = (((ma | mb).nev(z16)).bitmask() as usize);
            if (pm != 0) {
                if let Some(mm) = (teddy_drain_mask(&(*t), data, (from + at), pm, longest)) {
                    return Some(mm);
                };
            };
        };
        at = (at + 16);
    };
    teddy_scan_scalar(&(*t), data, (from + at), (from + starts), longest)
}

// pkg/regex/teddy/scan.blood:470
#[inline]
pub fn teddy_scan(
    mut t: &Teddy,
    mut data: &[u8],
    mut from: usize,
    mut longest: bool,
) -> Option<MultiMatch> {
    if ((from >= data.len()) || ((data.len() - from) < (*t).min_len)) {
        return None;
    };
    if !((*t).fat) {
        if (*t).tbl.two_byte {
            slim_scan2(&(*t), data, from, longest)
        } else {
            slim_scan1(&(*t), data, from, longest)
        }
    } else {
        if (*t).tbl.two_byte {
            fat_scan2(&(*t), data, from, longest)
        } else {
            fat_scan1(&(*t), data, from, longest)
        }
    }
}
