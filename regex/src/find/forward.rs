// Ported from pkg/regex/find/forward.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/find/forward.blood:7
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum FwdStep {
    NoMatch,
    Overflow,
    Match { value: usize },
}

// pkg/regex/find/forward.blood:14
#[inline(always)]
pub fn fwd_step_of(mut best: Option<usize>) -> FwdStep {
    match best {
        Some(pos) => FwdStep::Match { value: pos },
        None => FwdStep::NoMatch,
    }
}

// pkg/regex/find/forward.blood:21
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct WideStep {
    pub width: usize,
    pub cls: usize,
}

// pkg/regex/find/forward.blood:27
#[inline]
pub fn match_accept(
    mut m: &Matcher,
    mut acc: usize,
    mut st: usize,
    mut is_un: bool,
    mut d: &[u8],
    mut at: usize,
) -> bool {
    if (at >= d.len()) {
        return ((acc & (1usize << ((*m).stride & 63))) != 0);
    };
    let mut b: u8 = (d)[at];
    if (b < 128u8) {
        return ((acc & (1usize << ((((*m).alphabet.ascii)[(b as usize)] as usize) & 63))) != 0);
    };
    let mut ws: WideStep = match_wide_step(&(*m), d, at);
    if (ws.width != 0) {
        ((acc & (1usize << (ws.cls & 63))) != 0)
    } else if is_un {
        inv_allows(&((*m).un.inv), st)
    } else {
        inv_allows(&((*m).inv), st)
    }
}

// pkg/regex/find/forward.blood:43
#[cold]
pub fn match_prev_word_wide(mut m: &Matcher, mut d: &[u8], mut pos: usize) -> bool {
    let mut p: usize = (pos - 1usize);
    let mut back: usize = 0usize;
    while (p > 0usize) && (back < 3usize) && (((d)[p] & 192u8) == 128u8) {
        p = (p - 1usize);
        back = (back + 1usize);
    }
    let mut b: u8 = (d)[p];
    if (b < 128u8) {
        if ((p + 1usize) != pos) {
            if (*m).ill_prev_word {
                return true;
            };
            if !((*m).word_uni) {
                return false;
            };
        };
        ((((*m).word_mask >> ((((*m).alphabet.ascii)[(b as usize)] as usize) & 63usize)) & 1usize)
            != 0usize)
    } else {
        let mut ws: WideStep = match_wide_step(&(*m), d, p);
        if ((ws.width == 0usize) || ((p + ws.width) > pos)) {
            return (*m).ill_prev_word;
        };
        if ((p + ws.width) != pos) {
            if (*m).ill_prev_word {
                return true;
            };
            if !((*m).word_uni) {
                return false;
            };
        };
        ((((*m).word_mask >> (ws.cls & 63usize)) & 1usize) != 0usize)
    }
}

// pkg/regex/find/forward.blood:67
#[inline(always)]
pub fn match_prev_word_bytes(mut m: &Matcher, mut d: &[u8], mut pos: usize) -> bool {
    if (((pos == 0usize) || ((*m).word_mask == 0usize)) || (pos > d.len())) {
        return false;
    };
    let mut b: u8 = (d)[(pos - 1usize)];
    if (b < 128u8) {
        return ((((*m).word_mask >> ((((*m).alphabet.ascii)[(b as usize)] as usize) & 63usize))
            & 1usize)
            != 0usize);
    };
    match_prev_word_wide(&(*m), d, pos)
}

// pkg/regex/find/forward.blood:77
#[cold]
pub fn align_utf8_ceil_slow(mut d: &[u8], mut from: usize) -> usize {
    let mut p: usize = (from - 1);
    let mut back: usize = 0;
    while (p > 0) && (back < 2) && (((d)[p] & 192u8) == 128u8) {
        p = (p - 1);
        back = (back + 1);
    }
    let mut w: usize = match_utf8(d, p);
    if (w > (from - p)) { (p + w) } else { from }
}

// pkg/regex/find/forward.blood:93
#[inline(always)]
pub fn align_utf8_ceil(mut d: &[u8], mut from: usize) -> usize {
    if (((from == 0) || (from >= d.len())) || (((d)[from] & 192u8) != 128u8)) {
        return from;
    };
    align_utf8_ceil_slow(d, from)
}

// pkg/regex/find/forward.blood:103
#[inline]
pub fn match_utf8(mut d: &[u8], mut at: usize) -> usize {
    let mut b: u8 = (d)[at];
    if (b < 128u8) {
        return 1;
    };
    if ((b < 194u8) || (b > 244u8)) {
        return 0;
    };
    let mut width: usize = if (b < 224u8) {
        2
    } else if (b < 240u8) {
        3
    } else {
        4
    };
    if (width > (d.len() - at)) {
        return 0;
    };
    let mut c: u8 = (d)[(at + 1)];
    let mut lo: u8 = if (b == 224u8) {
        160u8
    } else if (b == 240u8) {
        144u8
    } else {
        128u8
    };
    let mut hi: u8 = if (b == 237u8) {
        159u8
    } else if (b == 244u8) {
        143u8
    } else {
        191u8
    };
    if ((c < lo) || (c > hi)) {
        return 0;
    };
    if (width >= 3) && (((d)[(at + 2)] & 192u8) != 128u8) {
        return 0;
    };
    if (width == 4) && (((d)[(at + 3)] & 192u8) != 128u8) {
        return 0;
    };
    width
}

