// Ported from pkg/regex/teddy/batch.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/teddy/batch.blood:9
#[inline(always)]
pub fn teddy_drain_all_mask_fast(
    mut t: &Teddy,
    mut data: &[u8],
    mut blob: &[u8],
    mut offs: &[u32],
    mut lens: &[u32],
    mut idxs: &[u32],
    mut base: usize,
    mut mask_in: usize,
    mut longest: bool,
    mut min_start: &mut usize,
    mut out: &mut Vec<Span>,
) -> () {
    let mut mask: usize = mask_in;
    while (mask != 0usize) {
        let mut cand: usize = (base + ((mask).trailing_zeros() as usize));
        if (cand >= (*min_start)) && (cand < data.len()) {
            let mut b0: usize = ((data)[cand] as usize);
            let mut lo_i: usize = (((*t).first_off)[b0] as usize);
            let mut hi_i: usize = (((*t).first_off)[(b0 + 1usize)] as usize);
            if (lo_i < hi_i) {
                let mut rem: usize = (data.len() - cand);
                if ((lo_i + 1usize) == hi_i) {
                    let mut pat: usize = ((idxs)[lo_i] as usize);
                    let mut nlen: usize = ((lens)[pat] as usize);
                    if (nlen <= rem)
                        && teddy_eq_at(data, cand, blob, ((offs)[pat] as usize), nlen, (*t).fold)
                    {
                        (*out).push(Span {
                            lo: cand,
                            hi: (cand + nlen),
                        });
                        (*min_start) = (cand + nlen);
                    };
                } else if !(longest) {
                    let mut j: usize = lo_i;
                    while (j < hi_i) {
                        let mut pat: usize = ((idxs)[j] as usize);
                        let mut nlen: usize = ((lens)[pat] as usize);
                        if (nlen <= rem)
                            && teddy_eq_at(
                                data,
                                cand,
                                blob,
                                ((offs)[pat] as usize),
                                nlen,
                                (*t).fold,
                            )
                        {
                            (*out).push(Span {
                                lo: cand,
                                hi: (cand + nlen),
                            });
                            (*min_start) = (cand + nlen);
                            break;
                        };
                        j = (j + 1usize);
                    }
                } else {
                    let mut best_len: usize = 0usize;
                    let mut j: usize = lo_i;
                    while (j < hi_i) {
                        let mut pat: usize = ((idxs)[j] as usize);
                        let mut nlen: usize = ((lens)[pat] as usize);
                        if (nlen <= rem)
                            && (nlen > best_len)
                            && teddy_eq_at(
                                data,
                                cand,
                                blob,
                                ((offs)[pat] as usize),
                                nlen,
                                (*t).fold,
                            )
                        {
                            best_len = nlen;
                        };
                        j = (j + 1usize);
                    }
                    if (best_len > 0usize) {
                        (*out).push(Span {
                            lo: cand,
                            hi: (cand + best_len),
                        });
                        (*min_start) = (cand + best_len);
                    };
                };
            };
        };
        mask = (mask).clear_lowest();
    }
}

// pkg/regex/teddy/batch.blood:68
#[cold]
pub fn teddy_drain_all_mask_cold(
    mut t: &Teddy,
    mut data: &[u8],
    mut blob: &[u8],
    mut offs: &[u32],
    mut lens: &[u32],
    mut idxs: &[u32],
    mut base: usize,
    mut mask_in: usize,
    mut longest: bool,
    mut min_start: &mut usize,
    mut out: &mut Vec<Span>,
) -> () {
    teddy_drain_all_mask_fast(
        &(*t),
        data,
        blob,
        &(offs),
        &(lens),
        &(idxs),
        base,
        mask_in,
        longest,
        &mut (*min_start),
        &mut (*out),
    );
}

// pkg/regex/teddy/batch.blood:77
#[cold]
pub fn teddy_drain_mask_cold(
    mut t: &Teddy,
    mut data: &[u8],
    mut base: usize,
    mut mask_in: usize,
    mut longest: bool,
) -> Option<MultiMatch> {
    teddy_drain_mask(&(*t), data, base, mask_in, longest)
}

// pkg/regex/teddy/batch.blood:84
#[cold]
pub fn slim_pick_extra_col(
    mut t: &Teddy,
    mut blob: &[u8],
    mut offs: &[u32],
    mut cap: usize,
    mut skip0: usize,
    mut skip1: usize,
    mut skip2: usize,
    mut lo_out: &mut [u8; 32],
    mut hi_out: &mut [u8; 32],
) -> usize {
    let mut best_c: usize = 0usize;
    let mut best_sum: usize = usize::MAX;
    for c in 0..cap {
        if (((c == skip0) || (c == skip1)) || (c == skip2)) {
            continue;
        };
        let mut lo: [u8; 32] = [0u8; 32];
        let mut hi: [u8; 32] = [0u8; 32];
        for i in 0..(*t).count {
            let mut bit: u8 = ((1usize << (i & 7usize)) as u8);
            teddy_add_byte(
                &mut (lo),
                &mut (hi),
                (blob)[(((offs)[i] as usize) + c)],
                bit,
                (*t).fold,
            );
        }
        let mut w: [usize; 8] = teddy_col_weights(lo, hi);
        let mut sum: usize = 0usize;
        for b in 0..8 {
            sum = (sum + (w)[b]);
        }
        if (sum < best_sum) {
            best_sum = sum;
            best_c = c;
            (*lo_out) = lo;
            (*hi_out) = hi;
        };
    }
    best_c
}

