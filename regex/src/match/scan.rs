// Ported from pkg/regex/match/scan.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/match/scan.blood:12
#[inline]
pub fn inv_allows(mut inv: &Vec<usize>, mut st: usize) -> bool {
    let mut w: usize = (st >> 6);
    ((w < (*inv).len()) && ((((*inv)[w] >> (st & 63)) & 1usize) != 0))
}

// pkg/regex/match/scan.blood:19
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum UnStep {
    Cont,
    Matched { value: usize },
    Dead,
}

// pkg/regex/match/scan.blood:27
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum UnWideStep {
    Cont { s: usize, i: usize, win_lo: usize },
    Matched { value: usize },
    Dead,
}

// pkg/regex/match/scan.blood:34
#[inline(always)]
pub fn un_direct_ok(
    mut dtrans: &[u16],
    mut accepts: &[usize],
    mut dmask: usize,
    mut amask: usize,
    mut min_accepts: usize,
) -> bool {
    (((((dtrans.len() >= 512usize) && (dtrans.len() <= DIRECT_MAX_ENTRIES))
        && (accepts.len() >= min_accepts))
        && ((dtrans.len() & dmask) == 0usize))
        && ((accepts.len() & amask) == 0usize))
}

// pkg/regex/match/scan.blood:40
#[inline(always)]
pub fn un_compact_ok(
    mut trans: &[u32],
    mut accepts: &[usize],
    mut tmask: usize,
    mut amask: usize,
) -> bool {
    ((((trans.len() > 0usize) && (accepts.len() >= 2usize)) && ((trans.len() & tmask) == 0usize))
        && ((accepts.len() & amask) == 0usize))
}

// pkg/regex/match/scan.blood:46
#[inline(always)]
pub fn un_bad_table(mut is_bool: bool) -> FwdStep {
    if is_bool {
        FwdStep::NoMatch
    } else {
        FwdStep::Overflow
    }
}

// pkg/regex/match/scan.blood:52
#[inline(always)]
pub fn un_start_word(
    mut m: &Matcher,
    mut accepts: &[usize],
    mut shift: u32,
    mut start: u32,
) -> u32 {
    if ((*m).word_mask != 0usize) && (accepts.len() > 2usize) {
        ((2u32 << shift) & STATE_MASK)
    } else {
        start
    }
}

// pkg/regex/match/scan.blood:57
#[inline(always)]
pub fn un_init_compact(
    mut m: &Matcher,
    mut d: &[u8],
    mut pos: usize,
    mut start: u32,
    mut start_w: u32,
) -> u32 {
    if (start_w != start) && (pos > 0usize) && match_prev_word_bytes(&(*m), d, pos) {
        start_w
    } else {
        start
    }
}

// pkg/regex/match/scan.blood:62
#[inline(always)]
pub fn un_init_direct(
    mut m: &Matcher,
    mut d: &[u8],
    mut pos: usize,
    mut two_starts: bool,
) -> usize {
    if two_starts && (pos > 0usize) && match_prev_word_bytes(&(*m), d, pos) {
        2usize
    } else {
        1usize
    }
}

// pkg/regex/match/scan.blood:67
#[inline(always)]
pub fn un_jump_compact(
    mut m: &Matcher,
    mut d: &[u8],
    mut hit: usize,
    mut start: u32,
    mut start_w: u32,
    mut s: &mut u32,
    mut i: &mut usize,
    mut win_lo: &mut usize,
) -> () {
    (*i) = hit;
    (*win_lo) = hit;
    if (start_w != start) {
        (*s) = if match_prev_word_bytes(&(*m), d, hit) {
            start_w
        } else {
            start
        };
    };
}

// pkg/regex/match/scan.blood:77
#[inline(always)]
pub fn un_jump_direct(
    mut m: &Matcher,
    mut d: &[u8],
    mut hit: usize,
    mut two_starts: bool,
    mut s: &mut usize,
    mut i: &mut usize,
    mut win_lo: &mut usize,
) -> () {
    (*i) = hit;
    (*win_lo) = hit;
    if two_starts {
        (*s) = if match_prev_word_bytes(&(*m), d, hit) {
            512usize
        } else {
            256usize
        };
    };
}

