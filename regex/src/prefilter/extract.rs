// Ported from pkg/regex/prefilter/extract.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/prefilter/extract.blood:4
pub fn mask_union(mut a: ByteMask, mut b: ByteMask) -> ByteMask {
    ByteMask {
        lo: (a.lo | b.lo),
        hi: (a.hi | b.hi),
        wide: (a.wide || b.wide),
    }
}

// pkg/regex/prefilter/extract.blood:10
#[inline]
pub fn mask_from_byte(mut b: u8) -> ByteMask {
    let mut bv: usize = (b as usize);
    if (bv >= 128) {
        ByteMask {
            lo: 0,
            hi: 0,
            wide: true,
        }
    } else if (bv < 64) {
        ByteMask {
            lo: (1usize << bv),
            hi: 0,
            wide: false,
        }
    } else {
        ByteMask {
            lo: 0,
            hi: (1usize << (bv - 64)),
            wide: false,
        }
    }
}

// pkg/regex/prefilter/extract.blood:23
#[inline]
pub fn is_ascii_word_byte(mut b: u8) -> bool {
    (std_text_is_ascii_alnum(b) || (b == b'_'))
}

// pkg/regex/prefilter/extract.blood:29
pub fn edge_combine(mut near: EdgeMask, mut far: EdgeMask) -> EdgeMask {
    if near.ne {
        near
    } else {
        EdgeMask {
            mask: mask_union(near.mask, far.mask),
            ne: far.ne,
        }
    }
}

// pkg/regex/prefilter/extract.blood:34
#[inline(always)]
pub fn utf8_width(mut c: usize) -> usize {
    if ((c < 128) || (c >= PAT_RAW_BASE)) {
        1
    } else if (c < 2048) {
        2
    } else if (c < 65536) {
        3
    } else {
        4
    }
}

// pkg/regex/prefilter/extract.blood:39
pub fn set_byte_bounds(mut s: &Set) -> ByteBounds {
    set_byte_bounds_mode(&(*s), false)
}

// pkg/regex/prefilter/extract.blood:41
pub fn set_byte_bounds_mode(mut s: &Set, mut raw_ill: bool) -> ByteBounds {
    let mut n: usize = ((*s).ranges).len();
    if (n == 0) {
        return ByteBounds {
            min: 0,
            max: 0,
            dead: true,
        };
    };
    let mut mn: usize = 4;
    let mut mx: usize = 1;
    let mut any: bool = false;
    for i in 0..n {
        let mut r: Chars = ((*s).ranges)[i];
        if (((r.lo < 128) || (r.hi > PAT_RAW_BASE))
            || ((raw_ill && (r.lo <= 0xdcff)) && (r.hi > 0xdc80)))
        {
            mn = 1;
            any = true;
        };
        if (r.lo < PAT_SCALARS) {
            let mut slo: usize = r.lo;
            let mut shi: usize = if (r.hi <= PAT_SCALARS) {
                r.hi
            } else {
                PAT_SCALARS
            };
            if (slo < shi) {
                if !(raw_ill) {
                    let mut wlo: usize = utf8_width(slo);
                    let mut whi: usize = utf8_width((shi - 1));
                    if (wlo < mn) {
                        mn = wlo;
                    };
                    if (whi > mx) {
                        mx = whi;
                    };
                    any = true;
                } else {
                    if (slo < 2048) && (shi > 128) {
                        if (2 < mn) {
                            mn = 2;
                        };
                        if (2 > mx) {
                            mx = 2;
                        };
                        any = true;
                    };
                    if (((slo < 55296) && (shi > 2048)) || ((slo < 65536) && (shi > 57344))) {
                        if (3 < mn) {
                            mn = 3;
                        };
                        if (3 > mx) {
                            mx = 3;
                        };
                        any = true;
                    };
                    if (shi > 65536) {
                        if (4 > mx) {
                            mx = 4;
                        };
                        any = true;
                    };
                };
            };
        };
    }
    if raw_ill && !(any) {
        return ByteBounds {
            min: 0,
            max: 0,
            dead: true,
        };
    };
    ByteBounds {
        min: mn,
        max: mx,
        dead: false,
    }
}

