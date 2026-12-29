// Ported from pkg/regex/pcre/analyze.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pcre/analyze.blood:7
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct WidthBounds {
    pub min: usize,
    pub max: usize,
    pub bounded: bool,
}

// pkg/regex/pcre/analyze.blood:17
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum WidthUnit {
    Scalars,
    Bytes,
}

// pkg/regex/pcre/analyze.blood:22
pub fn pcre_width(
    mut ast: &PcreAst,
    mut sets: &Vec<Set>,
    mut node_id: usize,
    mut unit: WidthUnit,
    mut visiting: usize,
    mut depth: usize,
) -> WidthBounds {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        return WidthBounds {
            min: 0,
            max: 0,
            bounded: false,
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
        | Part::Look { .. }
        | Part::ResetStart => WidthBounds {
            min: 0,
            max: 0,
            bounded: true,
        },
        Part::Sym { set: set } => {
            if let WidthUnit::Scalars = (unit) {
                WidthBounds {
                    min: 1,
                    max: 1,
                    bounded: true,
                }
            } else {
                let mut b: ByteBounds = set_byte_bounds(&((*sets)[set]));
                if b.dead {
                    WidthBounds {
                        min: 0,
                        max: 0,
                        bounded: true,
                    }
                } else {
                    WidthBounds {
                        min: b.min,
                        max: b.max,
                        bounded: true,
                    }
                }
            }
        }
        Part::Grapheme => WidthBounds {
            min: 1,
            max: 0,
            bounded: false,
        },
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => {
            pcre_width(&(*ast), &(*sets), body, unit, visiting, (depth + 1))
        }
        Part::Backref {
            idx: idx,
            icase: icase,
            unicode: unicode,
        } => {
            let mut g: usize = (idx as usize);
            if (((g == 0) || (g > ((*ast).group_bodies).len())) || (g > 64)) {
                return WidthBounds {
                    min: 0,
                    max: 0,
                    bounded: false,
                };
            };
            let mut bit: usize = (1usize << (g - 1));
            if ((visiting & bit) != 0) {
                return WidthBounds {
                    min: 0,
                    max: 0,
                    bounded: false,
                };
            };
            let Some(gb) = (((*ast).group_bodies)[(g - 1)]) else {
                return WidthBounds {
                    min: 0,
                    max: 0,
                    bounded: false,
                };
            };
            if let WidthUnit::Bytes = (unit)
                && icase
                && unicode
            {
                let mut sw: WidthBounds = pcre_width(
                    &(*ast),
                    &(*sets),
                    gb,
                    WidthUnit::Scalars,
                    (visiting | bit),
                    (depth + 1),
                );
                let mut mn: usize =
                    if pcre_ast_raw_bytes(&(*ast), &(*sets), gb, (visiting | bit), (depth + 1)) {
                        let mut bw: WidthBounds = pcre_width(
                            &(*ast),
                            &(*sets),
                            gb,
                            WidthUnit::Bytes,
                            (visiting | bit),
                            (depth + 1),
                        );
                        (pat_saturating_add(bw.min, 3usize) / 4usize)
                    } else {
                        sw.min
                    };
                let mut mx: usize = pat_saturating_mul(sw.max, 4usize);
                return WidthBounds {
                    min: mn,
                    max: mx,
                    bounded: (sw.bounded && (mx <= (PCRE_MAX_LOOKBEHIND * 4usize))),
                };
            };
            pcre_width(&(*ast), &(*sets), gb, unit, (visiting | bit), (depth + 1))
        }
        Part::Series { kids: kids } => {
            let mut mn: usize = 0;
            let mut mx: usize = 0;
            let mut ok: bool = true;
            for i in 0..(kids).len() {
                let mut w: WidthBounds =
                    pcre_width(&(*ast), &(*sets), (kids)[i], unit, visiting, (depth + 1));
                mn = pat_saturating_add(mn, w.min);
                if !(w.bounded) {
                    ok = false;
                } else {
                    mx = pat_saturating_add(mx, w.max);
                };
            }
            WidthBounds {
                min: mn,
                max: mx,
                bounded: ok,
            }
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 0) {
                return WidthBounds {
                    min: 0,
                    max: 0,
                    bounded: true,
                };
            };
            let mut first: WidthBounds =
                pcre_width(&(*ast), &(*sets), (kids)[0], unit, visiting, (depth + 1));
            let mut mn: usize = first.min;
            let mut mx: usize = first.max;
            let mut ok: bool = first.bounded;
            for i in 1..(kids).len() {
                let mut w: WidthBounds =
                    pcre_width(&(*ast), &(*sets), (kids)[i], unit, visiting, (depth + 1));
                if (w.min < mn) {
                    mn = w.min;
                };
                if !(w.bounded) {
                    ok = false;
                } else if (w.max > mx) {
                    mx = w.max;
                };
            }
            WidthBounds {
                min: mn,
                max: mx,
                bounded: ok,
            }
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            ..
        } => {
            let mut cap: usize = if let WidthUnit::Bytes = (unit) {
                (PCRE_MAX_LOOKBEHIND * 4usize)
            } else {
                PCRE_MAX_LOOKBEHIND
            };
            let mut w: WidthBounds =
                pcre_width(&(*ast), &(*sets), body, unit, visiting, (depth + 1));
            let mut mn: usize = pat_saturating_mul(min, w.min);
            if (max == usize::MAX) {
                if w.bounded && (w.max == 0) {
                    WidthBounds {
                        min: 0,
                        max: 0,
                        bounded: true,
                    }
                } else {
                    WidthBounds {
                        min: mn,
                        max: 0,
                        bounded: false,
                    }
                }
            } else if !(w.bounded) {
                WidthBounds {
                    min: mn,
                    max: 0,
                    bounded: false,
                }
            } else {
                let mut mx: usize = pat_saturating_mul(max, w.max);
                WidthBounds {
                    min: mn,
                    max: mx,
                    bounded: (mx <= cap),
                }
            }
        }
    }
}