// pkg/regex/teddy/batch.blood:117
#[cold]
pub fn slim_scan_wide_all_from(
    mut t: &Teddy,
    mut data: &[u8],
    mut start_at: usize,
    mut start_min: usize,
    mut longest: bool,
    mut out: &mut Vec<Span>,
) -> () {
    let mut starts: usize = ((data.len() - (*t).min_len) + 1usize);
    let mut at: usize = start_at;
    let mut min_start: usize = start_min;
    let mut blob: &[u8] = (&((*t).blob)[0..((*t).blob).len()]);
    let mut offs: &[u32] = (&((*t).off)[0..((*t).off).len()]);
    let mut lens: &[u32] = (&((*t).len)[0..((*t).len).len()]);
    let mut idxs: &[u32] = (&((*t).first_idx)[0..((*t).first_idx).len()]);
    let mut cap: usize = if ((*t).min_len < 8usize) {
        (*t).min_len
    } else {
        8usize
    };
    let mut lo2a: [u8; 32] = (*t).tbl.lo2a;
    let mut hi2a: [u8; 32] = (*t).tbl.hi2a;
    let mut c2: usize = if (*t).tbl.has_c2 {
        (*t).tbl.c2
    } else {
        slim_pick_extra_col(
            &(*t),
            blob,
            &(offs),
            cap,
            (*t).tbl.c0,
            (*t).tbl.c1,
            usize::MAX,
            &mut (lo2a),
            &mut (hi2a),
        )
    };
    if (starts >= 32usize) && (at <= (starts - 32usize)) {
        let mut lim32: usize = (starts - 32usize);
        let mut a: &[u8] = (&(data)[(*t).tbl.c0..((*t).tbl.c0 + starts)]);
        let mut b: &[u8] = (&(data)[(*t).tbl.c1..((*t).tbl.c1 + starts)]);
        let mut c: &[u8] = (&(data)[c2..(c2 + starts)]);
        let mut lo0: Lane<32> = Lane::<32>((*t).tbl.lo0a);
        let mut hi0: Lane<32> = Lane::<32>((*t).tbl.hi0a);
        let mut lo1: Lane<32> = Lane::<32>((*t).tbl.lo1a);
        let mut hi1: Lane<32> = Lane::<32>((*t).tbl.hi1a);
        let mut lo2: Lane<32> = Lane::<32>(lo2a);
        let mut hi2: Lane<32> = Lane::<32>(hi2a);
        let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
        let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
        let mut zero: Lane<32> = Lane::<32>::splat(0u8);
        if (cap >= 4usize) {
            let mut lo3a: [u8; 32] = [0u8; 32];
            let mut hi3a: [u8; 32] = [0u8; 32];
            let mut c3: usize = slim_pick_extra_col(
                &(*t),
                blob,
                &(offs),
                cap,
                (*t).tbl.c0,
                (*t).tbl.c1,
                c2,
                &mut (lo3a),
                &mut (hi3a),
            );
            let mut d3: &[u8] = (&(data)[c3..(c3 + starts)]);
            let mut lo3: Lane<32> = Lane::<32>(lo3a);
            let mut hi3: Lane<32> = Lane::<32>(hi3a);
            while (at <= lim32) {
                let mut v0: Lane<32> = Lane::<32>::load(a, at);
                let mut v1: Lane<32> = Lane::<32>::load(b, at);
                let mut v2: Lane<32> = Lane::<32>::load(c, at);
                let mut v3: Lane<32> = Lane::<32>::load(d3, at);
                let mut m: Lane<32> = (((((lo0).swizzle((v0 & m0f))
                    & (hi0).swizzle((v0 >> sh4)))
                    & ((lo1).swizzle((v1 & m0f)) & (hi1).swizzle((v1 >> sh4))))
                    & ((lo2).swizzle((v2 & m0f)) & (hi2).swizzle((v2 >> sh4))))
                    & ((lo3).swizzle((v3 & m0f)) & (hi3).swizzle((v3 >> sh4))));
                let mut pm: usize = (((m).nev(zero)).bitmask() as usize);
                if (pm != 0usize) {
                    teddy_drain_all_mask_cold(
                        &(*t),
                        data,
                        blob,
                        &(offs),
                        &(lens),
                        &(idxs),
                        at,
                        pm,
                        longest,
                        &mut (min_start),
                        &mut (*out),
                    );
                    if (min_start > (at + 32usize)) {
                        at = (min_start - 32usize);
                    };
                };
                at = (at + 32usize);
            }
        } else {
            if (starts >= 64usize) && (at <= (starts - 64usize)) {
                let mut lim64: usize = (starts - 64usize);
                while (at <= lim64) {
                    let mut v0a: Lane<32> = Lane::<32>::load(a, at);
                    let mut v1a: Lane<32> = Lane::<32>::load(b, at);
                    let mut v2a: Lane<32> = Lane::<32>::load(c, at);
                    let mut ma: Lane<32> = ((((lo0).swizzle((v0a & m0f))
                        & (hi0).swizzle((v0a >> sh4)))
                        & ((lo1).swizzle((v1a & m0f)) & (hi1).swizzle((v1a >> sh4))))
                        & ((lo2).swizzle((v2a & m0f)) & (hi2).swizzle((v2a >> sh4))));
                    let mut v0b: Lane<32> = Lane::<32>::load(a, (at + 32usize));
                    let mut v1b: Lane<32> = Lane::<32>::load(b, (at + 32usize));
                    let mut v2b: Lane<32> = Lane::<32>::load(c, (at + 32usize));
                    let mut mb: Lane<32> = ((((lo0).swizzle((v0b & m0f))
                        & (hi0).swizzle((v0b >> sh4)))
                        & ((lo1).swizzle((v1b & m0f)) & (hi1).swizzle((v1b >> sh4))))
                        & ((lo2).swizzle((v2b & m0f)) & (hi2).swizzle((v2b >> sh4))));
                    if (((ma | mb).nev(zero)).bitmask() != 0u32) {
                        let mut pm: usize = ((((ma).nev(zero)).bitmask() as usize)
                            | ((((mb).nev(zero)).bitmask() as usize) << 32usize));
                        teddy_drain_all_mask_cold(
                            &(*t),
                            data,
                            blob,
                            &(offs),
                            &(lens),
                            &(idxs),
                            at,
                            pm,
                            longest,
                            &mut (min_start),
                            &mut (*out),
                        );
                        if (min_start > (at + 64usize)) {
                            at = (min_start - 64usize);
                        };
                    };
                    at = (at + 64usize);
                }
            };
            if (at <= lim32) {
                let mut v0: Lane<32> = Lane::<32>::load(a, at);
                let mut v1: Lane<32> = Lane::<32>::load(b, at);
                let mut v2: Lane<32> = Lane::<32>::load(c, at);
                let mut m: Lane<32> = ((((lo0).swizzle((v0 & m0f)) & (hi0).swizzle((v0 >> sh4)))
                    & ((lo1).swizzle((v1 & m0f)) & (hi1).swizzle((v1 >> sh4))))
                    & ((lo2).swizzle((v2 & m0f)) & (hi2).swizzle((v2 >> sh4))));
                let mut pm: usize = (((m).nev(zero)).bitmask() as usize);
                if (pm != 0usize) {
                    teddy_drain_all_mask_cold(
                        &(*t),
                        data,
                        blob,
                        &(offs),
                        &(lens),
                        &(idxs),
                        at,
                        pm,
                        longest,
                        &mut (min_start),
                        &mut (*out),
                    );
                };
                at = (at + 32usize);
            };
        };
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_all(&(*t), data, tail, longest, &mut (*out));
    };
}

// pkg/regex/teddy/batch.blood:219
#[inline(always)]
pub fn fat_filter_col_u32(
    mut ma: Lane<32>,
    mut mb: Lane<32>,
    mut data: &[u8],
    mut pos: usize,
    mut lo_a: [u8; 32],
    mut hi_a: [u8; 32],
    mut lo_b: [u8; 32],
    mut hi_b: [u8; 32],
    mut m0f: Lane<32>,
    mut sh4: Lane<32>,
    mut zero: Lane<32>,
) -> usize {
    let mut v: Lane<32> = Lane::<32>::load(data, pos);
    let mut l: Lane<32> = (v & m0f);
    let mut h: Lane<32> = (v >> sh4);
    let mut ca: Lane<32> = ((ma & (Lane::<32>(lo_a)).swizzle(l)) & (Lane::<32>(hi_a)).swizzle(h));
    let mut cb: Lane<32> = ((mb & (Lane::<32>(lo_b)).swizzle(l)) & (Lane::<32>(hi_b)).swizzle(h));
    (((ca | cb).nev(zero)).bitmask() as usize)
}

// pkg/regex/teddy/batch.blood:234
pub fn fat_scan3_inline_all_u32(
    mut t: &Teddy,
    mut data: &[u8],
    mut longest: bool,
    mut out: &mut Vec<Span>,
) -> () {
    let mut starts: usize = ((data.len() - (*t).min_len) + 1usize);
    let mut a: &[u8] = (&(data)[(*t).tbl.c0..((*t).tbl.c0 + starts)]);
    let mut b: &[u8] = (&(data)[(*t).tbl.c1..((*t).tbl.c1 + starts)]);
    let mut c: &[u8] = (&(data)[(*t).tbl.c2..((*t).tbl.c2 + starts)]);
    let mut at: usize = 0usize;
    let mut min_start: usize = 0usize;
    let mut blob: &[u8] = (&((*t).blob)[0..((*t).blob).len()]);
    let mut offs: &[u32] = (&((*t).off)[0..((*t).off).len()]);
    let mut lens: &[u32] = (&((*t).len)[0..((*t).len).len()]);
    let mut idxs: &[u32] = (&((*t).first_idx)[0..((*t).first_idx).len()]);
    if (a.len() == starts) && (b.len() == starts) && (c.len() == starts) && (starts >= 32usize) {
        let mut lim32: usize = (starts - 32usize);
        let mut lo0a: Lane<32> = Lane::<32>((*t).tbl.lo0a);
        let mut hi0a: Lane<32> = Lane::<32>((*t).tbl.hi0a);
        let mut lo0b: Lane<32> = Lane::<32>((*t).tbl.lo0b);
        let mut hi0b: Lane<32> = Lane::<32>((*t).tbl.hi0b);
        let mut lo1a: Lane<32> = Lane::<32>((*t).tbl.lo1a);
        let mut hi1a: Lane<32> = Lane::<32>((*t).tbl.hi1a);
        let mut lo1b: Lane<32> = Lane::<32>((*t).tbl.lo1b);
        let mut hi1b: Lane<32> = Lane::<32>((*t).tbl.hi1b);
        let mut lo2a: Lane<32> = Lane::<32>((*t).tbl.lo2a);
        let mut hi2a: Lane<32> = Lane::<32>((*t).tbl.hi2a);
        let mut lo2b: Lane<32> = Lane::<32>((*t).tbl.lo2b);
        let mut hi2b: Lane<32> = Lane::<32>((*t).tbl.hi2b);
        let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
        let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
        let mut zero: Lane<32> = Lane::<32>::splat(0u8);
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
            let mut pm: usize = (((ma | mb).nev(zero)).bitmask() as usize);
            if (pm != 0usize) {
                if (*t).tbl.has_c3
                    && ((*t).tbl.c3 < data.len())
                    && ((at + 32usize) <= (data.len() - (*t).tbl.c3))
                {
                    pm = fat_filter_col_u32(
                        ma,
                        mb,
                        data,
                        (at + (*t).tbl.c3),
                        (*t).tbl.lo3a,
                        (*t).tbl.hi3a,
                        (*t).tbl.lo3b,
                        (*t).tbl.hi3b,
                        m0f,
                        sh4,
                        zero,
                    );
                };
                if (pm != 0usize) {
                    teddy_drain_all_mask_cold(
                        &(*t),
                        data,
                        blob,
                        &(offs),
                        &(lens),
                        &(idxs),
                        at,
                        pm,
                        longest,
                        &mut (min_start),
                        &mut (*out),
                    );
                    if (min_start > (at + 32usize)) {
                        at = (min_start - 32usize);
                    };
                };
            };
            at = (at + 32usize);
        }
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_all(&(*t), data, tail, longest, &mut (*out));
    };
}