// pkg/regex/find/forward.blood:120
pub fn match_wide_step(mut m: &Matcher, mut d: &[u8], mut at: usize) -> WideStep {
    let mut b0: u8 = (d)[at];
    if (b0 >= 194u8) && (b0 <= 223u8) && ((at + 1usize) < d.len()) {
        let mut b1: u8 = (d)[(at + 1usize)];
        if ((b1 & 192u8) == 128u8) {
            if (((*m).alphabet.pages).len() == 0usize) {
                return WideStep {
                    width: 2usize,
                    cls: (((*m).alphabet.cells)[0] as usize),
                };
            };
            let mut sc: usize = ((((b0 & 31u8) as usize) << 6usize) | ((b1 & 63u8) as usize));
            return WideStep {
                width: 2usize,
                cls: (((*m).alphabet.cells)[(((((*m).alphabet.pages)[(sc >> 8usize)] as usize)
                    << 8usize)
                    | (sc & 255usize))] as usize),
            };
        };
    };
    let mut width: usize = match_utf8(d, at);
    if (width < 2) {
        if !((*m).alphabet.raw_ill) {
            return WideStep { width: 0, cls: 0 };
        };
        if (((*m).alphabet.pages).len() == 0) {
            return WideStep {
                width: 1,
                cls: (((*m).alphabet.cells)[0] as usize),
            };
        };
        let mut sc: usize = (0xdc00 + ((d)[at] as usize));
        return WideStep {
            width: 1,
            cls: (((*m).alphabet.cells)
                [(((((*m).alphabet.pages)[(sc >> 8)] as usize) << 8) | (sc & 255))]
                as usize),
        };
    };
    if (((*m).alphabet.pages).len() == 0) {
        return WideStep {
            width: width,
            cls: (((*m).alphabet.cells)[0] as usize),
        };
    };
    let mut b: u8 = (d)[at];
    let mut c1: usize = (((d)[(at + 1)] & 63u8) as usize);
    let mut sc: usize = if (width == 2) {
        ((((b & 31u8) as usize) << 6) | c1)
    } else if (width == 3) {
        (((((b & 15u8) as usize) << 12) | (c1 << 6)) | (((d)[(at + 2)] & 63u8) as usize))
    } else {
        ((((((b & 7u8) as usize) << 18) | (c1 << 12)) | ((((d)[(at + 2)] & 63u8) as usize) << 6))
            | (((d)[(at + 3)] & 63u8) as usize))
    };
    WideStep {
        width: width,
        cls: (((*m).alphabet.cells)
            [(((((*m).alphabet.pages)[(sc >> 8)] as usize) << 8) | (sc & 255))]
            as usize),
    }
}

// pkg/regex/find/forward.blood:150
pub const DEAD_CK_SLOTS: usize = 1024usize;

// pkg/regex/find/forward.blood:151
pub const DEAD_CK_MASK: usize = 1023usize;

// pkg/regex/find/forward.blood:152
pub const DEAD_CK_MIN_SHIFT: u32 = 4u32;

// pkg/regex/find/forward.blood:153
pub const DEAD_CK_MAX_SHIFT: u32 = 20u32;

// pkg/regex/find/forward.blood:154
pub const DEAD_CK_ST_BITS: usize = 24usize;

// pkg/regex/find/forward.blood:155
pub const DEAD_CK_ST_LIMIT: u32 = (1u32 << 24u32);

// pkg/regex/find/forward.blood:156
pub const DEAD_CK_POS_LIMIT: usize = ((1usize << 40usize) - 1usize);

// pkg/regex/find/forward.blood:157
pub const DEAD_CK_TRIGGER: usize = 512usize;

// pkg/regex/find/forward.blood:161
#[cold]
pub fn dead_tail_record(
    mut m: &Matcher,
    mut d: &[u8],
    mut lo: usize,
    mut best: usize,
    mut ck_shift: u32,
    mut dead_ck: &mut [usize],
) -> () {
    if (dead_ck.len() != DEAD_CK_SLOTS) {
        return ();
    };
    let mut trans: &[u32] = (&((*m).fwd.trans)[0..((*m).fwd.trans).len()]);
    let mut tmask: usize = (trans.len() - 1usize);
    if ((trans.len() == 0usize) || ((trans.len() & tmask) != 0usize)) {
        return ();
    };
    let mut stride_shift: usize = ((ck_shift as usize) & 31usize);
    let mut stride_mask: usize = ((1usize << stride_shift) - 1usize);
    let mut shift: u32 = (((*m).fwd.shift as u32) & 31u32);
    let mut init: usize = if ((*m).word_start != 1usize) && match_prev_word_bytes(&(*m), d, lo) {
        (*m).word_start
    } else {
        1usize
    };
    let mut st: u32 = (((init as u32) << shift) & STATE_MASK);
    let mut p: usize = lo;
    while (p < d.len()) {
        if (p >= best) && ((p & stride_mask) == 0usize) {
            let mut p_key: usize = (p >> stride_shift);
            if (st < DEAD_CK_ST_LIMIT) && (p_key < DEAD_CK_POS_LIMIT) {
                (dead_ck)[(p_key & DEAD_CK_MASK)] =
                    (((p_key + 1usize) << DEAD_CK_ST_BITS) | (st as usize));
            };
        };
        let mut b: u8 = (d)[p];
        if (b < 128u8) {
            let mut e: u32 =
                (trans)[(((st as usize) + (((*m).alphabet.ascii)[(b as usize)] as usize)) & tmask)];
            if (e == 0u32) {
                return ();
            };
            st = (e & STATE_MASK);
            p = (p + 1usize);
        } else {
            let mut ws: WideStep = match_wide_step(&(*m), d, p);
            if (ws.width == 0usize) {
                return ();
            };
            let mut e: u32 = (trans)[(((st as usize) + ws.cls) & tmask)];
            if (e == 0u32) {
                return ();
            };
            st = (e & STATE_MASK);
            p = (p + ws.width);
        };
    }
}

