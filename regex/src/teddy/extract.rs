// Ported from pkg/regex/teddy/extract.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/teddy/extract.blood:8
#[derive(Clone, Debug, PartialEq)]
pub struct TeddyExtract {
    pub teddy: Option<Teddy>,
    pub full: bool,
}

// pkg/regex/teddy/extract.blood:13
#[derive(Clone, Debug, PartialEq)]
pub struct TeddyLit {
    pub bytes: Vec<u8>,
    pub stopped: bool,
    pub extra: bool,
    pub any_fold: bool,
    pub any_exact_alpha: bool,
}

// pkg/regex/teddy/extract.blood:21
#[derive(Clone, Debug, PartialEq)]
pub struct TeddyAcc {
    pub lits: Vec<TeddyLit>,
    pub aborted: bool,
    pub has_choice: bool,
    pub used_twin: bool,
}

// pkg/regex/teddy/extract.blood:28
pub fn teddy_lit_clone(mut src: &TeddyLit) -> TeddyLit {
    let mut b: Vec<u8> = Vec::<u8>::new();
    for i in 0..((*src).bytes).len() {
        (b).push(((*src).bytes)[i]);
    }
    TeddyLit {
        bytes: b.clone(),
        stopped: (*src).stopped,
        extra: (*src).extra,
        any_fold: (*src).any_fold,
        any_exact_alpha: (*src).any_exact_alpha,
    }
}

// pkg/regex/teddy/extract.blood:40
pub fn teddy_mark_extra(mut acc: &mut TeddyAcc, mut stop: bool) -> () {
    let mut n: usize = ((*acc).lits).len();
    for i in 0..n {
        let mut lit: TeddyLit = teddy_lit_clone(&(((*acc).lits)[i]));
        lit.extra = true;
        if stop {
            lit.stopped = true;
        };
        ((*acc).lits)[i] = lit.clone();
    }
}

// pkg/regex/teddy/extract.blood:50
pub fn teddy_all_stopped(mut acc: &TeddyAcc) -> bool {
    for i in 0..((*acc).lits).len() {
        if !((((*acc).lits)[i]).stopped) {
            return false;
        };
    }
    true
}