// pkg/regex/match/scan.blood:88
#[inline(always)]
pub fn un_eof_accepts(
    mut m: &Matcher,
    mut accepts: &[usize],
    mut state_idx: usize,
    mut amask: usize,
) -> bool {
    (((accepts)[(state_idx & amask)] & (1usize << ((*m).stride & 63usize))) != 0usize)
}

// pkg/regex/match/scan.blood:94
#[inline(always)]
pub fn un_eof_step(
    mut m: &Matcher,
    mut accepts: &[usize],
    mut state_idx: usize,
    mut amask: usize,
    mut win_lo: usize,
    mut is_bool: bool,
) -> FwdStep {
    if is_bool && un_eof_accepts(&(*m), &(accepts), state_idx, amask) {
        FwdStep::Match { value: win_lo }
    } else {
        FwdStep::NoMatch
    }
}

// pkg/regex/match/scan.blood:101
#[inline(always)]
pub fn un_range_hit(mut d: &[u8], mut i: usize, mut lo: u8, mut span: u8) -> usize {
    let mut p: usize = (i + 1usize);
    if ((d.len() - p) >= 32usize) {
        let mut pm: u32 = ((Lane::<32>::load(d, p) - lo).lev(Lane::splat(span))).bitmask();
        if (pm != 0u32) {
            return (p + ((pm as usize).trailing_zeros() as usize));
        };
        return skip_range(d, (p + 32usize), lo, span);
    };
    while (p < d.len()) && (((d)[p] - lo) > span) {
        p = (p + 1usize);
    }
    p
}

// pkg/regex/match/scan.blood:114
#[inline(always)]
pub fn un_lead_exact_hit(
    mut d: &[u8],
    mut i: usize,
    mut lit: &[u8],
    mut o1: usize,
    mut c1: u8,
    mut o2: usize,
    mut c2: u8,
) -> usize {
    let mut rem: usize = (d.len() - i);
    if (rem < lit.len()) {
        d.len()
    } else if ((d)[(i + o1)] == c1) && ((d)[(i + o2)] == c2) && lead_exact_eq(d, i, lit) {
        i
    } else if ((rem - lit.len()) >= 64usize) {
        find_exact_rare_simd(d, (i + 1usize), lit, o1, c1, o2, c2)
    } else {
        lead_exact_hit(
            d,
            (i + 1usize),
            lit,
            (lit)[0],
            (lit)[1],
            (lit)[(lit.len() - 1usize)],
        )
    }
}

// pkg/regex/match/scan.blood:130
pub fn match_un_direct_wide(
    mut m: &Matcher,
    mut d: &[u8],
    mut i: usize,
    mut s_idx: usize,
    mut win_lo: usize,
    mut two_starts: bool,
    mut accepts: &[usize],
) -> UnWideStep {
    let mut amask: usize = (accepts.len() - 1usize);
    let mut ws: WideStep = match_wide_step(&(*m), d, i);
    if (ws.width == 0usize) {
        let mut pw: bool = if (*m).ill_prev_word {
            true
        } else if (*m).word_uni {
            match_prev_word_bytes(&(*m), d, (i + 1usize))
        } else {
            false
        };
        let mut ridx: usize = if pw && two_starts { 2usize } else { 1usize };
        let mut ni: usize = (i + 1usize);
        if ((accepts)[(ridx & amask)] != 0usize)
            && match_accept(&(*m), (accepts)[(ridx & amask)], ridx, true, d, ni)
        {
            return UnWideStep::Matched { value: ni };
        };
        return UnWideStep::Cont {
            s: (ridx << 8usize),
            i: ni,
            win_lo: ni,
        };
    };
    let mut trans: &[u32] = (&((*m).un.trans)[0..((*m).un.trans).len()]);
    let mut tmask: usize = (trans.len() - 1usize);
    if ((trans.len() == 0usize) || ((trans.len() & tmask) != 0usize)) {
        return UnWideStep::Dead;
    };
    let mut shift: u32 = (((*m).un.shift as u32) & 31u32);
    let mut we: u32 = (trans)[(((s_idx << (shift as usize)) + ws.cls) & tmask)];
    if (we == 0u32) {
        return UnWideStep::Dead;
    };
    let mut nidx: usize = (((we & STATE_MASK) >> shift) as usize);
    let mut ns: usize = (nidx << 8usize);
    let mut ni: usize = (i + ws.width);
    let mut idle_lim: usize = if two_starts { 512usize } else { 256usize };
    let mut nw: usize = if (ns <= idle_lim) { ni } else { win_lo };
    if (we >= PURE_MATCH_BIT)
        && (((we & PURE_MATCH_BIT) != 0u32)
            || match_accept(&(*m), (accepts)[(nidx & amask)], nidx, true, d, ni))
    {
        return UnWideStep::Matched { value: nw };
    };
    UnWideStep::Cont {
        s: ns,
        i: ni,
        win_lo: nw,
    }
}