// pkg/regex/teddy/batch.blood:292
#[derive(Clone, Debug, PartialEq)]
pub struct InlineC2Tables {
    pub lo0a: Lane<16>,
    pub hi0a: Lane<16>,
    pub lo0b: Lane<16>,
    pub hi0b: Lane<16>,
    pub lo1a: Lane<16>,
    pub hi1a: Lane<16>,
    pub lo1b: Lane<16>,
    pub hi1b: Lane<16>,
    pub lo2a: Lane<16>,
    pub hi2a: Lane<16>,
    pub lo2b: Lane<16>,
    pub hi2b: Lane<16>,
    pub m0f: Lane<16>,
    pub sh4: Lane<16>,
    pub zero: Lane<16>,
}

// pkg/regex/teddy/batch.blood:304
#[inline(always)]
pub fn inline_c2_tables_u16(mut t: &Teddy) -> InlineC2Tables {
    InlineC2Tables {
        lo0a: lo16((*t).tbl.lo0a),
        hi0a: lo16((*t).tbl.hi0a),
        lo0b: lo16((*t).tbl.lo0b),
        hi0b: lo16((*t).tbl.hi0b),
        lo1a: lo16((*t).tbl.lo1a),
        hi1a: lo16((*t).tbl.hi1a),
        lo1b: lo16((*t).tbl.lo1b),
        hi1b: lo16((*t).tbl.hi1b),
        lo2a: lo16((*t).tbl.lo2a),
        hi2a: lo16((*t).tbl.hi2a),
        lo2b: lo16((*t).tbl.lo2b),
        hi2b: lo16((*t).tbl.hi2b),
        m0f: Lane::<16>::splat(15u8),
        sh4: Lane::<16>::splat(4u8),
        zero: Lane::<16>::splat(0u8),
    }
}

// pkg/regex/teddy/batch.blood:321
#[inline(always)]
pub fn inline_c2_scan_pm_u16(
    mut tb: &InlineC2Tables,
    mut a: &[u8],
    mut b: &[u8],
    mut c: &[u8],
    mut at: usize,
) -> usize {
    let mut v0: Lane<16> = Lane::<16>::load(a, at);
    let mut v1: Lane<16> = Lane::<16>::load(b, at);
    let mut v2: Lane<16> = Lane::<16>::load(c, at);
    let mut l0: Lane<16> = (v0 & (*tb).m0f);
    let mut h0: Lane<16> = (v0 >> (*tb).sh4);
    let mut l1: Lane<16> = (v1 & (*tb).m0f);
    let mut h1: Lane<16> = (v1 >> (*tb).sh4);
    let mut l2: Lane<16> = (v2 & (*tb).m0f);
    let mut h2: Lane<16> = (v2 >> (*tb).sh4);
    let mut m_lo: Lane<16> = ((((((*tb).lo0a).swizzle(l0) & ((*tb).hi0a).swizzle(h0))
        & (((*tb).lo1a).swizzle(l1) & ((*tb).hi1a).swizzle(h1)))
        & (((*tb).lo2a).swizzle(l2) & ((*tb).hi2a).swizzle(h2)))
        | (((((*tb).lo0b).swizzle(l0) & ((*tb).hi0b).swizzle(h0))
            & (((*tb).lo1b).swizzle(l1) & ((*tb).hi1b).swizzle(h1)))
            & (((*tb).lo2b).swizzle(l2) & ((*tb).hi2b).swizzle(h2))));
    let mut v0h: Lane<16> = Lane::<16>::load(a, (at + 16usize));
    let mut v1h: Lane<16> = Lane::<16>::load(b, (at + 16usize));
    let mut v2h: Lane<16> = Lane::<16>::load(c, (at + 16usize));
    let mut l0h: Lane<16> = (v0h & (*tb).m0f);
    let mut h0h: Lane<16> = (v0h >> (*tb).sh4);
    let mut l1h: Lane<16> = (v1h & (*tb).m0f);
    let mut h1h: Lane<16> = (v1h >> (*tb).sh4);
    let mut l2h: Lane<16> = (v2h & (*tb).m0f);
    let mut h2h: Lane<16> = (v2h >> (*tb).sh4);
    let mut m_hi: Lane<16> = ((((((*tb).lo0a).swizzle(l0h) & ((*tb).hi0a).swizzle(h0h))
        & (((*tb).lo1a).swizzle(l1h) & ((*tb).hi1a).swizzle(h1h)))
        & (((*tb).lo2a).swizzle(l2h) & ((*tb).hi2a).swizzle(h2h)))
        | (((((*tb).lo0b).swizzle(l0h) & ((*tb).hi0b).swizzle(h0h))
            & (((*tb).lo1b).swizzle(l1h) & ((*tb).hi1b).swizzle(h1h)))
            & (((*tb).lo2b).swizzle(l2h) & ((*tb).hi2b).swizzle(h2h))));
    if (((m_lo | m_hi).nev((*tb).zero)).bitmask() == 0u32) {
        return 0usize;
    };
    ((((m_lo).nev((*tb).zero)).bitmask() as usize)
        | ((((m_hi).nev((*tb).zero)).bitmask() as usize) << 16usize))
}

// pkg/regex/teddy/batch.blood:354
pub fn fat_scan3_inline_all_u16(
    mut t: &Teddy,
    mut data: &[u8],
    mut longest: bool,
    mut out: &mut Vec<Span>,
) -> () {
    let mut starts: usize = ((data.len() - (*t).min_len) + 1usize);
    let mut a: &[u8] = (&(data)[(*t).tbl.c0..((*t).tbl.c0 + starts)]);
    let mut b: &[u8] = (&(data)[(*t).tbl.c1..((*t).tbl.c1 + starts)]);
    let mut c: &[u8] = (&(data)[(*t).tbl.c2..((*t).tbl.c2 + starts)]);
    let mut at: usize = 0usize;
    let mut min_start: usize = 0usize;
    let mut blob: &[u8] = (&((*t).blob)[0..((*t).blob).len()]);
    let mut offs: &[u32] = (&((*t).off)[0..((*t).off).len()]);
    let mut lens: &[u32] = (&((*t).len)[0..((*t).len).len()]);
    let mut idxs: &[u32] = (&((*t).first_idx)[0..((*t).first_idx).len()]);
    if (a.len() == starts) && (b.len() == starts) && (c.len() == starts) && (starts >= 32usize) {
        let mut lim32: usize = (starts - 32usize);
        let mut tb: InlineC2Tables = inline_c2_tables_u16(&(*t));
        while (at <= lim32) {
            let mut pm: usize = inline_c2_scan_pm_u16(&(tb), a, b, c, at);
            if (pm != 0usize) {
                teddy_drain_all_mask_fast(
                    &(*t),
                    data,
                    blob,
                    &(offs),
                    &(lens),
                    &(idxs),
                    at,
                    pm,
                    longest,
                    &mut (min_start),
                    &mut (*out),
                );
                if (min_start > (at + 32usize)) {
                    at = (min_start - 32usize);
                };
            };
            at = (at + 32usize);
        }
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_all(&(*t), data, tail, longest, &mut (*out));
    };
}