// pkg/regex/teddy/extract.blood:57
pub fn teddy_walk(
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut acc: &mut TeddyAcc,
    mut depth: usize,
) -> () {
    if (*acc).aborted {
        return ();
    };
    if (depth > PAT_DEPTH) {
        teddy_mark_extra(&mut (*acc), true);
        return ();
    };
    match (*parts)[id].clone() {
        Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Atomic { .. }
        | Part::Look { .. }
        | Part::Backref { .. }
        | Part::ResetStart
        | Part::Grapheme => teddy_mark_extra(&mut (*acc), true),
        Part::Nothing => (),
        Part::AtStart => teddy_mark_extra(&mut (*acc), false),
        Part::AtEnd => teddy_mark_extra(&mut (*acc), false),
        Part::LineStart { .. } => teddy_mark_extra(&mut (*acc), false),
        Part::LineEnd { .. } => teddy_mark_extra(&mut (*acc), false),
        Part::Not { set: _, unicode: _ } => teddy_mark_extra(&mut (*acc), false),
        Part::WordBound { set: _, kind: _ } => teddy_mark_extra(&mut (*acc), false),
        Part::Capture { body: body, .. } => {
            teddy_walk(&(*parts), &(*sets), body, &mut (*acc), (depth + 1))
        }
        Part::Sym { set: set } => {
            let mut s: Set = (*sets)[set].clone();
            if ((s.ranges).len() == 0) {
                (*acc).aborted = true;
                return ();
            };
            let mut atom = fixed_scalar(&(s));
            if (atom.width == 0) {
                let mut tw: SkipKind = literal_twin(&(s));
                if let SkipKind::Byte3 { b: low_b, .. } = (tw) {
                    let mut cur_n: usize = ((*acc).lits).len();
                    let mut open_cnt: usize = 0usize;
                    for i in 0..cur_n {
                        let mut it: TeddyLit = ((*acc).lits)[i].clone();
                        if !(it.stopped)
                            && (((it.bytes).len() + 3usize) <= TEDDY_MAX_AST_LIT_LEN)
                            && !(((cur_n == 1usize) && !((*acc).has_choice))
                                && ((it.bytes).len() >= 4usize))
                        {
                            open_cnt = (open_cnt + 1usize);
                        };
                    }
                    if (open_cnt > 0usize)
                        && (((cur_n - open_cnt) + (open_cnt * 2usize)) <= TEDDY_MAX_LITERALS)
                    {
                        let mut next_lits: Vec<TeddyLit> = Vec::<TeddyLit>::new();
                        let mut is_s: bool = (low_b == b's');
                        for i in 0..cur_n {
                            let mut orig: TeddyLit = teddy_lit_clone(&(((*acc).lits)[i]));
                            if ((orig.stopped
                                || (((orig.bytes).len() + 3usize) > TEDDY_MAX_AST_LIT_LEN))
                                || (((cur_n == 1usize) && !((*acc).has_choice))
                                    && ((orig.bytes).len() >= 4usize)))
                            {
                                let mut kept: TeddyLit = orig.clone();
                                kept.stopped = true;
                                kept.extra = true;
                                (next_lits).push(kept.clone());
                            } else {
                                let mut la: TeddyLit = teddy_lit_clone(&(orig));
                                (la.bytes).push(low_b);
                                la.any_fold = true;
                                (next_lits).push(la.clone());
                                let mut lw: TeddyLit = orig.clone();
                                if is_s {
                                    (lw.bytes).push(0xc5u8);
                                    (lw.bytes).push(0xbfu8);
                                } else {
                                    (lw.bytes).push(0xe2u8);
                                    (lw.bytes).push(0x84u8);
                                    (lw.bytes).push(0xaau8);
                                };
                                lw.any_fold = true;
                                (next_lits).push(lw.clone());
                            };
                        }
                        (*acc).lits = next_lits.clone();
                        (*acc).used_twin = true;
                        return ();
                    };
                };
                let mut sn: usize = (s.ranges).len();
                if (sn >= 2usize) && (sn <= 3usize) {
                    let mut u_ok: bool = 'done: {
                        for ri in 0..sn {
                            let mut rg: Chars = (s.ranges)[ri];
                            if ((((rg.hi != (rg.lo + 1usize)) || (rg.lo < 128usize))
                                || (rg.lo >= PAT_SCALARS))
                                || ((rg.lo >= 55296usize) && (rg.lo < 57344usize)))
                            {
                                break 'done false;
                            };
                        }
                        { true }
                    };
                    if u_ok {
                        let mut cur_n: usize = ((*acc).lits).len();
                        let mut open_cnt: usize = 0usize;
                        for i in 0..cur_n {
                            let mut it: TeddyLit = ((*acc).lits)[i].clone();
                            if !(it.stopped)
                                && (((it.bytes).len() + 4usize) <= TEDDY_MAX_AST_LIT_LEN)
                            {
                                open_cnt = (open_cnt + 1usize);
                            };
                        }
                        if (open_cnt > 0usize)
                            && (((cur_n - open_cnt) + (open_cnt * sn)) <= TEDDY_MAX_LITERALS)
                        {
                            let mut next_lits: Vec<TeddyLit> = Vec::<TeddyLit>::new();
                            for i in 0..cur_n {
                                let mut orig: TeddyLit = teddy_lit_clone(&(((*acc).lits)[i]));
                                if (orig.stopped
                                    || (((orig.bytes).len() + 4usize) > TEDDY_MAX_AST_LIT_LEN))
                                {
                                    let mut kept: TeddyLit = orig.clone();
                                    kept.stopped = true;
                                    kept.extra = true;
                                    (next_lits).push(kept.clone());
                                } else {
                                    for ri in 0..sn {
                                        let mut enc: String =
                                            std_text_from_scalar((((s.ranges)[ri]).lo as u32));
                                        let mut eb: &[u8] = (enc).as_bytes();
                                        let mut lit: TeddyLit = teddy_lit_clone(&(orig));
                                        for k in 0..eb.len() {
                                            (lit.bytes).push((eb)[k]);
                                        }
                                        (next_lits).push(lit.clone());
                                    }
                                };
                            }
                            (*acc).lits = next_lits.clone();
                            return ();
                        };
                    };
                };
                let mut cls_bytes: [u8; 6] = [0u8; 6];
                let mut cls_n: usize = 0usize;
                let mut cls_ok: bool = true;
                for ri in 0..(s.ranges).len() {
                    let mut rg: Chars = (s.ranges)[ri];
                    if ((rg.hi > 128usize) || ((rg.hi - rg.lo) > (6usize - cls_n))) {
                        cls_ok = false;
                        break;
                    };
                    let mut c: usize = rg.lo;
                    while (c < rg.hi) {
                        (cls_bytes)[cls_n] = (c as u8);
                        cls_n = (cls_n + 1usize);
                        c = (c + 1usize);
                    }
                }
                if cls_ok && (cls_n >= 2usize) {
                    let mut cur_n: usize = ((*acc).lits).len();
                    let mut open_cnt: usize = 0usize;
                    for i in 0..cur_n {
                        let mut it: TeddyLit = ((*acc).lits)[i].clone();
                        if !(it.stopped) && (((it.bytes).len() + 1usize) <= TEDDY_MAX_AST_LIT_LEN) {
                            open_cnt = (open_cnt + 1usize);
                        };
                    }
                    if (open_cnt > 0usize) && (((cur_n - open_cnt) + (open_cnt * cls_n)) <= 16usize)
                    {
                        let mut next_lits: Vec<TeddyLit> = Vec::<TeddyLit>::new();
                        for i in 0..cur_n {
                            let mut orig: TeddyLit = teddy_lit_clone(&(((*acc).lits)[i]));
                            if (orig.stopped
                                || (((orig.bytes).len() + 1usize) > TEDDY_MAX_AST_LIT_LEN))
                            {
                                let mut kept: TeddyLit = orig.clone();
                                kept.stopped = true;
                                kept.extra = true;
                                (next_lits).push(kept.clone());
                            } else {
                                for k in 0..cls_n {
                                    let mut cb: u8 = (cls_bytes)[k];
                                    let mut is_alpha: bool = (((cb >= b'A') && (cb <= b'Z'))
                                        || ((cb >= b'a') && (cb <= b'z')));
                                    let mut lit: TeddyLit = teddy_lit_clone(&(orig));
                                    (lit.bytes).push(cb);
                                    if is_alpha {
                                        lit.any_exact_alpha = true;
                                    };
                                    (next_lits).push(lit.clone());
                                }
                            };
                        }
                        (*acc).lits = next_lits.clone();
                        return ();
                    };
                };
                teddy_mark_extra(&mut (*acc), true);
                return ();
            };
            if !(atom.fold) {
                let mut enc: String = std_text_from_scalar((atom.scalar as u32));
                let mut eb: &[u8] = (enc).as_bytes();
                let mut is_alpha: bool = (((atom.scalar >= 65) && (atom.scalar <= 90))
                    || ((atom.scalar >= 97) && (atom.scalar <= 122)));
                let mut n: usize = ((*acc).lits).len();
                for i in 0..n {
                    let mut lit: TeddyLit = teddy_lit_clone(&(((*acc).lits)[i]));
                    if !(lit.stopped) {
                        if (((lit.bytes).len() + eb.len()) <= TEDDY_MAX_AST_LIT_LEN) {
                            for k in 0..eb.len() {
                                (lit.bytes).push((eb)[k]);
                            }
                            if is_alpha {
                                lit.any_exact_alpha = true;
                            };
                        } else {
                            lit.stopped = true;
                            lit.extra = true;
                        };
                    } else {
                        lit.extra = true;
                    };
                    ((*acc).lits)[i] = lit.clone();
                }
            } else {
                let mut b_low: u8 = (atom.scalar as u8);
                let mut n: usize = ((*acc).lits).len();
                for i in 0..n {
                    let mut lit: TeddyLit = teddy_lit_clone(&(((*acc).lits)[i]));
                    if !(lit.stopped) {
                        if (((lit.bytes).len() + 1) <= TEDDY_MAX_AST_LIT_LEN) {
                            (lit.bytes).push(b_low);
                            lit.any_fold = true;
                        } else {
                            lit.stopped = true;
                            lit.extra = true;
                        };
                    } else {
                        lit.extra = true;
                    };
                    ((*acc).lits)[i] = lit.clone();
                }
            };
        }
        Part::Series { kids: kids } => {
            for k in 0..(kids).len() {
                if teddy_all_stopped(&(*acc)) {
                    if (pf_bounds(&(*parts), &(*sets), (kids)[k], (depth + 1))).dead {
                        (*acc).aborted = true;
                        return ();
                    };
                    teddy_mark_extra(&mut (*acc), true);
                } else {
                    teddy_walk(&(*parts), &(*sets), (kids)[k], &mut (*acc), (depth + 1));
                    if (*acc).aborted {
                        return ();
                    };
                };
            }
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 0) {
                return ();
            };
            if ((kids).len() == 1) {
                teddy_walk(&(*parts), &(*sets), (kids)[0], &mut (*acc), (depth + 1));
                return ();
            };
            if teddy_all_stopped(&(*acc)) {
                if (pf_bounds(&(*parts), &(*sets), id, depth)).dead {
                    (*acc).aborted = true;
                    return ();
                };
                teddy_mark_extra(&mut (*acc), true);
                return ();
            };
            (*acc).has_choice = true;
            let mut next_lits: Vec<TeddyLit> = Vec::<TeddyLit>::new();
            let mut cur_n: usize = ((*acc).lits).len();
            for i in 0..cur_n {
                let mut orig: TeddyLit = teddy_lit_clone(&(((*acc).lits)[i]));
                if orig.stopped {
                    let mut kept: TeddyLit = orig.clone();
                    kept.extra = true;
                    (next_lits).push(kept.clone());
                    if ((next_lits).len() > TEDDY_MAX_LITERALS) {
                        (*acc).aborted = true;
                        return ();
                    };
                } else {
                    for k in 0..(kids).len() {
                        let mut sub: TeddyAcc = TeddyAcc {
                            lits: vec![teddy_lit_clone(&(orig))],
                            aborted: false,
                            has_choice: true,
                            used_twin: (*acc).used_twin,
                        };
                        teddy_walk(&(*parts), &(*sets), (kids)[k], &mut (sub), (depth + 1));
                        if sub.aborted {
                            (*acc).aborted = true;
                            return ();
                        };
                        if sub.used_twin {
                            (*acc).used_twin = true;
                        };
                        for j in 0..(sub.lits).len() {
                            (next_lits).push(teddy_lit_clone(&((sub.lits)[j])));
                            if ((next_lits).len() > TEDDY_MAX_LITERALS) {
                                (*acc).aborted = true;
                                return ();
                            };
                        }
                    }
                };
            }
            (*acc).lits = next_lits.clone();
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: _,
            lazy: _,
        } => {
            if (pf_bounds(&(*parts), &(*sets), id, depth)).dead {
                (*acc).aborted = true;
                return ();
            };
            if (max == 0) {
                return ();
            };
            if (min == 0) {
                teddy_mark_extra(&mut (*acc), true);
                return ();
            };
            let mut take: usize = if (min <= TEDDY_MAX_REPEAT_UNROLL) {
                min
            } else {
                TEDDY_MAX_REPEAT_UNROLL
            };
            for _r in 0..take {
                if teddy_all_stopped(&(*acc)) {
                    break;
                };
                teddy_walk(&(*parts), &(*sets), body, &mut (*acc), (depth + 1));
                if (*acc).aborted {
                    return ();
                };
            }
            if ((max > min) || (min > take)) {
                teddy_mark_extra(&mut (*acc), true);
            };
        }
    };
}