// pkg/regex/prefilter/extract.blood:75
pub fn set_to_mask(mut s: &Set) -> ByteMask {
    let mut lo: usize = 0;
    let mut hi: usize = 0;
    let mut wide: bool = false;
    for i in 0..((*s).ranges).len() {
        let mut r: Chars = ((*s).ranges)[i];
        if (r.hi > 128) {
            wide = true;
        };
        let mut stop: usize = if (r.hi < 128) { r.hi } else { 128 };
        let mut c: usize = r.lo;
        while (c < stop) {
            if (c < 64) {
                lo = (lo | (1usize << c));
            } else {
                hi = (hi | (1usize << (c - 64)));
            };
            c = (c + 1);
        }
    }
    ByteMask {
        lo: lo,
        hi: hi,
        wide: wide,
    }
}

// pkg/regex/prefilter/extract.blood:92
pub fn pf_bounds(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut depth: usize,
) -> ByteBounds {
    pf_bounds_mode(&(*parts), &(*sets), id, depth, false)
}

// pkg/regex/prefilter/extract.blood:96
pub fn pf_bounds_mode(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut depth: usize,
    mut raw_ill: bool,
) -> ByteBounds {
    if (depth > PAT_DEPTH) {
        return ByteBounds {
            min: 0,
            max: usize::MAX,
            dead: false,
        };
    };
    match &(*parts)[id] {
        Part::Nothing
        | Part::AtStart
        | Part::AtEnd
        | Part::LineStart { .. }
        | Part::LineEnd { .. }
        | Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::ResetStart
        | Part::Look { .. } => ByteBounds {
            min: 0,
            max: 0,
            dead: false,
        },
        Part::Backref { .. } | Part::Grapheme => ByteBounds {
            min: 0,
            max: usize::MAX,
            dead: false,
        },
        Part::Atomic { body: body } => {
            pf_bounds_mode(&(*parts), &(*sets), *body, (depth + 1), raw_ill)
        }
        Part::Capture { body: body, .. } => {
            pf_bounds_mode(&(*parts), &(*sets), *body, (depth + 1), raw_ill)
        }
        Part::Not { set: _, unicode: _ } => ByteBounds {
            min: 0,
            max: 0,
            dead: false,
        },
        Part::WordBound { set: _, kind: _ } => ByteBounds {
            min: 0,
            max: 0,
            dead: false,
        },
        Part::Sym { set: set } => set_byte_bounds_mode(&((*sets)[*set]), raw_ill),
        Part::Series { kids: kids } => {
            let mut mn: usize = 0;
            let mut mx: usize = 0;
            let mut dead: bool = 'done: {
                for k in 0..(kids).len() {
                    let mut b: ByteBounds =
                        pf_bounds_mode(&(*parts), &(*sets), (kids)[k], (depth + 1), raw_ill);
                    if b.dead {
                        break 'done true;
                    };
                    mn = pat_saturating_add(mn, b.min);
                    mx = if ((mx == usize::MAX) || (b.max == usize::MAX)) {
                        usize::MAX
                    } else {
                        pat_saturating_add(mx, b.max)
                    };
                }
                { false }
            };
            ByteBounds {
                min: mn,
                max: mx,
                dead: dead,
            }
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 0) {
                return ByteBounds {
                    min: 0,
                    max: 0,
                    dead: false,
                };
            };
            let mut mn: usize = usize::MAX;
            let mut mx: usize = 0;
            let mut any_live: bool = false;
            for k in 0..(kids).len() {
                let mut b: ByteBounds =
                    pf_bounds_mode(&(*parts), &(*sets), (kids)[k], (depth + 1), raw_ill);
                if b.dead {
                    continue;
                };
                any_live = true;
                if (b.min < mn) {
                    mn = b.min;
                };
                if (b.max > mx) {
                    mx = b.max;
                };
            }
            if !(any_live) {
                ByteBounds {
                    min: 0,
                    max: 0,
                    dead: true,
                }
            } else {
                ByteBounds {
                    min: mn,
                    max: mx,
                    dead: false,
                }
            }
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: _,
            lazy: _,
        } => {
            if (*max == 0) {
                return ByteBounds {
                    min: 0,
                    max: 0,
                    dead: false,
                };
            };
            let mut b: ByteBounds =
                pf_bounds_mode(&(*parts), &(*sets), *body, (depth + 1), raw_ill);
            if b.dead {
                return if (*min == 0) {
                    ByteBounds {
                        min: 0,
                        max: 0,
                        dead: false,
                    }
                } else {
                    ByteBounds {
                        min: 0,
                        max: 0,
                        dead: true,
                    }
                };
            };
            let mut mn: usize = pat_saturating_mul(b.min, *min);
            let mut mx: usize = if ((*max == usize::MAX) || (b.max == usize::MAX)) {
                if (b.max == 0) { 0 } else { usize::MAX }
            } else {
                pat_saturating_mul(b.max, *max)
            };
            ByteBounds {
                min: mn,
                max: mx,
                dead: false,
            }
        }
    }
}

