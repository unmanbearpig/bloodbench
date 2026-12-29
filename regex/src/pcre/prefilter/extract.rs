// Ported from pkg/regex/pcre/prefilter/extract.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pcre/prefilter/extract.blood:5
#[derive(Clone, Debug, PartialEq)]
pub struct ReqAcc {
    pub cur: Vec<u8>,
    pub fmask: usize,
    pub runs: Vec<PcreLitSpec>,
    pub prev: EdgeMask,
    pub run_pre: ByteMask,
    pub run_pre_ne: bool,
}

// pkg/regex/pcre/prefilter/extract.blood:16
pub fn req_acc_new(mut prev: EdgeMask) -> ReqAcc {
    ReqAcc {
        cur: Vec::<u8>::new(),
        fmask: 0,
        runs: Vec::<PcreLitSpec>::new(),
        prev: prev,
        run_pre: MASK_ANY,
        run_pre_ne: false,
    }
}

// pkg/regex/pcre/prefilter/extract.blood:27
pub fn req_acc_flush(mut acc: &mut ReqAcc) -> () {
    if (((*acc).cur).len() == 0) {
        return ();
    };
    if (((*acc).runs).len() < PCRE_MAX_RUNS) {
        let mut lit: PcreLitSpec = pcre_lit_finish(((*acc).cur).clone(), (*acc).fmask);
        lit.pre = (*acc).run_pre;
        lit.pre_ne = (*acc).run_pre_ne;
        ((*acc).runs).push(lit.clone());
    };
    ((*acc).cur).clear();
    (*acc).fmask = 0;
    (*acc).run_pre = MASK_ANY;
    (*acc).run_pre_ne = false;
}

// pkg/regex/pcre/prefilter/extract.blood:41
pub fn req_acc_push_fixed(mut acc: &mut ReqAcc, mut fs: FixedScalar) -> () {
    if (fs.width == 0) {
        req_acc_flush(&mut (*acc));
        return ();
    };
    if ((((*acc).cur).len() + fs.width) > LITERAL_LIMIT) {
        req_acc_flush(&mut (*acc));
        (*acc).prev = EDGE_UNKNOWN;
    };
    if (((*acc).cur).len() == 0) {
        (*acc).run_pre_ne = ((*acc).prev.ne && !(mask_is_any((*acc).prev.mask)));
        (*acc).run_pre = if (*acc).run_pre_ne {
            (*acc).prev.mask
        } else {
            MASK_ANY
        };
    };
    literal_push(&mut ((*acc).cur), &mut ((*acc).fmask), fs);
}

// pkg/regex/pcre/prefilter/extract.blood:58
pub fn pcre_extract_suffix_rev(
    mut ast: &PcreAst,
    mut sets: &Vec<Set>,
    mut node_id: usize,
    mut depth: usize,
    mut rev_b: &mut Vec<u8>,
    mut rev_f: &mut Vec<u8>,
) -> bool {
    if ((depth >= PCRE_MAX_AST_DEPTH) || ((*rev_b).len() >= LITERAL_LIMIT)) {
        return false;
    };
    match ((*ast).nodes)[node_id].clone() {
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
        | Part::Look { .. } => true,
        Part::Sym { set: set } => {
            let mut fs: FixedScalar = fixed_scalar(&((*sets)[set]));
            if ((fs.width == 0) || (((*rev_b).len() + fs.width) > LITERAL_LIMIT)) {
                return false;
            };
            if (fs.width == 1) {
                (*rev_b).push((fs.scalar as u8));
                (*rev_f).push(if fs.fold { 1u8 } else { 0u8 });
            } else {
                let mut tmp: Vec<u8> = Vec::<u8>::with_capacity(4);
                literal_push_scalar(fs.scalar, &mut (tmp));
                let mut k: usize = (tmp).len();
                while (k > 0) {
                    k -= 1;
                    (*rev_b).push((tmp)[k]);
                    (*rev_f).push(0u8);
                }
            };
            true
        }
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => pcre_extract_suffix_rev(
            &(*ast),
            &(*sets),
            body,
            (depth + 1),
            &mut (*rev_b),
            &mut (*rev_f),
        ),
        Part::Series { kids: kids } => {
            let mut i: usize = (kids).len();
            while (i > 0) {
                i -= 1;
                if !(pcre_extract_suffix_rev(
                    &(*ast),
                    &(*sets),
                    (kids)[i],
                    (depth + 1),
                    &mut (*rev_b),
                    &mut (*rev_f),
                )) {
                    return false;
                };
            }
            true
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            ..
        } => {
            if (min == 0) {
                return false;
            };
            if (min == 1) && (max == 1) {
                return pcre_extract_suffix_rev(
                    &(*ast),
                    &(*sets),
                    body,
                    (depth + 1),
                    &mut (*rev_b),
                    &mut (*rev_f),
                );
            };
            let mut reps: usize = if (min > 16) { 16 } else { min };
            for _r in 0..reps {
                if !(pcre_extract_suffix_rev(
                    &(*ast),
                    &(*sets),
                    body,
                    (depth + 1),
                    &mut (*rev_b),
                    &mut (*rev_f),
                )) {
                    return false;
                };
            }
            ((min == max) && (reps == min))
        }
        Part::Choice { .. } | Part::Backref { .. } | Part::Grapheme => false,
    }
}

