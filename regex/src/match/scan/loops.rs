// Ported from pkg/regex/match/scan/loops.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/match/scan/loops.blood:5
pub fn match_un_plain_direct_bool(mut m: &Matcher, mut d: &[u8], mut from: usize) -> bool {
    let mut dtrans: &[u16] = (&((*m).un.direct)[0..((*m).un.direct).len()]);
    let mut accepts: &[usize] = (&((*m).un.accepts)[0..((*m).un.accepts).len()]);
    let mut dmask: usize = (dtrans.len() - 1usize);
    let mut amask: usize = (accepts.len() - 1usize);
    if !(un_direct_ok(&(dtrans), &(accepts), dmask, amask, 2usize)) {
        return false;
    };
    let mut two_starts: bool = (((*m).word_mask != 0usize) && (accepts.len() > 2usize));
    let mut init: usize = un_init_direct(&(*m), d, from, two_starts);
    if ((accepts)[(init & amask)] != 0usize)
        && match_accept(&(*m), (accepts)[(init & amask)], init, true, d, from)
    {
        return true;
    };
    let mut s: usize = (init << 8usize);
    let mut i: usize = from;
    let mut win_lo: usize = from;
    while (i < d.len()) {
        match match_un_direct_step(
            &(*m),
            d,
            &(dtrans),
            dmask,
            &(accepts),
            amask,
            256usize,
            two_starts,
            false,
            &mut (s),
            &mut (i),
            &mut (win_lo),
        ) {
            UnStep::Cont => (),
            UnStep::Matched { value: _ } => return true,
            UnStep::Dead => return false,
        };
    }
    un_eof_accepts(&(*m), &(accepts), (s >> 8usize), amask)
}

// pkg/regex/match/scan/loops.blood:29
#[inline(always)]
pub fn match_un_plain_direct_win(
    mut m: &Matcher,
    mut d: &[u8],
    mut from: usize,
    mut two_starts: bool,
) -> FwdStep {
    let mut dtrans: &[u16] = (&((*m).un.direct)[0..((*m).un.direct).len()]);
    let mut accepts: &[usize] = (&((*m).un.accepts)[0..((*m).un.accepts).len()]);
    let mut dmask: usize = (dtrans.len() - 1usize);
    let mut amask: usize = (accepts.len() - 1usize);
    let mut min_accepts: usize = if two_starts { 3usize } else { 2usize };
    if !(un_direct_ok(&(dtrans), &(accepts), dmask, amask, min_accepts)) {
        return FwdStep::Overflow;
    };
    let mut init: usize = un_init_direct(&(*m), d, from, two_starts);
    if ((accepts)[(init & amask)] != 0usize)
        && match_accept(&(*m), (accepts)[(init & amask)], init, true, d, from)
    {
        return FwdStep::Match { value: from };
    };
    let mut idle_lim: usize = if two_starts { 512usize } else { 256usize };
    let mut s: usize = (init << 8usize);
    let mut win_lo: usize = from;
    let mut i: usize = from;
    while (i < d.len()) {
        match match_un_direct_step(
            &(*m),
            d,
            &(dtrans),
            dmask,
            &(accepts),
            amask,
            idle_lim,
            two_starts,
            true,
            &mut (s),
            &mut (i),
            &mut (win_lo),
        ) {
            UnStep::Cont => (),
            UnStep::Matched { value: pos } => return FwdStep::Match { value: pos },
            UnStep::Dead => return FwdStep::NoMatch,
        };
    }
    FwdStep::NoMatch
}

// pkg/regex/match/scan/loops.blood:53
pub fn match_un_plain_direct_win1(mut m: &Matcher, mut d: &[u8], mut from: usize) -> FwdStep {
    match_un_plain_direct_win(&(*m), d, from, false)
}

// pkg/regex/match/scan/loops.blood:58
pub fn match_un_plain_direct_win2(mut m: &Matcher, mut d: &[u8], mut from: usize) -> FwdStep {
    match_un_plain_direct_win(&(*m), d, from, true)
}