// pkg/regex/match/scan.blood:163
#[cold]
pub fn match_un_wide(
    mut m: &Matcher,
    mut d: &[u8],
    mut i: usize,
    mut s: u32,
    mut win_lo: usize,
    mut start: u32,
    mut start_w: u32,
    mut shift: u32,
    mut trans: &[u32],
    mut tmask: usize,
    mut accepts: &[usize],
    mut amask: usize,
    mut track_win: bool,
) -> UnWideStep {
    let mut ws: WideStep = match_wide_step(&(*m), d, i);
    if (ws.width == 0usize) {
        let mut pw: bool = if (*m).ill_prev_word {
            true
        } else if (*m).word_uni {
            match_prev_word_bytes(&(*m), d, (i + 1usize))
        } else {
            false
        };
        let mut rst: u32 = if pw { start_w } else { start };
        let mut ridx: usize = if pw && (accepts.len() > 2usize) {
            2usize
        } else {
            1usize
        };
        let mut ni: usize = (i + 1usize);
        if ((accepts)[ridx] != 0usize) && match_accept(&(*m), (accepts)[ridx], ridx, true, d, ni) {
            return UnWideStep::Matched { value: ni };
        };
        return UnWideStep::Cont {
            s: (rst as usize),
            i: ni,
            win_lo: ni,
        };
    };
    let mut e: u32 = (trans)[(((s as usize) + ws.cls) & tmask)];
    if (e == 0u32) {
        return UnWideStep::Dead;
    };
    let mut ns: u32 = (e & STATE_MASK);
    let mut ni: usize = (i + ws.width);
    let mut nw: usize = if track_win && (ns <= start_w) {
        ni
    } else {
        win_lo
    };
    let mut idx: usize = ((ns >> shift) as usize);
    if (e >= PURE_MATCH_BIT)
        && (((e & PURE_MATCH_BIT) != 0u32)
            || match_accept(&(*m), (accepts)[(idx & amask)], idx, true, d, ni))
    {
        return UnWideStep::Matched { value: nw };
    };
    UnWideStep::Cont {
        s: (ns as usize),
        i: ni,
        win_lo: nw,
    }
}

// pkg/regex/match/scan.blood:192
#[inline(always)]
pub fn match_un_direct_step(
    mut m: &Matcher,
    mut d: &[u8],
    mut dtrans: &[u16],
    mut dmask: usize,
    mut accepts: &[usize],
    mut amask: usize,
    mut idle_lim: usize,
    mut two_starts: bool,
    mut track_win: bool,
    mut s: &mut usize,
    mut i: &mut usize,
    mut win_lo: &mut usize,
) -> UnStep {
    let mut e: u32 = ((dtrans)[(((*s) + ((d)[(*i)] as usize)) & dmask)] as u32);
    if (e < DPURE_MATCH_BIT) {
        (*s) = (e as usize);
        (*i) = ((*i) + 1usize);
        if track_win && ((*s) <= idle_lim) {
            (*win_lo) = (*i);
        };
        return UnStep::Cont;
    };
    if (e >= DDEAD_U32) {
        if (e == DDEAD_U32) {
            return UnStep::Dead;
        };
        return match match_un_direct_wide(
            &(*m),
            d,
            (*i),
            ((*s) >> 8usize),
            (*win_lo),
            two_starts,
            &(accepts),
        ) {
            UnWideStep::Matched { value: pos } => UnStep::Matched { value: pos },
            UnWideStep::Dead => UnStep::Dead,
            UnWideStep::Cont {
                s: ns,
                i: ni,
                win_lo: nw,
            } => {
                (*s) = ns;
                (*i) = ni;
                if track_win {
                    (*win_lo) = nw;
                };
                UnStep::Cont
            }
        };
    };
    (*s) = ((e & DSTATE_MASK) as usize);
    (*i) = ((*i) + 1usize);
    if track_win && ((*s) <= idle_lim) {
        (*win_lo) = (*i);
    };
    let mut idx: usize = ((*s) >> 8usize);
    if (((e & DPURE_MATCH_BIT) != 0u32)
        || match_accept(&(*m), (accepts)[(idx & amask)], idx, true, d, (*i)))
    {
        return UnStep::Matched { value: (*win_lo) };
    };
    UnStep::Cont
}

