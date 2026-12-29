// Ported from pkg/regex/parse/classes.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/parse/classes.blood:7
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum SetOp {
    None,
    And,
    Diff,
    SymDiff,
}

// pkg/regex/parse/classes.blood:14
pub fn pat_apply_set_op(mut op: SetOp, mut acc: &Set, mut cur: Set) -> Set {
    match op {
        SetOp::None => cur,
        SetOp::And => pat_intersect(&(*acc), &(cur)),
        SetOp::Diff => pat_difference(&(*acc), &(cur)),
        SetOp::SymDiff => pat_sym_difference(&(*acc), &(cur)),
    }
}

// pkg/regex/parse/classes.blood:27
pub fn pat_class(mut p: &mut Parser, mut u: &Unicode) -> Result<Set, Refused> {
    Ok({ (pat_class_depth(&mut (*p), &(*u), 0))? })
}

// pkg/regex/parse/classes.blood:33
pub fn pat_class_space(mut p: &mut Parser) -> () {
    if let BudgetMode::Runtime = ((*p).budget) {
        pat_token_gap(&mut (*p));
    };
}

// pkg/regex/parse/classes.blood:37
pub fn pat_class_gap(mut p: &mut Parser) -> () {
    if !((*p).pcre_mode) {
        pat_class_space(&mut (*p));
        return ();
    };
    while (((*p).at + 1) < (*p).text.len()) && (((*p).text).as_bytes()[(*p).at] == 92) {
        let mut qb: u8 = ((*p).text).as_bytes()[((*p).at + 1)];
        if !((*p).in_quote) && (qb == 81) {
            (*p).in_quote = true;
            (*p).at = ((*p).at + 2);
        } else if (qb == 69) {
            (*p).in_quote = false;
            (*p).at = ((*p).at + 2);
        } else {
            break;
        };
    }
}

// pkg/regex/parse/classes.blood:54
pub const PAT_ACC_COMPACT_MIN: usize = 256usize;

// pkg/regex/parse/classes.blood:59
#[derive(Clone, Debug, PartialEq)]
pub struct ClassAcc {
    pub merged: Vec<Chars>,
    pub pending: Vec<Chars>,
    pub scratch: Vec<Chars>,
    pub seen: u8,
}

// pkg/regex/parse/classes.blood:70
pub fn pat_acc_new() -> ClassAcc {
    ClassAcc {
        merged: Vec::<Chars>::new(),
        pending: Vec::<Chars>::new(),
        scratch: Vec::<Chars>::new(),
        seen: 0u8,
    }
}

// pkg/regex/parse/classes.blood:78
pub fn pat_acc_limit(mut a: &ClassAcc) -> usize {
    let mut m: usize = ((*a).merged).len();
    if (m > PAT_ACC_COMPACT_MIN) {
        m
    } else {
        PAT_ACC_COMPACT_MIN
    }
}

// pkg/regex/parse/classes.blood:83
pub fn pat_acc_merge_sorted(mut a: &mut ClassAcc, mut rs: &[Chars]) -> () {
    if ((rs.len() == 0usize) || pat_ranges_subset(&(((*a).merged).as_slice()), &(rs))) {
        return ();
    };
    let mut tmp: Vec<Chars> = std::mem::take(&mut a.scratch);
    (*a).scratch = Vec::<Chars>::new();
    pat_union_into(&(((*a).merged).as_slice()), &(rs), &mut (tmp));
    (*a).scratch = std::mem::take(&mut a.merged);
    (*a).merged = tmp;
}

// pkg/regex/parse/classes.blood:92
pub fn pat_acc_compact(mut a: &mut ClassAcc) -> () {
    if (((*a).pending).len() == 0usize) {
        return ();
    };
    let mut pend: Vec<Chars> = std::mem::take(&mut a.pending);
    (*a).pending = Vec::<Chars>::new();
    let mut norm: Set = pat_normalize_owned(pend);
    if (((*a).merged).len() == 0usize) {
        (*a).merged = norm.ranges;
    } else {
        pat_acc_merge_sorted(&mut (*a), &((norm.ranges).as_slice()));
    };
}

// pkg/regex/parse/classes.blood:104
pub fn pat_acc_push_range(mut a: &mut ClassAcc, mut r: Chars) -> () {
    let mut pn: usize = ((*a).pending).len();
    if (pn > 0usize) {
        let mut last: Chars = ((*a).pending)[(pn - 1usize)];
        if (r.lo >= last.lo) && (r.hi <= last.hi) {
            return ();
        };
        if (r.lo <= last.hi) && (r.hi >= last.lo) {
            let mut lo: usize = if (r.lo < last.lo) { r.lo } else { last.lo };
            let mut hi: usize = if (r.hi > last.hi) { r.hi } else { last.hi };
            ((*a).pending)[(pn - 1usize)] = Chars { lo: lo, hi: hi };
            return ();
        };
    };
    ((*a).pending).push(r);
    if (((*a).pending).len() >= pat_acc_limit(&(*a))) {
        pat_acc_compact(&mut (*a));
    };
}

