// Ported from pkg/regex/match/find.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/match/find.blood:8
pub fn Matcher_captures(mut m: &Matcher, mut hay: &str) -> Option<Captures> {
    Matcher_captures_at(&(*m), &(hay), 0)
}

// pkg/regex/match/find.blood:15
#[inline(always)]
pub fn needs_unicode_pike(mut m: &Matcher, mut d: &[u8]) -> bool {
    ((*m).has_uni_nwb && !(std_bytes_is_ascii(d)))
}

// pkg/regex/match/find.blood:20
pub fn prelocate_captures(mut m: &Matcher, mut d: &[u8]) -> bool {
    if let Some(_) = ((*m).wide.clone()) {
        return true;
    };
    (if let None = ((*m).prog.run.clone())
        && !((*m).use_pike)
        && (Matcher_has_flat_dfa(&(*m)) || matches!((*m).teddy, Some(_)))
        && !(needs_unicode_pike(&(*m), d))
    {
        true
    } else {
        false
    })
}

// pkg/regex/match/find.blood:27
#[inline(always)]
pub fn prelocate_capture_one(
    mut m: &Matcher,
    mut hay: &str,
    mut start: usize,
    mut direct_win: bool,
    mut w: &mut PikeWork,
) -> Option<Captures> {
    if direct_win && ((*m).prog.captures < (CAP_INLINE_SLOTS / 2usize)) {
        let mut s0: usize = if (*m).prog.byte_mode {
            start
        } else {
            align_utf8_ceil((hay).as_bytes(), start)
        };
        if (((*hay).len() - s0) < (*m).prog.min_bytes) {
            return None;
        };
        match str_un_window(&(*m), (hay).as_bytes(), s0) {
            FwdStep::NoMatch => return None,
            FwdStep::Overflow => (),
            FwdStep::Match { value: win_lo } => {
                if let Some(cap) = (pike_try_captures_onepass_at(
                    &((*m).prog),
                    &((*m).alphabet),
                    (hay).as_bytes(),
                    win_lo,
                )) {
                    return Some(cap.clone());
                };
            }
        };
    };
    match search_at(&(*m), (hay).as_bytes(), start, false) {
        Some(sp) => pike_captures_exact_at(
            &((*m).prog),
            &((*m).alphabet),
            &mut (*w),
            (hay).as_bytes(),
            sp.lo,
        ),
        None => None,
    }
}

// pkg/regex/match/find.blood:48
pub fn Matcher_captures_at(mut m: &Matcher, mut hay: &str, mut from: usize) -> Option<Captures> {
    if (from > (*hay).len()) {
        return None;
    };
    if (*m).anchored && (from > 0) {
        return None;
    };
    let mut start: usize = if (*m).prog.byte_mode {
        from
    } else {
        align_utf8_ceil((hay).as_bytes(), from)
    };
    if (((*hay).len() - start) < (*m).prog.min_bytes) {
        return None;
    };
    if prelocate_captures(&(*m), (hay).as_bytes()) {
        let mut direct_win: bool = (if !((*m).anchored)
            && !((*m).use_pike)
            && let None = ((*m).teddy.clone())
            && let None = ((*m).wide.clone())
            && let None = ((*m).prog.run.clone())
            && (((*m).un.trans).len() > 0usize)
            && (((*m).fwd.trans).len() > 0usize)
        {
            true
        } else {
            false
        });
        let mut w: PikeWork = pike_work_empty();
        return prelocate_capture_one(&(*m), &(hay), start, direct_win, &mut (w));
    };
    let mut w: PikeWork = pike_work_for(&((*m).prog));
    pike_captures_bytes(
        &((*m).prog),
        &((*m).alphabet),
        &mut (w),
        (hay).as_bytes(),
        start,
    )
}