// pkg/regex/find/forward.blood:199
pub fn str_fwd_longest_cached(
    mut m: &Matcher,
    mut d: &[u8],
    mut lo: usize,
    mut dead_ck: &[usize],
    mut ck_shift: u32,
    mut saw_dead: &mut bool,
) -> FwdStep {
    let mut trans: &[u32] = (&((*m).fwd.trans)[0..((*m).fwd.trans).len()]);
    let mut accepts: &[usize] = (&((*m).fwd.accepts)[0..((*m).fwd.accepts).len()]);
    let mut tmask: usize = (trans.len() - 1usize);
    let mut amask: usize = (accepts.len() - 1usize);
    if ((((trans.len() == 0usize) || (accepts.len() < 2usize))
        || ((trans.len() & tmask) != 0usize))
        || ((accepts.len() & amask) != 0usize))
    {
        return FwdStep::Overflow;
    };
    let mut shift: u32 = (((*m).fwd.shift as u32) & 31u32);
    let mut init: usize = if ((*m).word_start != 1usize) && match_prev_word_bytes(&(*m), d, lo) {
        (*m).word_start
    } else {
        1usize
    };
    let mut best: Option<usize> = if ((accepts)[(init & amask)] != 0usize)
        && match_accept(&(*m), (accepts)[(init & amask)], init, false, d, lo)
    {
        Some(lo)
    } else {
        None
    };
    if (dead_ck.len() != DEAD_CK_SLOTS) {
        let mut dtrans: &[u16] = (&((*m).fwd.direct)[0..((*m).fwd.direct).len()]);
        let mut dmask: usize = (dtrans.len() - 1usize);
        if (dtrans.len() >= 512usize)
            && (dtrans.len() <= DIRECT_MAX_ENTRIES)
            && ((dtrans.len() & dmask) == 0usize)
        {
            let mut dst: usize = (init << 8usize);
            let mut dp: usize = lo;
            while (dp < d.len()) {
                let mut e: u32 = ((dtrans)[((dst + ((d)[dp] as usize)) & dmask)] as u32);
                if (e < DPURE_MATCH_BIT) {
                    dst = (e as usize);
                    dp = (dp + 1usize);
                    continue;
                };
                if (e >= DDEAD_U32) {
                    if (e == DDEAD_U32) {
                        break;
                    };
                    let mut wr: FwdWideRes = match_fwd_direct_wide(&(*m), d, dp, (dst >> 8usize));
                    if (wr.e == 0u32) {
                        break;
                    };
                    dst = wr.st;
                    dp = wr.i;
                    if (wr.e >= PURE_MATCH_BIT)
                        && (((wr.e & PURE_MATCH_BIT) != 0u32)
                            || match_accept(
                                &(*m),
                                (accepts)[((dst >> 8usize) & amask)],
                                (dst >> 8usize),
                                false,
                                d,
                                dp,
                            ))
                    {
                        best = Some(dp);
                    };
                    continue;
                };
                dst = ((e & DSTATE_MASK) as usize);
                dp = (dp + 1usize);
                if (((e & DPURE_MATCH_BIT) != 0u32)
                    || match_accept(
                        &(*m),
                        (accepts)[((dst >> 8usize) & amask)],
                        (dst >> 8usize),
                        false,
                        d,
                        dp,
                    ))
                {
                    best = Some(dp);
                };
            }
            if let Some(hi) = (best) {
                if ((dp - hi) >= DEAD_CK_TRIGGER) {
                    (*saw_dead) = true;
                };
                return FwdStep::Match { value: hi };
            };
            return FwdStep::NoMatch;
        };
    };
    let mut st: u32 = (((init as u32) << shift) & STATE_MASK);
    let mut p: usize = lo;
    if (dead_ck.len() == DEAD_CK_SLOTS) {
        let mut stride_shift: usize = ((ck_shift as usize) & 31usize);
        let mut stride: usize = (1usize << stride_shift);
        let mut stride_mask: usize = (stride - 1usize);
        while (p < d.len()) {
            if ((p & stride_mask) == 0usize) {
                let mut p_key: usize = (p >> stride_shift);
                if (st < DEAD_CK_ST_LIMIT) && (p_key < DEAD_CK_POS_LIMIT) {
                    let mut want: usize = (((p_key + 1usize) << DEAD_CK_ST_BITS) | (st as usize));
                    if ((dead_ck)[(p_key & DEAD_CK_MASK)] == want) {
                        return fwd_step_of(best);
                    };
                };
            };
            let mut b: u8 = (d)[p];
            if (b < 128u8) {
                let mut e: u32 = (trans)
                    [(((st as usize) + (((*m).alphabet.ascii)[(b as usize)] as usize)) & tmask)];
                if (e == 0u32) {
                    break;
                };
                p = (p + 1usize);
                if (e < PURE_MATCH_BIT) {
                    st = e;
                    continue;
                };
                st = (e & STATE_MASK);
                if (((e & PURE_MATCH_BIT) != 0u32)
                    || match_accept(
                        &(*m),
                        (accepts)[(((st >> shift) as usize) & amask)],
                        ((st >> shift) as usize),
                        false,
                        d,
                        p,
                    ))
                {
                    best = Some(p);
                };
            } else {
                let mut ws: WideStep = match_wide_step(&(*m), d, p);
                if (ws.width == 0usize) {
                    break;
                };
                let mut e: u32 = (trans)[(((st as usize) + ws.cls) & tmask)];
                if (e == 0u32) {
                    break;
                };
                st = (e & STATE_MASK);
                p = (p + ws.width);
                if (e >= PURE_MATCH_BIT)
                    && (((e & PURE_MATCH_BIT) != 0u32)
                        || match_accept(
                            &(*m),
                            (accepts)[(((st >> shift) as usize) & amask)],
                            ((st >> shift) as usize),
                            false,
                            d,
                            p,
                        ))
                {
                    best = Some(p);
                };
            };
        }
        let mut rec_thresh: usize = if (stride > DEAD_CK_TRIGGER) {
            stride
        } else {
            DEAD_CK_TRIGGER
        };
        if let Some(hi) = (best) {
            if ((p - hi) >= rec_thresh) {
                (*saw_dead) = true;
            };
            return FwdStep::Match { value: hi };
        };
        return FwdStep::NoMatch;
    };
    while (p < d.len()) {
        let mut b: u8 = (d)[p];
        if (b < 128u8) {
            let mut e: u32 =
                (trans)[(((st as usize) + (((*m).alphabet.ascii)[(b as usize)] as usize)) & tmask)];
            if (e == 0u32) {
                break;
            };
            p = (p + 1usize);
            if (e < PURE_MATCH_BIT) {
                st = e;
                continue;
            };
            st = (e & STATE_MASK);
            if (((e & PURE_MATCH_BIT) != 0u32)
                || match_accept(
                    &(*m),
                    (accepts)[(((st >> shift) as usize) & amask)],
                    ((st >> shift) as usize),
                    false,
                    d,
                    p,
                ))
            {
                best = Some(p);
            };
        } else {
            let mut ws: WideStep = match_wide_step(&(*m), d, p);
            if (ws.width == 0usize) {
                break;
            };
            let mut e: u32 = (trans)[(((st as usize) + ws.cls) & tmask)];
            if (e == 0u32) {
                break;
            };
            st = (e & STATE_MASK);
            p = (p + ws.width);
            if (e >= PURE_MATCH_BIT)
                && (((e & PURE_MATCH_BIT) != 0u32)
                    || match_accept(
                        &(*m),
                        (accepts)[(((st >> shift) as usize) & amask)],
                        ((st >> shift) as usize),
                        false,
                        d,
                        p,
                    ))
            {
                best = Some(p);
            };
        };
    }
    if let Some(hi) = (best) {
        if ((p - hi) >= DEAD_CK_TRIGGER) {
            (*saw_dead) = true;
        };
        return FwdStep::Match { value: hi };
    };
    FwdStep::NoMatch
}