// pkg/regex/pcre/analyze.blood:130
pub fn pcre_ast_raw_bytes(
    mut ast: &PcreAst,
    mut sets: &Vec<Set>,
    mut node_id: usize,
    mut visiting: usize,
    mut depth: usize,
) -> bool {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        return true;
    };
    match ((*ast).nodes)[node_id].clone() {
        Part::Sym { set: set } => pcre_set_has_raw_bytes(&((*sets)[set])),
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => {
            pcre_ast_raw_bytes(&(*ast), &(*sets), body, visiting, (depth + 1))
        }
        Part::Series { kids: kids } | Part::Choice { kids: kids } => {
            for i in 0..(kids).len() {
                if pcre_ast_raw_bytes(&(*ast), &(*sets), (kids)[i], visiting, (depth + 1)) {
                    return true;
                };
            }
            false
        }
        Part::Repeat {
            body: body,
            max: max,
            ..
        } => ((max > 0) && pcre_ast_raw_bytes(&(*ast), &(*sets), body, visiting, (depth + 1))),
        Part::Grapheme => pcre_is_raw_grapheme(&(*ast), node_id),
        Part::Backref { idx: idx, .. } => {
            let mut g: usize = (idx as usize);
            if (((g == 0) || (g > ((*ast).group_bodies).len())) || (g > 64)) {
                return true;
            };
            let mut bit: usize = (1usize << (g - 1));
            if ((visiting & bit) != 0) {
                return true;
            };
            let Some(gb) = (((*ast).group_bodies)[(g - 1)]) else {
                return true;
            };
            pcre_ast_raw_bytes(&(*ast), &(*sets), gb, (visiting | bit), (depth + 1))
        }
        _ => false,
    }
}

// pkg/regex/pcre/analyze.blood:159
pub fn pcre_is_anchored_search(mut ast: &PcreAst, mut node_id: usize, mut depth: usize) -> bool {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        return false;
    };
    match ((*ast).nodes)[node_id].clone() {
        Part::StartSearch => true,
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => {
            pcre_is_anchored_search(&(*ast), body, (depth + 1))
        }
        Part::Series { kids: kids } => {
            (((kids).len() > 0) && pcre_is_anchored_search(&(*ast), (kids)[0], (depth + 1)))
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 0) {
                return false;
            };
            for i in 0..(kids).len() {
                if !(pcre_is_anchored_search(&(*ast), (kids)[i], (depth + 1))) {
                    return false;
                };
            }
            true
        }
        Part::Repeat {
            body: body,
            min: min,
            ..
        } => ((min >= 1) && pcre_is_anchored_search(&(*ast), body, (depth + 1))),
        _ => false,
    }
}