// pkg/regex/teddy/extract.blood:346
pub fn teddy_same_bytes(mut a: &[u8], mut b: &[u8], mut fold: bool) -> bool {
    if (a.len() != b.len()) {
        return false;
    };
    for i in 0..a.len() {
        let mut ba: u8 = if fold {
            std_text_ascii_lower((a)[i])
        } else {
            (a)[i]
        };
        let mut bb: u8 = if fold {
            std_text_ascii_lower((b)[i])
        } else {
            (b)[i]
        };
        if (ba != bb) {
            return false;
        };
    }
    true
}

// pkg/regex/teddy/extract.blood:358
pub fn extract_teddy(
    mut parsed: &Parsed,
    mut wrap_word: bool,
    mut has_inner: bool,
) -> TeddyExtract {
    if (*parsed).anchored {
        return TeddyExtract {
            teddy: None,
            full: false,
        };
    };
    let mut seed: TeddyLit = TeddyLit {
        bytes: Vec::<u8>::new(),
        stopped: false,
        extra: false,
        any_fold: false,
        any_exact_alpha: false,
    };
    let mut acc: TeddyAcc = TeddyAcc {
        lits: vec![seed.clone()],
        aborted: false,
        has_choice: false,
        used_twin: false,
    };
    teddy_walk(
        &((*parsed).parts),
        &((*parsed).sets),
        (*parsed).root,
        &mut (acc),
        0,
    );
    let mut raw_n: usize = (acc.lits).len();
    if (((acc.aborted || (raw_n < TEDDY_MIN_LITERALS)) || (raw_n > TEDDY_MAX_LITERALS))
        || ((acc.used_twin && !(acc.has_choice)) && has_inner))
    {
        return TeddyExtract {
            teddy: None,
            full: false,
        };
    };
    let mut any_extra: bool = false;
    let mut any_fold: bool = false;
    let mut any_exact_alpha: bool = false;
    for i in 0..raw_n {
        let mut lit: TeddyLit = (acc.lits)[i].clone();
        if ((lit.bytes).len() == 0) {
            return TeddyExtract {
                teddy: None,
                full: false,
            };
        };
        if lit.extra {
            any_extra = true;
        };
        if lit.any_fold {
            any_fold = true;
        };
        if lit.any_exact_alpha {
            any_exact_alpha = true;
        };
    }
    let mut fold: bool = any_fold;
    let mut fold_exact: bool = (!(any_fold) || !(any_exact_alpha));
    let mut blob: Vec<u8> = Vec::<u8>::new();
    let mut off: Vec<u32> = Vec::<u32>::new();
    let mut len: Vec<u32> = Vec::<u32>::new();
    let mut uniq: usize = 0;
    let mut min_len: usize = usize::MAX;
    for i in 0..raw_n {
        let mut lb: Vec<u8> = ((acc.lits)[i]).bytes.clone();
        let mut ls: &[u8] = (&(lb)[0..(lb).len()]);
        let mut cur_blob: &[u8] = (&(blob)[0..(blob).len()]);
        let mut dup: bool = 'done: {
            for j in 0..uniq {
                let mut jo: usize = ((off)[j] as usize);
                let mut jl: usize = ((len)[j] as usize);
                if teddy_same_bytes(&(&(cur_blob)[jo..(jo + jl)]), ls, fold) {
                    break 'done true;
                };
            }
            { false }
        };
        if dup {
            continue;
        };
        if (ls.len() < min_len) {
            min_len = ls.len();
        };
        (off).push(((blob).len() as u32));
        (len).push((ls.len() as u32));
        for k in 0..ls.len() {
            (blob).push(if fold {
                std_text_ascii_lower((ls)[k])
            } else {
                (ls)[k]
            });
        }
        uniq = (uniq + 1);
    }
    if ((uniq < TEDDY_MIN_LITERALS) || (uniq > TEDDY_MAX_LITERALS)) {
        return TeddyExtract {
            teddy: None,
            full: false,
        };
    };
    let mut can_full: bool = (((((!(any_extra) && fold_exact) && !(wrap_word))
        && !((*parsed).anchored))
        && !((*parsed).mixed_anchor))
        && !((*parsed).has_multiline));
    match teddy_build_flat(uniq, min_len, fold, blob.clone(), off.clone(), len.clone()) {
        Some(td) => TeddyExtract {
            teddy: Some(td.clone()),
            full: can_full,
        },
        None => TeddyExtract {
            teddy: None,
            full: false,
        },
    }
}