// pkg/regex/match/scan.blood:231
#[inline(always)]
pub fn match_un_compact_step(
    mut m: &Matcher,
    mut d: &[u8],
    mut trans: &[u32],
    mut tmask: usize,
    mut accepts: &[usize],
    mut amask: usize,
    mut shift: u32,
    mut start: u32,
    mut start_w: u32,
    mut track_win: bool,
    mut s: &mut u32,
    mut i: &mut usize,
    mut win_lo: &mut usize,
) -> UnStep {
    let mut b: u8 = (d)[(*i)];
    if (b < 128u8) {
        let mut e: u32 =
            (trans)[((((*s) as usize) + (((*m).alphabet.ascii)[(b as usize)] as usize)) & tmask)];
        if (e == 0u32) {
            return UnStep::Dead;
        };
        if (e < PURE_MATCH_BIT) {
            (*s) = e;
            (*i) = ((*i) + 1usize);
            if track_win && ((*s) <= start_w) {
                (*win_lo) = (*i);
            };
            return UnStep::Cont;
        };
        (*s) = (e & STATE_MASK);
        (*i) = ((*i) + 1usize);
        if track_win && ((*s) <= start_w) {
            (*win_lo) = (*i);
        };
        let mut idx: usize = (((*s) >> shift) as usize);
        if (((e & PURE_MATCH_BIT) != 0u32)
            || match_accept(&(*m), (accepts)[(idx & amask)], idx, true, d, (*i)))
        {
            return UnStep::Matched { value: (*win_lo) };
        };
        return UnStep::Cont;
    };
    match match_un_wide(
        &(*m),
        d,
        (*i),
        (*s),
        (*win_lo),
        start,
        start_w,
        shift,
        &(trans),
        tmask,
        &(accepts),
        amask,
        track_win,
    ) {
        UnWideStep::Matched { value: pos } => UnStep::Matched { value: pos },
        UnWideStep::Dead => UnStep::Dead,
        UnWideStep::Cont {
            s: ns,
            i: ni,
            win_lo: nw,
        } => {
            (*s) = (ns as u32);
            (*i) = ni;
            (*win_lo) = nw;
            UnStep::Cont
        }
    }
}

// pkg/regex/match/scan.blood:272
pub fn str_un_window(mut m: &Matcher, mut d: &[u8], mut from: usize) -> FwdStep {
    if (from > d.len()) {
        return FwdStep::NoMatch;
    };
    if let Some(td) = ((*m).teddy.as_ref()) {
        return match_un_teddy(&(*m), &(td), d, from, false);
    };
    if inner_ready((*m).inner, d, from) {
        let mut hit: usize = inner_find_hit((*m).inner, d, from);
        if (hit >= d.len()) {
            return FwdStep::NoMatch;
        };
        let mut floor: usize = inner_start_floor((*m).inner, d, from, hit);
        return if (((*m).un.direct).len() >= 512usize) {
            match_un_inner_seeded_direct(&(*m), d, floor, hit, false)
        } else {
            match_un_inner_seeded(&(*m), d, floor, hit, false)
        };
    };
    if !(matches!((*m).lead, LeadSkip::None)) {
        return match_un_lead(&(*m), d, from, false);
    };
    if !(matches!((*m).skip, SkipKind::None)) {
        return match_un_skip(&(*m), d, from, false);
    };
    if (((*m).un.direct).len() >= 512usize) {
        return if (((*m).word_mask == 0usize) || (((*m).un.accepts).len() <= 2usize)) {
            match_un_plain_direct_win1(&(*m), d, from)
        } else {
            match_un_plain_direct_win2(&(*m), d, from)
        };
    };
    match_un_plain(&(*m), d, from, false)
}