// pkg/regex/pcre/prefilter/extract.blood:118
pub fn pcre_extract_behind_lit(
    mut ast: &PcreAst,
    mut sets: &Vec<Set>,
    mut node_id: usize,
    mut depth: usize,
    mut best_b: &mut Vec<u8>,
    mut best_f: &mut usize,
) -> bool {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        return false;
    };
    match ((*ast).nodes)[node_id].clone() {
        Part::Nothing
        | Part::AtStart
        | Part::AtEnd
        | Part::LineStart { .. }
        | Part::LineEnd { .. }
        | Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Not { .. }
        | Part::WordBound { .. }
        | Part::ResetStart => true,
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => pcre_extract_behind_lit(
            &(*ast),
            &(*sets),
            body,
            (depth + 1),
            &mut (*best_b),
            &mut (*best_f),
        ),
        Part::Look {
            kind: kind,
            body: body,
        } => {
            if let PcreLookKind::PosBehind = (kind) {
                let mut rb: Vec<u8> = Vec::<u8>::new();
                let mut rf: Vec<u8> = Vec::<u8>::new();
                let _ = pcre_extract_suffix_rev(
                    &(*ast),
                    &(*sets),
                    body,
                    (depth + 1),
                    &mut (rb),
                    &mut (rf),
                );
                if ((rb).len() > (*best_b).len()) {
                    (*best_b).clear();
                    (*best_f) = 0;
                    let mut i: usize = (rb).len();
                    while (i > 0) {
                        i -= 1;
                        let mut idx: usize = (*best_b).len();
                        (*best_b).push((rb)[i]);
                        if ((rf)[i] != 0u8) {
                            (*best_f) |= (1usize << idx);
                        };
                    }
                };
            };
            true
        }
        Part::Series { kids: kids } => {
            for i in 0..(kids).len() {
                if !(pcre_extract_behind_lit(
                    &(*ast),
                    &(*sets),
                    (kids)[i],
                    (depth + 1),
                    &mut (*best_b),
                    &mut (*best_f),
                )) {
                    return false;
                };
            }
            true
        }
        _ => false,
    }
}