// pkg/regex/pcre/analyze.blood:178
pub fn pcre_is_anchored(mut ast: &PcreAst, mut node_id: usize, mut depth: usize) -> bool {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        return false;
    };
    match ((*ast).nodes)[node_id].clone() {
        Part::AtStart => true,
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => {
            pcre_is_anchored(&(*ast), body, (depth + 1))
        }
        Part::Series { kids: kids } => {
            (((kids).len() > 0) && pcre_is_anchored(&(*ast), (kids)[0], (depth + 1)))
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 0) {
                return false;
            };
            for i in 0..(kids).len() {
                if !(pcre_is_anchored(&(*ast), (kids)[i], (depth + 1))) {
                    return false;
                };
            }
            true
        }
        Part::Repeat {
            body: body,
            min: min,
            ..
        } => ((min >= 1) && pcre_is_anchored(&(*ast), body, (depth + 1))),
        _ => false,
    }
}

// pkg/regex/pcre/analyze.blood:198
pub fn pcre_node_cost(mut ast: &PcreAst, mut node_id: usize, mut depth: usize) -> usize {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        return (PCRE_MAX_OPS + 1);
    };
    let mut cap: usize = (PCRE_MAX_OPS + 1);
    match ((*ast).nodes)[node_id].clone() {
        Part::Nothing
        | Part::AtStart
        | Part::AtEnd
        | Part::LineStart { .. }
        | Part::LineEnd { .. }
        | Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Not { .. }
        | Part::Sym { .. }
        | Part::WordBound { .. }
        | Part::Backref { .. }
        | Part::ResetStart
        | Part::Grapheme => 1,
        Part::Capture { body: body, .. }
        | Part::Atomic { body: body }
        | Part::Look { body: body, .. } => {
            let mut bc: usize = pcre_node_cost(&(*ast), body, (depth + 1));
            let mut tot: usize = pat_saturating_add(bc, 2);
            if (tot > cap) { cap } else { tot }
        }
        Part::Series { kids: kids } => {
            if ((kids).len() == 0) {
                return 1;
            };
            let mut sum: usize = 0;
            for i in 0..(kids).len() {
                sum = pat_saturating_add(sum, pcre_node_cost(&(*ast), (kids)[i], (depth + 1)));
                if (sum > PCRE_MAX_OPS) {
                    return cap;
                };
            }
            if (sum == 0) { 1 } else { sum }
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 0) {
                return 1;
            };
            let mut sum: usize = 0;
            for i in 0..(kids).len() {
                sum = pat_saturating_add(
                    sum,
                    pat_saturating_add(pcre_node_cost(&(*ast), (kids)[i], (depth + 1)), 2),
                );
                if (sum > PCRE_MAX_OPS) {
                    return cap;
                };
            }
            if (sum == 0) { 1 } else { sum }
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: possessive,
            ..
        } => {
            if (min == 0) && (max == 0) {
                return 1;
            };
            let mut poss_ops: usize = if possessive { 2 } else { 0 };
            if (min <= PCRE_MAX_REPEAT)
                && ((max == usize::MAX) || (max <= PCRE_MAX_REPEAT))
                && pcre_ast_is_bare_sym(&(*ast), body, (depth + 1))
            {
                return (1 + poss_ops);
            };
            let mut bc: usize = pcre_node_cost(&(*ast), body, (depth + 1));
            if (bc > PCRE_MAX_OPS) {
                return cap;
            };
            let mut step: usize = if (bc > 0) { bc } else { 1 };
            let mut tot: usize = if (max == usize::MAX) {
                let mut reps: usize = if (min <= 1) {
                    1
                } else {
                    pat_saturating_add(min, 1)
                };
                pat_saturating_add(pat_saturating_mul(reps, step), (4 + poss_ops))
            } else {
                pat_saturating_add(
                    pat_saturating_mul(max, step),
                    pat_saturating_add((max - min), poss_ops),
                )
            };
            if (tot > cap) { cap } else { tot }
        }
    }
}

