// Ported from pkg/regex/pike/search.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pike/search.blood:6
pub fn pike_matches_bytes(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut w: &mut PikeWork,
    mut d: &[u8],
) -> bool {
    if (*prog).teddy_full {
        if let Some(td) = ((*prog).teddy.clone()) {
            return Teddy_matches_whole(&(td), d);
        };
    };
    pike_exec(&(*prog), &(*alpha), &mut (*w), d, 0, 0, true, false, false)
}

// pkg/regex/pike/search.blood:14
pub fn pike_is_match_bytes(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut from: usize,
) -> bool {
    if ((from > d.len()) || ((d.len() - from) < (*prog).min_bytes)) {
        return false;
    };
    if (*prog).teddy_full && !((*prog).anchored) {
        if let Some(td) = ((*prog).teddy.clone()) {
            let mut start: usize = if (*prog).byte_mode {
                from
            } else {
                align_utf8_ceil(d, from)
            };
            return if (start == 0) {
                Teddy_is_match(&(td), d)
            } else {
                matches!(Teddy_find_at(&(td), d, start), Some(_))
            };
        };
    };
    pike_exec(
        &(*prog),
        &(*alpha),
        &mut (*w),
        d,
        from,
        0,
        false,
        false,
        false,
    )
}

// pkg/regex/pike/search.blood:27
pub fn pike_find_first_bytes(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut from: usize,
) -> Option<Span> {
    pike_find_first(&(*prog), &(*alpha), &mut (*w), d, from, false)
}

// pkg/regex/pike/search.blood:33
pub fn pike_find_first_raw_bytes(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut from: usize,
) -> Option<Span> {
    pike_find_first(&(*prog), &(*alpha), &mut (*w), d, from, true)
}

// pkg/regex/pike/search.blood:37
pub fn pike_find_first(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut from: usize,
    mut raw: bool,
) -> Option<Span> {
    if ((from > d.len()) || ((d.len() - from) < (*prog).min_bytes)) {
        return None;
    };
    if (*prog).teddy_full && !((*prog).anchored) {
        if let Some(td) = ((*prog).teddy.clone()) {
            let mut start: usize = if ((raw && !((*alpha).raw_ill)) || (*prog).byte_mode) {
                from
            } else {
                align_utf8_ceil(d, from)
            };
            let mut hit: Option<MultiMatch> = if (*prog).longest {
                Teddy_find_longest_at(&(td), d, start)
            } else {
                Teddy_find_at(&(td), d, start)
            };
            return match hit {
                Some(mm) => Some(Span {
                    lo: mm.lo,
                    hi: mm.hi,
                }),
                None => None,
            };
        };
    };
    if pike_exec(
        &(*prog),
        &(*alpha),
        &mut (*w),
        d,
        from,
        2,
        false,
        false,
        raw,
    ) {
        Some(Span {
            lo: ((*w).best_slots)[0],
            hi: ((*w).best_slots)[1],
        })
    } else {
        None
    }
}

// pkg/regex/pike/search.blood:58
pub fn pike_matches_empty_at(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut d: &[u8],
    mut at: usize,
) -> bool {
    if (((at > d.len()) || (((*prog).ops).len() == 0)) || ((*prog).min_bytes > 0)) {
        return false;
    };
    if (*prog).anchored && (at > 0) {
        return false;
    };
    let mut w: PikeWork = pike_work_for(&(*prog));
    pike_ensure_work(&(*prog), &mut (w), 0);
    w._gen = pike_bump_gen(&mut (w.seen), &mut (w._gen));
    let mut ops: &[PikeOp] = (&((*prog).ops)[0..((*prog).ops).len()]);
    if (*prog).raw_bytes {
        return pike_add_thread_raw(&(*prog), &mut (w), &(ops), d, (*prog).start, at, 0, false);
    };
    let mut prev_cls: usize = pike_prev_cls(&(*alpha), d, at);
    let mut prev_dl: usize = pike_prev_dl(&(*alpha), d, at);
    let mut next_cls: usize = if (at >= d.len()) {
        (*prog).eof_cls
    } else {
        let mut step: WideStep = pike_step(&(*alpha), d, at);
        if (step.width == 0) {
            PIKE_CLS_NONE
        } else {
            step.cls
        }
    };
    pike_add_thread(
        &(*prog),
        &mut (w),
        &(ops),
        d,
        (*prog).start,
        at,
        prev_cls,
        prev_dl,
        next_cls,
        0,
        false,
    )
}

// pkg/regex/pike/search.blood:79
pub fn pike_find_all_first(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut byte_step: bool,
) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::<Span>::new();
    pike_find_all_first_into(&(*prog), &(*alpha), &mut (*w), d, byte_step, &mut (out));
    out.clone()
}

// pkg/regex/pike/search.blood:85
pub fn pike_find_all_first_into(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut byte_step: bool,
    mut out: &mut Vec<Span>,
) -> () {
    if (d.len() < (*prog).min_bytes) {
        return ();
    };
    let mut bs = (byte_step || (*prog).byte_mode);
    if (*prog).teddy_full && !((*prog).anchored) {
        if let Some(td) = ((*prog).teddy.clone()) {
            teddy_find_all_spans_into_pure(&(td), d, (*prog).longest, &mut (*out));
            return ();
        };
    };
    let mut at: usize = 0;
    let mut last_end: Option<usize> = None;
    while (at <= d.len()) {
        let mut found: Option<Span> = if bs {
            pike_find_first_raw_bytes(&(*prog), &(*alpha), &mut (*w), d, at)
        } else {
            pike_find_first_bytes(&(*prog), &(*alpha), &mut (*w), d, at)
        };
        match found {
            Some(sp) => {
                if (sp.lo == sp.hi) && (last_end == Some(sp.hi)) {
                    at = pike_step_empty_mode(d, sp.lo, bs);
                } else {
                    (*out).push(sp);
                    last_end = Some(sp.hi);
                    at = pike_advance_mode(d, sp, bs);
                };
            }
            None => break,
        };
    }
}