// pkg/regex/parse/classes.blood:122
pub fn pat_push_set(mut a: &mut ClassAcc, mut s: Set) -> () {
    let mut sn: usize = (s.ranges).len();
    if (sn == 0usize) {
        return ();
    };
    if (sn == 1usize) {
        pat_acc_push_range(&mut (*a), (s.ranges)[0usize]);
        return ();
    };
    let mut limit: usize = pat_acc_limit(&(*a));
    if (((*a).merged).len() == 0usize) && (sn >= PAT_ACC_COMPACT_MIN) {
        (*a).merged = s.ranges;
        return ();
    };
    if (sn >= limit) {
        pat_acc_merge_sorted(&mut (*a), &((s.ranges).as_slice()));
        return ();
    };
    if ((((*a).pending).len() + sn) >= limit) {
        if (((*a).merged).len() > 0usize)
            && pat_ranges_subset(&(((*a).merged).as_slice()), &((s.ranges).as_slice()))
        {
            return ();
        };
        pat_acc_compact(&mut (*a));
        if (((*a).merged).len() == 0usize) {
            (*a).merged = s.ranges;
            return ();
        };
        if (sn >= pat_acc_limit(&(*a))) {
            pat_acc_merge_sorted(&mut (*a), &((s.ranges).as_slice()));
            return ();
        };
    };
    for i in 0..sn {
        ((*a).pending).push((s.ranges)[i]);
    }
}

// pkg/regex/parse/classes.blood:155
pub fn pat_acc_finish(mut a: ClassAcc) -> Set {
    if ((a.merged).len() == 0usize) {
        return pat_normalize_owned(a.pending);
    };
    if ((a.pending).len() > 0usize) {
        let mut acc: ClassAcc = a;
        pat_acc_compact(&mut (acc));
        return Set { ranges: acc.merged };
    };
    Set { ranges: a.merged }
}

// pkg/regex/parse/classes.blood:168
pub fn pat_class_shorthand_bit(mut b: u8) -> u8 {
    match b {
        119u8 => 1u8,
        87u8 => 2u8,
        100u8 => 4u8,
        68u8 => 8u8,
        115u8 => 16u8,
        83u8 => 32u8,
        _ => 0u8,
    }
}