// pkg/regex/pcre/analyze.blood:247
pub fn pcre_try_exact_bytes(
    mut ast: &PcreAst,
    mut p: &Parser,
    mut keep_cap: &[bool],
    mut node_id: usize,
    mut depth: usize,
    mut out: &mut Vec<u8>,
) -> bool {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        return false;
    };
    match ((*ast).nodes)[node_id].clone() {
        Part::Nothing => true,
        Part::Sym { set: set } => match literal_scalar(&(((*p).sets)[set])) {
            Some(c) => {
                if (((*out).len() + utf8_width(c)) > 4096) {
                    return false;
                };
                literal_push_scalar(c, &mut (*out));
                true
            }
            None => match pcre_raw_byte(&(((*p).sets)[set])) {
                Some(b) => {
                    if ((*out).len() >= 4096) {
                        return false;
                    };
                    (*out).push(b);
                    true
                }
                None => false,
            },
        },
        Part::Capture {
            idx: idx,
            body: body,
            ..
        } => {
            let mut g: usize = idx;
            if (g < keep_cap.len()) && (keep_cap)[g] {
                false
            } else {
                pcre_try_exact_bytes(&(*ast), &(*p), &(keep_cap), body, (depth + 1), &mut (*out))
            }
        }
        Part::Atomic { body: body } => {
            pcre_try_exact_bytes(&(*ast), &(*p), &(keep_cap), body, (depth + 1), &mut (*out))
        }
        Part::Series { kids: kids } => {
            for i in 0..(kids).len() {
                if !(pcre_try_exact_bytes(
                    &(*ast),
                    &(*p),
                    &(keep_cap),
                    (kids)[i],
                    (depth + 1),
                    &mut (*out),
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
            if (min == 0) && (max == 0) {
                return true;
            };
            if ((min != max) || (min > 64)) {
                return false;
            };
            let mut sub: Vec<u8> = Vec::<u8>::new();
            if !(pcre_try_exact_bytes(&(*ast), &(*p), &(keep_cap), body, (depth + 1), &mut (sub))) {
                return false;
            };
            if (((*out).len() + (min * (sub).len())) > 4096) {
                return false;
            };
            for _r in 0..min {
                for j in 0..(sub).len() {
                    (*out).push((sub)[j]);
                }
            }
            true
        }
        _ => false,
    }
}

// pkg/regex/pcre/analyze.blood:306
pub fn pcre_ast_is_bare_sym(mut ast: &PcreAst, mut node_id: usize, mut depth: usize) -> bool {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        return false;
    };
    match ((*ast).nodes)[node_id].clone() {
        Part::Sym { .. } => true,
        Part::Atomic { body: body } => pcre_ast_is_bare_sym(&(*ast), body, (depth + 1)),
        Part::Series { kids: kids } => {
            (((kids).len() == 1) && pcre_ast_is_bare_sym(&(*ast), (kids)[0], (depth + 1)))
        }
        _ => false,
    }
}

// pkg/regex/pcre/analyze.blood:317
pub fn pcre_unwrap_sym(
    mut ast: &PcreAst,
    mut keep_cap: &[bool],
    mut node_id: usize,
    mut depth: usize,
) -> Option<u32> {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        return None;
    };
    match ((*ast).nodes)[node_id].clone() {
        Part::Sym { set: set } => Some((set as u32)),
        Part::Capture {
            idx: idx,
            body: body,
            ..
        } => {
            let mut g: usize = idx;
            if (g < keep_cap.len()) && (keep_cap)[g] {
                None
            } else {
                pcre_unwrap_sym(&(*ast), &(keep_cap), body, (depth + 1))
            }
        }
        Part::Atomic { body: body } => pcre_unwrap_sym(&(*ast), &(keep_cap), body, (depth + 1)),
        Part::Series { kids: kids } => {
            if ((kids).len() == 1) {
                pcre_unwrap_sym(&(*ast), &(keep_cap), (kids)[0], (depth + 1))
            } else {
                None
            }
        }
        _ => None,
    }
}

// pkg/regex/pcre/analyze.blood:343
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum FollowInfo {
    Any,
    MustSet {
        set_id: u32,
        icase: bool,
        unicode: bool,
    },
    EndText,
    EndLine {
        crlf: bool,
    },
}

