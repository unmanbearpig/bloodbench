// Ported from pkg/regex/teddy/prefilter.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/teddy/prefilter.blood:9
#[cold]
pub fn teddy_drain_pf_mask_cold(
    mut m: &Matcher,
    mut t: &Teddy,
    mut data: &[u8],
    mut blob: &[u8],
    mut offs: &[u32],
    mut lens: &[u32],
    mut idxs: &[u32],
    mut base: usize,
    mut mask_in: usize,
    mut min_start: &mut usize,
    mut out: &mut Vec<Span>,
) -> Option<usize> {
    let mut mask: usize = mask_in;
    while (mask != 0usize) {
        let mut cand: usize = (base + ((mask).trailing_zeros() as usize));
        if (cand >= (*min_start)) && (cand < data.len()) {
            let mut b0: usize = ((data)[cand] as usize);
            let mut lo_i: usize = (((*t).first_off)[b0] as usize);
            let mut hi_i: usize = (((*t).first_off)[(b0 + 1usize)] as usize);
            let mut hit_lit: bool = false;
            if (lo_i < hi_i)
                && ((*m).word_start == 2usize)
                && (cand > 0usize)
                && (b0 < 128usize)
                && (((*m).fwd.direct).len() >= 1024usize)
            {
                if (((*m).fwd.direct)[(512usize + b0)] == DDEAD_ENTRY)
                    && match_prev_word_bytes(&(*m), data, cand)
                {
                    lo_i = hi_i;
                };
            };
            let mut rem: usize = (data.len() - cand);
            let mut j: usize = lo_i;
            while (j < hi_i) {
                let mut pat: usize = ((idxs)[j] as usize);
                let mut nlen: usize = ((lens)[pat] as usize);
                if (nlen <= rem)
                    && teddy_eq_at(data, cand, blob, ((offs)[pat] as usize), nlen, (*t).fold)
                {
                    hit_lit = true;
                    break;
                };
                j = (j + 1usize);
            }
            if hit_lit {
                match teddy_pf_verify_fwd(&(*m), data, cand) {
                    FwdStep::Overflow => return Some(cand),
                    FwdStep::Match { value: hi } => {
                        (*out).push(Span { lo: cand, hi: hi });
                        (*min_start) = hi;
                    }
                    FwdStep::NoMatch => (),
                };
            };
        };
        mask = (mask).clear_lowest();
    }
    None
}

// pkg/regex/teddy/prefilter.blood:54
#[cold]
pub fn teddy_scan_tail_pf_all(
    mut m: &Matcher,
    mut t: &Teddy,
    mut data: &[u8],
    mut from: usize,
    mut out: &mut Vec<Span>,
) -> usize {
    let mut tail: usize = from;
    while (tail < data.len()) {
        match teddy_scan(&(*t), data, tail, false) {
            Some(mm) => {
                match teddy_pf_verify_fwd(&(*m), data, mm.lo) {
                    FwdStep::Overflow => return mm.lo,
                    FwdStep::Match { value: hi } => {
                        (*out).push(Span { lo: mm.lo, hi: hi });
                        tail = hi;
                    }
                    FwdStep::NoMatch => {
                        let mut w: usize = match_utf8(data, mm.lo);
                        tail = (mm.lo + (if (w == 0usize) { 1usize } else { w }));
                    }
                };
            }
            None => break,
        };
    }
    (data.len() + 1usize)
}

// pkg/regex/teddy/prefilter.blood:79
#[cold]
pub fn slim_scan3_pf_all_from(
    mut m: &Matcher,
    mut t: &Teddy,
    mut data: &[u8],
    mut start_at: usize,
    mut start_min: usize,
    mut out: &mut Vec<Span>,
) -> usize {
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
    if (starts >= 64usize) && (at <= (starts - 64usize)) {
        let mut lim64: usize = (starts - 64usize);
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
        if (a.len() == starts) && (b.len() == starts) && (c.len() == starts) {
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
                    if let Some(bail) = (teddy_drain_pf_mask_cold(
                        &(*m),
                        &(*t),
                        data,
                        blob,
                        &(offs),
                        &(lens),
                        &(idxs),
                        at,
                        pm,
                        &mut (min_start),
                        &mut (*out),
                    )) {
                        return bail;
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
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_pf_all(&(*m), &(*t), data, tail, &mut (*out))
    } else {
        (data.len() + 1usize)
    }
}

// pkg/regex/teddy/prefilter.blood:132
pub fn slim_scan2_pf_all(
    mut m: &Matcher,
    mut t: &Teddy,
    mut data: &[u8],
    mut out: &mut Vec<Span>,
) -> usize {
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
                if let Some(bail) = (teddy_drain_pf_mask_cold(
                    &(*m),
                    &(*t),
                    data,
                    blob,
                    &(offs),
                    &(lens),
                    &(idxs),
                    at,
                    pm,
                    &mut (min_start),
                    &mut (*out),
                )) {
                    return bail;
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
                if (fp >= 16usize)
                    && ((fp * 1024usize) >= next_at)
                    && ((*t).min_len >= 3usize)
                    && (starts > next_at)
                    && ((starts - next_at) >= 64usize)
                {
                    return slim_scan3_pf_all_from(
                        &(*m),
                        &(*t),
                        data,
                        next_at,
                        min_start,
                        &mut (*out),
                    );
                };
                at = next_at;
                continue;
            };
            at = (at + 64usize);
        }
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_pf_all(&(*m), &(*t), data, tail, &mut (*out))
    } else {
        (data.len() + 1usize)
    }
}