// pkg/regex/find/forward.blood:301
pub fn teddy_pf_verify_fwd(mut m: &Matcher, mut d: &[u8], mut cand: usize) -> FwdStep {
    let mut accepts: &[usize] = (&((*m).fwd.accepts)[0..((*m).fwd.accepts).len()]);
    let mut amask: usize = (accepts.len() - 1usize);
    if ((accepts.len() < 2usize) || ((accepts.len() & amask) != 0usize)) {
        return FwdStep::Overflow;
    };
    let mut init: usize = if ((*m).word_start != 1usize)
        && (cand > 0usize)
        && match_prev_word_bytes(&(*m), d, cand)
    {
        (*m).word_start
    } else {
        1usize
    };
    let mut best: Option<usize> = None;
    let mut spec_base: usize = cand;
    let mut dtrans: &[u16] = (&((*m).fwd.direct)[0..((*m).fwd.direct).len()]);
    let mut dmask: usize = (dtrans.len() - 1usize);
    if (dtrans.len() >= 512usize)
        && (dtrans.len() <= DIRECT_MAX_ENTRIES)
        && ((dtrans.len() & dmask) == 0usize)
    {
        let mut st: usize = (init << 8usize);
        let mut p: usize = cand;
        while (p < d.len()) {
            let mut e: u32 = ((dtrans)[((st + ((d)[p] as usize)) & dmask)] as u32);
            if (e < DPURE_MATCH_BIT) {
                st = (e as usize);
                p = (p + 1usize);
                if ((p - spec_base) >= 256usize) {
                    return FwdStep::Overflow;
                };
                continue;
            };
            if (e >= DDEAD_U32) {
                if (e == DDEAD_U32) {
                    break;
                };
                let mut wr: FwdWideRes = match_fwd_direct_wide(&(*m), d, p, (st >> 8usize));
                if (wr.e == 0u32) {
                    break;
                };
                st = wr.st;
                p = wr.i;
                if (wr.e >= PURE_MATCH_BIT)
                    && (((wr.e & PURE_MATCH_BIT) != 0u32)
                        || match_accept(
                            &(*m),
                            (accepts)[((st >> 8usize) & amask)],
                            (st >> 8usize),
                            false,
                            d,
                            p,
                        ))
                {
                    best = Some(p);
                    spec_base = p;
                } else if ((p - spec_base) >= 256usize) {
                    return FwdStep::Overflow;
                };
                continue;
            };
            st = ((e & DSTATE_MASK) as usize);
            p = (p + 1usize);
            if (((e & DPURE_MATCH_BIT) != 0u32)
                || match_accept(
                    &(*m),
                    (accepts)[((st >> 8usize) & amask)],
                    (st >> 8usize),
                    false,
                    d,
                    p,
                ))
            {
                best = Some(p);
                spec_base = p;
            } else if ((p - spec_base) >= 256usize) {
                return FwdStep::Overflow;
            };
        }
        return fwd_step_of(best);
    };
    let mut trans: &[u32] = (&((*m).fwd.trans)[0..((*m).fwd.trans).len()]);
    let mut tmask: usize = (trans.len() - 1usize);
    if ((trans.len() == 0usize) || ((trans.len() & tmask) != 0usize)) {
        return FwdStep::Overflow;
    };
    let mut shift: u32 = (((*m).fwd.shift as u32) & 31u32);
    let mut st: u32 = (((init as u32) << shift) & STATE_MASK);
    let mut p: usize = cand;
    while (p < d.len()) {
        let mut b: u8 = (d)[p];
        if (b < 128u8) {
            let mut e: u32 =
                (trans)[(((st as usize) + (((*m).alphabet.ascii)[(b as usize)] as usize)) & tmask)];
            if (e == 0u32) {
                break;
            };
            p = (p + 1usize);
            if (e < PURE_MATCH_BIT) {
                st = e;
                if ((p - spec_base) >= 256usize) {
                    return FwdStep::Overflow;
                };
                continue;
            };
            st = (e & STATE_MASK);
            if (((e & PURE_MATCH_BIT) != 0u32)
                || match_accept(
                    &(*m),
                    (accepts)[(((st >> shift) as usize) & amask)],
                    ((st >> shift) as usize),
                    false,
                    d,
                    p,
                ))
            {
                best = Some(p);
                spec_base = p;
            } else if ((p - spec_base) >= 256usize) {
                return FwdStep::Overflow;
            };
        } else {
            let mut ws: WideStep = match_wide_step(&(*m), d, p);
            if (ws.width == 0usize) {
                break;
            };
            let mut e: u32 = (trans)[(((st as usize) + ws.cls) & tmask)];
            if (e == 0u32) {
                break;
            };
            st = (e & STATE_MASK);
            p = (p + ws.width);
            if (e >= PURE_MATCH_BIT)
                && (((e & PURE_MATCH_BIT) != 0u32)
                    || match_accept(
                        &(*m),
                        (accepts)[(((st >> shift) as usize) & amask)],
                        ((st >> shift) as usize),
                        false,
                        d,
                        p,
                    ))
            {
                best = Some(p);
                spec_base = p;
            } else if ((p - spec_base) >= 256usize) {
                return FwdStep::Overflow;
            };
        };
    }
    fwd_step_of(best)
}