// pkg/regex/match/find.blood:66
pub fn Matcher_captures_all(mut m: &Matcher, mut hay: &str) -> Vec<Captures> {
    let mut out: Vec<Captures> = Vec::<Captures>::new();
    if ((*hay).len() < (*m).prog.min_bytes) {
        return out.clone();
    };
    if prelocate_captures(&(*m), (hay).as_bytes()) {
        let mut direct_win: bool = (if !((*m).anchored)
            && !((*m).use_pike)
            && let None = ((*m).teddy.clone())
            && let None = ((*m).wide.clone())
            && let None = ((*m).prog.run.clone())
            && (((*m).un.trans).len() > 0usize)
            && (((*m).fwd.trans).len() > 0usize)
        {
            true
        } else {
            false
        });
        let mut w: PikeWork = pike_work_empty();
        let mut at: usize = 0;
        let mut last_end: Option<usize> = None;
        while (at <= (*hay).len()) {
            match prelocate_capture_one(&(*m), &(hay), at, direct_win, &mut (w)) {
                Some(cap) => {
                    let mut sp: Span = Span {
                        lo: cap_slot(&(cap), 0),
                        hi: cap_slot(&(cap), 1),
                    };
                    if (sp.lo == sp.hi) && (last_end == Some(sp.hi)) {
                        at = pike_step_empty_mode((hay).as_bytes(), sp.lo, (*m).prog.byte_mode);
                    } else {
                        (out).push(cap.clone());
                        last_end = Some(sp.hi);
                        at = pike_advance_mode((hay).as_bytes(), sp, (*m).prog.byte_mode);
                    };
                }
                None => break,
            };
            if (*m).anchored && (at > 0) {
                break;
            };
        }
        return out.clone();
    };
    let mut w: PikeWork = pike_work_for(&((*m).prog));
    let mut at: usize = 0;
    let mut last_end: Option<usize> = None;
    while (at <= (*hay).len()) {
        match pike_captures_bytes(
            &((*m).prog),
            &((*m).alphabet),
            &mut (w),
            (hay).as_bytes(),
            at,
        ) {
            Some(cap) => {
                let mut sp: Span = Span {
                    lo: cap_slot(&(cap), 0),
                    hi: cap_slot(&(cap), 1),
                };
                if (sp.lo == sp.hi) && (last_end == Some(sp.hi)) {
                    at = pike_step_empty_mode((hay).as_bytes(), sp.lo, (*m).prog.byte_mode);
                } else {
                    (out).push(cap.clone());
                    last_end = Some(sp.hi);
                    at = pike_advance_mode((hay).as_bytes(), sp, (*m).prog.byte_mode);
                };
            }
            None => break,
        };
    }
    out.clone()
}

// pkg/regex/match/find.blood:115
pub fn Matcher_capture_names(mut m: &Matcher) -> &[String] {
    (&((*m).prog.names)[0..((*m).prog.names).len()])
}

// pkg/regex/match/find.blood:120
pub fn Matcher_capture_index(mut m: &Matcher, mut name: &str) -> Option<usize> {
    pike_name_index(&((*m).prog.names), &(name))
}

// pkg/regex/match/find.blood:125
pub fn Matcher_matches(mut m: &Matcher, mut s: &str) -> bool {
    matches_bytes(&(*m), (s).as_bytes())
}

// pkg/regex/match/find.blood:128
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FwdWideRes {
    pub st: usize,
    pub i: usize,
    pub e: u32,
}

// pkg/regex/match/find.blood:131
pub fn match_fwd_direct_wide(
    mut m: &Matcher,
    mut d: &[u8],
    mut i: usize,
    mut st_idx: usize,
) -> FwdWideRes {
    let mut ws: WideStep = match_wide_step(&(*m), d, i);
    if (ws.width == 0usize) {
        return FwdWideRes {
            st: 0usize,
            i: i,
            e: 0u32,
        };
    };
    let mut trans: &[u32] = (&((*m).fwd.trans)[0..((*m).fwd.trans).len()]);
    let mut tmask: usize = (trans.len() - 1usize);
    if ((trans.len() == 0usize) || ((trans.len() & tmask) != 0usize)) {
        return FwdWideRes {
            st: 0usize,
            i: i,
            e: 0u32,
        };
    };
    let mut shift: u32 = (((*m).fwd.shift as u32) & 31u32);
    let mut we: u32 = (trans)[(((st_idx << (shift as usize)) + ws.cls) & tmask)];
    if (we == 0u32) {
        return FwdWideRes {
            st: 0usize,
            i: i,
            e: 0u32,
        };
    };
    let mut nidx: usize = (((we & STATE_MASK) >> shift) as usize);
    FwdWideRes {
        st: (nidx << 8usize),
        i: (i + ws.width),
        e: we,
    }
}