// pkg/regex/prefilter/extract.blood:152
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum EdgeSide {
    First,
    Last,
    Start,
    Tail,
}

// pkg/regex/prefilter/extract.blood:154
pub const EDGE_EMPTY: EdgeMask = EdgeMask {
    mask: MASK_EMPTY,
    ne: false,
};

// pkg/regex/prefilter/extract.blood:155
pub const EDGE_UNKNOWN: EdgeMask = EdgeMask {
    mask: MASK_ANY,
    ne: false,
};

// pkg/regex/prefilter/extract.blood:158
#[inline]
pub fn mask_intersect(mut a: ByteMask, mut b: ByteMask) -> ByteMask {
    ByteMask {
        lo: (a.lo & b.lo),
        hi: (a.hi & b.hi),
        wide: (a.wide && b.wide),
    }
}

// pkg/regex/prefilter/extract.blood:167
#[inline]
pub fn mask_is_empty(mut m: ByteMask) -> bool {
    (((m.lo == 0) && (m.hi == 0)) && !(m.wide))
}

// pkg/regex/prefilter/extract.blood:172
#[inline]
pub fn mask_is_any(mut m: ByteMask) -> bool {
    (((m.lo == usize::MAX) && (m.hi == usize::MAX)) && m.wide)
}

// pkg/regex/prefilter/extract.blood:176
pub fn pf_edge(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut side: EdgeSide,
    mut depth: usize,
) -> EdgeMask {
    if ((depth >= PCRE_MAX_AST_DEPTH)
        || ((depth > PAT_DEPTH) && (matches!(side, EdgeSide::First | EdgeSide::Last))))
    {
        return EDGE_UNKNOWN;
    };
    match &(*parts)[id] {
        Part::Nothing
        | Part::AtStart
        | Part::AtEnd
        | Part::LineStart { .. }
        | Part::LineEnd { .. }
        | Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Not { .. }
        | Part::WordBound { .. }
        | Part::ResetStart => EDGE_EMPTY,
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => {
            pf_edge(&(*parts), &(*sets), *body, side, (depth + 1))
        }
        Part::Look {
            kind: kind,
            body: body,
        } => {
            if (matches!(side, EdgeSide::Start)) && (matches!(kind, PcreLookKind::PosAhead)) {
                pf_edge(&(*parts), &(*sets), *body, side, (depth + 1))
            } else {
                EDGE_EMPTY
            }
        }
        Part::Backref { .. } => EDGE_UNKNOWN,
        Part::Grapheme => EdgeMask {
            mask: MASK_ANY,
            ne: true,
        },
        Part::Sym { set: set } => {
            let mut s = (*sets)[*set].clone();
            EdgeMask {
                mask: set_to_mask(&(s)),
                ne: ((s.ranges).len() > 0),
            }
        }
        Part::Series { kids: kids } => {
            let mut acc = EDGE_EMPTY;
            let mut required = EDGE_EMPTY;
            let mut n = (kids).len();
            for step in 0..n {
                let mut idx = if let EdgeSide::Last | EdgeSide::Tail = (side) {
                    ((n - 1) - step)
                } else {
                    step
                };
                let mut kid = (kids)[idx];
                if let EdgeSide::Start = (side) {
                    if let Part::Look {
                        kind: kind,
                        body: body,
                    } = ((*parts)[kid])
                    {
                        if (matches!(kind, PcreLookKind::PosAhead)) && mask_is_empty(acc.mask) {
                            let mut ahead = pf_edge(&(*parts), &(*sets), body, side, (depth + 1));
                            if ahead.ne {
                                required = if required.ne {
                                    EdgeMask {
                                        mask: mask_intersect(required.mask, ahead.mask),
                                        ne: true,
                                    }
                                } else {
                                    ahead
                                };
                            };
                        };
                        continue;
                    };
                };
                acc = edge_combine(acc, pf_edge(&(*parts), &(*sets), kid, side, (depth + 1)));
                if acc.ne {
                    break;
                };
            }
            if !(required.ne) {
                acc
            } else if !(acc.ne) {
                required
            } else {
                EdgeMask {
                    mask: mask_intersect(required.mask, acc.mask),
                    ne: true,
                }
            }
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 0) {
                return EdgeMask {
                    mask: MASK_EMPTY,
                    ne: false,
                };
            };
            let mut acc: ByteMask = MASK_EMPTY;
            let mut all_ne: bool = true;
            for k in 0..(kids).len() {
                let mut em: EdgeMask = pf_edge(&(*parts), &(*sets), (kids)[k], side, (depth + 1));
                acc = mask_union(acc, em.mask);
                if !(em.ne) {
                    all_ne = false;
                };
            }
            EdgeMask {
                mask: acc,
                ne: all_ne,
            }
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: _,
            lazy: _,
        } => {
            if (*max == 0) {
                return EdgeMask {
                    mask: MASK_EMPTY,
                    ne: false,
                };
            };
            let mut em: EdgeMask = pf_edge(&(*parts), &(*sets), *body, side, (depth + 1));
            EdgeMask {
                mask: em.mask,
                ne: ((*min >= 1) && em.ne),
            }
        }
    }
}