// pkg/regex/teddy/prefilter.blood:183
pub fn fat_scan3_merged_pf_all_u32(
    mut m: &Matcher,
    mut t: &Teddy,
    mut data: &[u8],
    mut out: &mut Vec<Span>,
) -> usize {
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
                    if let Some(bail) = (teddy_drain_pf_mask_cold(
                        &(*m),
                        &(*t),
                        data,
                        blob,
                        &(offs),
                        &(lens),
                        &(idxs),
                        at,
                        pm,
                        &mut (min_start),
                        &mut (*out),
                    )) {
                        return bail;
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
            let mut mk: Lane<32> = ((((lo0).swizzle((v0 & m0f)) & (hi0).swizzle((v0 >> sh4)))
                & ((lo1).swizzle((v1 & m0f)) & (hi1).swizzle((v1 >> sh4))))
                & ((lo2).swizzle((v2 & m0f)) & (hi2).swizzle((v2 >> sh4))));
            if (((mk).nev(zero)).bitmask() != 0u32) {
                let mut pm: usize = (((mk).nev(zero)).bitmask() as usize);
                if let Some(bail) = (teddy_drain_pf_mask_cold(
                    &(*m),
                    &(*t),
                    data,
                    blob,
                    &(offs),
                    &(lens),
                    &(idxs),
                    at,
                    pm,
                    &mut (min_start),
                    &mut (*out),
                )) {
                    return bail;
                };
            };
            at = (at + 32usize);
        };
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_pf_all(&(*m), &(*t), data, tail, &mut (*out))
    } else {
        (data.len() + 1usize)
    }
}

// pkg/regex/teddy/prefilter.blood:247
pub fn fat_scan2_pf_all_u32(
    mut m: &Matcher,
    mut t: &Teddy,
    mut data: &[u8],
    mut out: &mut Vec<Span>,
) -> usize {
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
                if let Some(bail) = (teddy_drain_pf_mask_cold(
                    &(*m),
                    &(*t),
                    data,
                    blob,
                    &(offs),
                    &(lens),
                    &(idxs),
                    at,
                    pm,
                    &mut (min_start),
                    &mut (*out),
                )) {
                    return bail;
                };
                at = if (min_start > (at + 32usize)) {
                    min_start
                } else {
                    (at + 32usize)
                };
                continue;
            };
            at = (at + 32usize);
        }
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_pf_all(&(*m), &(*t), data, tail, &mut (*out))
    } else {
        (data.len() + 1usize)
    }
}

// pkg/regex/teddy/prefilter.blood:291
pub fn fat_scan3_inline_pf_all_u32(
    mut m: &Matcher,
    mut t: &Teddy,
    mut data: &[u8],
    mut out: &mut Vec<Span>,
) -> usize {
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
                if let Some(bail) = (teddy_drain_pf_mask_cold(
                    &(*m),
                    &(*t),
                    data,
                    blob,
                    &(offs),
                    &(lens),
                    &(idxs),
                    at,
                    pm,
                    &mut (min_start),
                    &mut (*out),
                )) {
                    return bail;
                };
                at = if (min_start > (at + 32usize)) {
                    min_start
                } else {
                    (at + 32usize)
                };
                continue;
            };
            at = (at + 32usize);
        }
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_pf_all(&(*m), &(*t), data, tail, &mut (*out))
    } else {
        (data.len() + 1usize)
    }
}