// pkg/regex/pcre/prefilter/extract.blood:165
pub fn pcre_collect_reqs(
    mut ast: &PcreAst,
    mut sets: &Vec<Set>,
    mut node_id: usize,
    mut depth: usize,
    mut acc: &mut ReqAcc,
) -> () {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        req_acc_flush(&mut (*acc));
        (*acc).prev = EDGE_UNKNOWN;
        return ();
    };
    let mut tail = pf_edge(&((*ast).nodes), &(*sets), node_id, EdgeSide::Tail, depth);
    match ((*ast).nodes)[node_id].clone() {
        Part::Nothing
        | Part::AtStart
        | Part::AtEnd
        | Part::LineStart { .. }
        | Part::LineEnd { .. }
        | Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Not { .. }
        | Part::WordBound { .. }
        | Part::ResetStart => (),
        Part::Sym { set: set } => {
            let mut fs: FixedScalar = fixed_scalar(&((*sets)[set]));
            req_acc_push_fixed(&mut (*acc), fs);
        }
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => {
            pcre_collect_reqs(&(*ast), &(*sets), body, (depth + 1), &mut (*acc));
        }
        Part::Series { kids: kids } => {
            for i in 0..(kids).len() {
                pcre_collect_reqs(&(*ast), &(*sets), (kids)[i], (depth + 1), &mut (*acc));
            }
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            ..
        } => {
            if (min == 0) {
                req_acc_flush(&mut (*acc));
            } else if (min == 1) && (max == 1) {
                pcre_collect_reqs(&(*ast), &(*sets), body, (depth + 1), &mut (*acc));
            } else {
                let mut saved: EdgeMask = (*acc).prev;
                if (max != 1) {
                    (*acc).prev = EDGE_UNKNOWN;
                };
                pcre_collect_reqs(&(*ast), &(*sets), body, (depth + 1), &mut (*acc));
                (*acc).prev = saved;
                let mut single_sym: bool = false;
                if (min > 1) {
                    if let Part::Sym { set: set } = (((*ast).nodes)[body].clone()) {
                        let mut fs: FixedScalar = fixed_scalar(&((*sets)[set]));
                        if (fs.width != 0) {
                            single_sym = true;
                            let mut extra: usize = if ((min - 1) > 15) { 15 } else { (min - 1) };
                            for _k in 0..extra {
                                req_acc_push_fixed(&mut (*acc), fs);
                            }
                        };
                    };
                };
                if (((max > min) || (min > 16)) || ((min > 1) && !(single_sym))) {
                    req_acc_flush(&mut (*acc));
                };
            };
        }
        Part::Look {
            kind: kind,
            body: body,
        } => {
            if (matches!(kind, PcreLookKind::PosAhead))
                && (((*acc).cur).len() > 0)
                && (((*acc).cur).len() < LITERAL_LIMIT)
                && (((*acc).runs).len() < PCRE_MAX_RUNS)
            {
                let mut ahead = literal_prefix(
                    &((*ast).nodes),
                    &(*sets),
                    body,
                    (depth + 1),
                    LiteralUse::Probe,
                );
                let mut ap_b = (ahead.bytes).as_slice();
                let mut ap_f = ahead.fmask;
                if (ap_b.len() > 0) {
                    let mut jb: Vec<u8> = ((*acc).cur).clone();
                    let mut jf: usize = (*acc).fmask;
                    literal_append_masked(&mut (jb), &mut (jf), ap_b, ap_f);
                    let mut lit: PcreLitSpec = pcre_lit_finish(jb.clone(), jf);
                    lit.pre = (*acc).run_pre;
                    lit.pre_ne = (*acc).run_pre_ne;
                    ((*acc).runs).push(lit.clone());
                };
            };
            if let PcreLookKind::PosAhead | PcreLookKind::PosBehind = (kind) {
                let mut sub_acc: ReqAcc = req_acc_new(if let PcreLookKind::PosAhead = (kind) {
                    (*acc).prev
                } else {
                    EDGE_UNKNOWN
                });
                pcre_collect_reqs(&(*ast), &(*sets), body, (depth + 1), &mut (sub_acc));
                req_acc_flush(&mut (sub_acc));
                for i in 0..(sub_acc.runs).len() {
                    if (((*acc).runs).len() < PCRE_MAX_RUNS) {
                        ((*acc).runs).push(pcre_lit_clone(&((sub_acc.runs)[i])));
                    };
                }
            };
        }
        Part::Choice { kids: kids } => {
            req_acc_flush(&mut (*acc));
            if ((kids).len() >= 2) {
                let mut prefix =
                    literal_prefix(&((*ast).nodes), &(*sets), node_id, depth, LiteralUse::Probe);
                if ((prefix.bytes).len() > 0) && (((*acc).runs).len() < PCRE_MAX_RUNS) {
                    ((*acc).runs).push(pcre_lit_finish(prefix.bytes.clone(), prefix.fmask));
                };
            };
        }
        Part::Backref { .. } | Part::Grapheme => {
            req_acc_flush(&mut (*acc));
        }
    };
    (*acc).prev = edge_combine(tail, (*acc).prev);
}

// pkg/regex/pcre/prefilter/extract.blood:259
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PcreMinSpan {
    pub consumed: usize,
    pub needed: usize,
    pub behind: usize,
    pub max_consumed: usize,
}