// pkg/regex/prefilter/extract.blood:237
pub fn max_add(mut a: usize, mut b: usize) -> usize {
    if ((a == usize::MAX) || (b == usize::MAX)) {
        usize::MAX
    } else {
        pat_saturating_add(a, b)
    }
}

// pkg/regex/prefilter/extract.blood:241
pub fn advance_state(mut st: &mut WalkState, mut b: ByteBounds) -> () {
    if b.dead {
        (*st).dead = true;
        return ();
    };
    (*st).min_before = pat_saturating_add((*st).min_before, b.min);
    (*st).max_before = max_add((*st).max_before, b.max);
    if (b.min == b.max) && (b.max != usize::MAX) {
        (*st).seg_off = pat_saturating_add((*st).seg_off, b.min);
    } else {
        (*st).seg = ((*st).seg + 1);
        (*st).seg_off = 0;
    };
}

// pkg/regex/prefilter/extract.blood:253
pub fn part_byte_mask(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut depth: usize,
) -> ByteMask {
    if (depth > PAT_DEPTH) {
        return MASK_ANY;
    };
    match &(*parts)[id] {
        Part::Nothing
        | Part::AtStart
        | Part::AtEnd
        | Part::LineStart { .. }
        | Part::LineEnd { .. }
        | Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Not { .. }
        | Part::WordBound { .. }
        | Part::ResetStart
        | Part::Look { .. } => MASK_EMPTY,
        Part::Backref { .. } | Part::Grapheme => MASK_ANY,
        Part::Atomic { body: body } | Part::Capture { body: body, .. } => {
            part_byte_mask(&(*parts), &(*sets), *body, (depth + 1))
        }
        Part::Sym { set: set } => set_to_mask(&((*sets)[*set])),
        Part::Series { kids: kids } | Part::Choice { kids: kids } => {
            let mut acc: ByteMask = MASK_EMPTY;
            for k in 0..(kids).len() {
                acc = mask_union(
                    acc,
                    part_byte_mask(&(*parts), &(*sets), (kids)[k], (depth + 1)),
                );
                if mask_is_any(acc) {
                    return MASK_ANY;
                };
            }
            acc
        }
        Part::Repeat {
            body: body,
            max: max,
            ..
        } => {
            if (*max == 0) {
                MASK_EMPTY
            } else {
                part_byte_mask(&(*parts), &(*sets), *body, (depth + 1))
            }
        }
    }
}