// pkg/regex/find/forward.blood:382
pub fn str_fwd_longest(mut m: &Matcher, mut d: &[u8], mut lo: usize, mut budget: usize) -> FwdStep {
    let mut trans: &[u32] = (&((*m).fwd.trans)[0..((*m).fwd.trans).len()]);
    let mut accepts: &[usize] = (&((*m).fwd.accepts)[0..((*m).fwd.accepts).len()]);
    let mut tmask: usize = (trans.len() - 1);
    let mut amask: usize = (accepts.len() - 1);
    if ((((trans.len() == 0) || (accepts.len() < 2)) || ((trans.len() & tmask) != 0))
        || ((accepts.len() & amask) != 0))
    {
        return FwdStep::Overflow;
    };
    let mut shift: u32 = (((*m).fwd.shift as u32) & 31u32);
    let mut init: usize = if ((*m).word_start != 1) && match_prev_word_bytes(&(*m), d, lo) {
        (*m).word_start
    } else {
        1
    };
    let mut best: Option<usize> = if ((accepts)[(init & amask)] != 0)
        && match_accept(&(*m), (accepts)[(init & amask)], init, false, d, lo)
    {
        Some(lo)
    } else {
        None
    };
    if (budget == usize::MAX) {
        let mut dtrans: &[u16] = (&((*m).fwd.direct)[0..((*m).fwd.direct).len()]);
        let mut dmask: usize = (dtrans.len() - 1usize);
        if (dtrans.len() >= 512usize)
            && (dtrans.len() <= DIRECT_MAX_ENTRIES)
            && ((dtrans.len() & dmask) == 0usize)
        {
            let mut dst: usize = (init << 8usize);
            let mut dp: usize = lo;
            while (dp < d.len()) {
                let mut e: u32 = ((dtrans)[((dst + ((d)[dp] as usize)) & dmask)] as u32);
                if (e < DPURE_MATCH_BIT) {
                    dst = (e as usize);
                    dp = (dp + 1usize);
                    continue;
                };
                if (e >= DDEAD_U32) {
                    if (e == DDEAD_U32) {
                        break;
                    };
                    let mut wr: FwdWideRes = match_fwd_direct_wide(&(*m), d, dp, (dst >> 8usize));
                    if (wr.e == 0u32) {
                        break;
                    };
                    dst = wr.st;
                    dp = wr.i;
                    if (wr.e >= PURE_MATCH_BIT)
                        && (((wr.e & PURE_MATCH_BIT) != 0u32)
                            || match_accept(
                                &(*m),
                                (accepts)[((dst >> 8usize) & amask)],
                                (dst >> 8usize),
                                false,
                                d,
                                dp,
                            ))
                    {
                        best = Some(dp);
                    };
                    continue;
                };
                dst = ((e & DSTATE_MASK) as usize);
                dp = (dp + 1usize);
                if (((e & DPURE_MATCH_BIT) != 0u32)
                    || match_accept(
                        &(*m),
                        (accepts)[((dst >> 8usize) & amask)],
                        (dst >> 8usize),
                        false,
                        d,
                        dp,
                    ))
                {
                    best = Some(dp);
                };
            }
            return fwd_step_of(best);
        };
    };
    let mut st: u32 = (((init as u32) << shift) & STATE_MASK);
    let mut p: usize = lo;
    if (budget == usize::MAX) {
        while (p < d.len()) {
            let mut b: u8 = (d)[p];
            if (b < 128u8) {
                let mut e: u32 = (trans)
                    [(((st as usize) + (((*m).alphabet.ascii)[(b as usize)] as usize)) & tmask)];
                if (e == 0u32) {
                    break;
                };
                p = (p + 1);
                if (e < PURE_MATCH_BIT) {
                    st = e;
                    continue;
                };
                st = (e & STATE_MASK);
                if (((e & PURE_MATCH_BIT) != 0)
                    || match_accept(
                        &(*m),
                        (accepts)[(((st >> shift) as usize) & amask)],
                        ((st >> shift) as usize),
                        false,
                        d,
                        p,
                    ))
                {
                    best = Some(p);
                };
            } else {
                let mut ws: WideStep = match_wide_step(&(*m), d, p);
                if (ws.width == 0) {
                    break;
                };
                let mut e: u32 = (trans)[(((st as usize) + ws.cls) & tmask)];
                if (e == 0u32) {
                    break;
                };
                st = (e & STATE_MASK);
                p = (p + ws.width);
                if (e >= PURE_MATCH_BIT)
                    && (((e & PURE_MATCH_BIT) != 0)
                        || match_accept(
                            &(*m),
                            (accepts)[(((st >> shift) as usize) & amask)],
                            ((st >> shift) as usize),
                            false,
                            d,
                            p,
                        ))
                {
                    best = Some(p);
                };
            };
        }
        return fwd_step_of(best);
    };
    let mut steps: usize = 0;
    while (p < d.len()) {
        if (matches!(best, None)) && (steps >= budget) {
            return FwdStep::Overflow;
        };
        steps = (steps + 1);
        let mut b: u8 = (d)[p];
        if (b < 128u8) {
            let mut e: u32 =
                (trans)[(((st as usize) + (((*m).alphabet.ascii)[(b as usize)] as usize)) & tmask)];
            if (e == 0u32) {
                break;
            };
            p = (p + 1);
            if (e < PURE_MATCH_BIT) {
                st = e;
                continue;
            };
            st = (e & STATE_MASK);
            if (((e & PURE_MATCH_BIT) != 0)
                || match_accept(
                    &(*m),
                    (accepts)[(((st >> shift) as usize) & amask)],
                    ((st >> shift) as usize),
                    false,
                    d,
                    p,
                ))
            {
                best = Some(p);
            };
        } else {
            let mut ws: WideStep = match_wide_step(&(*m), d, p);
            if (ws.width == 0) {
                break;
            };
            let mut e: u32 = (trans)[(((st as usize) + ws.cls) & tmask)];
            if (e == 0u32) {
                break;
            };
            st = (e & STATE_MASK);
            p = (p + ws.width);
            if (e >= PURE_MATCH_BIT)
                && (((e & PURE_MATCH_BIT) != 0)
                    || match_accept(
                        &(*m),
                        (accepts)[(((st >> shift) as usize) & amask)],
                        ((st >> shift) as usize),
                        false,
                        d,
                        p,
                    ))
            {
                best = Some(p);
            };
        };
    }
    fwd_step_of(best)
}

// pkg/regex/find/forward.blood:464
#[inline]
pub fn search(mut m: &Matcher, mut d: &[u8], mut from: usize) -> Option<Span> {
    if needs_unicode_pike(&(*m), d) {
        return pike_search(&(*m), d, from);
    };
    search_at(&(*m), d, from, false)
}

// pkg/regex/find/forward.blood:469
pub fn pike_search_with(
    mut m: &Matcher,
    mut d: &[u8],
    mut from: usize,
    mut w: &mut PikeWork,
) -> Option<Span> {
    if (((from > (d).len()) || ((*m).anchored && (from > 0)))
        || (((d).len() - from) < (*m).prog.min_bytes))
    {
        return None;
    };
    pike_find_first_bytes(&((*m).prog), &((*m).alphabet), &mut (*w), d, from)
}

// pkg/regex/find/forward.blood:474
pub fn pike_search(mut m: &Matcher, mut d: &[u8], mut from: usize) -> Option<Span> {
    if (((from > (d).len()) || ((*m).anchored && (from > 0)))
        || (((d).len() - from) < (*m).prog.min_bytes))
    {
        return None;
    };
    let mut w = pike_work_for(&((*m).prog));
    pike_find_first_bytes(&((*m).prog), &((*m).alphabet), &mut (w), d, from)
}