// pkg/regex/parse/classes.blood:180
pub fn pat_class_depth(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut depth: usize,
) -> Result<Set, Refused> {
    Ok({
        if (depth >= PAT_DEPTH) {
            return Err(Refused {
                from: (*p).at,
                to: ((*p).at + 1),
                why: "character classes nest too deep".to_owned(),
            });
        };
        let mut open: usize = (*p).at;
        (*p).at = ((*p).at + 1);
        pat_class_space(&mut (*p));
        let mut negated: bool = (pat_peek(&mut (*p)) == 94);
        if negated {
            (*p).at += 1;
            pat_class_space(&mut (*p));
        };
        let mut prev_neg: bool = (*p).in_neg_class;
        let mut prev_nl: Option<usize> = (*p).literal_newline_at;
        let mut prev_cr: Option<usize> = (*p).literal_cr_at;
        let mut prev_nul: Option<usize> = (*p).literal_nul_at;
        (*p).in_neg_class = (prev_neg || negated);
        let mut acc: Set = pat_none();
        let mut op: SetOp = SetOp::None;
        let mut cur: ClassAcc = pat_acc_new();
        let mut first_item: bool = true;
        while !((*p).pcre_mode) && !((*p).in_quote) && (pat_peek(&mut (*p)) == 45) {
            (*p).at = ((*p).at + 1);
            pat_class_space(&mut (*p));
            pat_acc_push_range(&mut (cur), Chars { lo: 45, hi: 46 });
            first_item = false;
        }
        {
            loop {
                pat_class_gap(&mut (*p));
                let mut b: u8 = pat_peek(&mut (*p));
                if !((*p).in_quote) && (b == 93) && !(first_item) {
                    break;
                };
                if (b == PAT_END) {
                    (*p).in_quote = false;
                    (*p).in_neg_class = prev_neg;
                    return Err(Refused {
                        from: open,
                        to: (*p).at,
                        why: "an unclosed character class".to_owned(),
                    });
                };
                if !((*p).pcre_mode)
                    && !((*p).in_quote)
                    && (((b == 38) || (b == 45)) || (b == 126))
                    && (((*p).at + 1) < (*p).text.len())
                    && (((*p).text).as_bytes()[((*p).at + 1)] == b)
                {
                    acc = pat_apply_set_op(op, &(acc), pat_acc_finish(cur));
                    cur = pat_acc_new();
                    op = if (b == 38) {
                        SetOp::And
                    } else if (b == 45) {
                        SetOp::Diff
                    } else {
                        SetOp::SymDiff
                    };
                    (*p).at = ((*p).at + 2);
                    first_item = false;
                    continue;
                };
                let mut esc_bit: u8 =
                    if !((*p).in_quote) && (b == 92) && (((*p).at + 1) < (*p).text.len()) {
                        pat_class_shorthand_bit(((*p).text).as_bytes()[((*p).at + 1)])
                    } else {
                        0u8
                    };
                if (esc_bit != 0u8) && ((cur.seen & esc_bit) != 0u8) {
                    let mut saved: usize = (*p).at;
                    let mut saved_quote: bool = (*p).in_quote;
                    (*p).at = ((*p).at + 2);
                    pat_class_gap(&mut (*p));
                    if ((*p).pcre_mode || (pat_peek(&mut (*p)) != b'-')) {
                        first_item = false;
                        continue;
                    };
                    (*p).at = saved;
                    (*p).in_quote = saved_quote;
                };
                let mut first: ClassItem = (pat_class_item(&mut (*p), &(*u), depth))?;
                first_item = false;
                pat_class_gap(&mut (*p));
                let mut dash: usize = (*p).at;
                if !((*p).in_quote)
                    && (first.is_scalar || (!((*p).pcre_mode) && (b == b'\\')))
                    && (pat_peek(&mut (*p)) == b'-')
                    && (((*p).at + 1) < ((*p).text).len())
                {
                    (*p).at += 1;
                    pat_class_space(&mut (*p));
                    let mut after_dash = pat_peek(&mut (*p));
                    let mut endpoint = (*p).at;
                    (*p).at = dash;
                    if (after_dash != PAT_END)
                        && (after_dash != b']')
                        && ((*p).pcre_mode || (after_dash != b'-'))
                    {
                        if !(first.is_scalar) {
                            return Err(Refused {
                                from: dash,
                                to: (dash + 1),
                                why: "a class range needs one scalar on each side, in order"
                                    .to_owned(),
                            });
                        };
                        (*p).at = endpoint;
                        pat_class_gap(&mut (*p));
                        if ((*p).at == ((*p).text).len()) {
                            return Err(Refused {
                                from: open,
                                to: (*p).at,
                                why: "an unclosed character class".to_owned(),
                            });
                        };
                        if !((*p).in_quote) && (pat_peek(&mut (*p)) == 93) {
                            pat_push_set(&mut (cur), (pat_folded(&mut (*p), &(first.set), &(*u)))?);
                            pat_acc_push_range(&mut (cur), Chars { lo: 45, hi: 46 });
                            continue;
                        };
                        let mut second: ClassItem = (pat_class_item(&mut (*p), &(*u), depth))?;
                        if !((*p).in_neg_class)
                            && second.is_scalar
                            && let None = ((*p).literal_cr_at)
                        {
                            let mut lo_sc: usize = ((first.set.ranges)[0]).lo;
                            let mut hi_sc: usize = ((second.set.ranges)[0]).lo;
                            if (lo_sc <= 13) && (13 <= hi_sc) {
                                (*p).literal_cr_at = Some(dash);
                            };
                        };
                        if pat_runtime_bytes(&(*p)) {
                            let mut b1_opt: Option<u8> = if first.is_scalar {
                                pat_raw_code_to_byte(((first.set.ranges)[0]).lo)
                            } else {
                                None
                            };
                            let mut b2_opt: Option<u8> = if second.is_scalar {
                                pat_raw_code_to_byte(((second.set.ranges)[0]).lo)
                            } else {
                                None
                            };
                            match (b1_opt, b2_opt) {
                                (Some(b1), Some(b2)) => {
                                    if (b2 < b1) {
                                        (*p).in_quote = false;
                                        (*p).in_neg_class = prev_neg;
                                        return Err(Refused{from: dash,to: (*p).at,why: "a class range needs one scalar on each side, in order".to_owned()});
                                    };
                                    let mut range_set: Set = pat_byte_range(b1, b2);
                                    pat_push_set(
                                        &mut (cur),
                                        (pat_folded(&mut (*p), &(range_set), &(*u)))?,
                                    );
                                    continue;
                                }
                                _ => {
                                    (*p).in_quote = false;
                                    (*p).in_neg_class = prev_neg;
                                    return Err(Refused {
                                        from: dash,
                                        to: (*p).at,
                                        why:
                                            "a class range needs one scalar on each side, in order"
                                                .to_owned(),
                                    });
                                }
                            };
                        };
                        if (!(second.is_scalar)
                            || (((second.set.ranges)[0]).lo < ((first.set.ranges)[0]).lo))
                        {
                            (*p).in_quote = false;
                            (*p).in_neg_class = prev_neg;
                            return Err(Refused {
                                from: dash,
                                to: (*p).at,
                                why: "a class range needs one scalar on each side, in order"
                                    .to_owned(),
                            });
                        };
                        let mut range_set: Set = pat_single(
                            ((first.set.ranges)[0]).lo,
                            (((second.set.ranges)[0]).lo + 1),
                        );
                        pat_push_set(&mut (cur), (pat_folded(&mut (*p), &(range_set), &(*u)))?);
                        continue;
                    };
                };
                if first.is_scalar {
                    pat_push_set(&mut (cur), (pat_folded(&mut (*p), &(first.set), &(*u)))?);
                } else {
                    if (esc_bit != 0u8) {
                        cur.seen = (cur.seen | esc_bit);
                    };
                    pat_push_set(&mut (cur), first.set);
                };
                continue;
            }
        };
        (*p).in_neg_class = prev_neg;
        (*p).at = ((*p).at + 1);
        let mut res: Set = pat_apply_set_op(op, &(acc), pat_acc_finish(cur));
        let mut final_set: Set = if negated {
            if pat_runtime_bytes(&(*p)) {
                pat_byte_complement(&(res))
            } else {
                pat_complement(&(res))
            }
        } else {
            res
        };
        if !(pat_holds(&(final_set), 10)) {
            (*p).literal_newline_at = prev_nl;
        };
        if !(pat_holds(&(final_set), 13)) {
            (*p).literal_cr_at = prev_cr;
        };
        let mut only_nul: bool = ((((final_set.ranges).len() == 1)
            && (((final_set.ranges)[0]).lo == 0))
            && (((final_set.ranges)[0]).hi == 1));
        if !(only_nul) {
            (*p).literal_nul_at = prev_nul;
        };
        final_set
    })
}