// pkg/regex/prefilter/extract.blood:273
pub fn pf_collect(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut st: &mut WalkState,
    mut ctx_prev: EdgeMask,
    mut ctx_next: EdgeMask,
    mut min_after: usize,
    mut depth: usize,
) -> () {
    if (*st).dead {
        return ();
    };
    let mut raw_ill: bool = (*st).raw_ill;
    if (depth > PAT_DEPTH) {
        (*st).seen_mask = MASK_ANY;
        advance_state(
            &mut (*st),
            pf_bounds_mode(&(*parts), &(*sets), id, depth, raw_ill),
        );
        return ();
    };
    match &(*parts)[id] {
        Part::Nothing
        | Part::AtStart
        | Part::AtEnd
        | Part::LineStart { .. }
        | Part::LineEnd { .. }
        | Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::ResetStart
        | Part::Look { .. } => (),
        Part::Backref { .. } | Part::Grapheme => {
            (*st).seen_mask = MASK_ANY;
            advance_state(
                &mut (*st),
                pf_bounds_mode(&(*parts), &(*sets), id, depth, raw_ill),
            );
        }
        Part::Atomic { body: body } => pf_collect(
            &(*parts),
            &(*sets),
            *body,
            &mut (*st),
            ctx_prev,
            ctx_next,
            min_after,
            (depth + 1),
        ),
        Part::Capture { body: body, .. } => pf_collect(
            &(*parts),
            &(*sets),
            *body,
            &mut (*st),
            ctx_prev,
            ctx_next,
            min_after,
            (depth + 1),
        ),
        Part::Not { set: _, unicode: _ } => (),
        Part::WordBound { set: _, kind: _ } => (),
        Part::Sym { set: set } => {
            let s: &Set = &(*sets)[*set];
            if ((s.ranges).len() == 0) {
                (*st).dead = true;
                return ();
            };
            let mut ex: ExactByte = exact_ascii(&(s));
            if ex.ok && (((*st).reqs).len() < PREFILTER_MAX_REQS) {
                ((*st).reqs).push(ReqEntry {
                    b: ex.b,
                    fold: ex.fold,
                    seg: (*st).seg,
                    seg_off: (*st).seg_off,
                    min_before: (*st).min_before,
                    max_before: (*st).max_before,
                    min_after: min_after,
                    prev: if ctx_prev.ne { ctx_prev.mask } else { MASK_ANY },
                    next: if ctx_next.ne { ctx_next.mask } else { MASK_ANY },
                    before: (*st).seen_mask,
                });
            };
            (*st).seen_mask = mask_union((*st).seen_mask, set_to_mask(&(s)));
            advance_state(&mut (*st), set_byte_bounds_mode(&(s), raw_ill));
        }
        Part::Series { kids: kids } => {
            let mut n: usize = (kids).len();
            if (n == 0) {
                return ();
            };
            let mut suf_min: Vec<usize> = vec![0; n];
            let mut suf_next: Vec<EdgeMask> = vec![ctx_next; n];
            let mut run_min: usize = min_after;
            let mut run_next: EdgeMask = ctx_next;
            for step in 0..n {
                let mut k: usize = ((n - 1) - step);
                (suf_min)[k] = run_min;
                (suf_next)[k] = run_next;
                let mut kb: ByteBounds =
                    pf_bounds_mode(&(*parts), &(*sets), (kids)[k], (depth + 1), raw_ill);
                if kb.dead {
                    (*st).dead = true;
                    return ();
                };
                run_min = pat_saturating_add(run_min, kb.min);
                run_next = edge_combine(
                    pf_edge(&(*parts), &(*sets), (kids)[k], EdgeSide::First, (depth + 1)),
                    run_next,
                );
            }
            let mut cur_prev: EdgeMask = ctx_prev;
            for k in 0..n {
                let mut kid: usize = (kids)[k];
                pf_collect(
                    &(*parts),
                    &(*sets),
                    kid,
                    &mut (*st),
                    cur_prev,
                    (suf_next)[k],
                    (suf_min)[k],
                    (depth + 1),
                );
                if (*st).dead {
                    return ();
                };
                cur_prev = edge_combine(
                    pf_edge(&(*parts), &(*sets), kid, EdgeSide::Last, (depth + 1)),
                    cur_prev,
                );
            }
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 1) {
                pf_collect(
                    &(*parts),
                    &(*sets),
                    (kids)[0],
                    &mut (*st),
                    ctx_prev,
                    ctx_next,
                    min_after,
                    (depth + 1),
                );
            } else {
                (*st).seen_mask = mask_union(
                    (*st).seen_mask,
                    part_byte_mask(&(*parts), &(*sets), id, depth),
                );
                advance_state(
                    &mut (*st),
                    pf_bounds_mode(&(*parts), &(*sets), id, depth, raw_ill),
                );
            };
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: _,
            lazy: _,
        } => {
            let mut total: ByteBounds = pf_bounds_mode(&(*parts), &(*sets), id, depth, raw_ill);
            if total.dead {
                (*st).dead = true;
                return ();
            };
            if ((*min == 0) || (*max == 0)) {
                if (*max > 0) {
                    (*st).seen_mask = mask_union(
                        (*st).seen_mask,
                        part_byte_mask(&(*parts), &(*sets), *body, (depth + 1)),
                    );
                };
                advance_state(&mut (*st), total);
                return ();
            };
            match (*parts)[*body] {
                Part::Sym { set: set } => {
                    if !((exact_ascii(&((*sets)[set]))).ok) {
                        (*st).seen_mask = mask_union((*st).seen_mask, set_to_mask(&((*sets)[set])));
                        advance_state(&mut (*st), total);
                        return ();
                    };
                }
                _ => (),
            };
            let mut bb: ByteBounds =
                pf_bounds_mode(&(*parts), &(*sets), *body, (depth + 1), raw_ill);
            if bb.dead {
                (*st).dead = true;
                return ();
            };
            let mut b_first: EdgeMask =
                pf_edge(&(*parts), &(*sets), *body, EdgeSide::First, (depth + 1));
            let mut b_last: EdgeMask =
                pf_edge(&(*parts), &(*sets), *body, EdgeSide::Last, (depth + 1));
            let mut tail_next: EdgeMask = if (max > min) {
                EdgeMask {
                    mask: mask_union(b_first.mask, ctx_next.mask),
                    ne: ctx_next.ne,
                }
            } else {
                ctx_next
            };
            if (bb.min == bb.max) && (bb.max != usize::MAX) && (bb.min > 0) {
                let mut take: usize = if (*min <= PREFILTER_MAX_UNROLL) {
                    *min
                } else {
                    PREFILTER_MAX_UNROLL
                };
                let mut r_prev: EdgeMask = ctx_prev;
                for i in 0..take {
                    let mut last = ((i + 1) == take);
                    let mut r = if last { (min - 1) } else { i };
                    if (r > i) {
                        let mut rest = pat_saturating_mul((r - i), bb.min);
                        (*st).min_before = pat_saturating_add((*st).min_before, rest);
                        (*st).max_before = max_add((*st).max_before, rest);
                        (*st).seg_off = pat_saturating_add((*st).seg_off, rest);
                    };
                    let mut rem_after =
                        pat_saturating_add(min_after, pat_saturating_mul(((min - 1) - r), bb.min));
                    let mut r_next = if last {
                        tail_next
                    } else {
                        edge_combine(b_first, tail_next)
                    };
                    pf_collect(
                        &(*parts),
                        &(*sets),
                        *body,
                        &mut (*st),
                        r_prev,
                        r_next,
                        rem_after,
                        (depth + 1),
                    );
                    if (*st).dead {
                        return ();
                    };
                    r_prev = edge_combine(b_last, r_prev);
                }
                if (max > min) {
                    let mut extra: usize = if (*max == usize::MAX) {
                        usize::MAX
                    } else {
                        pat_saturating_mul((max - min), bb.max)
                    };
                    (*st).max_before = max_add((*st).max_before, extra);
                    (*st).seg = ((*st).seg + 1);
                    (*st).seg_off = 0;
                };
            } else {
                let mut rem_after: usize =
                    pat_saturating_add(min_after, pat_saturating_mul((min - 1), bb.min));
                let mut r_next: EdgeMask = if (*min > 1) {
                    edge_combine(b_first, tail_next)
                } else {
                    tail_next
                };
                pf_collect(
                    &(*parts),
                    &(*sets),
                    *body,
                    &mut (*st),
                    ctx_prev,
                    r_next,
                    rem_after,
                    (depth + 1),
                );
                if (*st).dead {
                    return ();
                };
                if (*min > 1) {
                    (*st).min_before =
                        pat_saturating_add((*st).min_before, pat_saturating_mul((min - 1), bb.min));
                };
                if (*max > 1) {
                    let mut extra: usize = if ((*max == usize::MAX) || (bb.max == usize::MAX)) {
                        usize::MAX
                    } else {
                        pat_saturating_mul((max - 1), bb.max)
                    };
                    (*st).max_before = max_add((*st).max_before, extra);
                    (*st).seg = ((*st).seg + 1);
                    (*st).seg_off = 0;
                };
            };
        }
    };
}