// pkg/regex/match/scan/loops.blood:64
pub fn match_run_anchored(mut m: &Matcher, mut d: &[u8]) -> bool {
    let mut trans: &[u32] = (&((*m).fwd.trans)[0..((*m).fwd.trans).len()]);
    let mut accepts: &[usize] = (&((*m).fwd.accepts)[0..((*m).fwd.accepts).len()]);
    let mut tmask: usize = (trans.len() - 1);
    let mut amask: usize = (accepts.len() - 1);
    if ((((trans.len() == 0) || (accepts.len() < 2)) || ((trans.len() & tmask) != 0))
        || ((accepts.len() & amask) != 0))
    {
        return false;
    };
    if ((accepts)[1] != 0) && match_accept(&(*m), (accepts)[1], 1, false, d, 0) {
        return true;
    };
    let mut dtrans: &[u16] = (&((*m).fwd.direct)[0..((*m).fwd.direct).len()]);
    let mut dmask: usize = (dtrans.len() - 1usize);
    if (dtrans.len() >= 512usize)
        && (dtrans.len() <= DIRECT_MAX_ENTRIES)
        && ((dtrans.len() & dmask) == 0usize)
    {
        let mut ds: usize = 256usize;
        let mut di: usize = 0usize;
        while (di < d.len()) {
            let mut e: u32 = ((dtrans)[((ds + ((d)[di] as usize)) & dmask)] as u32);
            if (e < DPURE_MATCH_BIT) {
                ds = (e as usize);
                di = (di + 1usize);
                continue;
            };
            if (e >= DDEAD_U32) {
                if (e == DDEAD_U32) {
                    return false;
                };
                let mut wr: FwdWideRes = match_fwd_direct_wide(&(*m), d, di, (ds >> 8usize));
                if (wr.e == 0u32) {
                    return false;
                };
                ds = wr.st;
                di = wr.i;
                if (wr.e >= PURE_MATCH_BIT)
                    && (((wr.e & PURE_MATCH_BIT) != 0u32)
                        || match_accept(
                            &(*m),
                            (accepts)[((ds >> 8usize) & amask)],
                            (ds >> 8usize),
                            false,
                            d,
                            di,
                        ))
                {
                    return true;
                };
                continue;
            };
            ds = ((e & DSTATE_MASK) as usize);
            di = (di + 1usize);
            if (((e & DPURE_MATCH_BIT) != 0u32)
                || match_accept(
                    &(*m),
                    (accepts)[((ds >> 8usize) & amask)],
                    (ds >> 8usize),
                    false,
                    d,
                    di,
                ))
            {
                return true;
            };
        }
        return (((accepts)[((ds >> 8usize) & amask)] & (1usize << ((*m).stride & 63usize)))
            != 0usize);
    };
    let mut shift: u32 = (((*m).fwd.shift as u32) & 31u32);
    let mut s: u32 = ((1u32 << shift) & STATE_MASK);
    let mut i: usize = 0;
    while (i < d.len()) {
        let mut b: u8 = (d)[i];
        if (b < 128u8) {
            let mut e: u32 =
                (trans)[(((s as usize) + (((*m).alphabet.ascii)[(b as usize)] as usize)) & tmask)];
            if (e == 0u32) {
                return false;
            };
            if (e < PURE_MATCH_BIT) {
                s = e;
                i = (i + 1);
                continue;
            };
            s = (e & STATE_MASK);
            if (((e & PURE_MATCH_BIT) != 0)
                || match_accept(
                    &(*m),
                    (accepts)[(((s >> shift) as usize) & amask)],
                    ((s >> shift) as usize),
                    false,
                    d,
                    (i + 1),
                ))
            {
                return true;
            };
            i = (i + 1);
        } else {
            let mut ws: WideStep = match_wide_step(&(*m), d, i);
            if (ws.width == 0) {
                return false;
            };
            let mut e: u32 = (trans)[(((s as usize) + ws.cls) & tmask)];
            if (e == 0u32) {
                return false;
            };
            s = (e & STATE_MASK);
            if (e >= PURE_MATCH_BIT)
                && (((e & PURE_MATCH_BIT) != 0)
                    || match_accept(
                        &(*m),
                        (accepts)[(((s >> shift) as usize) & amask)],
                        ((s >> shift) as usize),
                        false,
                        d,
                        (i + ws.width),
                    ))
            {
                return true;
            };
            i = (i + ws.width);
        };
    }
    (((accepts)[(((s >> shift) as usize) & amask)] & (1usize << ((*m).stride & 63))) != 0)
}

// pkg/regex/match/scan/loops.blood:124
pub fn match_run_unanchored(mut m: &Matcher, mut d: &[u8], mut from: usize) -> bool {
    if let Some(td) = ((*m).teddy.as_ref()) {
        return matches!(
            match_un_teddy(&(*m), &(td), d, from, true),
            FwdStep::Match { value: _ }
        );
    };
    if inner_ready((*m).inner, d, from) {
        let mut hit: usize = inner_find_hit((*m).inner, d, from);
        if (hit >= d.len()) {
            return false;
        };
        let mut floor: usize = inner_start_floor((*m).inner, d, from, hit);
        let mut step: FwdStep = if (((*m).un.direct).len() >= 512usize) {
            match_un_inner_seeded_direct(&(*m), d, floor, hit, true)
        } else {
            match_un_inner_seeded(&(*m), d, floor, hit, true)
        };
        return matches!(step, FwdStep::Match { value: _ });
    };
    if (matches!((*m).lead, LeadSkip::Exact { .. }))
        && ((*m).word_mask == 0)
        && !((*m).ill_prev_word)
        && !((*m).word_uni)
        && ((*m).prog.lead_lit.len() >= 2)
    {
        return match_un_lead_exact_bool(&(*m), d, from);
    };
    if !(matches!((*m).lead, LeadSkip::None)) {
        return matches!(
            match_un_lead(&(*m), d, from, true),
            FwdStep::Match { value: _ }
        );
    };
    if !(matches!((*m).skip, SkipKind::None)) {
        return matches!(
            match_un_skip(&(*m), d, from, true),
            FwdStep::Match { value: _ }
        );
    };
    if (((*m).un.direct).len() >= 512usize) {
        return match_un_plain_direct_bool(&(*m), d, from);
    };
    matches!(
        match_un_plain(&(*m), d, from, true),
        FwdStep::Match { value: _ }
    )
}