// pkg/regex/pcre/analyze.blood:351
pub fn pcre_set_has_wide_scalars(mut s: &Set) -> bool {
    for i in 0..((*s).ranges).len() {
        let mut r: Chars = ((*s).ranges)[i];
        if (r.lo < PAT_SCALARS) && (r.hi > 128) {
            return true;
        };
    }
    false
}

// pkg/regex/pcre/analyze.blood:360
pub fn pcre_set_has_raw_bytes(mut s: &Set) -> bool {
    let mut n: usize = ((*s).ranges).len();
    ((n > 0) && ((((*s).ranges)[(n - 1)]).hi > PAT_SCALARS))
}

// pkg/regex/pcre/analyze.blood:366
pub fn pcre_sets_disjoint(mut a: &Set, mut b: &Set) -> bool {
    if ((pcre_set_has_wide_scalars(&(*a)) && pcre_set_has_raw_bytes(&(*b)))
        || (pcre_set_has_raw_bytes(&(*a)) && pcre_set_has_wide_scalars(&(*b))))
    {
        return false;
    };
    let mut i: usize = 0;
    let mut j: usize = 0;
    let mut na: usize = ((*a).ranges).len();
    let mut nb: usize = ((*b).ranges).len();
    while (i < na) && (j < nb) {
        let mut ra: Chars = ((*a).ranges)[i];
        let mut rb: Chars = ((*b).ranges)[j];
        if (ra.hi <= rb.lo) {
            i += 1;
        } else if (rb.hi <= ra.lo) {
            j += 1;
        } else {
            return false;
        };
    }
    true
}

// pkg/regex/pcre/analyze.blood:393
pub fn pcre_raw_set_holds(mut s: &Set, mut c: usize) -> bool {
    let mut lo: usize = 0;
    let mut hi: usize = ((*s).ranges).len();
    while (lo < hi) {
        let mut mid: usize = ((lo + hi) >> 1);
        let mut r: Chars = ((*s).ranges)[mid];
        if (c < r.lo) {
            hi = mid;
        } else if (c >= r.hi) {
            lo = (mid + 1);
        } else {
            return true;
        };
    }
    false
}

// pkg/regex/pcre/analyze.blood:407
pub fn pcre_is_follow_transparent(mut ast: &PcreAst, mut node_id: usize) -> bool {
    match ((*ast).nodes)[node_id].clone() {
        Part::Nothing
        | Part::ResetStart
        | Part::WordBound { .. }
        | Part::AtStart
        | Part::LineStart { .. }
        | Part::StartSearch
        | Part::EndTextOptNl { .. } => true,
        Part::Look { kind: kind, .. } => !(matches!(kind, PcreLookKind::PosAhead)),
        _ => false,
    }
}