// pkg/regex/teddy/prefilter.blood:347
pub fn fat_scan2_pf_all_u16(
    mut m: &Matcher,
    mut t: &Teddy,
    mut data: &[u8],
    mut out: &mut Vec<Span>,
) -> usize {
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
                if let Some(bail) = (teddy_drain_pf_mask_cold(
                    &(*m),
                    &(*t),
                    data,
                    blob,
                    &(offs),
                    &(lens),
                    &(idxs),
                    at,
                    pm,
                    &mut (min_start),
                    &mut (*out),
                )) {
                    return bail;
                };
                at = if (min_start > (at + 32usize)) {
                    min_start
                } else {
                    (at + 32usize)
                };
                continue;
            };
            at = (at + 32usize);
        }
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_pf_all(&(*m), &(*t), data, tail, &mut (*out))
    } else {
        (data.len() + 1usize)
    }
}

// pkg/regex/teddy/prefilter.blood:398
pub fn fat_scan3_merged_pf_all_u16(
    mut m: &Matcher,
    mut t: &Teddy,
    mut data: &[u8],
    mut out: &mut Vec<Span>,
) -> usize {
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
                if let Some(bail) = (teddy_drain_pf_mask_cold(
                    &(*m),
                    &(*t),
                    data,
                    blob,
                    &(offs),
                    &(lens),
                    &(idxs),
                    at,
                    pm,
                    &mut (min_start),
                    &mut (*out),
                )) {
                    return bail;
                };
                at = if (min_start > (at + 32usize)) {
                    min_start
                } else {
                    (at + 32usize)
                };
                continue;
            };
            at = (at + 32usize);
        }
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_pf_all(&(*m), &(*t), data, tail, &mut (*out))
    } else {
        (data.len() + 1usize)
    }
}

// pkg/regex/teddy/prefilter.blood:448
pub fn fat_scan3_inline_pf_all_u16(
    mut m: &Matcher,
    mut t: &Teddy,
    mut data: &[u8],
    mut out: &mut Vec<Span>,
) -> usize {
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
                if let Some(bail) = (teddy_drain_pf_mask_cold(
                    &(*m),
                    &(*t),
                    data,
                    blob,
                    &(offs),
                    &(lens),
                    &(idxs),
                    at,
                    pm,
                    &mut (min_start),
                    &mut (*out),
                )) {
                    return bail;
                };
                at = if (min_start > (at + 32usize)) {
                    min_start
                } else {
                    (at + 32usize)
                };
                continue;
            };
            at = (at + 32usize);
        }
    };
    let mut tail: usize = if (min_start > at) { min_start } else { at };
    if (tail < data.len()) {
        teddy_scan_tail_pf_all(&(*m), &(*t), data, tail, &mut (*out))
    } else {
        (data.len() + 1usize)
    }
}

// pkg/regex/teddy/prefilter.blood:480
pub fn teddy_find_all_pf_into(
    mut m: &Matcher,
    mut t: &Teddy,
    mut data: &[u8],
    mut out: &mut Vec<Span>,
) -> usize {
    if (data.len() < (*t).min_len) {
        return (data.len() + 1usize);
    };
    if (((*m).fwd.accepts)[1] != 0usize) {
        return 0usize;
    };
    if ((*m).word_start != 1usize)
        && ((((*m).word_start != 2usize) || (((*m).fwd.accepts).len() < 3usize))
            || (((*m).fwd.accepts)[2] != 0usize))
    {
        return 0usize;
    };
    if (*t).tbl.two_byte {
        if !((*t).tbl.inline_c2) {
            if !((*t).fat) && (((data.len() - (*t).min_len) + 1usize) >= 64usize) {
                return slim_scan2_pf_all(&(*m), &(*t), data, &mut (*out));
            };
            if (*t).fat && (((data.len() - (*t).min_len) + 1usize) >= 32usize) {
                if ((*t).count <= 12usize) && (*t).tbl.has_c2 && !((*t).fold) {
                    if std_os_macos() {
                        return fat_scan3_merged_pf_all_u16(&(*m), &(*t), data, &mut (*out));
                    };
                    return fat_scan3_merged_pf_all_u32(&(*m), &(*t), data, &mut (*out));
                };
                if std_os_macos() {
                    return fat_scan2_pf_all_u16(&(*m), &(*t), data, &mut (*out));
                };
                return fat_scan2_pf_all_u32(&(*m), &(*t), data, &mut (*out));
            };
        } else if (*t).fat && (((data.len() - (*t).min_len) + 1usize) >= 32usize) {
            if std_os_macos() {
                if ((*t).count <= 12usize) && (*t).tbl.has_c2 && !((*t).fold) {
                    return fat_scan3_merged_pf_all_u16(&(*m), &(*t), data, &mut (*out));
                };
                return fat_scan3_inline_pf_all_u16(&(*m), &(*t), data, &mut (*out));
            };
            return fat_scan3_inline_pf_all_u32(&(*m), &(*t), data, &mut (*out));
        };
    };
    teddy_scan_tail_pf_all(&(*m), &(*t), data, 0usize, &mut (*out))
}