// pkg/regex/find/forward.blood:482
pub fn search_at(mut m: &Matcher, mut d: &[u8], mut from: usize, mut raw: bool) -> Option<Span> {
    if let Some(run) = ((*m).prog.run.clone()) {
        return run_find(
            &(run),
            &((*m).alphabet),
            d,
            from,
            if (*m).longest {
                RunQuery::Longest
            } else {
                RunQuery::First
            },
        );
    };
    if (from > d.len()) {
        return None;
    };
    if (*m).anchored {
        if (from > 0) {
            return None;
        };
        if (((*m).fwd.trans).len() > 0) {
            return match str_fwd_longest(&(*m), d, 0, usize::MAX) {
                FwdStep::NoMatch => None,
                FwdStep::Overflow => bytes_search_slow(&(*m), d, 0),
                FwdStep::Match { value: hi } => Some(Span { lo: 0, hi: hi }),
            };
        };
    };
    let mut start: usize = if ((raw && !((*m).alphabet.raw_ill)) || (*m).prog.byte_mode) {
        from
    } else {
        align_utf8_ceil(d, from)
    };
    if ((d.len() - start) < (*m).prog.min_bytes) {
        return None;
    };
    if !((*m).anchored)
        && let Some(ac) = ((*m).wide.as_ref())
    {
        return AhoCorasick_find_at_mode(&(ac), &(*m), d, start, (*m).longest);
    };
    if !((*m).anchored) && !((*m).use_pike) {
        if let Some(td) = ((*m).teddy.as_ref()) {
            if (*m).teddy_full {
                return match Teddy_find_longest_at(&(td), d, start) {
                    Some(mm) => Some(Span {
                        lo: mm.lo,
                        hi: mm.hi,
                    }),
                    None => None,
                };
            };
            if (((*m).fwd.trans).len() > 0) && (((*m).un.trans).len() > 0) {
                return search_fast(&(*m), d, start);
            };
            if (((*m).fwd.trans).len() > 0) {
                return search_teddy_fwd(&(*m), &(td), d, start);
            };
        };
    };
    if !((*m).anchored) && (((*m).fwd.trans).len() > 0) && (((*m).un.trans).len() > 0) {
        return search_fast(&(*m), d, start);
    };
    if (*m).use_pike {
        let mut w: PikeWork = pike_work_for(&((*m).prog));
        return if raw {
            pike_find_first_raw_bytes(&((*m).prog), &((*m).alphabet), &mut (w), d, start)
        } else {
            pike_find_first_bytes(&((*m).prog), &((*m).alphabet), &mut (w), d, start)
        };
    };
    if (((*m).fwd.trans).len() > 0) {
        return search_forward_only(&(*m), d, start);
    };
    bytes_search_slow(&(*m), d, start)
}

// pkg/regex/find/forward.blood:530
pub fn search_forward_only(mut m: &Matcher, mut d: &[u8], mut from: usize) -> Option<Span> {
    if (((*m).accepts).len() <= 64) {
        return bytes_search_fwd64(&(*m), d, from);
    };
    if ((*m).prog.min_bytes == 0) {
        return bytes_search_slow(&(*m), d, from);
    };
    let mut lo = from;
    if inner_ready((*m).prog.inner, d, from) {
        let mut hit = inner_find_hit((*m).prog.inner, d, from);
        if (hit >= (d).len()) {
            return None;
        };
        lo = inner_start_floor((*m).prog.inner, d, from, hit);
    } else if !(matches!((*m).prog.lead, LeadSkip::None)) {
        lo = lead_next((*m).prog.lead, ((*m).prog.lead_lit).as_bytes(), d, from);
    } else {
        lo = skip_next((*m).prog.skip, d, from);
    };
    if ((lo >= (d).len()) || (((d).len() - lo) < (*m).prog.min_bytes)) {
        return None;
    };
    match str_fwd_longest(&(*m), d, lo, usize::MAX) {
        FwdStep::Overflow => return bytes_search_slow(&(*m), d, lo),
        FwdStep::Match { value: hi } => return Some(Span { lo: lo, hi: hi }),
        FwdStep::NoMatch => (),
    };
    bytes_search_slow(&(*m), d, (lo + std::cmp::max(1, match_utf8(d, lo))))
}

// pkg/regex/find/forward.blood:553
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct LiveStart {
    pub state: usize,
    pub lo: usize,
}

// pkg/regex/find/forward.blood:558
pub fn bytes_search_slow(mut m: &Matcher, mut d: &[u8], mut from: usize) -> Option<Span> {
    if ((from > (d).len()) || ((*m).anchored && (from > 0))) {
        return None;
    };
    let mut states = ((*m).accepts).len();
    let mut live = vec![LiveStart { state: 0, lo: 0 }; states];
    let mut seen = vec![0; states];
    bytes_search_slow_with(
        &(*m),
        d,
        from,
        1usize,
        &mut (live),
        &mut (seen),
        false,
        [0u8; 32],
        0u8,
        &([]),
    )
}