// pkg/regex/prefilter/extract.blood:427
pub fn mask_freq(mut m: ByteMask) -> usize {
    if (m.lo == usize::MAX) && (m.hi == usize::MAX) {
        return 10000;
    };
    let mut total: usize = if m.wide { 1000 } else { 0 };
    let mut lo: usize = m.lo;
    while (lo != 0usize) {
        total = (total + ((BYTE_FREQ)[((lo).trailing_zeros() as usize)] as usize));
        if (total >= 10000) {
            return 10000;
        };
        lo = (lo).clear_lowest();
    }
    let mut hi: usize = m.hi;
    while (hi != 0usize) {
        total = (total + ((BYTE_FREQ)[(64usize + ((hi).trailing_zeros() as usize))] as usize));
        if (total >= 10000) {
            return 10000;
        };
        hi = (hi).clear_lowest();
    }
    if (total == 0) { 1 } else { total }
}

// pkg/regex/prefilter/extract.blood:445
pub fn entry_eff(mut r: ReqEntry) -> usize {
    let mut f: usize = entry_freq(r.b, r.fold);
    let mut pf: usize = if (r.min_before > 0) {
        mask_freq(r.prev)
    } else {
        10000
    };
    let mut nf: usize = if (r.min_after > 0) {
        mask_freq(r.next)
    } else {
        10000
    };
    let mut e: usize = ((((f * pf) / 10000) * nf) / 10000);
    if (e == 0) { 1 } else { e }
}