// pkg/regex/teddy/batch.blood:384
pub fn fat_scan2_all_u16(
    mut t: &Teddy,
    mut data: &[u8],
    mut longest: bool,
    mut out: &mut Vec<Span>,
) -> () {
    let mut starts: usize = ((data.len() - (*t).min_len) + 1usize);
    let mut a: &[u8] = (&(data)[(*t).tbl.c0..((*t).tbl.c0 + starts)]);
    let mut b: &[u8] = (&(data)[(*t).tbl.c1..((*t).tbl.c1 + starts)]);
    let mut at: usize = 0usize;
    let mut min_start: usize = 0usize;
    let mut blob: &[u8] = (&((*t).blob)[0..((*t).blob).len()]);
    let mut offs: &[u32] = (&((*t).off)[0..((*t).off).len()]);
    let mut lens: &[u32] = (&((*t).len)[0..((*t).len).len()]);
    let mut idxs: &[u32] = (&((*t).first_idx)[0..((*t).first_idx).len()]);
    if (a.len() == starts) && (b.len() == starts) && (starts >= 32usize) {
        let mut lim32: usize = (starts - 32usize);
        let mut lo0a: Lane<16> = lo16((*t).tbl.lo0a);
        let mut hi0a: Lane<16> = lo16((*t).tbl.hi0a);
        let mut lo0b: Lane<16> = lo16((*t).tbl.lo0b);
        let mut hi0b: Lane<16> = lo16((*t).tbl.hi0b);
        let mut lo1a: Lane<16> = lo16((*t).tbl.lo1a);
        let mut hi1a: Lane<16> = lo16((*t).tbl.hi1a);
        let mut lo1b: Lane<16> = lo16((*t).tbl.lo1b);
        let mut hi1b: Lane<16> = lo16((*t).tbl.hi1b);
        let mut m0f: Lane<16> = Lane::<16>::splat(15u8);
        let mut sh4: Lane<16> = Lane::<16>::splat(4u8);
        let mut zero: Lane<16> = Lane::<16>::splat(0u8);
        while (at <= lim32) {
            let mut v0: Lane<16> = Lane::<16>::load(a, at);
            let mut v1: Lane<16> = Lane::<16>::load(b, at);
            let mut l0: Lane<16> = (v0 & m0f);
            let mut h0: Lane<16> = (v0 >> sh4);
            let mut l1: Lane<16> = (v1 & m0f);
            let mut h1: Lane<16> = (v1 >> sh4);
            let mut m_lo: Lane<16> = (((((lo0a).swizzle(l0) & (hi0a).swizzle(h0))
                & (lo1a).swizzle(l1))
                & (hi1a).swizzle(h1))
                | ((((lo0b).swizzle(l0) & (hi0b).swizzle(h0)) & (lo1b).swizzle(l1))
                    & (hi1b).swizzle(h1)));
            let mut v0h: Lane<16> = Lane::<16>::load(a, (at + 16usize));
            let mut v1h: Lane<16> = Lane::<16>::load(b, (at + 16usize));
            let mut l0h: Lane<16> = (v0h & m0f);
            let mut h0h: Lane<16> = (v0h >> sh4);
            let mut l1h: Lane<16> = (v1h & m0f);
            let mut h1h: Lane<16> = (v1h >> sh4);
            let mut m_hi: Lane<16> = (((((lo0a).swizzle(l0h) & (hi0a).swizzle(h0h))
                & (lo1a).swizzle(l1h))
                & (hi1a).swizzle(h1h))
                | ((((lo0b).swizzle(l0h) & (hi0b).swizzle(h0h)) & (lo1b).swizzle(l1h))
                    & (hi1b).swizzle(h1h)));
            if (((m_lo | m_hi).nev(zero)).bitmask() != 0u32) {
                let mut pm: usize = ((((m_lo).nev(zero)).bitmask() as usize)
                    | ((((m_hi).nev(zero)).bitmask() as usize) << 16usize));
                teddy_drain_all_mask_fast(
                    &(*t),
                    data,
                    blob,
                    &(offs),
                    &(lens),
                    &(idxs),
                    at,
                    pm,
                    longest,
                    &mut (min_start),
                    &mut (*out),
                );
                if (min_start > (at + 32usize)) {
                    at = (min_start - 32usize);
                };
            };
            at = (at + 32usize);
        }
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_all(&(*t), data, tail, longest, &mut (*out));
    };
}

// pkg/regex/teddy/batch.blood:435
pub fn fat_scan2_all_u32(
    mut t: &Teddy,
    mut data: &[u8],
    mut longest: bool,
    mut out: &mut Vec<Span>,
) -> () {
    let mut starts: usize = ((data.len() - (*t).min_len) + 1usize);
    let mut a: &[u8] = (&(data)[(*t).tbl.c0..((*t).tbl.c0 + starts)]);
    let mut b: &[u8] = (&(data)[(*t).tbl.c1..((*t).tbl.c1 + starts)]);
    let mut at: usize = 0usize;
    let mut min_start: usize = 0usize;
    let mut blob: &[u8] = (&((*t).blob)[0..((*t).blob).len()]);
    let mut offs: &[u32] = (&((*t).off)[0..((*t).off).len()]);
    let mut lens: &[u32] = (&((*t).len)[0..((*t).len).len()]);
    let mut idxs: &[u32] = (&((*t).first_idx)[0..((*t).first_idx).len()]);
    if (a.len() == starts) && (b.len() == starts) && (starts >= 32usize) {
        let mut lim32: usize = (starts - 32usize);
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
            let mut pm: usize = (((ma | mb).nev(zero)).bitmask() as usize);
            if (pm != 0usize) {
                if (*t).tbl.has_c2
                    && ((*t).tbl.c2 < data.len())
                    && ((at + 32usize) <= (data.len() - (*t).tbl.c2))
                {
                    pm = fat_filter_col_u32(
                        ma,
                        mb,
                        data,
                        (at + (*t).tbl.c2),
                        (*t).tbl.lo2a,
                        (*t).tbl.hi2a,
                        (*t).tbl.lo2b,
                        (*t).tbl.hi2b,
                        m0f,
                        sh4,
                        zero,
                    );
                };
                if (pm != 0usize) {
                    if std_os_macos() {
                        teddy_drain_all_mask_fast(
                            &(*t),
                            data,
                            blob,
                            &(offs),
                            &(lens),
                            &(idxs),
                            at,
                            pm,
                            longest,
                            &mut (min_start),
                            &mut (*out),
                        );
                    } else {
                        teddy_drain_all_mask_cold(
                            &(*t),
                            data,
                            blob,
                            &(offs),
                            &(lens),
                            &(idxs),
                            at,
                            pm,
                            longest,
                            &mut (min_start),
                            &mut (*out),
                        );
                    };
                    if (min_start > (at + 32usize)) {
                        at = (min_start - 32usize);
                    };
                };
            };
            at = (at + 32usize);
        }
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_all(&(*t), data, tail, longest, &mut (*out));
    };
}