// pkg/regex/match/find.blood:145
#[cold]
pub fn matches_bytes_pike(mut m: &Matcher, mut d: &[u8]) -> bool {
    let mut w: PikeWork = pike_work_for(&((*m).prog));
    pike_matches_bytes(&((*m).prog), &((*m).alphabet), &mut (w), d)
}

// pkg/regex/match/find.blood:153
pub fn matches_bytes(mut m: &Matcher, mut d: &[u8]) -> bool {
    if (d.len() < (*m).prog.min_bytes) {
        return false;
    };
    if let Some(run) = ((*m).prog.run.clone()) {
        return matches!(
            run_find(&(run), &((*m).alphabet), d, 0, RunQuery::Whole),
            Some(_)
        );
    };
    if (*m).use_pike {
        return matches_bytes_pike(&(*m), d);
    };
    if (*m).teddy_full {
        if let Some(td) = ((*m).teddy.clone()) {
            return Teddy_matches_whole(&(td), d);
        };
    };
    match (*m).lead {
        LeadSkip::Exact { full: true, .. } => {
            return std_bytes_eq(d, ((*m).prog.lead_lit).as_bytes());
        }
        LeadSkip::Fold {
            full: true,
            fmask: fmask,
            ..
        } => {
            return ((d.len() == (*m).prog.lead_lit.len())
                && eq_fold_lit(d, 0, ((*m).prog.lead_lit).as_bytes(), fmask));
        }
        _ => (),
    };
    let mut accepts: &[usize] = (&((*m).fwd.accepts)[0..((*m).fwd.accepts).len()]);
    let mut amask: usize = (accepts.len() - 1);
    let mut dtrans: &[u16] = (&((*m).fwd.direct)[0..((*m).fwd.direct).len()]);
    let mut dmask: usize = (dtrans.len() - 1usize);
    if (dtrans.len() >= 512usize)
        && (dtrans.len() <= DIRECT_MAX_ENTRIES)
        && (accepts.len() >= 2usize)
        && ((dtrans.len() & dmask) == 0usize)
        && ((accepts.len() & amask) == 0usize)
    {
        let mut st: usize = 256usize;
        let mut i: usize = 0usize;
        while (i < d.len()) {
            let mut e: u32 = ((dtrans)[((st + ((d)[i] as usize)) & dmask)] as u32);
            if (e < DDEAD_U32) {
                st = (e as usize);
                i = (i + 1usize);
                continue;
            };
            if (e == DDEAD_U32) {
                return false;
            };
            let mut wr: FwdWideRes =
                match_fwd_direct_wide(&(*m), d, i, ((st & (DSTATE_MASK as usize)) >> 8usize));
            if (wr.e == 0u32) {
                return false;
            };
            st = wr.st;
            i = wr.i;
        }
        return (((accepts)[(((st & (DSTATE_MASK as usize)) >> 8usize) & amask)]
            & (1usize << ((*m).stride & 63)))
            != 0);
    };
    let mut trans: &[u32] = (&((*m).fwd.trans)[0..((*m).fwd.trans).len()]);
    let mut tmask: usize = (trans.len() - 1);
    if (trans.len() > 0)
        && (accepts.len() >= 2)
        && ((trans.len() & tmask) == 0)
        && ((accepts.len() & amask) == 0)
    {
        let mut shift: u32 = (((*m).fwd.shift as u32) & 31u32);
        let mut st: u32 = ((1u32 << shift) & STATE_MASK);
        let mut i: usize = 0usize;
        while (i < d.len()) {
            let mut b: u8 = (d)[i];
            if (b < 128u8) {
                let mut e: u32 = (trans)
                    [(((st as usize) + (((*m).alphabet.ascii)[(b as usize)] as usize)) & tmask)];
                if (e == 0u32) {
                    return false;
                };
                st = (e & STATE_MASK);
                i = (i + 1usize);
            } else {
                let mut ws: WideStep = match_wide_step(&(*m), d, i);
                if (ws.width == 0usize) {
                    return false;
                };
                let mut e: u32 = (trans)[(((st as usize) + ws.cls) & tmask)];
                if (e == 0u32) {
                    return false;
                };
                st = (e & STATE_MASK);
                i = (i + ws.width);
            };
        }
        return (((accepts)[(((st >> shift) as usize) & amask)] & (1usize << ((*m).stride & 63)))
            != 0);
    };
    let mut state: usize = 1usize;
    let mut i: usize = 0usize;
    while (i < d.len()) {
        let mut b: u8 = (d)[i];
        if (b < 128u8) {
            state = (((*m).next)
                [((state * (*m).stride) + (((*m).alphabet.ascii)[(b as usize)] as usize))]
                as usize);
            if (state == 0usize) {
                return false;
            };
            i = (i + 1usize);
        } else {
            let mut ws: WideStep = match_wide_step(&(*m), d, i);
            if (ws.width == 0usize) {
                return false;
            };
            state = (((*m).next)[((state * (*m).stride) + ws.cls)] as usize);
            if (state == 0usize) {
                return false;
            };
            i = (i + ws.width);
        };
    }
    ((((*m).accepts)[state] & (1usize << ((*m).stride & 63))) != 0)
}