// pkg/regex/prefilter/extract.blood:453
pub fn to_req_byte(mut r: ReqEntry) -> ReqByte {
    ReqByte {
        b: r.b,
        fold: r.fold,
        min_before: r.min_before,
        min_after: r.min_after,
        prev: r.prev,
        next: r.next,
    }
}

// pkg/regex/prefilter/extract.blood:459
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum InnerSkip {
    None,
    Byte {
        b: u8,
        fold: bool,
        min_before: usize,
        max_before: usize,
        min_after: usize,
        prev: ByteMask,
        next: ByteMask,
        line_bound: bool,
        before: ByteMask,
        use_before: bool,
    },
    Pair {
        b1: u8,
        fold1: bool,
        b2: u8,
        fold2: bool,
        gap: usize,
        pick2: bool,
        min_before: usize,
        max_before: usize,
        min_after2: usize,
        prev: ByteMask,
        next: ByteMask,
        prev2: ByteMask,
        next2: ByteMask,
        line_bound: bool,
        before: ByteMask,
        use_before: bool,
    },
}

// pkg/regex/prefilter/extract.blood:494
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PrefilterPlan {
    pub pf: Prefilter,
    pub inner: InnerSkip,
}

// pkg/regex/prefilter/extract.blood:500
pub fn extract_prefilter_plan(mut parsed: &Parsed) -> PrefilterPlan {
    let mut st: WalkState = WalkState {
        seg: 0,
        seg_off: 0,
        min_before: 0,
        max_before: 0,
        seen_mask: MASK_EMPTY,
        reqs: Vec::<ReqEntry>::new(),
        dead: false,
        raw_ill: (*parsed).raw_ill,
    };
    let mut open: EdgeMask = EdgeMask {
        mask: MASK_EMPTY,
        ne: false,
    };
    pf_collect(
        &((*parsed).parts),
        &((*parsed).sets),
        (*parsed).root,
        &mut (st),
        open,
        open,
        0,
        0,
    );
    let mut n: usize = (st.reqs).len();
    if (st.dead || (n == 0)) {
        return PrefilterPlan {
            pf: Prefilter::None,
            inner: InnerSkip::None,
        };
    };
    let mut no_nl: bool =
        !(part_can_match_nl(&((*parsed).parts), &((*parsed).sets), (*parsed).root));
    let mut best_i: usize = 0;
    let mut best_raw: usize = entry_freq(((st.reqs)[0]).b, ((st.reqs)[0]).fold);
    let mut best_eff: usize = entry_eff((st.reqs)[0]);
    for i in 1..n {
        let mut r: ReqEntry = (st.reqs)[i];
        let mut raw: usize = entry_freq(r.b, r.fold);
        let mut eff: usize = entry_eff(r);
        if ((raw < best_raw) || ((raw == best_raw) && (eff < best_eff))) {
            best_i = i;
            best_raw = raw;
            best_eff = eff;
        };
    }
    let mut has_pair: bool = false;
    let mut pi: usize = 0;
    let mut pj: usize = 0;
    let mut best_pscore: usize = usize::MAX;
    for i in 0..n {
        let mut a: ReqEntry = (st.reqs)[i];
        let mut fa: usize = entry_freq(a.b, a.fold);
        for j in (i + 1)..n {
            let mut b: ReqEntry = (st.reqs)[j];
            if (b.seg != a.seg) {
                break;
            };
            if (b.seg_off <= a.seg_off) {
                continue;
            };
            let mut gap: usize = (b.seg_off - a.seg_off);
            if (gap > PREFILTER_MAX_GAP) {
                break;
            };
            let mut fb: usize = entry_freq(b.b, b.fold);
            let mut near: usize = if (gap < 4) { gap } else { 4 };
            let mut same: bool = ((a.b == b.b) && (a.fold == b.fold));
            let mut div: usize = if same { 4000 } else { 10000 };
            let mut score: usize = ((((fa * fb) + div) - 1) / div);
            score = ((score * 4) / near);
            if same {
                score = (score + 1);
            };
            if (!(has_pair) || (score < best_pscore)) {
                has_pair = true;
                pi = i;
                pj = j;
                best_pscore = score;
            };
        }
    }
    if has_pair && (best_pscore < best_raw) {
        let mut a: ReqEntry = (st.reqs)[pi];
        let mut b: ReqEntry = (st.reqs)[pj];
        let mut gap: usize = (b.seg_off - a.seg_off);
        let mut bounded = ((a.max_before <= PREFILTER_MAX_GAP) || (a.min_before == a.max_before));
        let mut inner: InnerSkip = if (bounded || no_nl) {
            let mut use_b: bool = (((((a.before.lo).count_ones() as usize)
                + ((a.before.hi).count_ones() as usize))
                <= 96usize)
                && (bounded || !(ByteMask_allows(a.before, 10u8))));
            InnerSkip::Pair {
                b1: a.b,
                fold1: a.fold,
                b2: b.b,
                fold2: b.fold,
                gap: gap,
                pick2: (entry_freq(b.b, b.fold) < entry_freq(a.b, a.fold)),
                min_before: a.min_before,
                max_before: a.max_before,
                min_after2: b.min_after,
                prev: a.prev,
                next: a.next,
                prev2: b.prev,
                next2: b.next,
                line_bound: (!(bounded) && no_nl),
                before: a.before,
                use_before: use_b,
            }
        } else {
            InnerSkip::None
        };
        return PrefilterPlan {
            pf: Prefilter::Pair {
                first: to_req_byte(a),
                b2: b.b,
                fold2: b.fold,
                gap: gap,
                min_after2: b.min_after,
                prev2: b.prev,
                next2: b.next,
            },
            inner: inner,
        };
    };
    let mut selective = ((best_raw <= 400) || ((best_eff <= 25) && (best_raw <= 700)));
    let mut a = (st.reqs)[best_i];
    let mut bounded = ((a.max_before <= PREFILTER_MAX_GAP) || (a.min_before == a.max_before));
    if (selective || (!(bounded) && no_nl)) {
        let mut has_after: bool = false;
        let mut after_b: u8 = 0u8;
        let mut after_fold: bool = false;
        let mut after_gap: usize = 0;
        let mut after_freq: usize = usize::MAX;
        for j in (best_i + 1)..n {
            let mut c: ReqEntry = (st.reqs)[j];
            if (c.min_before <= a.min_before) {
                continue;
            };
            let mut cf: usize = entry_freq(c.b, c.fold);
            if (cf < after_freq) {
                has_after = true;
                after_b = c.b;
                after_fold = c.fold;
                after_gap = (c.min_before - a.min_before);
                after_freq = cf;
            };
        }
        let mut inner: InnerSkip = if (bounded || no_nl) {
            let mut use_b: bool = (((((a.before.lo).count_ones() as usize)
                + ((a.before.hi).count_ones() as usize))
                <= 96usize)
                && (bounded || !(ByteMask_allows(a.before, 10u8))));
            InnerSkip::Byte {
                b: a.b,
                fold: a.fold,
                min_before: a.min_before,
                max_before: a.max_before,
                min_after: a.min_after,
                prev: a.prev,
                next: a.next,
                line_bound: (!(bounded) && no_nl),
                before: a.before,
                use_before: use_b,
            }
        } else {
            InnerSkip::None
        };
        return PrefilterPlan {
            pf: if selective {
                Prefilter::Byte {
                    anchor: to_req_byte(a),
                    has_after: has_after,
                    after_b: after_b,
                    after_fold: after_fold,
                    after_gap: after_gap,
                }
            } else {
                Prefilter::None
            },
            inner: inner,
        };
    };
    PrefilterPlan {
        pf: Prefilter::None,
        inner: InnerSkip::None,
    }
}