// pkg/regex/teddy/batch.blood:488
pub fn slim_scan2_all(
    mut t: &Teddy,
    mut data: &[u8],
    mut longest: bool,
    mut out: &mut Vec<Span>,
) -> () {
    let mut starts: usize = ((data.len() - (*t).min_len) + 1usize);
    let mut a: &[u8] = (&(data)[(*t).tbl.c0..((*t).tbl.c0 + starts)]);
    let mut b: &[u8] = (&(data)[(*t).tbl.c1..((*t).tbl.c1 + starts)]);
    let mut at: usize = 0usize;
    let mut min_start: usize = 0usize;
    let mut blob: &[u8] = (&((*t).blob)[0..((*t).blob).len()]);
    let mut offs: &[u32] = (&((*t).off)[0..((*t).off).len()]);
    let mut lens: &[u32] = (&((*t).len)[0..((*t).len).len()]);
    let mut idxs: &[u32] = (&((*t).first_idx)[0..((*t).first_idx).len()]);
    if (a.len() == starts) && (b.len() == starts) && (starts >= 64usize) {
        let mut lim64: usize = (starts - 64usize);
        let mut lo0: Lane<32> = Lane::<32>((*t).tbl.lo0a);
        let mut hi0: Lane<32> = Lane::<32>((*t).tbl.hi0a);
        let mut lo1: Lane<32> = Lane::<32>((*t).tbl.lo1a);
        let mut hi1: Lane<32> = Lane::<32>((*t).tbl.hi1a);
        let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
        let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
        let mut zero: Lane<32> = Lane::<32>::splat(0u8);
        let mut fp: usize = 0usize;
        while (at <= lim64) {
            let mut v0a: Lane<32> = Lane::<32>::load(a, at);
            let mut v1a: Lane<32> = Lane::<32>::load(b, at);
            let mut ma: Lane<32> = (((lo0).swizzle((v0a & m0f)) & (hi0).swizzle((v0a >> sh4)))
                & ((lo1).swizzle((v1a & m0f)) & (hi1).swizzle((v1a >> sh4))));
            let mut v0b: Lane<32> = Lane::<32>::load(a, (at + 32usize));
            let mut v1b: Lane<32> = Lane::<32>::load(b, (at + 32usize));
            let mut mb: Lane<32> = (((lo0).swizzle((v0b & m0f)) & (hi0).swizzle((v0b >> sh4)))
                & ((lo1).swizzle((v1b & m0f)) & (hi1).swizzle((v1b >> sh4))));
            if (((ma | mb).nev(zero)).bitmask() != 0u32) {
                let mut pm: usize = ((((ma).nev(zero)).bitmask() as usize)
                    | ((((mb).nev(zero)).bitmask() as usize) << 32usize));
                let mut prev_len: usize = (*out).len();
                if std_os_macos() {
                    teddy_drain_all_mask_fast(
                        &(*t),
                        data,
                        blob,
                        &(offs),
                        &(lens),
                        &(idxs),
                        at,
                        pm,
                        longest,
                        &mut (min_start),
                        &mut (*out),
                    );
                } else {
                    teddy_drain_all_mask_cold(
                        &(*t),
                        data,
                        blob,
                        &(offs),
                        &(lens),
                        &(idxs),
                        at,
                        pm,
                        longest,
                        &mut (min_start),
                        &mut (*out),
                    );
                };
                let mut cands: usize = ((pm).count_ones() as usize);
                let mut added: usize = ((*out).len() - prev_len);
                if (cands > added) {
                    fp = (fp + (cands - added));
                } else if (fp > 0usize) {
                    fp = (fp - 1usize);
                };
                let mut next_at: usize = if (min_start > (at + 64usize)) {
                    min_start
                } else {
                    (at + 64usize)
                };
                if !(std_os_macos())
                    && (fp >= 16usize)
                    && ((fp * 2048usize) >= next_at)
                    && ((*t).min_len >= 3usize)
                    && (starts > next_at)
                    && ((starts - next_at) >= 128usize)
                {
                    slim_scan_wide_all_from(&(*t), data, next_at, min_start, longest, &mut (*out));
                    return ();
                };
                at = (next_at - 64usize);
            };
            at = (at + 64usize);
        }
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_all(&(*t), data, tail, longest, &mut (*out));
    };
}

// pkg/regex/teddy/batch.blood:543
#[cold]
pub fn teddy_scan_tail_all(
    mut t: &Teddy,
    mut data: &[u8],
    mut from: usize,
    mut longest: bool,
    mut out: &mut Vec<Span>,
) -> () {
    let mut tail: usize = from;
    while (tail < data.len()) {
        match teddy_scan(&(*t), data, tail, longest) {
            Some(mm) => {
                (*out).push(Span {
                    lo: mm.lo,
                    hi: mm.hi,
                });
                tail = mm.hi;
            }
            None => break,
        };
    }
}