// pkg/regex/match/find.blood:238
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Span {
    pub lo: usize,
    pub hi: usize,
}

// pkg/regex/match/find.blood:244
#[derive(Clone, Debug, PartialEq)]
pub struct Scratch {
    pub pike: PikeWork,
}

// pkg/regex/match/find.blood:248
pub fn regex_scratch_of(mut pike: PikeWork) -> Scratch {
    Scratch { pike: pike.clone() }
}

// pkg/regex/match/find.blood:252
pub fn regex_scratch_is_match(
    mut m: &Matcher,
    mut hay: &[u8],
    mut from: usize,
    mut sc: &mut Scratch,
) -> bool {
    if (((from > hay.len()) || ((*m).anchored && (from > 0)))
        || ((hay.len() - from) < (*m).prog.min_bytes))
    {
        return false;
    };
    pike_is_match_bytes(&((*m).prog), &((*m).alphabet), &mut ((*sc).pike), hay, from)
}

// pkg/regex/match/find.blood:257
pub fn regex_scratch_find(
    mut m: &Matcher,
    mut hay: &[u8],
    mut from: usize,
    mut sc: &mut Scratch,
) -> Option<Span> {
    pike_search_with(&(*m), hay, from, &mut ((*sc).pike))
}

// pkg/regex/match/find.blood:261
pub fn regex_scratch_find_all(
    mut m: &Matcher,
    mut hay: &[u8],
    mut sc: &mut Scratch,
    mut out: &mut Vec<Span>,
) -> () {
    pike_find_all_first_into(
        &((*m).prog),
        &((*m).alphabet),
        &mut ((*sc).pike),
        hay,
        false,
        &mut (*out),
    );
}

// pkg/regex/match/find.blood:266
pub fn Scratch_new() -> Scratch {
    regex_scratch_of(pike_work_empty())
}

// pkg/regex/match/find.blood:271
pub fn Matcher_scratch(mut m: &Matcher) -> Scratch {
    regex_scratch_of(if ((*m).use_pike || (*m).has_uni_nwb) {
        pike_work_for(&((*m).prog))
    } else {
        pike_work_empty()
    })
}

// pkg/regex/match/find.blood:276
pub fn is_match(mut m: &Matcher, mut s: &str) -> bool {
    Matcher_is_match_bytes_at(&(*m), (s).as_bytes(), 0)
}

// pkg/regex/match/find.blood:280
pub fn find(mut m: &Matcher, mut s: &str) -> Option<Span> {
    Matcher_find_bytes_at(&(*m), (s).as_bytes(), 0)
}

// pkg/regex/match/find.blood:283
pub fn find_at(mut m: &Matcher, mut s: &str, mut from: usize) -> Option<Span> {
    Matcher_find_bytes_at(&(*m), (s).as_bytes(), from)
}

// pkg/regex/match/find.blood:289
pub fn find_all(mut m: &Matcher, mut s: &str) -> Vec<Span> {
    find_all_bytes(&(*m), (s).as_bytes())
}