// pkg/regex/match/scan/loops.blood:150
pub fn match_un_plain(
    mut m: &Matcher,
    mut d: &[u8],
    mut from: usize,
    mut is_bool: bool,
) -> FwdStep {
    if (((*m).un.direct).len() >= 512usize) {
        if is_bool {
            return if match_un_plain_direct_bool(&(*m), d, from) {
                FwdStep::Match { value: from }
            } else {
                FwdStep::NoMatch
            };
        };
        if (((*m).word_mask == 0usize) || (((*m).un.accepts).len() <= 2usize)) {
            return match_un_plain_direct_win1(&(*m), d, from);
        };
        return match_un_plain_direct_win2(&(*m), d, from);
    };
    let mut trans: &[u32] = (&((*m).un.trans)[0..((*m).un.trans).len()]);
    let mut accepts: &[usize] = (&((*m).un.accepts)[0..((*m).un.accepts).len()]);
    let mut tmask: usize = (trans.len() - 1);
    let mut amask: usize = (accepts.len() - 1);
    if !(un_compact_ok(&(trans), &(accepts), tmask, amask)) {
        return un_bad_table(is_bool);
    };
    let mut shift: u32 = (((*m).un.shift as u32) & 31u32);
    let mut start: u32 = ((1u32 << shift) & STATE_MASK);
    let mut start_w: u32 = un_start_word(&(*m), &(accepts), shift, start);
    let mut init: usize =
        if (start_w != start) && (from > 0) && match_prev_word_bytes(&(*m), d, from) {
            2
        } else {
            1
        };
    if ((accepts)[(init & amask)] != 0)
        && match_accept(&(*m), (accepts)[(init & amask)], init, true, d, from)
    {
        return FwdStep::Match { value: from };
    };
    let mut s: u32 = if (init == 2) { start_w } else { start };
    let mut i: usize = from;
    let mut win_lo: usize = from;
    if is_bool {
        while (i < d.len()) {
            match match_un_compact_step(
                &(*m),
                d,
                &(trans),
                tmask,
                &(accepts),
                amask,
                shift,
                start,
                start_w,
                false,
                &mut (s),
                &mut (i),
                &mut (win_lo),
            ) {
                UnStep::Cont => (),
                UnStep::Matched { value: _ } => return FwdStep::Match { value: from },
                UnStep::Dead => return FwdStep::NoMatch,
            };
        }
        return un_eof_step(
            &(*m),
            &(accepts),
            ((s >> shift) as usize),
            amask,
            from,
            true,
        );
    };
    while (i < d.len()) {
        match match_un_compact_step(
            &(*m),
            d,
            &(trans),
            tmask,
            &(accepts),
            amask,
            shift,
            start,
            start_w,
            true,
            &mut (s),
            &mut (i),
            &mut (win_lo),
        ) {
            UnStep::Cont => (),
            UnStep::Matched { value: pos } => return FwdStep::Match { value: pos },
            UnStep::Dead => return FwdStep::NoMatch,
        };
    }
    FwdStep::NoMatch
}

// pkg/regex/match/scan/loops.blood:192
pub fn match_un_range_direct(
    mut m: &Matcher,
    mut d: &[u8],
    mut from: usize,
    mut lo: u8,
    mut span: u8,
    mut is_bool: bool,
) -> FwdStep {
    let mut dtrans: &[u16] = (&((*m).un.direct)[0..((*m).un.direct).len()]);
    let mut accepts: &[usize] = (&((*m).un.accepts)[0..((*m).un.accepts).len()]);
    let mut dmask: usize = (dtrans.len() - 1usize);
    let mut amask: usize = (accepts.len() - 1usize);
    if !(un_direct_ok(&(dtrans), &(accepts), dmask, amask, 2usize)) {
        return un_bad_table(is_bool);
    };
    let mut two_starts: bool = (((*m).word_mask != 0usize) && (accepts.len() > 2usize));
    let mut start_w: usize = if two_starts { 512usize } else { 256usize };
    let mut s: usize = (un_init_direct(&(*m), d, from, two_starts) << 8usize);
    let mut win_lo: usize = from;
    let mut i: usize = from;
    let mut track_win: bool = !(is_bool);
    while (i < d.len()) {
        if (s <= start_w) && (((d)[i] - lo) > span) {
            let mut hit: usize = un_range_hit(d, i, lo, span);
            if (hit >= d.len()) {
                return FwdStep::NoMatch;
            };
            un_jump_direct(&(*m), d, hit, two_starts, &mut (s), &mut (i), &mut (win_lo));
        };
        match match_un_direct_step(
            &(*m),
            d,
            &(dtrans),
            dmask,
            &(accepts),
            amask,
            start_w,
            two_starts,
            track_win,
            &mut (s),
            &mut (i),
            &mut (win_lo),
        ) {
            UnStep::Cont => (),
            UnStep::Matched { value: pos } => return FwdStep::Match { value: pos },
            UnStep::Dead => return FwdStep::NoMatch,
        };
    }
    un_eof_step(&(*m), &(accepts), (s >> 8usize), amask, win_lo, is_bool)
}