// pkg/regex/pike/search.blood:117
pub fn pike_pack_captures(mut prog: &PikeProg, mut w: &PikeWork, mut nslots: usize) -> Captures {
    let mut inline_slots: [usize; 16] = [PIKE_UNSET; 16];
    let mut extra: Vec<usize> = Vec::<usize>::new();
    if (nslots <= CAP_INLINE_SLOTS) {
        for s in 0..nslots {
            (inline_slots)[s] = ((*w).best_slots)[s];
        }
    } else {
        extra = vec![PIKE_UNSET; nslots];
        for s in 0..nslots {
            (extra)[s] = ((*w).best_slots)[s];
        }
    };
    let mut names: Vec<String> = if (*prog).has_names {
        pike_clone_names(&((*prog).names))
    } else {
        Vec::<String>::new()
    };
    Captures {
        nslots: nslots,
        inline_slots: inline_slots,
        extra: extra.clone(),
        names: names.clone(),
    }
}

// pkg/regex/pike/search.blood:131
pub fn pike_captures_bytes(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut from: usize,
) -> Option<Captures> {
    pike_captures_from(&(*prog), &(*alpha), &mut (*w), d, from, false)
}

// pkg/regex/pike/search.blood:136
pub fn pike_captures_from(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut from: usize,
    mut raw: bool,
) -> Option<Captures> {
    let mut nslots: usize = (((*prog).captures + 1) * 2);
    if !(pike_exec(
        &(*prog),
        &(*alpha),
        &mut (*w),
        d,
        from,
        nslots,
        false,
        false,
        raw,
    )) {
        return None;
    };
    Some(pike_pack_captures(&(*prog), &(*w), nslots))
}

// pkg/regex/pike/search.blood:144
#[inline(always)]
pub fn pike_try_captures_onepass_at(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut d: &[u8],
    mut lo: usize,
) -> Option<Captures> {
    let mut nslots: usize = (((*prog).captures + 1) * 2);
    if (nslots > CAP_INLINE_SLOTS) {
        return None;
    };
    let mut inline_slots: [usize; 16] = [PIKE_UNSET; 16];
    if !(pike_try_onepass_slots(&(*prog), &(*alpha), d, lo, nslots, &mut (inline_slots))) {
        return None;
    };
    let mut names: Vec<String> = if (*prog).has_names {
        pike_clone_names(&((*prog).names))
    } else {
        Vec::<String>::new()
    };
    Some(Captures {
        nslots: nslots,
        inline_slots: inline_slots,
        extra: Vec::<usize>::new(),
        names: names.clone(),
    })
}

// pkg/regex/pike/search.blood:154
pub fn pike_captures_exact_at(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut lo: usize,
) -> Option<Captures> {
    if let Some(cap) = (pike_try_captures_onepass_at(&(*prog), &(*alpha), d, lo)) {
        return Some(cap.clone());
    };
    let mut nslots: usize = (((*prog).captures + 1) * 2);
    if !(pike_exec(
        &(*prog),
        &(*alpha),
        &mut (*w),
        d,
        lo,
        nslots,
        false,
        true,
        false,
    )) {
        return None;
    };
    Some(pike_pack_captures(&(*prog), &(*w), nslots))
}

// pkg/regex/pike/search.blood:162
pub fn pike_prog_captures_all(
    mut prog: &PikeProg,
    mut alpha: &Alphabet,
    mut w: &mut PikeWork,
    mut d: &[u8],
    mut byte_step: bool,
) -> Vec<Captures> {
    let mut out: Vec<Captures> = Vec::<Captures>::new();
    if (d.len() < (*prog).min_bytes) {
        return out.clone();
    };
    let mut bs = (byte_step || (*prog).byte_mode);
    let mut at: usize = 0;
    let mut last_end: Option<usize> = None;
    while (at <= d.len()) {
        match pike_captures_from(&(*prog), &(*alpha), &mut (*w), d, at, bs) {
            Some(cap) => {
                let mut sp: Span = Span {
                    lo: cap_slot(&(cap), 0),
                    hi: cap_slot(&(cap), 1),
                };
                if (sp.lo == sp.hi) && (last_end == Some(sp.hi)) {
                    at = pike_step_empty_mode(d, sp.lo, bs);
                } else {
                    (out).push(cap.clone());
                    last_end = Some(sp.hi);
                    at = pike_advance_mode(d, sp, bs);
                };
            }
            None => break,
        };
    }
    out.clone()
}

// pkg/regex/pike/search.blood:188
#[inline]
pub fn pike_step_empty(mut d: &[u8], mut pos: usize) -> usize {
    if (pos < d.len()) {
        let mut cw: usize = match_utf8(d, pos);
        (pos + (if (cw == 0) { 1 } else { cw }))
    } else {
        (d.len() + 1)
    }
}

// pkg/regex/pike/search.blood:198
#[inline]
pub fn pike_step_empty_mode(mut d: &[u8], mut pos: usize, mut raw_bytes: bool) -> usize {
    if raw_bytes {
        if (pos < d.len()) {
            (pos + 1)
        } else {
            (d.len() + 1)
        }
    } else {
        pike_step_empty(d, pos)
    }
}

// pkg/regex/pike/search.blood:207
#[inline]
pub fn pike_advance_mode(mut d: &[u8], mut sp: Span, mut raw_bytes: bool) -> usize {
    if (sp.hi > sp.lo) {
        sp.hi
    } else {
        pike_step_empty_mode(d, sp.lo, raw_bytes)
    }
}