// pkg/regex/pcre/prefilter/extract.blood:269
pub fn pcre_min_span(
    mut ast: &PcreAst,
    mut sets: &Vec<Set>,
    mut node_id: usize,
    mut visiting: usize,
    mut depth: usize,
) -> PcreMinSpan {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        return PcreMinSpan {
            max_consumed: usize::MAX,
            consumed: 0,
            needed: 0,
            behind: 0,
        };
    };
    match ((*ast).nodes)[node_id].clone() {
        Part::Nothing
        | Part::AtStart
        | Part::AtEnd
        | Part::LineStart { .. }
        | Part::LineEnd { .. }
        | Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Not { .. }
        | Part::WordBound { .. }
        | Part::ResetStart => PcreMinSpan {
            consumed: 0,
            needed: 0,
            behind: 0,
            max_consumed: 0,
        },
        Part::Look {
            kind: kind,
            body: body,
        } => {
            if let PcreLookKind::PosAhead = (kind) {
                let mut b = pcre_min_span(&(*ast), &(*sets), body, visiting, (depth + 1));
                PcreMinSpan {
                    needed: b.needed,
                    behind: b.behind,
                    consumed: 0,
                    max_consumed: 0,
                }
            } else if let PcreLookKind::PosBehind = (kind) {
                PcreMinSpan {
                    behind: (pcre_width(
                        &(*ast),
                        &(*sets),
                        body,
                        WidthUnit::Bytes,
                        visiting,
                        (depth + 1),
                    ))
                    .min,
                    consumed: 0,
                    needed: 0,
                    max_consumed: 0,
                }
            } else {
                PcreMinSpan {
                    consumed: 0,
                    needed: 0,
                    behind: 0,
                    max_consumed: 0,
                }
            }
        }
        Part::Sym { set: set } => {
            let mut b: ByteBounds = set_byte_bounds(&((*sets)[set]));
            if b.dead {
                return PcreMinSpan {
                    consumed: 0,
                    needed: 0,
                    behind: 0,
                    max_consumed: 0,
                };
            };
            PcreMinSpan {
                consumed: b.min,
                needed: b.min,
                max_consumed: b.max,
                behind: 0,
            }
        }
        Part::Grapheme => PcreMinSpan {
            consumed: 1,
            needed: 1,
            max_consumed: usize::MAX,
            behind: 0,
        },
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => {
            pcre_min_span(&(*ast), &(*sets), body, visiting, (depth + 1))
        }
        Part::Series { kids: kids } => {
            let mut span = PcreMinSpan {
                consumed: 0,
                needed: 0,
                behind: 0,
                max_consumed: 0,
            };
            for i in 0..(kids).len() {
                let mut cs = pcre_min_span(&(*ast), &(*sets), (kids)[i], visiting, (depth + 1));
                let mut req = pat_saturating_add(span.consumed, cs.needed);
                if (req > span.needed) {
                    span.needed = req;
                };
                if (cs.behind > span.max_consumed) {
                    let mut before = (cs.behind - span.max_consumed);
                    if (before > span.behind) {
                        span.behind = before;
                    };
                };
                span.consumed = pat_saturating_add(span.consumed, cs.consumed);
                span.max_consumed = pat_saturating_add(span.max_consumed, cs.max_consumed);
            }
            span
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 0) {
                return PcreMinSpan {
                    consumed: 0,
                    needed: 0,
                    behind: 0,
                    max_consumed: 0,
                };
            };
            let mut span = pcre_min_span(&(*ast), &(*sets), (kids)[0], visiting, (depth + 1));
            for i in 1..(kids).len() {
                let mut cs = pcre_min_span(&(*ast), &(*sets), (kids)[i], visiting, (depth + 1));
                if (cs.consumed < span.consumed) {
                    span.consumed = cs.consumed;
                };
                if (cs.needed < span.needed) {
                    span.needed = cs.needed;
                };
                if (cs.behind < span.behind) {
                    span.behind = cs.behind;
                };
                if (cs.max_consumed > span.max_consumed) {
                    span.max_consumed = cs.max_consumed;
                };
            }
            span
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            ..
        } => {
            let mut bs = pcre_min_span(&(*ast), &(*sets), body, visiting, (depth + 1));
            let mut max_consumed = pat_saturating_mul(max, bs.max_consumed);
            if (min == 0) {
                return PcreMinSpan {
                    max_consumed: max_consumed,
                    consumed: 0,
                    needed: 0,
                    behind: 0,
                };
            };
            let mut consumed = pat_saturating_mul(min, bs.consumed);
            let mut needed =
                pat_saturating_add(pat_saturating_mul((min - 1), bs.consumed), bs.needed);
            PcreMinSpan {
                consumed: consumed,
                needed: needed,
                behind: bs.behind,
                max_consumed: max_consumed,
            }
        }
        Part::Backref { .. } => {
            let mut c: usize = (pcre_width(
                &(*ast),
                &(*sets),
                node_id,
                WidthUnit::Bytes,
                visiting,
                depth,
            ))
            .min;
            PcreMinSpan {
                consumed: c,
                needed: c,
                max_consumed: usize::MAX,
                behind: 0,
            }
        }
    }
}

// pkg/regex/pcre/prefilter/extract.blood:336
pub fn pcre_pos_masks_empty() -> PcrePosMasks {
    PcrePosMasks {
        len: 0u8,
        m0: MASK_ANY,
        m1: MASK_ANY,
        m2: MASK_ANY,
        m3: MASK_ANY,
    }
}

// pkg/regex/pcre/prefilter/extract.blood:341
#[inline]
pub fn pcre_pos_masks_get(mut pm: PcrePosMasks, mut idx: usize) -> ByteMask {
    if (idx == 0) {
        pm.m0
    } else if (idx == 1) {
        pm.m1
    } else if (idx == 2) {
        pm.m2
    } else {
        pm.m3
    }
}

// pkg/regex/pcre/prefilter/extract.blood:345
pub fn pcre_pos_masks_set(mut pm: &mut PcrePosMasks, mut idx: usize, mut m: ByteMask) -> () {
    if (idx == 0) {
        (*pm).m0 = m;
    } else if (idx == 1) {
        (*pm).m1 = m;
    } else if (idx == 2) {
        (*pm).m2 = m;
    } else if (idx == 3) {
        (*pm).m3 = m;
    };
}