// pkg/regex/match/scan/loops.blood:220
pub fn match_un_range(
    mut m: &Matcher,
    mut d: &[u8],
    mut from: usize,
    mut lo: u8,
    mut span: u8,
    mut is_bool: bool,
) -> FwdStep {
    if (((*m).un.direct).len() >= 512usize) {
        return match_un_range_direct(&(*m), d, from, lo, span, is_bool);
    };
    let mut trans: &[u32] = (&((*m).un.trans)[0..((*m).un.trans).len()]);
    let mut accepts: &[usize] = (&((*m).un.accepts)[0..((*m).un.accepts).len()]);
    let mut tmask: usize = (trans.len() - 1);
    let mut amask: usize = (accepts.len() - 1);
    if !(un_compact_ok(&(trans), &(accepts), tmask, amask)) {
        return un_bad_table(is_bool);
    };
    let mut shift: u32 = (((*m).un.shift as u32) & 31u32);
    let mut start: u32 = ((1u32 << shift) & STATE_MASK);
    let mut start_w: u32 = un_start_word(&(*m), &(accepts), shift, start);
    let mut s: u32 = un_init_compact(&(*m), d, from, start, start_w);
    let mut win_lo: usize = from;
    let mut i: usize = from;
    let mut track_win: bool = !(is_bool);
    while (i < d.len()) {
        if (s <= start_w) && (((d)[i] - lo) > span) {
            let mut hit: usize = un_range_hit(d, i, lo, span);
            if (hit >= d.len()) {
                return FwdStep::NoMatch;
            };
            un_jump_compact(
                &(*m),
                d,
                hit,
                start,
                start_w,
                &mut (s),
                &mut (i),
                &mut (win_lo),
            );
        };
        match match_un_compact_step(
            &(*m),
            d,
            &(trans),
            tmask,
            &(accepts),
            amask,
            shift,
            start,
            start_w,
            track_win,
            &mut (s),
            &mut (i),
            &mut (win_lo),
        ) {
            UnStep::Cont => (),
            UnStep::Matched { value: pos } => return FwdStep::Match { value: pos },
            UnStep::Dead => return FwdStep::NoMatch,
        };
    }
    un_eof_step(
        &(*m),
        &(accepts),
        ((s >> shift) as usize),
        amask,
        win_lo,
        is_bool,
    )
}

// pkg/regex/match/scan/loops.blood:251
pub fn match_un_skip(mut m: &Matcher, mut d: &[u8], mut from: usize, mut is_bool: bool) -> FwdStep {
    if let SkipKind::Range { lo: lo, span: span } = ((*m).skip) {
        if (((*m).un.direct).len() >= 512usize) {
            return match_un_range_direct(&(*m), d, from, lo, span, is_bool);
        };
        return match_un_range(&(*m), d, from, lo, span, is_bool);
    };
    let mut trans: &[u32] = (&((*m).un.trans)[0..((*m).un.trans).len()]);
    let mut accepts: &[usize] = (&((*m).un.accepts)[0..((*m).un.accepts).len()]);
    let mut tmask: usize = (trans.len() - 1);
    let mut amask: usize = (accepts.len() - 1);
    if !(un_compact_ok(&(trans), &(accepts), tmask, amask)) {
        return un_bad_table(is_bool);
    };
    let mut shift: u32 = (((*m).un.shift as u32) & 31u32);
    let mut start: u32 = ((1u32 << shift) & STATE_MASK);
    let mut start_w: u32 = un_start_word(&(*m), &(accepts), shift, start);
    let mut is_single: bool = false;
    let mut is_fold: bool = false;
    let mut ka: u8 = 0u8;
    let mut kb: u8 = 0u8;
    let mut kc: u8 = 0u8;
    match (*m).skip {
        SkipKind::Byte { b: b } => {
            is_single = true;
            ka = b;
            kb = b;
            kc = b;
        }
        SkipKind::Byte2 { a: a, b: b } => {
            ka = a;
            kb = b;
            kc = b;
        }
        SkipKind::Byte3 { a: a, b: b, c: c } => {
            ka = a;
            kb = b;
            kc = c;
        }
        SkipKind::Fold2 { a: a, b: b } => {
            is_fold = true;
            ka = a;
            kb = b;
            kc = b;
        }
        SkipKind::Fold3 { a: a, b: b, c: c } => {
            is_fold = true;
            ka = a;
            kb = b;
            kc = c;
        }
        _ => (),
    };
    let mut fmask: u8 = if is_fold { 32u8 } else { 0u8 };
    let mut s: u32 = un_init_compact(&(*m), d, from, start, start_w);
    let mut win_lo: usize = from;
    let mut i: usize = from;
    let mut track_win: bool = !(is_bool);
    while (i < d.len()) {
        if (s <= start_w) {
            let mut v: u8 = ((d)[i] | fmask);
            if (v != ka) && (v != kb) && (v != kc) {
                let mut hit: usize = if is_single {
                    std_bytes_find_byte(&(d), (i + 1), d.len(), ka)
                } else if is_fold {
                    skip_fold3(d, (i + 1), ka, kb, kc)
                } else {
                    std_bytes_find_byte3(&(d), (i + 1), d.len(), ka, kb, kc)
                };
                if (hit >= d.len()) {
                    return FwdStep::NoMatch;
                };
                un_jump_compact(
                    &(*m),
                    d,
                    hit,
                    start,
                    start_w,
                    &mut (s),
                    &mut (i),
                    &mut (win_lo),
                );
            };
        };
        match match_un_compact_step(
            &(*m),
            d,
            &(trans),
            tmask,
            &(accepts),
            amask,
            shift,
            start,
            start_w,
            track_win,
            &mut (s),
            &mut (i),
            &mut (win_lo),
        ) {
            UnStep::Cont => (),
            UnStep::Matched { value: pos } => return FwdStep::Match { value: pos },
            UnStep::Dead => return FwdStep::NoMatch,
        };
    }
    un_eof_step(
        &(*m),
        &(accepts),
        ((s >> shift) as usize),
        amask,
        win_lo,
        is_bool,
    )
}