// pkg/regex/match/scan.blood:298
pub fn search_fast(mut m: &Matcher, mut d: &[u8], mut from: usize) -> Option<Span> {
    if (from > d.len()) {
        return None;
    };
    if (*m).anchored {
        return match str_fwd_longest(&(*m), d, 0, usize::MAX) {
            FwdStep::NoMatch => None,
            FwdStep::Overflow => bytes_search_slow(&(*m), d, 0),
            FwdStep::Match { value: hi } => Some(Span { lo: 0, hi: hi }),
        };
    };
    match (*m).lead {
        LeadSkip::Exact {
            full: true,
            o1: o1,
            c1: c1,
            o2: o2,
            c2: c2,
        } => {
            let mut lit: &[u8] = ((*m).prog.lead_lit).as_bytes();
            let mut hit: usize = if (lit.len() >= 2usize)
                && ((d.len() - from) >= 128usize)
                && (o1 < lit.len())
                && (o2 < lit.len())
            {
                find_exact_rare_simd(d, from, lit, o1, c1, o2, c2)
            } else {
                std_bytes_find(d, from, d.len(), lit)
            };
            return if (hit < d.len()) {
                Some(Span {
                    lo: hit,
                    hi: (hit + lit.len()),
                })
            } else {
                None
            };
        }
        LeadSkip::Fold {
            full: true,
            o1: o1,
            c1: c1,
            m1: m1,
            o2: o2,
            c2: c2,
            m2: m2,
            fmask: fmask,
        } => {
            let mut hit: usize = lead_fold_next(
                d,
                from,
                ((*m).prog.lead_lit).as_bytes(),
                o1,
                c1,
                m1,
                o2,
                c2,
                m2,
                fmask,
            );
            return if (hit < d.len()) {
                Some(Span {
                    lo: hit,
                    hi: (hit + (*m).prog.lead_lit.len()),
                })
            } else {
                None
            };
        }
        _ => (),
    };
    let mut win_lo: usize = match str_un_window(&(*m), d, from) {
        FwdStep::NoMatch => return None,
        FwdStep::Overflow => return bytes_search_slow(&(*m), d, from),
        FwdStep::Match { value: pos } => pos,
    };
    let mut lo: usize = win_lo;
    let mut tries: usize = 0;
    while (lo <= d.len()) {
        if (tries >= 16) {
            return bytes_search_slow(&(*m), d, win_lo);
        };
        tries = (tries + 1);
        match str_fwd_longest(&(*m), d, lo, if (tries == 1) { usize::MAX } else { 64 }) {
            FwdStep::Overflow => return bytes_search_slow(&(*m), d, win_lo),
            FwdStep::Match { value: hi } => return Some(Span { lo: lo, hi: hi }),
            FwdStep::NoMatch => (),
        };
        if (lo >= d.len()) {
            break;
        };
        let mut w: usize = match_utf8(d, lo);
        lo = (lo + (if (w == 0) { 1 } else { w }));
    }
    None
}

// pkg/regex/match/scan.blood:348
pub fn search_fast_cached(
    mut m: &Matcher,
    mut d: &[u8],
    mut from: usize,
    mut dead_ck: &[usize],
    mut ck_shift: u32,
    mut saw_dead: &mut bool,
) -> Option<Span> {
    if (from > d.len()) {
        return None;
    };
    let mut win_lo: usize = match str_un_window(&(*m), d, from) {
        FwdStep::NoMatch => return None,
        FwdStep::Overflow => return bytes_search_slow(&(*m), d, from),
        FwdStep::Match { value: pos } => pos,
    };
    let mut lo: usize = win_lo;
    let mut tries: usize = 0;
    while (lo <= d.len()) {
        if (tries >= 16) {
            return bytes_search_slow(&(*m), d, win_lo);
        };
        tries = (tries + 1);
        let mut step: FwdStep = if (tries == 1) && ((d.len() - lo) >= DEAD_CK_TRIGGER) {
            str_fwd_longest_cached(&(*m), d, lo, &(dead_ck), ck_shift, &mut (*saw_dead))
        } else {
            str_fwd_longest(&(*m), d, lo, if (tries == 1) { usize::MAX } else { 64 })
        };
        match step {
            FwdStep::Overflow => return bytes_search_slow(&(*m), d, win_lo),
            FwdStep::Match { value: hi } => return Some(Span { lo: lo, hi: hi }),
            FwdStep::NoMatch => (),
        };
        if (lo >= d.len()) {
            break;
        };
        let mut w: usize = match_utf8(d, lo);
        lo = (lo + (if (w == 0) { 1 } else { w }));
    }
    None
}