// pkg/regex/pcre/prefilter/extract.blood:352
pub fn pcre_pos_masks_intersect(mut a: PcrePosMasks, mut b: PcrePosMasks) -> PcrePosMasks {
    let mut out: PcrePosMasks = a;
    if (b.len > out.len) {
        out.len = b.len;
    };
    let mut n: usize = (out.len as usize);
    for i in 0..n {
        let mut ma: ByteMask = if (i < (a.len as usize)) {
            pcre_pos_masks_get(a, i)
        } else {
            MASK_ANY
        };
        let mut mb: ByteMask = if (i < (b.len as usize)) {
            pcre_pos_masks_get(b, i)
        } else {
            MASK_ANY
        };
        pcre_pos_masks_set(&mut (out), i, mask_intersect(ma, mb));
    }
    out
}

// pkg/regex/pcre/prefilter/extract.blood:365
pub fn pcre_extract_pos_masks_walk(
    mut ast: &PcreAst,
    mut sets: &Vec<Set>,
    mut node_id: usize,
    mut depth: usize,
    mut pm: &mut PcrePosMasks,
) -> bool {
    if ((depth >= PCRE_MAX_AST_DEPTH) || ((*pm).len >= 4u8)) {
        return false;
    };
    match ((*ast).nodes)[node_id].clone() {
        Part::Nothing
        | Part::AtStart
        | Part::AtEnd
        | Part::LineStart { .. }
        | Part::LineEnd { .. }
        | Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Not { .. }
        | Part::WordBound { .. }
        | Part::ResetStart => true,
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => {
            pcre_extract_pos_masks_walk(&(*ast), &(*sets), body, (depth + 1), &mut (*pm))
        }
        Part::Look {
            kind: kind,
            body: body,
        } => {
            if let PcreLookKind::PosAhead = (kind)
                && ((*pm).len == 0u8)
            {
                let mut sub: PcrePosMasks = pcre_pos_masks_empty();
                let _ =
                    pcre_extract_pos_masks_walk(&(*ast), &(*sets), body, (depth + 1), &mut (sub));
                if (sub.len > 0u8) {
                    (*pm) = sub;
                    return false;
                };
            };
            true
        }
        Part::Sym { set: set } => {
            let mut m: ByteMask = set_to_mask(&((*sets)[set]));
            if (m.wide || mask_is_empty(m)) {
                return false;
            };
            let mut idx: usize = ((*pm).len as usize);
            pcre_pos_masks_set(&mut (*pm), idx, m);
            (*pm).len += 1u8;
            true
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            ..
        } => {
            if (min == 0) {
                return false;
            };
            if let Part::Sym { set: set } = (((*ast).nodes)[body].clone()) {
                let mut m: ByteMask = set_to_mask(&((*sets)[set]));
                if (m.wide || mask_is_empty(m)) {
                    return false;
                };
                let mut fill: usize = if (min > 4) { 4 } else { min };
                for _i in 0..fill {
                    if ((*pm).len >= 4u8) {
                        break;
                    };
                    let mut idx: usize = ((*pm).len as usize);
                    pcre_pos_masks_set(&mut (*pm), idx, m);
                    (*pm).len += 1u8;
                }
                return ((min == max) && (min <= 4));
            };
            if (min == 1) && (max == 1) {
                return pcre_extract_pos_masks_walk(
                    &(*ast),
                    &(*sets),
                    body,
                    (depth + 1),
                    &mut (*pm),
                );
            };
            false
        }
        Part::Series { kids: kids } => {
            let mut ahead_pm: PcrePosMasks = pcre_pos_masks_empty();
            for i in 0..(kids).len() {
                let mut k: usize = (kids)[i];
                if ((*pm).len == 0u8) {
                    if let Part::Look {
                        kind: kind,
                        body: body,
                    } = (((*ast).nodes)[k].clone())
                    {
                        if let PcreLookKind::PosAhead = (kind) {
                            let mut sub: PcrePosMasks = pcre_pos_masks_empty();
                            let _ = pcre_extract_pos_masks_walk(
                                &(*ast),
                                &(*sets),
                                body,
                                (depth + 1),
                                &mut (sub),
                            );
                            if (sub.len > 0u8) {
                                ahead_pm = pcre_pos_masks_intersect(ahead_pm, sub);
                            };
                        };
                        continue;
                    };
                };
                if let Part::Look { .. } = (((*ast).nodes)[k].clone()) {
                    continue;
                };
                if !(pcre_extract_pos_masks_walk(&(*ast), &(*sets), k, (depth + 1), &mut (*pm))) {
                    if (ahead_pm.len > 0u8) {
                        (*pm) = pcre_pos_masks_intersect((*pm), ahead_pm);
                    };
                    return false;
                };
            }
            let mut unconsumed_ahead: bool = (ahead_pm.len > (*pm).len);
            if (ahead_pm.len > 0u8) {
                (*pm) = pcre_pos_masks_intersect((*pm), ahead_pm);
            };
            !(unconsumed_ahead)
        }
        Part::Choice { .. } | Part::Backref { .. } | Part::Grapheme => false,
    }
}