// pkg/regex/match/scan/loops.blood:302
pub fn match_un_teddy(
    mut m: &Matcher,
    mut td: &Teddy,
    mut d: &[u8],
    mut from: usize,
    mut is_bool: bool,
) -> FwdStep {
    let mut trans: &[u32] = (&((*m).un.trans)[0..((*m).un.trans).len()]);
    let mut accepts: &[usize] = (&((*m).un.accepts)[0..((*m).un.accepts).len()]);
    let mut tmask: usize = (trans.len() - 1);
    let mut amask: usize = (accepts.len() - 1);
    if !(un_compact_ok(&(trans), &(accepts), tmask, amask)) {
        return un_bad_table(is_bool);
    };
    let mut shift: u32 = (((*m).un.shift as u32) & 31u32);
    let mut start: u32 = ((1u32 << shift) & STATE_MASK);
    let mut start_w: u32 = un_start_word(&(*m), &(accepts), shift, start);
    let mut s: u32 = un_init_compact(&(*m), d, from, start, start_w);
    let mut win_lo: usize = from;
    let mut i: usize = from;
    let mut track_win: bool = !(is_bool);
    while (i < d.len()) {
        if (s <= start_w) {
            let mut hit: usize = Teddy_find_candidate_at(&(*td), d, i);
            if (hit >= d.len()) {
                return FwdStep::NoMatch;
            };
            if (hit > i) {
                un_jump_compact(
                    &(*m),
                    d,
                    hit,
                    start,
                    start_w,
                    &mut (s),
                    &mut (i),
                    &mut (win_lo),
                );
            };
        };
        match match_un_compact_step(
            &(*m),
            d,
            &(trans),
            tmask,
            &(accepts),
            amask,
            shift,
            start,
            start_w,
            track_win,
            &mut (s),
            &mut (i),
            &mut (win_lo),
        ) {
            UnStep::Cont => (),
            UnStep::Matched { value: pos } => return FwdStep::Match { value: pos },
            UnStep::Dead => return FwdStep::NoMatch,
        };
    }
    un_eof_step(
        &(*m),
        &(accepts),
        ((s >> shift) as usize),
        amask,
        win_lo,
        is_bool,
    )
}

// pkg/regex/match/scan/loops.blood:333
pub fn search_teddy_fwd(
    mut m: &Matcher,
    mut td: &Teddy,
    mut d: &[u8],
    mut from: usize,
) -> Option<Span> {
    let mut at: usize = from;
    let mut failed: usize = 0;
    while (at < d.len()) {
        let mut lo: usize = Teddy_find_candidate_at(&(*td), d, at);
        if (lo >= d.len()) {
            return None;
        };
        match str_fwd_longest(&(*m), d, lo, if (failed == 0) { usize::MAX } else { 64 }) {
            FwdStep::Overflow => {
                return if (((*m).accepts).len() <= 64) {
                    bytes_search_fwd64(&(*m), d, lo)
                } else {
                    bytes_search_slow(&(*m), d, lo)
                };
            }
            FwdStep::Match { value: hi } => return Some(Span { lo: lo, hi: hi }),
            FwdStep::NoMatch => (),
        };
        failed = (failed + 1);
        if (failed >= 32) && ((failed * 64) > ((lo - from) + 64)) {
            return if (((*m).accepts).len() <= 64) {
                bytes_search_fwd64(&(*m), d, lo)
            } else {
                bytes_search_slow(&(*m), d, lo)
            };
        };
        let mut w: usize = match_utf8(d, lo);
        at = (lo + (if (w == 0) { 1 } else { w }));
    }
    None
}