// pkg/regex/match/scan.blood:382
#[inline]
pub fn fwd64_prefilter(
    mut m: &Matcher,
    mut d: &[u8],
    mut at: usize,
    mut use_inner: bool,
    mut use_lead: bool,
    mut use_skip: bool,
    mut min_b: usize,
    mut has_hit: &mut bool,
    mut next_hit: &mut usize,
) -> usize {
    if let Some(td) = ((*m).teddy.as_ref()) {
        return Teddy_find_candidate_at(&(td), d, at);
    };
    if let Some(td) = ((*m).prog.teddy.as_ref()) {
        return Teddy_find_candidate_at(&(td), d, at);
    };
    if use_inner {
        if (!(*has_hit) || ((at + min_b) > (*next_hit))) {
            let mut hit: usize = inner_find_hit((*m).prog.inner, d, at);
            if (hit >= d.len()) {
                return d.len();
            };
            (*has_hit) = true;
            (*next_hit) = hit;
            return inner_start_floor((*m).prog.inner, d, at, hit);
        };
        return at;
    };
    if use_lead {
        return lead_next((*m).prog.lead, ((*m).prog.lead_lit).as_bytes(), d, at);
    };
    if use_skip && (at < d.len()) && !(skip_hits_byte((*m).prog.skip, (d)[at])) {
        return skip_next((*m).prog.skip, d, (at + 1));
    };
    at
}