// pkg/regex/pcre/prefilter/extract.blood:452
#[inline]
pub fn pcre_pos_masks_ok(mut pm: PcrePosMasks, mut d: &[u8], mut at: usize) -> bool {
    let mut n: usize = (pm.len as usize);
    if (n == 0) {
        return true;
    };
    if ((d.len() - at) < n) {
        return false;
    };
    if !(ByteMask_allows(pm.m0, (d)[at])) {
        return false;
    };
    if (n >= 2) && !(ByteMask_allows(pm.m1, (d)[(at + 1)])) {
        return false;
    };
    if (n >= 3) && !(ByteMask_allows(pm.m2, (d)[(at + 2)])) {
        return false;
    };
    if (n >= 4) && !(ByteMask_allows(pm.m3, (d)[(at + 3)])) {
        return false;
    };
    true
}

// pkg/regex/pcre/prefilter/extract.blood:464
pub fn pcre_leading_word_bound(
    mut ast: &PcreAst,
    mut node_id: usize,
    mut depth: usize,
) -> Option<u32> {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        return None;
    };
    match ((*ast).nodes)[node_id].clone() {
        Part::WordBound {
            set: set,
            kind: kind,
        } => {
            if let WordBoundKind::Boundary = (kind) {
                Some((set as u32))
            } else {
                None
            }
        }
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => {
            pcre_leading_word_bound(&(*ast), body, (depth + 1))
        }
        Part::Series { kids: kids } => {
            for i in 0..(kids).len() {
                let mut k: usize = (kids)[i];
                match ((*ast).nodes)[k].clone() {
                    Part::Nothing
                    | Part::AtStart
                    | Part::AtEnd
                    | Part::LineStart { .. }
                    | Part::LineEnd { .. }
                    | Part::StartSearch
                    | Part::EndTextOptNl { .. }
                    | Part::Not { .. }
                    | Part::ResetStart
                    | Part::Look { .. } => continue,
                    Part::WordBound {
                        set: set,
                        kind: kind,
                    } => {
                        if let WordBoundKind::Boundary = (kind) {
                            return Some((set as u32));
                        };
                        continue;
                    }
                    _ => return pcre_leading_word_bound(&(*ast), k, (depth + 1)),
                };
            }
            None
        }
        _ => None,
    }
}

// pkg/regex/pcre/prefilter/extract.blood:488
pub const PCRE_ASCII_WORD_LO: usize = 0x03ff_0000_0000_0000usize;

// pkg/regex/pcre/prefilter/extract.blood:489
pub const PCRE_ASCII_WORD_HI: usize = 0x07ff_fffe_87ff_fffeusize;

// pkg/regex/pcre/prefilter/extract.blood:493
#[inline]
pub fn pcre_is_std_word_ascii(mut s: &PcreSet) -> bool {
    (((*s).ascii_lo == PCRE_ASCII_WORD_LO) && ((*s).ascii_hi == PCRE_ASCII_WORD_HI))
}

// pkg/regex/pcre/prefilter/extract.blood:502
pub fn pcre_next_word_start(mut d: &[u8], mut from: usize) -> usize {
    let mut n: usize = d.len();
    if (from >= n) {
        return n;
    };
    let mut at: usize = from;
    let mut prev_word: u32 = if (at > 0) && is_ascii_word_byte((d)[(at - 1)]) {
        1u32
    } else {
        0u32
    };
    let mut prev_wide: u32 = if (at > 0) && ((d)[(at - 1)] >= 128u8) {
        1u32
    } else {
        0u32
    };
    while ((n - at) >= 32) {
        let mut v: Lane<32> = Lane::<32>::load(d, at);
        let mut alpha: Lane<32> = ((v | 32u8) - 97u8).lev(Lane::splat(25u8));
        let mut digit: Lane<32> = (v - 48u8).lev(Lane::splat(9u8));
        let mut under: Lane<32> = (v).eqv(Lane::splat(95u8));
        let mut wm: u32 = ((alpha | digit) | under).bitmask();
        let mut wide: u32 = ((v).gev(Lane::splat(128u8))).bitmask();
        let mut prev_w: u32 = ((wm << 1u32) | prev_word);
        let mut prev_hi: u32 = ((wide << 1u32) | prev_wide);
        let mut cand: u32 = (((wm & !(prev_w)) | wide) | prev_hi);
        if (cand != 0u32) {
            return (at + ((cand as usize).trailing_zeros() as usize));
        };
        prev_word = (wm >> 31u32);
        prev_wide = (wide >> 31u32);
        at += 32;
    }
    while (at < n) {
        let mut b: u8 = (d)[at];
        if ((b >= 128u8) || (prev_wide != 0u32)) {
            return at;
        };
        let mut is_w: bool = is_ascii_word_byte(b);
        if is_w && (prev_word == 0u32) {
            return at;
        };
        prev_word = if is_w { 1u32 } else { 0u32 };
        prev_wide = 0u32;
        at += 1;
    }
    n
}