// pkg/regex/match/scan/loops.blood:357
#[inline]
pub fn lead_exact_hit(
    mut d: &[u8],
    mut i: usize,
    mut lit: &[u8],
    mut b0: u8,
    mut b1: u8,
    mut blast: u8,
) -> usize {
    let mut rem: usize = (d.len() - i);
    let mut loff: usize = (lit.len() - 1);
    if (rem < lit.len()) {
        return d.len();
    };
    if ((d)[i] == b0) && ((d)[(i + 1)] == b1) && ((d)[(i + loff)] == blast) {
        return i;
    };
    if (rem == lit.len()) {
        return d.len();
    };
    if (rem <= 64usize) {
        let mut lim: usize = (d.len() - loff);
        let mut p: usize = (i + 1);
        let mut misses: usize = 0;
        while (p < lim) {
            let mut hit: usize = std_bytes_find_byte(&(d), p, lim, b0);
            if (hit >= lim) {
                return d.len();
            };
            if ((d)[(hit + 1)] == b1) && ((d)[(hit + loff)] == blast) {
                return hit;
            };
            misses = (misses + 1);
            p = (hit + 1);
            if (misses >= 2usize) {
                return std_bytes_find(d, p, d.len(), lit);
            };
        }
        return d.len();
    };
    std_bytes_find(d, (i + 1), d.len(), lit)
}

// pkg/regex/match/scan/loops.blood:384
pub fn match_un_lead_exact_bool(mut m: &Matcher, mut d: &[u8], mut from: usize) -> bool {
    let mut lit: &[u8] = ((*m).prog.lead_lit).as_bytes();
    if (((from > d.len()) || (lit.len() < 2)) || ((d.len() - from) < lit.len())) {
        return false;
    };
    let mut trans: &[u32] = (&((*m).un.trans)[0..((*m).un.trans).len()]);
    let mut accepts: &[usize] = (&((*m).un.accepts)[0..((*m).un.accepts).len()]);
    let mut tmask: usize = (trans.len() - 1);
    let mut amask: usize = (accepts.len() - 1);
    if !(un_compact_ok(&(trans), &(accepts), tmask, amask)) {
        return false;
    };
    let mut shift: u32 = (((*m).un.shift as u32) & 31u32);
    let mut start: u32 = ((1u32 << shift) & STATE_MASK);
    let mut o1: usize = 0usize;
    let mut c1: u8 = (lit)[0];
    let mut o2: usize = 1usize;
    let mut c2: u8 = (lit)[1];
    if let LeadSkip::Exact {
        o1: po1,
        c1: pc1,
        o2: po2,
        c2: pc2,
        ..
    } = ((*m).lead)
    {
        if (po1 < lit.len()) && (po2 < lit.len()) {
            o1 = po1;
            c1 = pc1;
            o2 = po2;
            c2 = pc2;
        };
    };
    let mut s: u32 = start;
    let mut i: usize = from;
    let mut win: usize = from;
    while (i < d.len()) {
        if (s == start) {
            let mut hit: usize = un_lead_exact_hit(d, i, lit, o1, c1, o2, c2);
            if (hit >= d.len()) {
                return false;
            };
            i = hit;
            win = hit;
        };
        let mut b: u8 = (d)[i];
        if (b >= 128u8) {
            return matches!(
                match_un_lead(&(*m), d, win, true),
                FwdStep::Match { value: _ }
            );
        };
        let mut e: u32 =
            (trans)[(((s as usize) + (((*m).alphabet.ascii)[(b as usize)] as usize)) & tmask)];
        if (e == 0u32) {
            return false;
        };
        if (e < PURE_MATCH_BIT) {
            s = e;
            i = (i + 1);
            continue;
        };
        s = (e & STATE_MASK);
        i = (i + 1);
        let mut idx: usize = ((s >> shift) as usize);
        if (((e & PURE_MATCH_BIT) != 0)
            || match_accept(&(*m), (accepts)[(idx & amask)], idx, true, d, i))
        {
            return true;
        };
    }
    un_eof_accepts(&(*m), &(accepts), ((s >> shift) as usize), amask)
}