// pkg/regex/find/forward.blood:568
pub fn bytes_search_slow_with(
    mut m: &Matcher,
    mut d: &[u8],
    mut from: usize,
    mut seen_base: usize,
    mut live: &mut Vec<LiveStart>,
    mut seen: &mut Vec<usize>,
    mut use_nib: bool,
    mut nib_lo: [u8; 32],
    mut wb: u8,
    mut first128: &[u32],
) -> Option<Span> {
    if ((from > (d).len()) || ((*m).anchored && (from > 0))) {
        return None;
    };
    let mut count: usize = 0usize;
    let mut hit: Option<Span> = None;
    let mut prev_w = (((*m).word_start != 1) && match_prev_word_bytes(&(*m), d, from));
    let mut stride: usize = (*m).stride;
    let mut next_sl: &[u16] = (&((*m).next)[0..((*m).next).len()]);
    let mut acc_sl: &[usize] = (&((*m).accepts)[0..((*m).accepts).len()]);
    let mut idle_ok: bool = ((((((*m).word_start == 1usize) && !((*m).anchored))
        && (acc_sl.len() > 1usize))
        && ((acc_sl)[1] == 0usize))
        && !(inv_allows(&((*m).inv), 1usize)));
    let mut ftrans: &[u32] = (&((*m).fwd.trans)[0..((*m).fwd.trans).len()]);
    let mut fmask: usize = (ftrans.len() - 1usize);
    let mut fshift: u32 = (((*m).fwd.shift as u32) & 31u32);
    let mut use_ft: bool = (((first128.len() == 128usize) && (ftrans.len() > 0usize))
        && ((ftrans.len() & fmask) == 0usize));
    let mut lv: Lane<32> = Lane::<32>(nib_lo);
    let mut hv: Lane<32> = Lane::<32>(ASCII_NIB_HI);
    let mut m0f: Lane<32> = Lane::<32>::splat(15u8);
    let mut sh4: Lane<32> = Lane::<32>::splat(4u8);
    let mut z: Lane<32> = Lane::<32>::splat(0u8);
    let mut wbv: Lane<32> = Lane::<32>::splat(wb);
    let mut at = from;
    while (at < (d).len()) {
        if idle_ok
            && let None = (hit)
            && (count == 0usize)
        {
            while use_nib && (((d).len() - at) >= 32usize) {
                let mut v: Lane<32> = Lane::<32>::load(d, at);
                let mut pm: u32 =
                    ((((lv).swizzle((v & m0f)) & (hv).swizzle((v >> sh4))) | (v & wbv)).nev(z))
                        .bitmask();
                if (pm != 0u32) {
                    at += ((pm as usize).trailing_zeros() as usize);
                    break;
                };
                at += 32usize;
            }
            if (at >= (d).len()) {
                break;
            };
            let mut b0: u8 = (d)[at];
            if use_ft && (b0 < 128u8) {
                let mut e0: u32 = (first128)[(b0 as usize)];
                if (e0 == 0u32) {
                    at += 1usize;
                    continue;
                };
                let mut s1: u32 = (e0 & STATE_MASK);
                let mut lo1: usize = at;
                at += 1usize;
                if (e0 >= PURE_MATCH_BIT)
                    && (((e0 & PURE_MATCH_BIT) != 0u32)
                        || match_accept(
                            &(*m),
                            (acc_sl)[((s1 >> fshift) as usize)],
                            ((s1 >> fshift) as usize),
                            false,
                            d,
                            at,
                        ))
                {
                    hit = Some(Span { lo: lo1, hi: at });
                    (*live)[0usize] = LiveStart {
                        state: ((s1 >> fshift) as usize),
                        lo: lo1,
                    };
                    count = 1usize;
                    continue;
                };
                let mut s2: u32 = 0u32;
                let mut lo2: usize = 0usize;
                while (at < (d).len()) {
                    let mut b1: u8 = (d)[at];
                    if (b1 >= 128u8) {
                        break;
                    };
                    let mut c1: usize = (((*m).alphabet.ascii)[(b1 as usize)] as usize);
                    let mut fe: u32 = (first128)[(b1 as usize)];
                    let mut e1: u32 = (ftrans)[(((s1 as usize) + c1) & fmask)];
                    let mut n1: u32 = (e1 & STATE_MASK);
                    let mut nf: u32 = (fe & STATE_MASK);
                    let mut r1: u32 = 0u32;
                    let mut l1: usize = 0usize;
                    let mut r2: u32 = 0u32;
                    let mut l2: usize = 0usize;
                    let mut tags: u32 = (e1 | fe);
                    if (s2 == 0u32) {
                        if (n1 != 0u32) {
                            r1 = n1;
                            l1 = lo1;
                            if (nf != 0u32) && (nf != n1) {
                                r2 = nf;
                                l2 = at;
                            };
                        } else {
                            r1 = nf;
                            l1 = at;
                        };
                    } else {
                        let mut e2: u32 = (ftrans)[(((s2 as usize) + c1) & fmask)];
                        let mut n2: u32 = (e2 & STATE_MASK);
                        tags = (tags | e2);
                        if (n1 != 0u32) {
                            r1 = n1;
                            l1 = lo1;
                        };
                        if (n2 != 0u32) && (n2 != r1) {
                            if (r1 == 0u32) {
                                r1 = n2;
                                l1 = lo2;
                            } else {
                                r2 = n2;
                                l2 = lo2;
                            };
                        };
                        if (nf != 0u32) && (nf != r1) && (nf != r2) {
                            if (r1 == 0u32) {
                                r1 = nf;
                                l1 = at;
                            } else if (r2 == 0u32) {
                                r2 = nf;
                                l2 = at;
                            } else {
                                break;
                            };
                        };
                    };
                    at += 1usize;
                    s1 = r1;
                    lo1 = l1;
                    s2 = r2;
                    lo2 = l2;
                    if (s1 == 0u32) {
                        break;
                    };
                    if (tags >= PURE_MATCH_BIT) {
                        let mut u1: usize = ((s1 >> fshift) as usize);
                        if ((acc_sl)[u1] != 0usize)
                            && match_accept(&(*m), (acc_sl)[u1], u1, false, d, at)
                        {
                            hit = Some(Span { lo: lo1, hi: at });
                            s2 = 0u32;
                            break;
                        };
                        if (s2 != 0u32) {
                            let mut u2: usize = ((s2 >> fshift) as usize);
                            if ((acc_sl)[u2] != 0usize)
                                && match_accept(&(*m), (acc_sl)[u2], u2, false, d, at)
                            {
                                hit = Some(Span { lo: lo2, hi: at });
                                break;
                            };
                        };
                    };
                }
                if (s1 != 0u32) {
                    (*live)[0usize] = LiveStart {
                        state: ((s1 >> fshift) as usize),
                        lo: lo1,
                    };
                    count = 1usize;
                    if (s2 != 0u32) {
                        (*live)[1usize] = LiveStart {
                            state: ((s2 >> fshift) as usize),
                            lo: lo2,
                        };
                        count = 2usize;
                    };
                };
                continue;
            } else if (b0 < 128u8) {
                let mut s1: usize = ((next_sl)
                    [(stride + (((*m).alphabet.ascii)[(b0 as usize)] as usize))]
                    as usize);
                let mut lo1: usize = at;
                at += 1usize;
                while (s1 != 0usize) {
                    if ((acc_sl)[s1] != 0usize)
                        && match_accept(&(*m), (acc_sl)[s1], s1, false, d, at)
                    {
                        hit = Some(Span { lo: lo1, hi: at });
                        break;
                    };
                    if ((at >= (d).len()) || ((d)[at] >= 128u8)) {
                        break;
                    };
                    let mut c1: usize = (((*m).alphabet.ascii)[((d)[at] as usize)] as usize);
                    let mut ns: usize = ((next_sl)[((s1 * stride) + c1)] as usize);
                    let mut fs: usize = ((next_sl)[(stride + c1)] as usize);
                    if (fs != 0usize) && (ns != 0usize) && (fs != ns) {
                        break;
                    };
                    at += 1usize;
                    if (ns == 0usize) {
                        if (fs == 0usize) {
                            s1 = 0usize;
                            break;
                        };
                        s1 = fs;
                        lo1 = (at - 1usize);
                    } else {
                        s1 = ns;
                    };
                }
                if (s1 != 0usize) {
                    (*live)[0usize] = LiveStart { state: s1, lo: lo1 };
                    count = 1usize;
                };
                continue;
            };
        };
        let mut b: u8 = (d)[at];
        let mut step: WideStep = if (b < 128u8) {
            WideStep {
                width: 1usize,
                cls: (((*m).alphabet.ascii)[(b as usize)] as usize),
            }
        } else {
            match_wide_step(&(*m), d, at)
        };
        let mut init: usize = if prev_w { (*m).word_start } else { 1 };
        let mut fresh = (if ((at == from) || !((*m).anchored))
            && let None = (hit)
        {
            true
        } else {
            false
        });
        if (step.width == 0) {
            if fresh && inv_allows(&((*m).inv), init) {
                return Some(Span { lo: at, hi: at });
            };
            if ((*m).anchored || matches!(hit, Some(_))) {
                return hit;
            };
            count = 0;
            at += 1;
            prev_w = ((*m).ill_prev_word || ((*m).word_uni && match_prev_word_bytes(&(*m), d, at)));
            continue;
        };
        if fresh {
            if (((((*m).accepts)[init] >> step.cls) & 1) != 0) {
                hit = Some(Span { lo: at, hi: at });
            };
            (*live)[count] = LiveStart {
                state: init,
                lo: at,
            };
            count += 1;
        };
        at += step.width;
        let mut kept: usize = 0;
        for i in 0..count {
            let mut item = (*live)[i];
            let mut state = ((next_sl)[((item.state * stride) + step.cls)] as usize);
            let mut stamp: usize = (seen_base + at);
            if ((state == 0) || ((*seen)[state] == stamp)) {
                continue;
            };
            (*seen)[state] = stamp;
            (*live)[kept] = LiveStart {
                state: state,
                lo: item.lo,
            };
            kept += 1;
            let mut acc = (acc_sl)[state];
            if (acc != 0) && match_accept(&(*m), acc, state, false, d, at) {
                hit = Some(Span {
                    lo: item.lo,
                    hi: at,
                });
                break;
            };
        }
        count = kept;
        if (count == 0) && ((*m).anchored || matches!(hit, Some(_))) {
            return hit;
        };
        prev_w = (((*m).word_start != 1) && ((((*m).word_mask >> step.cls) & 1) != 0));
    }
    if let None = (hit)
        && (!((*m).anchored) || ((d).len() == 0))
    {
        let mut init: usize = if prev_w { (*m).word_start } else { 1 };
        if (((((*m).accepts)[init] >> (*m).stride) & 1) != 0) {
            return Some(Span {
                lo: (d).len(),
                hi: (d).len(),
            });
        };
    };
    hit
}