// pkg/regex/match/scan.blood:416
pub fn bytes_search_fwd64(mut m: &Matcher, mut d: &[u8], mut from: usize) -> Option<Span> {
    if (from > d.len()) {
        return None;
    };
    let mut trans: &[u32] = (&((*m).fwd.trans)[0..((*m).fwd.trans).len()]);
    let mut accepts: &[usize] = (&((*m).fwd.accepts)[0..((*m).fwd.accepts).len()]);
    let mut tmask: usize = (trans.len() - 1);
    let mut amask: usize = (accepts.len() - 1);
    let mut states: usize = ((*m).accepts).len();
    if (((((trans.len() == 0) || (accepts.len() < 2)) || (states > 64))
        || ((trans.len() & tmask) != 0))
        || ((accepts.len() & amask) != 0))
    {
        return bytes_search_slow(&(*m), d, from);
    };
    let mut shift: u32 = (((*m).fwd.shift as u32) & 31u32);
    let mut has_wb: bool = ((*m).word_start != 1);
    let mut init1_acc: usize = (accepts)[1];
    let mut idle_acc_ok: bool =
        ((init1_acc == 0) && (!(has_wb) || ((accepts)[((*m).word_start & amask)] == 0)));
    let mut use_inner: bool = (!((*m).anchored) && inner_ready((*m).prog.inner, d, from));
    let mut use_lead: bool =
        ((!((*m).anchored) && !(use_inner)) && !(matches!((*m).prog.lead, LeadSkip::None)));
    let mut use_skip: bool = (((!((*m).anchored) && !(use_inner)) && !(use_lead))
        && !(matches!((*m).prog.skip, SkipKind::None)));
    let mut has_teddy: bool =
        ((matches!((*m).teddy, Some(_))) || (matches!((*m).prog.teddy, Some(_))));
    let mut can_jump: bool =
        ((!((*m).anchored) && idle_acc_ok) && (((use_inner || use_lead) || use_skip) || has_teddy));
    let mut min_b: usize = inner_min_before((*m).prog.inner);
    let mut has_hit: bool = false;
    let mut next_hit: usize = 0;
    let mut at: usize = from;
    if can_jump {
        let mut j: usize = fwd64_prefilter(
            &(*m),
            d,
            at,
            use_inner,
            use_lead,
            use_skip,
            min_b,
            &mut (has_hit),
            &mut (next_hit),
        );
        if (j >= d.len()) {
            return None;
        };
        if (j > at) {
            at = j;
        };
    };
    let mut live: [usize; 64] = [0usize; 64];
    let mut next: [usize; 64] = [0usize; 64];
    let mut live_mask: usize = 0;
    let mut hit: Option<Span> = None;
    let mut best: usize = usize::MAX;
    let mut prev_w: bool = (((*m).word_start != 1) && match_prev_word_bytes(&(*m), d, at));
    let mut first_pass: bool = true;
    while (at < d.len()) {
        if can_jump && (live_mask == 0) && !(first_pass) {
            let mut jump: usize = fwd64_prefilter(
                &(*m),
                d,
                at,
                use_inner,
                use_lead,
                use_skip,
                min_b,
                &mut (has_hit),
                &mut (next_hit),
            );
            if (jump >= d.len()) {
                return hit;
            };
            if (jump > at) {
                at = jump;
                prev_w = (has_wb && match_prev_word_bytes(&(*m), d, at));
            };
        };
        first_pass = false;
        let mut b: u8 = (d)[at];
        let mut width: usize = 1;
        let mut cls: usize = 0;
        if (b < 128u8) {
            cls = (((*m).alphabet.ascii)[(b as usize)] as usize);
            if (live_mask == 0) && !(has_wb) && idle_acc_ok && !((*m).anchored) {
                let mut row1: usize = (1usize << (shift as usize));
                let mut e0: u32 = (trans)[((row1 + cls) & tmask)];
                if (e0 == 0u32) {
                    at = (at + 1);
                    continue;
                };
                let mut to0: usize = ((((e0 & STATE_MASK) >> shift) as usize) & 63);
                let mut stop0: usize = (at + 1);
                if (e0 >= PURE_MATCH_BIT)
                    && (((e0 & PURE_MATCH_BIT) != 0)
                        || match_accept(&(*m), (accepts)[(to0 & amask)], to0, false, d, stop0))
                {
                    hit = better(hit, Span { lo: at, hi: stop0 });
                    if (at < best) {
                        best = at;
                    };
                };
                (live)[to0] = at;
                live_mask = (1usize << to0);
                at = stop0;
                continue;
            };
        } else {
            let mut ws: WideStep = match_wide_step(&(*m), d, at);
            width = ws.width;
            cls = ws.cls;
        };
        let mut init: usize = if prev_w { (*m).word_start } else { 1 };
        let mut fresh: bool = ((at == from) || !((*m).anchored));
        if (width == 0) {
            if fresh && inv_allows(&((*m).inv), init) {
                hit = better(hit, Span { lo: at, hi: at });
                if (at < best) {
                    best = at;
                };
            };
            if ((*m).anchored || (best != usize::MAX)) {
                return hit;
            };
            live_mask = 0;
            prev_w = if (*m).ill_prev_word {
                true
            } else if (*m).word_uni {
                match_prev_word_bytes(&(*m), d, (at + 1))
            } else {
                false
            };
            at = (at + 1);
            continue;
        };
        if fresh && (((accepts)[(init & amask)] & (1usize << (cls & 63))) != 0) {
            hit = better(hit, Span { lo: at, hi: at });
            if (at < best) {
                best = at;
            };
        };
        let mut next_mask: usize = 0;
        let mut lm: usize = live_mask;
        while (lm != 0) {
            let mut st: usize = ((lm).trailing_zeros() as usize);
            lm = (lm & (lm - 1));
            let mut lo: usize = (live)[st];
            let mut e: u32 = (trans)[(((st << (shift as usize)) + cls) & tmask)];
            if (e != 0u32) {
                let mut to: usize = ((((e & STATE_MASK) >> shift) as usize) & 63);
                let mut bit: usize = (1usize << to);
                if ((next_mask & bit) == 0) {
                    (next)[to] = lo;
                    next_mask = (next_mask | bit);
                } else if (lo < (next)[to]) {
                    (next)[to] = lo;
                };
            };
        }
        if fresh {
            let mut e: u32 = (trans)[(((init << (shift as usize)) + cls) & tmask)];
            if (e != 0u32) {
                let mut to: usize = ((((e & STATE_MASK) >> shift) as usize) & 63);
                let mut bit: usize = (1usize << to);
                if ((next_mask & bit) == 0) {
                    (next)[to] = at;
                    next_mask = (next_mask | bit);
                } else if (at < (next)[to]) {
                    (next)[to] = at;
                };
            };
        };
        let mut stop: usize = (at + width);
        let mut low: usize = usize::MAX;
        let mut nm: usize = next_mask;
        while (nm != 0) {
            let mut st: usize = ((nm).trailing_zeros() as usize);
            nm = (nm & (nm - 1));
            let mut lo: usize = (next)[st];
            (live)[st] = lo;
            if (lo < low) {
                low = lo;
            };
            let mut acc: usize = (accepts)[(st & amask)];
            if (acc != 0) && match_accept(&(*m), acc, st, false, d, stop) {
                hit = better(hit, Span { lo: lo, hi: stop });
                if (lo < best) {
                    best = lo;
                };
            };
        }
        live_mask = next_mask;
        prev_w = (has_wb && ((((*m).word_mask >> cls) & 1) != 0));
        if (low > best) {
            return hit;
        };
        at = stop;
    }
    if (!((*m).anchored) || ((from == 0) && (d.len() == 0))) {
        let mut init_eof: usize = if prev_w { (*m).word_start } else { 1 };
        if (((accepts)[(init_eof & amask)] & (1usize << ((*m).stride & 63))) != 0) {
            hit = better(
                hit,
                Span {
                    lo: d.len(),
                    hi: d.len(),
                },
            );
        };
    };
    hit
}