// pkg/regex/match/scan/loops.blood:429
pub fn match_un_lead(mut m: &Matcher, mut d: &[u8], mut from: usize, mut is_bool: bool) -> FwdStep {
    let mut trans: &[u32] = (&((*m).un.trans)[0..((*m).un.trans).len()]);
    let mut accepts: &[usize] = (&((*m).un.accepts)[0..((*m).un.accepts).len()]);
    let mut tmask: usize = (trans.len() - 1);
    let mut amask: usize = (accepts.len() - 1);
    if !(un_compact_ok(&(trans), &(accepts), tmask, amask)) {
        return un_bad_table(is_bool);
    };
    let mut shift: u32 = (((*m).un.shift as u32) & 31u32);
    let mut start: u32 = ((1u32 << shift) & STATE_MASK);
    let mut start_w: u32 = un_start_word(&(*m), &(accepts), shift, start);
    let mut lead: LeadSkip = (*m).lead;
    let mut lit: &[u8] = ((*m).prog.lead_lit).as_bytes();
    let mut s: u32 = un_init_compact(&(*m), d, from, start, start_w);
    let mut win_lo: usize = from;
    let mut i: usize = from;
    let mut track_win: bool = !(is_bool);
    while (i < d.len()) {
        if (s <= start_w) {
            let mut hit: usize = match lead {
                LeadSkip::Exact {
                    o1: o1,
                    c1: c1,
                    o2: o2,
                    c2: c2,
                    ..
                } => {
                    if (lit.len() >= 2usize) && (o1 < lit.len()) && (o2 < lit.len()) {
                        un_lead_exact_hit(d, i, lit, o1, c1, o2, c2)
                    } else {
                        lead_next(lead, lit, d, i)
                    }
                }
                LeadSkip::Fold {
                    o1: o1,
                    c1: c1,
                    m1: m1,
                    o2: o2,
                    c2: c2,
                    m2: m2,
                    ..
                } => {
                    if ((d.len() - i) < lit.len()) {
                        d.len()
                    } else if (o1 < lit.len()) && (o2 < lit.len()) {
                        if (((d)[(i + o1)] | m1) == c1) && (((d)[(i + o2)] | m2) == c2) {
                            i
                        } else {
                            lead_next(lead, lit, d, (i + 1))
                        }
                    } else {
                        lead_next(lead, lit, d, i)
                    }
                }
                LeadSkip::Byte3 { a: a, b: b3, c: c } => {
                    if ((((d)[i] == a) || ((d)[i] == b3)) || ((d)[i] == c)) {
                        i
                    } else {
                        std_bytes_find_byte3(&(d), (i + 1), d.len(), a, b3, c)
                    }
                }
                LeadSkip::None => i,
            };
            if (hit >= d.len()) {
                return FwdStep::NoMatch;
            };
            if (hit > i) {
                un_jump_compact(
                    &(*m),
                    d,
                    hit,
                    start,
                    start_w,
                    &mut (s),
                    &mut (i),
                    &mut (win_lo),
                );
            };
        };
        match match_un_compact_step(
            &(*m),
            d,
            &(trans),
            tmask,
            &(accepts),
            amask,
            shift,
            start,
            start_w,
            track_win,
            &mut (s),
            &mut (i),
            &mut (win_lo),
        ) {
            UnStep::Cont => (),
            UnStep::Matched { value: pos } => return FwdStep::Match { value: pos },
            UnStep::Dead => return FwdStep::NoMatch,
        };
    }
    un_eof_step(
        &(*m),
        &(accepts),
        ((s >> shift) as usize),
        amask,
        win_lo,
        is_bool,
    )
}