// pkg/regex/parse/classes.blood:336
pub fn pat_class_item(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut depth: usize,
) -> Result<ClassItem, Refused> {
    Ok({
        if !((*p).in_quote) && (pat_peek(&mut (*p)) == 91) {
            if let Some(value) = ((pat_try_posix(&mut (*p), &(*u)))?) {
                return Ok(ClassItem {
                    set: value,
                    is_scalar: false,
                });
            };
            if (*p).pcre_mode {
                let mut at: usize = (*p).at;
                (*p).at = ((*p).at + 1);
                pat_note_scalar(&mut (*p), 91);
                if !((*p).in_neg_class) {
                    pat_note_nl(&mut (*p), at, 91);
                    pat_note_cr(&mut (*p), at, 91);
                };
                return Ok(ClassItem {
                    set: pat_one(91),
                    is_scalar: true,
                });
            };
            let mut nested: Set = (pat_class_depth(&mut (*p), &(*u), (depth + 1)))?;
            return Ok(ClassItem {
                set: nested,
                is_scalar: false,
            });
        };
        if !((*p).in_quote) && (pat_peek(&mut (*p)) == 92) {
            let mut esc_from: usize = (*p).at;
            let mut item: ClassItem = (pat_escape(&mut (*p), &(*u), false))?;
            if pat_runtime_bytes(&(*p)) && item.is_scalar {
                let mut c0: usize = ((item.set.ranges)[0]).lo;
                if (c0 >= 128) && (c0 < PAT_RAW_BASE) {
                    return Err(Refused {
                        from: esc_from,
                        to: (*p).at,
                        why: "Unicode scalar is not allowed in byte class under `(?-u)`".to_owned(),
                    });
                };
            };
            item
        } else {
            let mut at: usize = (*p).at;
            let mut c: usize = (((*p).text).scalar_at((*p).at) as usize);
            (*p).at = ((*p).at + std_text_scalar_len(((*p).text).as_bytes()[(*p).at]));
            if pat_runtime_bytes(&(*p)) && (c >= 128) {
                return Err(Refused {
                    from: at,
                    to: (*p).at,
                    why: "Unicode scalar is not allowed in byte class under `(?-u)`".to_owned(),
                });
            };
            pat_note_scalar(&mut (*p), c);
            if !((*p).in_neg_class) {
                pat_note_nl(&mut (*p), at, c);
                pat_note_cr(&mut (*p), at, c);
                pat_note_nul(&mut (*p), at, c);
            };
            ClassItem {
                set: pat_one(c),
                is_scalar: true,
            }
        }
    })
}