// pkg/regex/match/find.blood:295
pub fn Matcher_is_match_bytes_at(mut m: &Matcher, mut hay: &[u8], mut from: usize) -> bool {
    if (from > hay.len()) {
        return false;
    };
    if (*m).anchored && (from > 0) {
        return false;
    };
    if let Some(run) = ((*m).prog.run.clone()) {
        return matches!(
            run_find(&(run), &((*m).alphabet), hay, from, RunQuery::Any),
            Some(_)
        );
    };
    if needs_unicode_pike(&(*m), hay) {
        return matches!(pike_search(&(*m), hay, from), Some(_));
    };
    let mut start: usize = if (*m).prog.byte_mode {
        from
    } else {
        align_utf8_ceil(hay, from)
    };
    if ((hay.len() - start) < (*m).prog.min_bytes) {
        return false;
    };
    if let Some(td) = ((*m).teddy.clone()) {
        if (*m).teddy_full {
            return if (start == 0) {
                Teddy_is_match(&(td), hay)
            } else {
                matches!(Teddy_find_at(&(td), hay, start), Some(_))
            };
        };
        if !((*m).anchored) && !((*m).use_pike) {
            if (((*m).un.trans).len() > 0) {
                return matches!(
                    match_un_teddy(&(*m), &(td), hay, start, true),
                    FwdStep::Match { value: _ }
                );
            };
            if (((*m).fwd.trans).len() > 0) {
                return matches!(search_teddy_fwd(&(*m), &(td), hay, start), Some(_));
            };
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
            if (lit.len() >= 2usize)
                && ((hay.len() - start) >= 128usize)
                && (o1 < lit.len())
                && (o2 < lit.len())
            {
                return (find_exact_rare_simd(hay, start, lit, o1, c1, o2, c2) < hay.len());
            };
            return (std_bytes_find(hay, start, hay.len(), lit) < hay.len());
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
            return (lead_fold_next(
                hay,
                start,
                ((*m).prog.lead_lit).as_bytes(),
                o1,
                c1,
                m1,
                o2,
                c2,
                m2,
                fmask,
            ) < hay.len());
        }
        _ => (),
    };
    if (*m).anchored && (((*m).fwd.trans).len() > 0) {
        return match_run_anchored(&(*m), hay);
    };
    if !((*m).anchored) && (((*m).un.trans).len() > 0) {
        return match_run_unanchored(&(*m), hay, start);
    };
    matches!(search_at(&(*m), hay, start, false), Some(_))
}

// pkg/regex/match/find.blood:329
pub fn Matcher_is_match_bytes_at_scratch(
    mut m: &Matcher,
    mut hay: &[u8],
    mut from: usize,
    mut scratch: &mut Scratch,
) -> bool {
    if (needs_unicode_pike(&(*m), hay)
        || (if (*m).use_pike
            && let None = ((*m).prog.run.clone())
            && ((*m).anchored || matches!((*m).wide, None))
        {
            true
        } else {
            false
        }))
    {
        return regex_scratch_is_match(&(*m), hay, from, &mut (*scratch));
    };
    Matcher_is_match_bytes_at(&(*m), hay, from)
}

// pkg/regex/match/find.blood:340
pub fn is_match_bytes(mut m: &Matcher, mut d: &[u8]) -> bool {
    Matcher_is_match_bytes_at(&(*m), d, 0)
}

// pkg/regex/match/find.blood:347
pub fn Matcher_find_bytes_at(mut m: &Matcher, mut hay: &[u8], mut from: usize) -> Option<Span> {
    search(&(*m), hay, from)
}

// pkg/regex/match/find.blood:350
pub fn Matcher_find_bytes_at_scratch(
    mut m: &Matcher,
    mut hay: &[u8],
    mut from: usize,
    mut scratch: &mut Scratch,
) -> Option<Span> {
    if needs_unicode_pike(&(*m), hay) {
        return regex_scratch_find(&(*m), hay, from, &mut (*scratch));
    };
    if (*m).use_pike
        && let None = ((*m).prog.run.clone())
        && ((*m).anchored || matches!((*m).wide, None))
    {
        return regex_scratch_find(&(*m), hay, from, &mut (*scratch));
    };
    search_at(&(*m), hay, from, false)
}