// pkg/regex/match/scan/loops.blood:484
pub fn match_un_inner_seeded_direct(
    mut m: &Matcher,
    mut d: &[u8],
    mut from: usize,
    mut first_hit: usize,
    mut is_bool: bool,
) -> FwdStep {
    let mut dtrans: &[u16] = (&((*m).un.direct)[0..((*m).un.direct).len()]);
    let mut accepts: &[usize] = (&((*m).un.accepts)[0..((*m).un.accepts).len()]);
    let mut dmask: usize = (dtrans.len() - 1usize);
    let mut amask: usize = (accepts.len() - 1usize);
    if !(un_direct_ok(&(dtrans), &(accepts), dmask, amask, 2usize)) {
        return un_bad_table(is_bool);
    };
    let mut two_starts: bool = (((*m).word_mask != 0usize) && (accepts.len() > 2usize));
    let mut start_w: usize = if two_starts { 512usize } else { 256usize };
    let mut min_b: usize = inner_min_before((*m).inner);
    let mut s: usize = (un_init_direct(&(*m), d, from, two_starts) << 8usize);
    let mut win_lo: usize = from;
    let mut i: usize = from;
    if !(is_bool) {
        let mut scan_lim: usize = if (first_hit < min_b) {
            0usize
        } else if ((first_hit - min_b) < d.len()) {
            ((first_hit - min_b) + 1usize)
        } else {
            d.len()
        };
        while (i < d.len()) {
            if (s <= start_w) && (i >= scan_lim) {
                let mut hit: usize = inner_find_hit((*m).inner, d, i);
                if (hit >= d.len()) {
                    return FwdStep::NoMatch;
                };
                scan_lim = if (hit < min_b) {
                    0usize
                } else if ((hit - min_b) < d.len()) {
                    ((hit - min_b) + 1usize)
                } else {
                    d.len()
                };
                let mut floor: usize = inner_start_floor((*m).inner, d, i, hit);
                if (floor > i) {
                    un_jump_direct(
                        &(*m),
                        d,
                        floor,
                        two_starts,
                        &mut (s),
                        &mut (i),
                        &mut (win_lo),
                    );
                };
            };
            while (i < d.len()) {
                let mut e: u32 = ((dtrans)[((s + ((d)[i] as usize)) & dmask)] as u32);
                if (e < DPURE_MATCH_BIT) {
                    s = (e as usize);
                    i = (i + 1usize);
                    if (s <= start_w) {
                        win_lo = i;
                        if (i >= scan_lim) {
                            break;
                        };
                    };
                    continue;
                };
                match match_un_direct_step(
                    &(*m),
                    d,
                    &(dtrans),
                    dmask,
                    &(accepts),
                    amask,
                    start_w,
                    two_starts,
                    true,
                    &mut (s),
                    &mut (i),
                    &mut (win_lo),
                ) {
                    UnStep::Cont => {
                        if (s <= start_w) && (i >= scan_lim) {
                            break;
                        }
                    }
                    UnStep::Matched { value: pos } => return FwdStep::Match { value: pos },
                    UnStep::Dead => return FwdStep::NoMatch,
                };
            }
        }
        return FwdStep::NoMatch;
    };
    let mut next_hit: usize = first_hit;
    let mut track_win: bool = !(is_bool);
    while (i < d.len()) {
        if (s <= start_w) && ((i + min_b) > next_hit) {
            let mut hit: usize = inner_find_hit((*m).inner, d, i);
            if (hit >= d.len()) {
                return FwdStep::NoMatch;
            };
            next_hit = hit;
            let mut floor: usize = inner_start_floor((*m).inner, d, i, hit);
            if (floor > i) {
                un_jump_direct(
                    &(*m),
                    d,
                    floor,
                    two_starts,
                    &mut (s),
                    &mut (i),
                    &mut (win_lo),
                );
            };
        };
        match match_un_direct_step(
            &(*m),
            d,
            &(dtrans),
            dmask,
            &(accepts),
            amask,
            start_w,
            two_starts,
            track_win,
            &mut (s),
            &mut (i),
            &mut (win_lo),
        ) {
            UnStep::Cont => (),
            UnStep::Matched { value: pos } => return FwdStep::Match { value: pos },
            UnStep::Dead => return FwdStep::NoMatch,
        };
    }
    un_eof_step(&(*m), &(accepts), (s >> 8usize), amask, win_lo, is_bool)
}

// pkg/regex/match/scan/loops.blood:542
pub fn match_un_inner_seeded(
    mut m: &Matcher,
    mut d: &[u8],
    mut from: usize,
    mut first_hit: usize,
    mut is_bool: bool,
) -> FwdStep {
    if (((*m).un.direct).len() >= 512usize) {
        return match_un_inner_seeded_direct(&(*m), d, from, first_hit, is_bool);
    };
    let mut trans: &[u32] = (&((*m).un.trans)[0..((*m).un.trans).len()]);
    let mut accepts: &[usize] = (&((*m).un.accepts)[0..((*m).un.accepts).len()]);
    let mut tmask: usize = (trans.len() - 1);
    let mut amask: usize = (accepts.len() - 1);
    if !(un_compact_ok(&(trans), &(accepts), tmask, amask)) {
        return un_bad_table(is_bool);
    };
    let mut shift: u32 = (((*m).un.shift as u32) & 31u32);
    let mut start: u32 = ((1u32 << shift) & STATE_MASK);
    let mut start_w: u32 = un_start_word(&(*m), &(accepts), shift, start);
    let mut min_b: usize = inner_min_before((*m).inner);
    let mut s: u32 = un_init_compact(&(*m), d, from, start, start_w);
    let mut win_lo: usize = from;
    let mut i: usize = from;
    let mut next_hit: usize = first_hit;
    let mut track_win: bool = !(is_bool);
    while (i < d.len()) {
        if (s <= start_w) && ((i + min_b) > next_hit) {
            let mut hit: usize = inner_find_hit((*m).inner, d, i);
            if (hit >= d.len()) {
                return FwdStep::NoMatch;
            };
            next_hit = hit;
            let mut floor: usize = inner_start_floor((*m).inner, d, i, hit);
            if (floor > i) {
                un_jump_compact(
                    &(*m),
                    d,
                    floor,
                    start,
                    start_w,
                    &mut (s),
                    &mut (i),
                    &mut (win_lo),
                );
            };
        };
        match match_un_compact_step(
            &(*m),
            d,
            &(trans),
            tmask,
            &(accepts),
            amask,
            shift,
            start,
            start_w,
            track_win,
            &mut (s),
            &mut (i),
            &mut (win_lo),
        ) {
            UnStep::Cont => (),
            UnStep::Matched { value: pos } => return FwdStep::Match { value: pos },
            UnStep::Dead => return FwdStep::NoMatch,
        };
    }
    un_eof_step(
        &(*m),
        &(accepts),
        ((s >> shift) as usize),
        amask,
        win_lo,
        is_bool,
    )
}