// pkg/regex/match/scan.blood:567
#[inline]
pub fn candidate_mask64(mut data: &[u8], mut at: usize, mut b: u8, mut fold: bool) -> usize {
    if fold {
        (std_bytes_mask64(&(data), at, b) | std_bytes_mask64(&(data), at, (b - 32u8)))
    } else {
        std_bytes_mask64(&(data), at, b)
    }
}

// pkg/regex/match/scan.blood:584
pub fn Matcher_next_candidate(
    mut m: &Matcher,
    mut data: &[u8],
    mut from: usize,
    mut to: usize,
) -> usize {
    if (from >= to) {
        return to;
    };
    if let Some(ac) = ((*m).wide.as_ref()) {
        let mut hit: usize = AhoCorasick_find_candidate_at(&(ac), &(*m), data, from);
        return if (hit < to) { hit } else { to };
    };
    if let Some(td) = ((*m).teddy.as_ref()) {
        let mut hit: usize = Teddy_find_candidate_at(&(td), data, from);
        return if (hit < to) { hit } else { to };
    };
    if let Some(td) = ((*m).prog.teddy.as_ref()) {
        let mut hit: usize = Teddy_find_candidate_at(&(td), data, from);
        return if (hit < to) { hit } else { to };
    };
    match (*m).prefilter {
        Prefilter::None => from,
        Prefilter::Byte { anchor: anchor, .. } => {
            if (anchor.min_before > (data.len() - from)) {
                return to;
            };
            let mut lo: usize = (from + anchor.min_before);
            let mut hit: usize = if anchor.fold {
                std_bytes_find_byte2(&(data), lo, data.len(), anchor.b, (anchor.b - 32u8))
            } else {
                std_bytes_find_byte(&(data), lo, data.len(), anchor.b)
            };
            if (hit >= data.len()) {
                return to;
            };
            if (hit < to) { hit } else { (to - 1) }
        }
        Prefilter::Pair {
            first: first,
            b2: b2,
            fold2: fold2,
            gap: gap,
            ..
        } => {
            if (first.min_before > (data.len() - from)) {
                return to;
            };
            let mut at: usize = (from + first.min_before);
            while (gap < (data.len() - at)) {
                if (((data.len() - at) - gap) >= 64) {
                    let mut hits: usize = (candidate_mask64(data, at, first.b, first.fold)
                        & candidate_mask64(data, (at + gap), b2, fold2));
                    if (hits != 0) {
                        let mut hit: usize = (at + ((hits).trailing_zeros() as usize));
                        return if (hit < to) { hit } else { (to - 1) };
                    };
                    at += 64;
                } else {
                    let mut b1: u8 = (data)[at];
                    let mut c2: u8 = (data)[(at + gap)];
                    let mut ok1: bool = if first.fold {
                        ((b1 | 32u8) == first.b)
                    } else {
                        (b1 == first.b)
                    };
                    let mut ok2: bool = if fold2 {
                        ((c2 | 32u8) == b2)
                    } else {
                        (c2 == b2)
                    };
                    if ok1 && ok2 {
                        return if (at < to) { at } else { (to - 1) };
                    };
                    at += 1;
                };
            }
            to
        }
    }
}