// pkg/regex/find/forward.blood:696
pub fn find_all_slow_into(
    mut m: &Matcher,
    mut d: &[u8],
    mut byte_step: bool,
    mut out: &mut Vec<Span>,
) -> () {
    let mut states: usize = ((*m).accepts).len();
    let mut live: Vec<LiveStart> = vec![LiveStart { state: 0, lo: 0 }; states];
    let mut seen: Vec<usize> = vec![0; states];
    let mut nib_lo: [u8; 32] = [0u8; 32];
    let mut first128: [u32; 128] = [0u32; 128];
    let mut use_nib: bool = false;
    let mut use_f128: bool = false;
    let mut wb: u8 = 0u8;
    if ((*m).word_start == 1usize)
        && (states > 1usize)
        && (((*m).accepts)[1] == 0usize)
        && ((*m).stride > 0usize)
        && ((d).len() >= 64usize)
    {
        let mut ft_len: usize = ((*m).fwd.trans).len();
        let mut fsh: usize = (((*m).fwd.shift & 31u8) as usize);
        use_f128 = ((ft_len > 0usize) && ((ft_len & (ft_len - 1usize)) == 0usize));
        let mut esc: usize = 0usize;
        for b in 0..128 {
            let mut c: usize = (((*m).alphabet.ascii)[b] as usize);
            if use_f128 {
                (first128)[b] = ((*m).fwd.trans)[(((1usize << fsh) + c) & (ft_len - 1usize))];
            };
            if (((*m).next)[((*m).stride + c)] != 0u16) {
                ascii_nib_add(&mut (nib_lo), (b as u8));
                esc += 1usize;
            };
        }
        if (((((*m).alphabet.pages).len() > 0usize) || (((*m).alphabet.cells).len() != 1usize))
            || (((((*m).alphabet.cells)[0] as usize) < (*m).stride)
                && (((*m).next)[((*m).stride + (((*m).alphabet.cells)[0] as usize))] != 0u16)))
        {
            wb = 128u8;
        };
        use_nib = (esc <= 32usize);
    };
    let mut bs: bool = ((byte_step && !((*m).alphabet.raw_ill)) || (*m).prog.byte_mode);
    let mut step_bs: bool = (byte_step || (*m).prog.byte_mode);
    let mut at: usize = 0usize;
    let mut seen_base: usize = 1usize;
    let mut last_end: Option<usize> = None;
    let mut span_w: usize = ((d).len() + 1usize);
    while (at <= (d).len()) {
        let mut start: usize = if bs { at } else { align_utf8_ceil(d, at) };
        if (((d).len() - start) < (*m).prog.min_bytes) {
            break;
        };
        let mut fsl: &[u32] = if use_f128 {
            (&(first128)[0..128])
        } else {
            (&(first128)[0..0])
        };
        let mut res = bytes_search_slow_with(
            &(*m),
            d,
            start,
            seen_base,
            &mut (live),
            &mut (seen),
            use_nib,
            nib_lo,
            wb,
            &(fsl),
        );
        let mut rem_stamp: usize = (usize::MAX - seen_base);
        if ((rem_stamp < span_w) || ((rem_stamp - span_w) < (d).len())) {
            for z in 0..(seen).len() {
                (seen)[z] = 0usize;
            }
            seen_base = 1usize;
        } else {
            seen_base += span_w;
        };
        match res {
            Some(sp) => {
                if (sp.lo == sp.hi) && (last_end == Some(sp.hi)) {
                    at = pike_step_empty_mode(d, sp.lo, step_bs);
                } else {
                    (*out).push(sp);
                    last_end = Some(sp.hi);
                    at = pike_advance_mode(d, sp, step_bs);
                }
            }
            None => break,
        };
    }
}

// pkg/regex/find/forward.blood:734
pub fn better(mut best: Option<Span>, mut cand: Span) -> Option<Span> {
    if let Some(old) = (best) {
        if ((cand.lo < old.lo) || ((cand.lo == old.lo) && (cand.hi > old.hi))) {
            Some(cand)
        } else {
            best
        }
    } else {
        Some(cand)
    }
}