// pkg/regex/match/find.blood:361
pub fn find_bytes(mut m: &Matcher, mut d: &[u8]) -> Option<Span> {
    Matcher_find_bytes_at(&(*m), d, 0)
}

// pkg/regex/match/find.blood:365
pub fn matches_empty_at(mut m: &Matcher, mut d: &[u8], mut at: usize) -> bool {
    if ((at > d.len()) || ((*m).prog.min_bytes > 0)) {
        return false;
    };
    if (*m).anchored && (at > 0) {
        return false;
    };
    if !((*m).use_pike) && !((*m).has_uni_nwb) && (((*m).fwd.accepts).len() > 1) {
        let mut init: usize = if ((*m).word_start != 1) && match_prev_word_bytes(&(*m), d, at) {
            (*m).word_start
        } else {
            1
        };
        let mut acc: usize = ((*m).fwd.accepts)[init];
        return ((acc != 0) && match_accept(&(*m), acc, init, false, d, at));
    };
    pike_matches_empty_at(&((*m).prog), &((*m).alphabet), d, at)
}

// pkg/regex/match/find.blood:380
pub fn Matcher_find_all_bytes_into(mut m: &Matcher, mut hay: &[u8], mut out: &mut Vec<Span>) -> () {
    find_all_mode_into(&(*m), hay, false, &mut (*out));
}

// pkg/regex/match/find.blood:386
pub fn Matcher_find_all_bytes_into_scratch(
    mut m: &Matcher,
    mut hay: &[u8],
    mut scratch: &mut Scratch,
    mut out: &mut Vec<Span>,
) -> () {
    if !((*m).anchored)
        && let Some(ac) = ((*m).wide.clone())
    {
        find_all_wide_into(&(*m), &(ac), hay, false, &mut (*out));
        return ();
    };
    if ((*m).use_pike || needs_unicode_pike(&(*m), hay)) {
        if (hay.len() >= (*m).prog.min_bytes) {
            regex_scratch_find_all(&(*m), hay, &mut (*scratch), &mut (*out));
        };
        return ();
    };
    find_all_dfa_into(&(*m), hay, false, &mut (*out));
}

// pkg/regex/match/find.blood:404
pub fn find_all_bytes(mut m: &Matcher, mut d: &[u8]) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::<Span>::new();
    Matcher_find_all_bytes_into(&(*m), d, &mut (out));
    out.clone()
}

// pkg/regex/match/find.blood:412
pub fn find_all_bytes_raw(mut m: &Matcher, mut d: &[u8]) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::<Span>::new();
    find_all_mode_into(&(*m), d, true, &mut (out));
    out.clone()
}

// pkg/regex/match/find.blood:418
pub fn find_all_wide_into(
    mut m: &Matcher,
    mut ac: &AhoCorasick,
    mut d: &[u8],
    mut byte_step: bool,
    mut out: &mut Vec<Span>,
) -> () {
    let mut at: usize = 0;
    while (at < d.len()) {
        match AhoCorasick_find_at_mode(&(*ac), &(*m), d, at, (*m).longest) {
            Some(sp) => {
                (*out).push(sp);
                at = if (sp.hi > at) {
                    sp.hi
                } else if byte_step {
                    (at + 1)
                } else {
                    align_utf8_ceil(d, (at + 1))
                };
            }
            None => break,
        };
    }
}

// pkg/regex/match/find.blood:432
pub fn find_all_mode_into(
    mut m: &Matcher,
    mut d: &[u8],
    mut byte_step: bool,
    mut out: &mut Vec<Span>,
) -> () {
    if !((*m).anchored)
        && let Some(ac) = ((*m).wide.clone())
    {
        find_all_wide_into(&(*m), &(ac), d, byte_step, &mut (*out));
        return ();
    };
    if ((*m).use_pike || needs_unicode_pike(&(*m), d)) {
        if (d.len() >= (*m).prog.min_bytes) {
            let mut w: PikeWork = pike_work_for(&((*m).prog));
            pike_find_all_first_into(
                &((*m).prog),
                &((*m).alphabet),
                &mut (w),
                d,
                byte_step,
                &mut (*out),
            );
        };
        return ();
    };
    find_all_dfa_into(&(*m), d, byte_step, &mut (*out));
}