// pkg/regex/pcre/prefilter/extract.blood:543
pub fn pcre_extract_alt_lits(
    mut ast: &PcreAst,
    mut sets: &Vec<Set>,
    mut node_id: usize,
    mut depth: usize,
) -> Option<Vec<PcreLitSpec>> {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        return None;
    };
    match ((*ast).nodes)[node_id].clone() {
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => {
            pcre_extract_alt_lits(&(*ast), &(*sets), body, (depth + 1))
        }
        Part::Series { kids: kids } => {
            if ((kids).len() == 1) {
                pcre_extract_alt_lits(&(*ast), &(*sets), (kids)[0], (depth + 1))
            } else {
                None
            }
        }
        Part::Choice { kids: kids } => {
            if (((kids).len() < 2) || ((kids).len() > PCRE_MAX_ALT_LITS)) {
                return None;
            };
            let mut out: Vec<PcreLitSpec> = Vec::<PcreLitSpec>::with_capacity((kids).len());
            for i in 0..(kids).len() {
                let mut acc: ReqAcc = req_acc_new(EDGE_EMPTY);
                pcre_collect_reqs(&(*ast), &(*sets), (kids)[i], (depth + 1), &mut (acc));
                req_acc_flush(&mut (acc));
                if ((acc.runs).len() == 0) {
                    return None;
                };
                let mut best_i: usize = 0;
                for j in 1..(acc.runs).len() {
                    if (((acc.runs)[j]).score < ((acc.runs)[best_i]).score) {
                        best_i = j;
                    };
                }
                (out).push(pcre_lit_clone(&((acc.runs)[best_i])));
            }
            Some(out.clone())
        }
        _ => None,
    }
}