// pkg/regex/teddy/batch.blood:559
pub fn fat_scan3_merged_all_u16(
    mut t: &Teddy,
    mut data: &[u8],
    mut longest: bool,
    mut out: &mut Vec<Span>,
) -> () {
    let mut starts: usize = ((data.len() - (*t).min_len) + 1usize);
    let mut a: &[u8] = (&(data)[(*t).tbl.c0..((*t).tbl.c0 + starts)]);
    let mut b: &[u8] = (&(data)[(*t).tbl.c1..((*t).tbl.c1 + starts)]);
    let mut c: &[u8] = (&(data)[(*t).tbl.c2..((*t).tbl.c2 + starts)]);
    let mut at: usize = 0usize;
    let mut min_start: usize = 0usize;
    let mut blob: &[u8] = (&((*t).blob)[0..((*t).blob).len()]);
    let mut offs: &[u32] = (&((*t).off)[0..((*t).off).len()]);
    let mut lens: &[u32] = (&((*t).len)[0..((*t).len).len()]);
    let mut idxs: &[u32] = (&((*t).first_idx)[0..((*t).first_idx).len()]);
    if (a.len() == starts) && (b.len() == starts) && (c.len() == starts) && (starts >= 32usize) {
        let mut lim32: usize = (starts - 32usize);
        let mut lo0: Lane<16> = (lo16((*t).tbl.lo0a) | lo16((*t).tbl.lo0b));
        let mut hi0: Lane<16> = (lo16((*t).tbl.hi0a) | lo16((*t).tbl.hi0b));
        let mut lo1: Lane<16> = (lo16((*t).tbl.lo1a) | lo16((*t).tbl.lo1b));
        let mut hi1: Lane<16> = (lo16((*t).tbl.hi1a) | lo16((*t).tbl.hi1b));
        let mut lo2: Lane<16> = (lo16((*t).tbl.lo2a) | lo16((*t).tbl.lo2b));
        let mut hi2: Lane<16> = (lo16((*t).tbl.hi2a) | lo16((*t).tbl.hi2b));
        let mut m0f: Lane<16> = Lane::<16>::splat(15u8);
        let mut sh4: Lane<16> = Lane::<16>::splat(4u8);
        let mut zero: Lane<16> = Lane::<16>::splat(0u8);
        if (starts >= 128usize) {
            let mut lim128: usize = (starts - 128usize);
            while (at <= lim128) {
                let mut v0a: Lane<16> = Lane::<16>::load(a, at);
                let mut v1a: Lane<16> = Lane::<16>::load(b, at);
                let mut v2a: Lane<16> = Lane::<16>::load(c, at);
                let mut ma: Lane<16> = ((((lo0).swizzle((v0a & m0f))
                    & (hi0).swizzle((v0a >> sh4)))
                    & ((lo1).swizzle((v1a & m0f)) & (hi1).swizzle((v1a >> sh4))))
                    & ((lo2).swizzle((v2a & m0f)) & (hi2).swizzle((v2a >> sh4))));
                let mut v0b: Lane<16> = Lane::<16>::load(a, (at + 16usize));
                let mut v1b: Lane<16> = Lane::<16>::load(b, (at + 16usize));
                let mut v2b: Lane<16> = Lane::<16>::load(c, (at + 16usize));
                let mut mb: Lane<16> = ((((lo0).swizzle((v0b & m0f))
                    & (hi0).swizzle((v0b >> sh4)))
                    & ((lo1).swizzle((v1b & m0f)) & (hi1).swizzle((v1b >> sh4))))
                    & ((lo2).swizzle((v2b & m0f)) & (hi2).swizzle((v2b >> sh4))));
                let mut v0c: Lane<16> = Lane::<16>::load(a, (at + 32usize));
                let mut v1c: Lane<16> = Lane::<16>::load(b, (at + 32usize));
                let mut v2c: Lane<16> = Lane::<16>::load(c, (at + 32usize));
                let mut mc: Lane<16> = ((((lo0).swizzle((v0c & m0f))
                    & (hi0).swizzle((v0c >> sh4)))
                    & ((lo1).swizzle((v1c & m0f)) & (hi1).swizzle((v1c >> sh4))))
                    & ((lo2).swizzle((v2c & m0f)) & (hi2).swizzle((v2c >> sh4))));
                let mut v0d: Lane<16> = Lane::<16>::load(a, (at + 48usize));
                let mut v1d: Lane<16> = Lane::<16>::load(b, (at + 48usize));
                let mut v2d: Lane<16> = Lane::<16>::load(c, (at + 48usize));
                let mut md: Lane<16> = ((((lo0).swizzle((v0d & m0f))
                    & (hi0).swizzle((v0d >> sh4)))
                    & ((lo1).swizzle((v1d & m0f)) & (hi1).swizzle((v1d >> sh4))))
                    & ((lo2).swizzle((v2d & m0f)) & (hi2).swizzle((v2d >> sh4))));
                let mut v0e: Lane<16> = Lane::<16>::load(a, (at + 64usize));
                let mut v1e: Lane<16> = Lane::<16>::load(b, (at + 64usize));
                let mut v2e: Lane<16> = Lane::<16>::load(c, (at + 64usize));
                let mut me: Lane<16> = ((((lo0).swizzle((v0e & m0f))
                    & (hi0).swizzle((v0e >> sh4)))
                    & ((lo1).swizzle((v1e & m0f)) & (hi1).swizzle((v1e >> sh4))))
                    & ((lo2).swizzle((v2e & m0f)) & (hi2).swizzle((v2e >> sh4))));
                let mut v0f: Lane<16> = Lane::<16>::load(a, (at + 80usize));
                let mut v1f: Lane<16> = Lane::<16>::load(b, (at + 80usize));
                let mut v2f: Lane<16> = Lane::<16>::load(c, (at + 80usize));
                let mut mf: Lane<16> = ((((lo0).swizzle((v0f & m0f))
                    & (hi0).swizzle((v0f >> sh4)))
                    & ((lo1).swizzle((v1f & m0f)) & (hi1).swizzle((v1f >> sh4))))
                    & ((lo2).swizzle((v2f & m0f)) & (hi2).swizzle((v2f >> sh4))));
                let mut v0g: Lane<16> = Lane::<16>::load(a, (at + 96usize));
                let mut v1g: Lane<16> = Lane::<16>::load(b, (at + 96usize));
                let mut v2g: Lane<16> = Lane::<16>::load(c, (at + 96usize));
                let mut mg: Lane<16> = ((((lo0).swizzle((v0g & m0f))
                    & (hi0).swizzle((v0g >> sh4)))
                    & ((lo1).swizzle((v1g & m0f)) & (hi1).swizzle((v1g >> sh4))))
                    & ((lo2).swizzle((v2g & m0f)) & (hi2).swizzle((v2g >> sh4))));
                let mut v0h: Lane<16> = Lane::<16>::load(a, (at + 112usize));
                let mut v1h: Lane<16> = Lane::<16>::load(b, (at + 112usize));
                let mut v2h: Lane<16> = Lane::<16>::load(c, (at + 112usize));
                let mut mh: Lane<16> = ((((lo0).swizzle((v0h & m0f))
                    & (hi0).swizzle((v0h >> sh4)))
                    & ((lo1).swizzle((v1h & m0f)) & (hi1).swizzle((v1h >> sh4))))
                    & ((lo2).swizzle((v2h & m0f)) & (hi2).swizzle((v2h >> sh4))));
                let mut anyv: Lane<16> = (((ma | mb) | (mc | md)) | ((me | mf) | (mg | mh)));
                if (((anyv).nev(zero)).bitmask() != 0u32) {
                    let mut ha: usize = ((((((ma).nev(zero)).bitmask() as usize)
                        | ((((mb).nev(zero)).bitmask() as usize) << 16usize))
                        | ((((mc).nev(zero)).bitmask() as usize) << 32usize))
                        | ((((md).nev(zero)).bitmask() as usize) << 48usize));
                    if (ha != 0usize) {
                        teddy_drain_all_mask_fast(
                            &(*t),
                            data,
                            blob,
                            &(offs),
                            &(lens),
                            &(idxs),
                            at,
                            ha,
                            longest,
                            &mut (min_start),
                            &mut (*out),
                        );
                    };
                    if (min_start < (at + 128usize)) {
                        let mut hb: usize = ((((((me).nev(zero)).bitmask() as usize)
                            | ((((mf).nev(zero)).bitmask() as usize) << 16usize))
                            | ((((mg).nev(zero)).bitmask() as usize) << 32usize))
                            | ((((mh).nev(zero)).bitmask() as usize) << 48usize));
                        if (hb != 0usize) {
                            teddy_drain_all_mask_fast(
                                &(*t),
                                data,
                                blob,
                                &(offs),
                                &(lens),
                                &(idxs),
                                (at + 64usize),
                                hb,
                                longest,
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
        if (starts >= 64usize) {
            let mut lim64: usize = (starts - 64usize);
            while (at <= lim64) {
                let mut v0a: Lane<16> = Lane::<16>::load(a, at);
                let mut v1a: Lane<16> = Lane::<16>::load(b, at);
                let mut v2a: Lane<16> = Lane::<16>::load(c, at);
                let mut ma: Lane<16> = ((((lo0).swizzle((v0a & m0f))
                    & (hi0).swizzle((v0a >> sh4)))
                    & ((lo1).swizzle((v1a & m0f)) & (hi1).swizzle((v1a >> sh4))))
                    & ((lo2).swizzle((v2a & m0f)) & (hi2).swizzle((v2a >> sh4))));
                let mut v0b: Lane<16> = Lane::<16>::load(a, (at + 16usize));
                let mut v1b: Lane<16> = Lane::<16>::load(b, (at + 16usize));
                let mut v2b: Lane<16> = Lane::<16>::load(c, (at + 16usize));
                let mut mb: Lane<16> = ((((lo0).swizzle((v0b & m0f))
                    & (hi0).swizzle((v0b >> sh4)))
                    & ((lo1).swizzle((v1b & m0f)) & (hi1).swizzle((v1b >> sh4))))
                    & ((lo2).swizzle((v2b & m0f)) & (hi2).swizzle((v2b >> sh4))));
                let mut v0c: Lane<16> = Lane::<16>::load(a, (at + 32usize));
                let mut v1c: Lane<16> = Lane::<16>::load(b, (at + 32usize));
                let mut v2c: Lane<16> = Lane::<16>::load(c, (at + 32usize));
                let mut mc: Lane<16> = ((((lo0).swizzle((v0c & m0f))
                    & (hi0).swizzle((v0c >> sh4)))
                    & ((lo1).swizzle((v1c & m0f)) & (hi1).swizzle((v1c >> sh4))))
                    & ((lo2).swizzle((v2c & m0f)) & (hi2).swizzle((v2c >> sh4))));
                let mut v0d: Lane<16> = Lane::<16>::load(a, (at + 48usize));
                let mut v1d: Lane<16> = Lane::<16>::load(b, (at + 48usize));
                let mut v2d: Lane<16> = Lane::<16>::load(c, (at + 48usize));
                let mut md: Lane<16> = ((((lo0).swizzle((v0d & m0f))
                    & (hi0).swizzle((v0d >> sh4)))
                    & ((lo1).swizzle((v1d & m0f)) & (hi1).swizzle((v1d >> sh4))))
                    & ((lo2).swizzle((v2d & m0f)) & (hi2).swizzle((v2d >> sh4))));
                if ((((ma | mb) | (mc | md)).nev(zero)).bitmask() != 0u32) {
                    let mut pm: usize = ((((((ma).nev(zero)).bitmask() as usize)
                        | ((((mb).nev(zero)).bitmask() as usize) << 16usize))
                        | ((((mc).nev(zero)).bitmask() as usize) << 32usize))
                        | ((((md).nev(zero)).bitmask() as usize) << 48usize));
                    teddy_drain_all_mask_fast(
                        &(*t),
                        data,
                        blob,
                        &(offs),
                        &(lens),
                        &(idxs),
                        at,
                        pm,
                        longest,
                        &mut (min_start),
                        &mut (*out),
                    );
                    if (min_start > (at + 64usize)) {
                        at = (min_start - 64usize);
                    };
                };
                at = (at + 64usize);
            }
        };
        while (at <= lim32) {
            let mut v0: Lane<16> = Lane::<16>::load(a, at);
            let mut v1: Lane<16> = Lane::<16>::load(b, at);
            let mut v2: Lane<16> = Lane::<16>::load(c, at);
            let mut m_lo: Lane<16> = ((((lo0).swizzle((v0 & m0f)) & (hi0).swizzle((v0 >> sh4)))
                & ((lo1).swizzle((v1 & m0f)) & (hi1).swizzle((v1 >> sh4))))
                & ((lo2).swizzle((v2 & m0f)) & (hi2).swizzle((v2 >> sh4))));
            let mut v0h: Lane<16> = Lane::<16>::load(a, (at + 16usize));
            let mut v1h: Lane<16> = Lane::<16>::load(b, (at + 16usize));
            let mut v2h: Lane<16> = Lane::<16>::load(c, (at + 16usize));
            let mut m_hi: Lane<16> = ((((lo0).swizzle((v0h & m0f)) & (hi0).swizzle((v0h >> sh4)))
                & ((lo1).swizzle((v1h & m0f)) & (hi1).swizzle((v1h >> sh4))))
                & ((lo2).swizzle((v2h & m0f)) & (hi2).swizzle((v2h >> sh4))));
            if (((m_lo | m_hi).nev(zero)).bitmask() != 0u32) {
                let mut pm: usize = ((((m_lo).nev(zero)).bitmask() as usize)
                    | ((((m_hi).nev(zero)).bitmask() as usize) << 16usize));
                teddy_drain_all_mask_fast(
                    &(*t),
                    data,
                    blob,
                    &(offs),
                    &(lens),
                    &(idxs),
                    at,
                    pm,
                    longest,
                    &mut (min_start),
                    &mut (*out),
                );
                if (min_start > (at + 32usize)) {
                    at = (min_start - 32usize);
                };
            };
            at = (at + 32usize);
        }
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_all(&(*t), data, tail, longest, &mut (*out));
    };
}

// pkg/regex/teddy/batch.blood:719
pub fn fat_scan3_merged_all_u32(
    mut t: &Teddy,
    mut data: &[u8],
    mut longest: bool,
    mut out: &mut Vec<Span>,
) -> () {
    let mut starts: usize = ((data.len() - (*t).min_len) + 1usize);
    let mut a: &[u8] = (&(data)[(*t).tbl.c0..((*t).tbl.c0 + starts)]);
    let mut b: &[u8] = (&(data)[(*t).tbl.c1..((*t).tbl.c1 + starts)]);
    let mut c: &[u8] = (&(data)[(*t).tbl.c2..((*t).tbl.c2 + starts)]);
    let mut at: usize = 0usize;
    let mut min_start: usize = 0usize;
    let mut blob: &[u8] = (&((*t).blob)[0..((*t).blob).len()]);
    let mut offs: &[u32] = (&((*t).off)[0..((*t).off).len()]);
    let mut lens: &[u32] = (&((*t).len)[0..((*t).len).len()]);
    let mut idxs: &[u32] = (&((*t).first_idx)[0..((*t).first_idx).len()]);
    if (a.len() == starts) && (b.len() == starts) && (c.len() == starts) && (starts >= 32usize) {
        let mut lo0: Lane<32> = (Lane::<32>((*t).tbl.lo0a) | Lane::<32>((*t).tbl.lo0b));
        let mut hi0: Lane<32> = (Lane::<32>((*t).tbl.hi0a) | Lane::<32>((*t).tbl.hi0b));
        let mut lo1: Lane<32> = (Lane::<32>((*t).tbl.lo1a) | Lane::<32>((*t).tbl.lo1b));
        let mut hi1: Lane<32> = (Lane::<32>((*t).tbl.hi1a) | Lane::<32>((*t).tbl.hi1b));
        let mut lo2: Lane<32> = (Lane::<32>((*t).tbl.lo2a) | Lane::<32>((*t).tbl.lo2b));
        let mut hi2: Lane<32> = (Lane::<32>((*t).tbl.hi2a) | Lane::<32>((*t).tbl.hi2b));
        let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
        let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
        let mut zero: Lane<32> = Lane::<32>::splat(0u8);
        if (starts >= 64usize) {
            let mut lim64: usize = (starts - 64usize);
            while (at <= lim64) {
                let mut v0a: Lane<32> = Lane::<32>::load(a, at);
                let mut v1a: Lane<32> = Lane::<32>::load(b, at);
                let mut v2a: Lane<32> = Lane::<32>::load(c, at);
                let mut ma: Lane<32> = ((((lo0).swizzle((v0a & m0f))
                    & (hi0).swizzle((v0a >> sh4)))
                    & ((lo1).swizzle((v1a & m0f)) & (hi1).swizzle((v1a >> sh4))))
                    & ((lo2).swizzle((v2a & m0f)) & (hi2).swizzle((v2a >> sh4))));
                let mut v0b: Lane<32> = Lane::<32>::load(a, (at + 32usize));
                let mut v1b: Lane<32> = Lane::<32>::load(b, (at + 32usize));
                let mut v2b: Lane<32> = Lane::<32>::load(c, (at + 32usize));
                let mut mb: Lane<32> = ((((lo0).swizzle((v0b & m0f))
                    & (hi0).swizzle((v0b >> sh4)))
                    & ((lo1).swizzle((v1b & m0f)) & (hi1).swizzle((v1b >> sh4))))
                    & ((lo2).swizzle((v2b & m0f)) & (hi2).swizzle((v2b >> sh4))));
                if (((ma | mb).nev(zero)).bitmask() != 0u32) {
                    let mut pm: usize = ((((ma).nev(zero)).bitmask() as usize)
                        | ((((mb).nev(zero)).bitmask() as usize) << 32usize));
                    if std_os_macos() {
                        teddy_drain_all_mask_fast(
                            &(*t),
                            data,
                            blob,
                            &(offs),
                            &(lens),
                            &(idxs),
                            at,
                            pm,
                            longest,
                            &mut (min_start),
                            &mut (*out),
                        );
                    } else {
                        teddy_drain_all_mask_cold(
                            &(*t),
                            data,
                            blob,
                            &(offs),
                            &(lens),
                            &(idxs),
                            at,
                            pm,
                            longest,
                            &mut (min_start),
                            &mut (*out),
                        );
                    };
                    at = if (min_start > (at + 64usize)) {
                        min_start
                    } else {
                        (at + 64usize)
                    };
                    continue;
                };
                at = (at + 64usize);
            }
        };
        if (starts > at) && ((starts - at) >= 32usize) {
            let mut v0: Lane<32> = Lane::<32>::load(a, at);
            let mut v1: Lane<32> = Lane::<32>::load(b, at);
            let mut v2: Lane<32> = Lane::<32>::load(c, at);
            let mut m: Lane<32> = ((((lo0).swizzle((v0 & m0f)) & (hi0).swizzle((v0 >> sh4)))
                & ((lo1).swizzle((v1 & m0f)) & (hi1).swizzle((v1 >> sh4))))
                & ((lo2).swizzle((v2 & m0f)) & (hi2).swizzle((v2 >> sh4))));
            if (((m).nev(zero)).bitmask() != 0u32) {
                let mut pm: usize = (((m).nev(zero)).bitmask() as usize);
                if std_os_macos() {
                    teddy_drain_all_mask_fast(
                        &(*t),
                        data,
                        blob,
                        &(offs),
                        &(lens),
                        &(idxs),
                        at,
                        pm,
                        longest,
                        &mut (min_start),
                        &mut (*out),
                    );
                } else {
                    teddy_drain_all_mask_cold(
                        &(*t),
                        data,
                        blob,
                        &(offs),
                        &(lens),
                        &(idxs),
                        at,
                        pm,
                        longest,
                        &mut (min_start),
                        &mut (*out),
                    );
                };
            };
            at = (at + 32usize);
        };
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_all(&(*t), data, tail, longest, &mut (*out));
    };
}

// pkg/regex/teddy/batch.blood:792
pub fn teddy_find_all_spans_into(
    mut t: &Teddy,
    mut data: &[u8],
    mut longest: bool,
    mut out: &mut Vec<Span>,
) -> () {
    if (data.len() < (*t).min_len) {
        return ();
    };
    if (*t).tbl.two_byte {
        if !((*t).tbl.inline_c2) {
            if !((*t).fat) && (((data.len() - (*t).min_len) + 1usize) >= 64usize) {
                slim_scan2_all(&(*t), data, longest, &mut (*out));
                return ();
            };
            if (*t).fat && (((data.len() - (*t).min_len) + 1usize) >= 32usize) {
                if ((*t).count <= 12usize) && (*t).tbl.has_c2 && !((*t).fold) {
                    if std_os_macos() {
                        fat_scan3_merged_all_u16(&(*t), data, longest, &mut (*out));
                    } else {
                        fat_scan3_merged_all_u32(&(*t), data, longest, &mut (*out));
                    };
                } else if std_os_macos() {
                    fat_scan2_all_u16(&(*t), data, longest, &mut (*out));
                } else {
                    fat_scan2_all_u32(&(*t), data, longest, &mut (*out));
                };
                return ();
            };
        } else if (*t).fat && (((data.len() - (*t).min_len) + 1usize) >= 32usize) {
            if std_os_macos() {
                if ((*t).count <= 12usize) && (*t).tbl.has_c2 && !((*t).fold) {
                    fat_scan3_merged_all_u16(&(*t), data, longest, &mut (*out));
                } else {
                    fat_scan3_inline_all_u16(&(*t), data, longest, &mut (*out));
                };
            } else {
                fat_scan3_inline_all_u32(&(*t), data, longest, &mut (*out));
            };
            return ();
        };
    };
    let mut at: usize = 0usize;
    while (at < data.len()) {
        match teddy_scan(&(*t), data, at, longest) {
            Some(mm) => {
                (*out).push(Span {
                    lo: mm.lo,
                    hi: mm.hi,
                });
                at = mm.hi;
            }
            None => break,
        };
    }
}

// pkg/regex/teddy/batch.blood:831
pub fn slim_scan2_all_pure(
    mut t: &Teddy,
    mut data: &[u8],
    mut longest: bool,
    mut out: &mut Vec<Span>,
) -> () {
    let mut starts: usize = ((data.len() - (*t).min_len) + 1usize);
    let mut a: &[u8] = (&(data)[(*t).tbl.c0..((*t).tbl.c0 + starts)]);
    let mut b: &[u8] = (&(data)[(*t).tbl.c1..((*t).tbl.c1 + starts)]);
    let mut at: usize = 0usize;
    let mut min_start: usize = 0usize;
    let mut blob: &[u8] = (&((*t).blob)[0..((*t).blob).len()]);
    let mut offs: &[u32] = (&((*t).off)[0..((*t).off).len()]);
    let mut lens: &[u32] = (&((*t).len)[0..((*t).len).len()]);
    let mut idxs: &[u32] = (&((*t).first_idx)[0..((*t).first_idx).len()]);
    if (a.len() == starts) && (b.len() == starts) && (starts >= 64usize) {
        let mut lim64: usize = (starts - 64usize);
        let mut fp: usize = 0usize;
        let mut lo0: Lane<32> = Lane::<32>((*t).tbl.lo0a);
        let mut hi0: Lane<32> = Lane::<32>((*t).tbl.hi0a);
        let mut lo1: Lane<32> = Lane::<32>((*t).tbl.lo1a);
        let mut hi1: Lane<32> = Lane::<32>((*t).tbl.hi1a);
        let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
        let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
        let mut z: Lane<32> = Lane::<32>::splat(0u8);
        while (at <= lim64) {
            let mut v0a: Lane<32> = Lane::<32>::load(a, at);
            let mut v1a: Lane<32> = Lane::<32>::load(b, at);
            let mut ma: Lane<32> = (((lo0).swizzle((v0a & m0f)) & (hi0).swizzle((v0a >> sh4)))
                & ((lo1).swizzle((v1a & m0f)) & (hi1).swizzle((v1a >> sh4))));
            let mut v0b: Lane<32> = Lane::<32>::load(a, (at + 32usize));
            let mut v1b: Lane<32> = Lane::<32>::load(b, (at + 32usize));
            let mut mb: Lane<32> = (((lo0).swizzle((v0b & m0f)) & (hi0).swizzle((v0b >> sh4)))
                & ((lo1).swizzle((v1b & m0f)) & (hi1).swizzle((v1b >> sh4))));
            if (((ma | mb).nev(z)).bitmask() != 0u32) {
                let mut pm: usize = ((((ma).nev(z)).bitmask() as usize)
                    | ((((mb).nev(z)).bitmask() as usize) << 32usize));
                let mut prev_len: usize = (*out).len();
                teddy_drain_all_mask_cold(
                    &(*t),
                    data,
                    blob,
                    &(offs),
                    &(lens),
                    &(idxs),
                    at,
                    pm,
                    longest,
                    &mut (min_start),
                    &mut (*out),
                );
                let mut cands: usize = ((pm).count_ones() as usize);
                let mut added: usize = ((*out).len() - prev_len);
                if (cands > added) {
                    fp += (cands - added);
                } else if (fp > 0usize) {
                    fp -= 1usize;
                };
                let mut next_at: usize = if (min_start > (at + 64usize)) {
                    min_start
                } else {
                    (at + 64usize)
                };
                if (fp >= 16usize)
                    && ((fp * 2048usize) >= next_at)
                    && ((*t).min_len >= 3usize)
                    && (starts > next_at)
                    && ((starts - next_at) >= 128usize)
                {
                    slim_scan_wide_all_from(&(*t), data, next_at, min_start, longest, &mut (*out));
                    return ();
                };
                at = (next_at - 64usize);
            };
            at += 64usize;
        }
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_all(&(*t), data, tail, longest, &mut (*out));
    };
}

// pkg/regex/teddy/batch.blood:867
pub fn teddy_find_all_spans_into_pure(
    mut t: &Teddy,
    mut data: &[u8],
    mut longest: bool,
    mut out: &mut Vec<Span>,
) -> () {
    if (data.len() < (*t).min_len) {
        return ();
    };
    if (*t).tbl.two_byte
        && !((*t).tbl.inline_c2)
        && !((*t).fat)
        && (((data.len() - (*t).min_len) + 1usize) >= 64usize)
    {
        slim_scan2_all_pure(&(*t), data, longest, &mut (*out));
        return ();
    };
    if (*t).tbl.two_byte
        && (*t).tbl.inline_c2
        && (*t).fat
        && (((data.len() - (*t).min_len) + 1usize) >= 32usize)
    {
        fat_scan3_inline_all_u32(&(*t), data, longest, &mut (*out));
        return ();
    };
    if (*t).tbl.two_byte
        && !((*t).tbl.inline_c2)
        && (*t).fat
        && (((data.len() - (*t).min_len) + 1usize) >= 32usize)
    {
        if ((*t).count <= 12usize) && (*t).tbl.has_c2 && !((*t).fold) {
            fat_scan3_merged_all_u16(&(*t), data, longest, &mut (*out));
        } else {
            fat_scan2_all_u16(&(*t), data, longest, &mut (*out));
        };
        return ();
    };
    let mut at: usize = 0usize;
    while (at < data.len()) {
        match teddy_scan(&(*t), data, at, longest) {
            Some(mm) => {
                (*out).push(Span {
                    lo: mm.lo,
                    hi: mm.hi,
                });
                at = mm.hi;
            }
            None => break,
        };
    }
}