// pkg/regex/pcre/analyze.blood:418
pub fn pcre_follow_of(
    mut ast: &PcreAst,
    mut node_id: usize,
    mut visiting: usize,
    mut allow_lookahead: bool,
    mut depth: usize,
) -> FollowInfo {
    if (depth >= PCRE_MAX_AST_DEPTH) {
        return FollowInfo::Any;
    };
    match ((*ast).nodes)[node_id].clone() {
        Part::Sym { set: set } => FollowInfo::MustSet {
            set_id: (set as u32),
            icase: false,
            unicode: false,
        },
        Part::Capture { body: body, .. } | Part::Atomic { body: body } => {
            pcre_follow_of(&(*ast), body, visiting, allow_lookahead, (depth + 1))
        }
        Part::Repeat {
            body: body,
            min: min,
            ..
        } => {
            if (min >= 1) {
                pcre_follow_of(&(*ast), body, visiting, allow_lookahead, (depth + 1))
            } else {
                FollowInfo::Any
            }
        }
        Part::AtEnd => FollowInfo::EndText,
        Part::LineEnd { crlf: crlf } => FollowInfo::EndLine { crlf: crlf },
        Part::Look {
            kind: kind,
            body: body,
        } => {
            if allow_lookahead && (matches!(kind, PcreLookKind::PosAhead)) {
                pcre_follow_of(&(*ast), body, visiting, true, (depth + 1))
            } else {
                FollowInfo::Any
            }
        }
        Part::Backref {
            idx: idx,
            icase: icase,
            unicode: unicode,
        } => {
            let mut g: usize = (idx as usize);
            if (((g == 0) || (g > ((*ast).group_bodies).len())) || (g > 64)) {
                return FollowInfo::Any;
            };
            let mut bit: usize = (1usize << (g - 1));
            if ((visiting & bit) != 0) {
                return FollowInfo::Any;
            };
            let Some(gb) = (((*ast).group_bodies)[(g - 1)]) else {
                return FollowInfo::Any;
            };
            match pcre_follow_of(&(*ast), gb, (visiting | bit), false, (depth + 1)) {
                FollowInfo::MustSet {
                    set_id: set_id,
                    icase: gi,
                    unicode: gu,
                } => FollowInfo::MustSet {
                    set_id: set_id,
                    icase: (icase || gi),
                    unicode: (unicode || gu),
                },
                _ => FollowInfo::Any,
            }
        }
        Part::Series { kids: kids } => {
            for i in 0..(kids).len() {
                let mut k: usize = (kids)[i];
                if pcre_is_follow_transparent(&(*ast), k) {
                    continue;
                };
                if let Part::Look {
                    kind: kind,
                    body: body,
                } = (((*ast).nodes)[k].clone())
                {
                    if allow_lookahead && (matches!(kind, PcreLookKind::PosAhead)) {
                        let mut f: FollowInfo =
                            pcre_follow_of(&(*ast), body, visiting, true, (depth + 1));
                        if !(matches!(f, FollowInfo::Any)) {
                            return f;
                        };
                    };
                    continue;
                };
                return pcre_follow_of(&(*ast), k, visiting, allow_lookahead, (depth + 1));
            }
            FollowInfo::Any
        }
        _ => FollowInfo::Any,
    }
}

// pkg/regex/pcre/analyze.blood:477
pub fn pcre_follow_disjoint(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut set_id: u32,
    mut follow: FollowInfo,
) -> Result<bool, Refused> {
    Ok({
        let mut a: Set = ((*p).sets)[(set_id as usize)].clone();
        match follow {
            FollowInfo::Any => false,
            FollowInfo::EndText => true,
            FollowInfo::EndLine { crlf: crlf } => {
                (!(pcre_raw_set_holds(&(a), 10)) && (!(crlf) || !(pcre_raw_set_holds(&(a), 13))))
            }
            FollowInfo::MustSet {
                set_id: b_id,
                icase: icase,
                unicode: unicode,
            } => {
                let mut b: Set = ((*p).sets)[(b_id as usize)].clone();
                if !(icase) {
                    pcre_sets_disjoint(&(a), &(b))
                } else if !(unicode) {
                    pcre_sets_disjoint(&(a), &(pat_fold_ascii(&(b))))
                } else {
                    pcre_sets_disjoint(&(a), &((pat_fold_close(&mut (*p), &(b), &(*u)))?))
                }
            }
        }
    })
}

// pkg/regex/pcre/analyze.blood:499
pub fn pcre_scalar_disjoint_follow(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut c0: usize,
    mut follow: FollowInfo,
) -> Result<bool, Refused> {
    Ok({
        match follow {
            FollowInfo::Any => false,
            FollowInfo::EndText => true,
            FollowInfo::EndLine { crlf: crlf } => ((c0 != 10) && (!(crlf) || (c0 != 13))),
            FollowInfo::MustSet {
                set_id: b_id,
                icase: icase,
                unicode: unicode,
            } => {
                let mut b: Set = ((*p).sets)[(b_id as usize)].clone();
                if (((c0 >= PAT_RAW_BASE) && pcre_set_has_wide_scalars(&(b)))
                    || (((c0 >= 128) && (c0 < PAT_SCALARS)) && pcre_set_has_raw_bytes(&(b))))
                {
                    return Ok(false);
                };
                if !(icase) {
                    !(pcre_raw_set_holds(&(b), c0))
                } else if !(unicode) {
                    !(pcre_raw_set_holds(&(pat_fold_ascii(&(b))), c0))
                } else {
                    !(pcre_raw_set_holds(&((pat_fold_close(&mut (*p), &(b), &(*u)))?), c0))
                }
            }
        }
    })
}