// pkg/regex/pcre/prefilter/extract.blood:575
pub fn pcre_extract_plan(
    mut ast: &PcreAst,
    mut sets: &Vec<Set>,
    mut pcre_sets: &Vec<PcreSet>,
    mut root: usize,
    mut anchored: bool,
) -> PcrePlan {
    let mut acc: ReqAcc = req_acc_new(EDGE_EMPTY);
    pcre_collect_reqs(&(*ast), &(*sets), root, 0, &mut (acc));
    req_acc_flush(&mut (acc));
    let mut prefix = literal_prefix(&((*ast).nodes), &(*sets), root, 0, LiteralUse::Probe);
    let mut pref_b = prefix.bytes.clone();
    let mut pref_f = prefix.fmask;
    let mut beh_b: Vec<u8> = Vec::<u8>::new();
    let mut beh_f: usize = 0;
    let _ = pcre_extract_behind_lit(&(*ast), &(*sets), root, 0, &mut (beh_b), &mut (beh_f));
    let mut comb_b: Vec<u8> = Vec::<u8>::new();
    let mut comb_f: usize = 0;
    let mut comb_shift: usize = 0;
    if ((beh_b).len() > 0)
        && ((pref_b).len() > 0)
        && (((beh_b).len() + (pref_b).len()) <= LITERAL_LIMIT)
    {
        literal_append_masked(&mut (comb_b), &mut (comb_f), &((beh_b).as_slice()), beh_f);
        literal_append_masked(&mut (comb_b), &mut (comb_f), &((pref_b).as_slice()), pref_f);
        comb_shift = (beh_b).len();
        if ((acc.runs).len() < PCRE_MAX_RUNS) {
            (acc.runs).push(pcre_lit_finish((comb_b).clone(), comb_f));
        };
    };
    let mut best1: Option<usize> = None;
    for i in 0..(acc.runs).len() {
        let mut better: bool = match best1 {
            None => true,
            Some(b1) => (((acc.runs)[i]).score < ((acc.runs)[b1]).score),
        };
        if better {
            best1 = Some(i);
        };
    }
    let mut best2: Option<usize> = None;
    if let Some(b1) = (best1) {
        for i in 0..(acc.runs).len() {
            if (i == b1) {
                continue;
            };
            if literal_eq_masked(
                &((((acc.runs)[b1]).bytes).as_slice()),
                ((acc.runs)[b1]).fmask,
                &((((acc.runs)[i]).bytes).as_slice()),
                ((acc.runs)[i]).fmask,
            ) {
                continue;
            };
            let mut better: bool = match best2 {
                None => true,
                Some(b2) => (((acc.runs)[i]).score < ((acc.runs)[b2]).score),
            };
            if better {
                best2 = Some(i);
            };
        }
    };
    let mut start_edge = pf_edge(&((*ast).nodes), &(*sets), root, EdgeSide::Start, 0);
    let mut start_mask: ByteMask = if start_edge.ne {
        start_edge.mask
    } else {
        MASK_ANY
    };
    let mut pos_masks: PcrePosMasks = pcre_pos_masks_empty();
    let _ = pcre_extract_pos_masks_walk(&(*ast), &(*sets), root, 0, &mut (pos_masks));
    let mut span = pcre_min_span(&(*ast), &(*sets), root, 0, 0);
    let mut min_match_bytes = span.needed;
    let mut min_behind_bytes = span.behind;
    let mut min_line_bytes: usize = pat_saturating_add(min_behind_bytes, min_match_bytes);
    if let Some(b1) = (best1) {
        if ((((acc.runs)[b1]).bytes).len() > min_line_bytes) {
            min_line_bytes = (((acc.runs)[b1]).bytes).len();
        };
    };
    let mut start_skip: SkipKind = edge_to_ascii_skip(start_edge);
    if start_edge.ne && start_edge.mask.wide {
        if let Part::Sym { set: set } = (((*ast).nodes)[root].clone()) {
            start_skip = literal_twin(&((*sets)[set]));
        };
    };
    let mut has_beh: bool = ((beh_b).len() > 0);
    let mut at_line_start = false;
    if anchored && !(has_beh) {
        if let Some(b1) = (best1) {
            at_line_start = literal_eq_masked(
                &((pref_b).as_slice()),
                pref_f,
                &((((acc.runs)[b1]).bytes).as_slice()),
                ((acc.runs)[b1]).fmask,
            );
        };
    };
    let mut start_scan: PcreStartScan = PcreStartScan::None;
    if !(anchored) {
        if ((comb_b).len() > 0) {
            start_scan = PcreStartScan::Lit {
                lit: pcre_lit_finish(comb_b.clone(), comb_f),
                behind_shift: comb_shift,
            };
        } else if ((pref_b).len() > 0) && ((beh_b).len() == 0) {
            start_scan = PcreStartScan::Lit {
                lit: pcre_lit_finish(pref_b.clone(), pref_f),
                behind_shift: 0,
            };
        } else if ((beh_b).len() > 0) {
            let mut bshift: usize = (beh_b).len();
            start_scan = PcreStartScan::Lit {
                lit: pcre_lit_finish(beh_b.clone(), beh_f),
                behind_shift: bshift,
            };
        } else if !(matches!(start_skip, SkipKind::None)) {
            start_scan = PcreStartScan::Skip { kind: start_skip };
        } else if let Some(ws_id) = (pcre_leading_word_bound(&(*ast), root, 0)) {
            let mut ws: PcreSet = (*pcre_sets)[(ws_id as usize)].clone();
            if pcre_is_std_word_ascii(&(ws))
                && start_edge.ne
                && ((start_edge.mask.lo | start_edge.mask.hi) != 0)
                && ((start_edge.mask.lo & !(PCRE_ASCII_WORD_LO)) == 0)
                && ((start_edge.mask.hi & !(PCRE_ASCII_WORD_HI)) == 0)
            {
                start_scan = PcreStartScan::WordStart { word_set_id: ws_id };
            };
        };
    };
    let mut buf_pf: PcreBufPf = PcreBufPf::None;
    if let Some(b1) = (best1) {
        let mut req1: PcreLitSpec = pcre_lit_clone(&((acc.runs)[b1]));
        if let Some(b2) = (best2) {
            let mut req2: PcreLitSpec = pcre_lit_clone(&((acc.runs)[b2]));
            buf_pf = PcreBufPf::Lit2 {
                req1: req1.clone(),
                req2: req2.clone(),
                at_line_start: at_line_start,
            };
        } else {
            buf_pf = PcreBufPf::Lit1 {
                req: req1.clone(),
                at_line_start: at_line_start,
            };
        };
    } else if let Some(alits) = (pcre_extract_alt_lits(&(*ast), &(*sets), root, 0)) {
        let mut any_nl: bool = false;
        let mut any_cr: bool = false;
        for i in 0..(alits).len() {
            if ((alits)[i]).has_nl {
                any_nl = true;
            };
            if ((alits)[i]).has_cr {
                any_cr = true;
            };
        }
        buf_pf = PcreBufPf::AltLits {
            lits: alits.clone(),
            any_nl: any_nl,
            any_cr: any_cr,
        };
    } else if !(matches!(start_skip, SkipKind::None)) {
        buf_pf = PcreBufPf::StartSkip { kind: start_skip };
    };
    PcrePlan {
        start_scan: start_scan.clone(),
        start_mask: start_mask,
        pos_masks: pos_masks,
        min_match_bytes: min_match_bytes,
        min_behind_bytes: min_behind_bytes,
        min_line_bytes: min_line_bytes,
        buf_pf: buf_pf.clone(),
        anchor: pcre_run_anchor_none(),
    }
}
