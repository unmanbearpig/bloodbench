// Ported from pkg/regex/pike/compile.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pike/compile.blood:6
#[derive(Clone, Debug, PartialEq)]
pub struct PikeBuild {
    pub ops: Vec<PikeOp>,
    pub byte_sets: Vec<ByteMask256>,
    pub raw_not_sets: Vec<Set>,
    pub max_ops: usize,
    pub over: bool,
    pub raw_ill: bool,
    pub strict_not: bool,
}

// pkg/regex/pike/compile.blood:16
pub fn pike_add(mut b: &mut PikeBuild, mut op: PikeOp) -> u32 {
    let mut id: usize = ((*b).ops).len();
    if (id >= (*b).max_ops) {
        (*b).over = true;
        0u32
    } else {
        ((*b).ops).push(op);
        (id as u32)
    }
}

// pkg/regex/pike/compile.blood:27
pub fn pike_intern_byte_set(mut b: &mut PikeBuild, mut m: ByteMask256) -> u32 {
    for i in 0..((*b).byte_sets).len() {
        let mut e: ByteMask256 = ((*b).byte_sets)[i];
        if (e.w0 == m.w0) && (e.w1 == m.w1) && (e.w2 == m.w2) && (e.w3 == m.w3) {
            return (i as u32);
        };
    }
    let mut id: usize = ((*b).byte_sets).len();
    ((*b).byte_sets).push(m);
    (id as u32)
}

// pkg/regex/pike/compile.blood:39
pub fn pike_emit_byte_range(
    mut b: &mut PikeBuild,
    mut lo: u8,
    mut hi_incl: u8,
    mut to: u32,
) -> u32 {
    let mut m: ByteMask256 = byte_mask256_empty();
    byte_mask256_set_range(&mut (m), lo, hi_incl);
    let mut sid: u32 = pike_intern_byte_set(&mut (*b), m);
    pike_add(
        &mut (*b),
        PikeOp::ByteSym {
            set_id: sid,
            to: to,
        },
    )
}

// pkg/regex/pike/compile.blood:46
pub fn pike_chain_alts(mut b: &mut PikeBuild, mut arms: &Vec<u32>, mut to: u32) -> u32 {
    let mut n: usize = (*arms).len();
    if (n == 0) {
        let mut sid: u32 = pike_intern_byte_set(&mut (*b), byte_mask256_empty());
        return pike_add(
            &mut (*b),
            PikeOp::ByteSym {
                set_id: sid,
                to: to,
            },
        );
    };
    let mut p: u32 = (*arms)[(n - 1)];
    for k in 0..(n - 1) {
        p = pike_add(
            &mut (*b),
            PikeOp::Fork {
                first: (*arms)[((n - 2) - k)],
                second: p,
            },
        );
    }
    p
}

// pkg/regex/pike/compile.blood:61
pub fn pike_lower_utf8_fixed(
    mut b: &mut PikeBuild,
    mut rem: usize,
    mut total_w: usize,
    mut lo: usize,
    mut hi: usize,
    mut to: u32,
) -> u32 {
    if (*b).over {
        return to;
    };
    if (rem == 1) {
        let mut tag: u8 = if (total_w == 2) {
            0xC0u8
        } else if (total_w == 3) {
            0xE0u8
        } else {
            0xF0u8
        };
        return pike_emit_byte_range(&mut (*b), (tag | (lo as u8)), (tag | (hi as u8)), to);
    };
    let mut arms: Vec<u32> = Vec::<u32>::new();
    let mut cur_lo: usize = lo;
    let mut cur_hi: usize = hi;
    let mut tail_arm: Option<u32> = None;
    if ((cur_lo & 63) != 0) {
        let mut hi1: usize = if ((cur_lo | 63) < cur_hi) {
            (cur_lo | 63)
        } else {
            cur_hi
        };
        let mut sub_to: u32 = pike_emit_byte_range(
            &mut (*b),
            (0x80u8 | ((cur_lo & 63) as u8)),
            (0x80u8 | ((hi1 & 63) as u8)),
            to,
        );
        (arms).push(pike_lower_utf8_fixed(
            &mut (*b),
            (rem - 1),
            total_w,
            (cur_lo >> 6),
            (cur_lo >> 6),
            sub_to,
        ));
        cur_lo = (hi1 + 1);
    };
    if (cur_lo <= cur_hi) && ((cur_hi & 63) != 63) {
        let mut base_hi: usize = (cur_hi & (!(63usize)));
        let mut lo2: usize = if (base_hi > cur_lo) { base_hi } else { cur_lo };
        let mut sub_to: u32 = pike_emit_byte_range(
            &mut (*b),
            (0x80u8 | ((lo2 & 63) as u8)),
            (0x80u8 | ((cur_hi & 63) as u8)),
            to,
        );
        tail_arm = Some(pike_lower_utf8_fixed(
            &mut (*b),
            (rem - 1),
            total_w,
            (cur_hi >> 6),
            (cur_hi >> 6),
            sub_to,
        ));
        if (lo2 == 0) {
            cur_lo = 1;
            cur_hi = 0;
        } else {
            cur_hi = (lo2 - 1);
        };
    };
    if (cur_lo <= cur_hi) {
        let mut mid_to: u32 = pike_emit_byte_range(&mut (*b), 0x80u8, 0xBFu8, to);
        (arms).push(pike_lower_utf8_fixed(
            &mut (*b),
            (rem - 1),
            total_w,
            (cur_lo >> 6),
            (cur_hi >> 6),
            mid_to,
        ));
    };
    if let Some(ta) = (tail_arm) {
        (arms).push(ta);
    };
    pike_chain_alts(&mut (*b), &(arms), to)
}

// pkg/regex/pike/compile.blood:101
pub fn pike_push_utf8_span(
    mut b: &mut PikeBuild,
    mut arms: &mut Vec<u32>,
    mut lo: usize,
    mut hi_excl: usize,
    mut to: u32,
) -> () {
    if (lo >= hi_excl) {
        return ();
    };
    if (lo < 2048) {
        let mut end2: usize = if (hi_excl < 2048) { hi_excl } else { 2048 };
        (*arms).push(pike_lower_utf8_fixed(&mut (*b), 2, 2, lo, (end2 - 1), to));
    };
    let mut lo3: usize = if (lo > 2048) { lo } else { 2048 };
    let mut hi3: usize = if (hi_excl < 65536) { hi_excl } else { 65536 };
    if (lo3 < hi3) {
        if (lo3 < 55296) {
            let mut pre_hi: usize = if (hi3 < 55296) { hi3 } else { 55296 };
            if (lo3 < pre_hi) {
                (*arms).push(pike_lower_utf8_fixed(
                    &mut (*b),
                    3,
                    3,
                    lo3,
                    (pre_hi - 1),
                    to,
                ));
            };
        };
        if (hi3 > 57344) {
            let mut post_lo: usize = if (lo3 > 57344) { lo3 } else { 57344 };
            if (post_lo < hi3) {
                (*arms).push(pike_lower_utf8_fixed(
                    &mut (*b),
                    3,
                    3,
                    post_lo,
                    (hi3 - 1),
                    to,
                ));
            };
        };
    };
    if (hi_excl > 65536) {
        let mut lo4: usize = if (lo > 65536) { lo } else { 65536 };
        let mut hi4: usize = if (hi_excl < PAT_SCALARS) {
            hi_excl
        } else {
            PAT_SCALARS
        };
        if (lo4 < hi4) {
            (*arms).push(pike_lower_utf8_fixed(&mut (*b), 4, 4, lo4, (hi4 - 1), to));
        };
    };
}

// pkg/regex/pike/compile.blood:133
pub fn pike_byte_mask(mut s: &Set) -> (ByteMask256, bool) {
    let mut one_b: ByteMask256 = byte_mask256_empty();
    let mut wide = false;
    for i in 0..((*s).ranges).len() {
        let mut r: Chars = ((*s).ranges)[i];
        if (r.hi > 128) && (r.lo < PAT_SCALARS) {
            wide = true;
        };
        if (r.lo < 128) {
            let mut ahi: usize = if (r.hi < 128) { r.hi } else { 128 };
            if (r.lo < ahi) {
                byte_mask256_set_range(&mut (one_b), (r.lo as u8), ((ahi - 1) as u8));
            };
        };
        if (r.hi > PAT_RAW_BASE) {
            let mut rlo: usize = if (r.lo > PAT_RAW_BASE) {
                r.lo
            } else {
                PAT_RAW_BASE
            };
            let mut rhi: usize = if (r.hi < PAT_RAW_END) {
                r.hi
            } else {
                PAT_RAW_END
            };
            if (rlo < rhi) {
                byte_mask256_set_range(
                    &mut (one_b),
                    (((rlo - PAT_RAW_BASE) + 128) as u8),
                    (((rhi - PAT_RAW_BASE) + 127) as u8),
                );
            };
        };
    }
    (one_b, wide)
}

// pkg/regex/pike/compile.blood:161
pub fn pike_lower_raw_sym(mut b: &mut PikeBuild, mut s: &Set, mut to: u32) -> u32 {
    let mut arms: Vec<u32> = Vec::<u32>::new();
    let (one_b, wide) = pike_byte_mask(&(*s));
    if ((((one_b.w0 | one_b.w1) | one_b.w2) | one_b.w3) != 0) {
        let mut sid: u32 = pike_intern_byte_set(&mut (*b), one_b);
        (arms).push(pike_add(
            &mut (*b),
            PikeOp::ByteSym {
                set_id: sid,
                to: to,
            },
        ));
    };
    if !(wide) {
        return pike_chain_alts(&mut (*b), &(arms), to);
    };
    if (*b).raw_ill {
        let mut ill_b: ByteMask256 = byte_mask256_empty();
        for i in 0..((*s).ranges).len() {
            let mut r: Chars = ((*s).ranges)[i];
            if (r.hi > 0xdc80) && (r.lo <= 0xdcff) {
                let mut ilo: usize = if (r.lo > 0xdc80) { r.lo } else { 0xdc80 };
                let mut ihi: usize = if (r.hi <= 0xdcff) { r.hi } else { 0xdd00 };
                if (ilo < ihi) {
                    byte_mask256_set_range(
                        &mut (ill_b),
                        ((ilo - 0xdc00) as u8),
                        ((ihi - 0xdc01) as u8),
                    );
                };
            };
        }
        if ((ill_b.w2 | ill_b.w3) != 0) {
            let mut sid: u32 = pike_intern_byte_set(&mut (*b), ill_b);
            (arms).push(pike_add(
                &mut (*b),
                PikeOp::IllByteSym {
                    set_id: sid,
                    to: to,
                },
            ));
        };
    };
    for i in 0..((*s).ranges).len() {
        let mut r: Chars = ((*s).ranges)[i];
        if (r.hi > 128) && (r.lo < PAT_SCALARS) {
            let mut u_lo: usize = if (r.lo > 128) { r.lo } else { 128 };
            let mut u_hi: usize = if (r.hi < PAT_SCALARS) {
                r.hi
            } else {
                PAT_SCALARS
            };
            pike_push_utf8_span(&mut (*b), &mut (arms), u_lo, u_hi, to);
        };
    }
    pike_chain_alts(&mut (*b), &(arms), to)
}

// pkg/regex/pike/compile.blood:197
pub fn pike_lower_raw(
    mut b: &mut PikeBuild,
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut to: u32,
) -> u32 {
    if (*b).over {
        return to;
    };
    match (*parts)[id].clone() {
        Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Atomic { .. }
        | Part::Look { .. }
        | Part::Backref { .. }
        | Part::ResetStart
        | Part::Grapheme => {
            (*b).over = true;
            to
        }
        Part::Nothing => to,
        Part::Sym { set: set } => pike_lower_raw_sym(&mut (*b), &((*sets)[set]), to),
        Part::AtStart => pike_add(
            &mut (*b),
            PikeOp::Assert {
                kind: AssertKind::StartText,
                to: to,
            },
        ),
        Part::AtEnd => pike_add(
            &mut (*b),
            PikeOp::Assert {
                kind: AssertKind::EndText,
                to: to,
            },
        ),
        Part::LineStart { crlf: crlf } => pike_add(
            &mut (*b),
            PikeOp::Assert {
                kind: AssertKind::StartLine { crlf: crlf },
                to: to,
            },
        ),
        Part::LineEnd { crlf: crlf } => pike_add(
            &mut (*b),
            PikeOp::Assert {
                kind: AssertKind::EndLine { crlf: crlf },
                to: to,
            },
        ),
        Part::Not {
            set: set,
            unicode: unicode,
        } => {
            let mut s: Set = (*sets)[set].clone();
            let mut nid: u32 = (((*b).raw_not_sets).len() as u32);
            ((*b).raw_not_sets).push(Set {
                ranges: (s.ranges).clone(),
            });
            let mut reject_ill: bool = (((*b).strict_not && unicode) && ((s.ranges).len() > 0));
            pike_add(
                &mut (*b),
                PikeOp::RawNot {
                    set_id: nid,
                    reject_ill: reject_ill,
                    to: to,
                },
            )
        }
        Part::WordBound {
            set: set,
            kind: kind,
        } => {
            let mut s: Set = (*sets)[set].clone();
            let mut uni: bool =
                (((s.ranges).len() > 0) && (((s.ranges)[((s.ranges).len() - 1)]).hi > 128));
            if let WordBoundKind::StartHalf = (kind) {
                return pike_add(
                    &mut (*b),
                    PikeOp::RawPrevNotWord {
                        unicode: uni,
                        to: to,
                    },
                );
            };
            if let WordBoundKind::EndHalf = (kind) {
                return pike_add(
                    &mut (*b),
                    PikeOp::RawNextNotWord {
                        unicode: uni,
                        to: to,
                    },
                );
            };
            pike_add(
                &mut (*b),
                PikeOp::RawWordBound {
                    unicode: uni,
                    kind: kind,
                    to: to,
                },
            )
        }
        Part::Capture {
            idx: idx,
            name: _,
            body: body,
        } => {
            let mut close_slot: u16 = (((idx * 2) + 1) as u16);
            let mut open_slot: u16 = ((idx * 2) as u16);
            let mut after: u32 = pike_add(
                &mut (*b),
                PikeOp::Save {
                    slot: close_slot,
                    to: to,
                },
            );
            let mut inner: u32 = pike_lower_raw(&mut (*b), &(*parts), &(*sets), body, after);
            pike_add(
                &mut (*b),
                PikeOp::Save {
                    slot: open_slot,
                    to: inner,
                },
            )
        }
        Part::Series { kids: kids } => {
            let mut p: u32 = to;
            for k in 0..(kids).len() {
                p = pike_lower_raw(
                    &mut (*b),
                    &(*parts),
                    &(*sets),
                    (kids)[(((kids).len() - 1) - k)],
                    p,
                );
            }
            p
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 0) {
                return to;
            };
            let mut p: u32 = pike_lower_raw(
                &mut (*b),
                &(*parts),
                &(*sets),
                (kids)[((kids).len() - 1)],
                to,
            );
            for k in 0..((kids).len() - 1) {
                let mut first: u32 = pike_lower_raw(
                    &mut (*b),
                    &(*parts),
                    &(*sets),
                    (kids)[(((kids).len() - 2) - k)],
                    to,
                );
                p = pike_add(
                    &mut (*b),
                    PikeOp::Fork {
                        first: first,
                        second: p,
                    },
                );
            }
            p
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: is_pos,
            lazy: lazy,
        } => {
            if (max == 0) {
                return to;
            };
            let mut exit: u32 = to;
            if is_pos {
                if let Part::Sym { set: set } = ((*parts)[body].clone()) {
                    let mut nid: u32 = (((*b).raw_not_sets).len() as u32);
                    ((*b).raw_not_sets).push(Set {
                        ranges: (((*sets)[set]).ranges).clone(),
                    });
                    exit = pike_add(
                        &mut (*b),
                        PikeOp::RawNot {
                            set_id: nid,
                            reject_ill: false,
                            to: to,
                        },
                    );
                };
            };
            if (max == usize::MAX) {
                let mut head: u32 = pike_add(
                    &mut (*b),
                    PikeOp::Loop {
                        first: exit,
                        second: exit,
                        exit: exit,
                    },
                );
                let mut inner: u32 = pike_lower_raw(&mut (*b), &(*parts), &(*sets), body, head);
                if !((*b).over) && ((head as usize) < ((*b).ops).len()) {
                    let mut op: PikeOp = if lazy {
                        PikeOp::Loop {
                            first: exit,
                            second: inner,
                            exit: exit,
                        }
                    } else {
                        PikeOp::Loop {
                            first: inner,
                            second: exit,
                            exit: exit,
                        }
                    };
                    ((*b).ops)[(head as usize)] = op;
                };
                let mut q = if (min == 0) { head } else { inner };
                for _k in 1..min {
                    q = pike_lower_raw(&mut (*b), &(*parts), &(*sets), body, q);
                }
                q
            } else {
                let mut p: u32 = to;
                for _k in 0..(max - min) {
                    let mut step: u32 = pike_lower_raw(&mut (*b), &(*parts), &(*sets), body, p);
                    let mut op: PikeOp = if lazy {
                        PikeOp::Fork {
                            first: exit,
                            second: step,
                        }
                    } else {
                        PikeOp::Fork {
                            first: step,
                            second: exit,
                        }
                    };
                    p = pike_add(&mut (*b), op);
                }
                let mut q: u32 = p;
                for _k in 0..min {
                    q = pike_lower_raw(&mut (*b), &(*parts), &(*sets), body, q);
                }
                q
            }
        }
    }
}

// pkg/regex/pike/compile.blood:300
pub fn pike_compile_raw_prog(
    mut parsed: &Parsed,
    mut wrap_word: bool,
    mut wrap_unicode: bool,
    mut raw_inner: InnerSkip,
    mut teddy_opt: Option<Teddy>,
    mut teddy_full: bool,
    mut max_ops: usize,
) -> Result<PikeProg, Refused> {
    Ok({
        if (*parsed).raw_bytes && !(wrap_word) {
            if let Some(prog) = (counted_program(&(*parsed), &(Vec::<usize>::new()))) {
                return Ok(prog.clone());
            };
        };
        let mut b: PikeBuild = PikeBuild {
            ops: Vec::<PikeOp>::new(),
            byte_sets: Vec::<ByteMask256>::new(),
            raw_not_sets: Vec::<Set>::new(),
            max_ops: max_ops,
            over: false,
            raw_ill: (*parsed).raw_ill,
            strict_not: pat_strict_not(&(*parsed)),
        };
        let mut fin: u32 = pike_add(&mut (b), PikeOp::Match);
        let mut after_end: u32 = if wrap_word {
            pike_add(
                &mut (b),
                PikeOp::RawNextNotWord {
                    unicode: wrap_unicode,
                    to: fin,
                },
            )
        } else {
            fin
        };
        let mut body: u32 = pike_lower_raw(
            &mut (b),
            &((*parsed).parts),
            &((*parsed).sets),
            (*parsed).root,
            after_end,
        );
        let mut start: u32 = if wrap_word {
            pike_add(
                &mut (b),
                PikeOp::RawPrevNotWord {
                    unicode: wrap_unicode,
                    to: body,
                },
            )
        } else {
            body
        };
        if b.over {
            return Err(Refused {
                from: 0,
                to: (*parsed).text_len,
                why: format!(
                    "the pattern exceeds the {} Pike instruction budget",
                    max_ops
                ),
            });
        };
        let mut has_names = pike_has_names(&((*parsed).capture_names));
        let mut lex: LeadExtract = if !((*parsed).anchored) {
            extract_lead(&(*parsed), wrap_word)
        } else {
            LeadExtract {
                lead: LeadSkip::None,
                lit: "".to_owned(),
            }
        };
        let mut skip: SkipKind = if !((*parsed).anchored) {
            extract_ast_skip(&(*parsed))
        } else {
            SkipKind::None
        };
        let mut inner: InnerSkip = if !((*parsed).anchored) && prefer_inner(lex.lead, raw_inner) {
            raw_inner
        } else {
            InnerSkip::None
        };
        let mut min_b: usize = (pf_bounds_mode(
            &((*parsed).parts),
            &((*parsed).sets),
            (*parsed).root,
            0,
            (*parsed).raw_ill,
        ))
        .min;
        PikeProg {
            ops: b.ops.clone(),
            byte_sets: b.byte_sets.clone(),
            raw_not_sets: b.raw_not_sets.clone(),
            raw_bytes: true,
            byte_mode: ((*parsed).raw_bytes || (*parsed).byte_mode),
            min_bytes: min_b,
            start: start,
            eof_cls: 0,
            all_mask: 0,
            anchored: (*parsed).anchored,
            captures: (*parsed).captures,
            names: pike_clone_names(&((*parsed).capture_names)),
            has_names: has_names,
            lead: lex.lead,
            lead_lit: lex.lit.to_owned(),
            skip: skip,
            inner: inner,
            teddy: teddy_opt.clone(),
            teddy_full: teddy_full,
            raw_ill: (*parsed).raw_ill,
            run: None,
            longest: false,
            accel_pc: 0xffff_ffffu32,
            accel_kind: 0u8,
            accel_len: 0u8,
            accel_sole_line: false,
            accel_lit: [0u8; 16],
        }
    })
}

// pkg/regex/pike/compile.blood:360
pub fn pike_has_names(mut names: &Vec<String>) -> bool {
    for i in 0..(*names).len() {
        if (((*names)[i]).len() > 0) {
            return true;
        };
    }
    false
}

// pkg/regex/pike/compile.blood:365
pub fn pike_clone_names(mut names: &Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::<String>::new();
    (out).reserve((*names).len());
    for i in 0..(*names).len() {
        (out).push(((*names)[i]).to_owned());
    }
    out.clone()
}

// pkg/regex/pike/compile.blood:373
pub fn pike_name_index(mut names: &Vec<String>, mut name: &str) -> Option<usize> {
    if ((*name).len() == 0) {
        return None;
    };
    for i in 0..(*names).len() {
        if ((*names)[i] == name) {
            return Some((i + 1));
        };
    }
    None
}

// pkg/regex/pike/compile.blood:383
pub fn pike_lower(
    mut b: &mut PikeBuild,
    mut parts: &Vec<Part>,
    mut sets: &Vec<Set>,
    mut id: usize,
    mut masks: &Vec<usize>,
    mut all: usize,
    mut to: u32,
) -> u32 {
    if (*b).over {
        return to;
    };
    match (*parts)[id].clone() {
        Part::StartSearch
        | Part::EndTextOptNl { .. }
        | Part::Atomic { .. }
        | Part::Look { .. }
        | Part::Backref { .. }
        | Part::ResetStart
        | Part::Grapheme => {
            (*b).over = true;
            to
        }
        Part::Nothing => to,
        Part::Sym { set: set } => pike_add(
            &mut (*b),
            PikeOp::Sym {
                mask: (*masks)[set],
                to: to,
            },
        ),
        Part::AtStart => pike_add(
            &mut (*b),
            PikeOp::Assert {
                kind: AssertKind::StartText,
                to: to,
            },
        ),
        Part::AtEnd => pike_add(
            &mut (*b),
            PikeOp::Assert {
                kind: AssertKind::EndText,
                to: to,
            },
        ),
        Part::LineStart { crlf: crlf } => pike_add(
            &mut (*b),
            PikeOp::Assert {
                kind: AssertKind::StartLine { crlf: crlf },
                to: to,
            },
        ),
        Part::LineEnd { crlf: crlf } => pike_add(
            &mut (*b),
            PikeOp::Assert {
                kind: AssertKind::EndLine { crlf: crlf },
                to: to,
            },
        ),
        Part::Not {
            set: set,
            unicode: unicode,
        } => {
            let mut m: usize = ((*masks)[set] ^ all);
            {
                let a_1 = PikeOp::Ahead {
                    mask: m,
                    inv: (!((*b).strict_not && unicode) || (m == all)),
                    to: to,
                };
                pike_add(&mut (*b), a_1)
            }
        }
        Part::WordBound {
            set: set,
            kind: kind,
        } => {
            let mut s: Set = (*sets)[set].clone();
            let mut uni: bool =
                (((s.ranges).len() > 0) && (((s.ranges)[((s.ranges).len() - 1)]).hi > 128));
            if let WordBoundKind::StartHalf = (kind)
                && uni
            {
                pike_add(
                    &mut (*b),
                    PikeOp::PrevNotWord {
                        mask: (*masks)[set],
                        inv: false,
                        to: to,
                    },
                )
            } else if let WordBoundKind::EndHalf = (kind)
                && uni
            {
                pike_add(
                    &mut (*b),
                    PikeOp::NextNotWord {
                        mask: (*masks)[set],
                        inv: false,
                        to: to,
                    },
                )
            } else {
                pike_add(
                    &mut (*b),
                    PikeOp::WordBound {
                        mask: (*masks)[set],
                        kind: kind,
                        unicode: uni,
                        to: to,
                    },
                )
            }
        }
        Part::Capture {
            idx: idx,
            name: _,
            body: body,
        } => {
            let mut close_slot: u16 = (((idx * 2) + 1) as u16);
            let mut open_slot: u16 = ((idx * 2) as u16);
            let mut after: u32 = pike_add(
                &mut (*b),
                PikeOp::Save {
                    slot: close_slot,
                    to: to,
                },
            );
            let mut inner: u32 =
                pike_lower(&mut (*b), &(*parts), &(*sets), body, &(*masks), all, after);
            pike_add(
                &mut (*b),
                PikeOp::Save {
                    slot: open_slot,
                    to: inner,
                },
            )
        }
        Part::Series { kids: kids } => {
            let mut p: u32 = to;
            for k in 0..(kids).len() {
                p = pike_lower(
                    &mut (*b),
                    &(*parts),
                    &(*sets),
                    (kids)[(((kids).len() - 1) - k)],
                    &(*masks),
                    all,
                    p,
                );
            }
            p
        }
        Part::Choice { kids: kids } => {
            if ((kids).len() == 0) {
                return to;
            };
            let mut p: u32 = pike_lower(
                &mut (*b),
                &(*parts),
                &(*sets),
                (kids)[((kids).len() - 1)],
                &(*masks),
                all,
                to,
            );
            for k in 0..((kids).len() - 1) {
                let mut first: u32 = pike_lower(
                    &mut (*b),
                    &(*parts),
                    &(*sets),
                    (kids)[(((kids).len() - 2) - k)],
                    &(*masks),
                    all,
                    to,
                );
                p = pike_add(
                    &mut (*b),
                    PikeOp::Fork {
                        first: first,
                        second: p,
                    },
                );
            }
            p
        }
        Part::Repeat {
            body: body,
            min: min,
            max: max,
            possessive: is_pos,
            lazy: lazy,
        } => {
            if (max == 0) {
                return to;
            };
            let mut pm: usize = 0;
            if is_pos {
                if let Part::Sym { set: set } = ((*parts)[body].clone()) {
                    pm = (*masks)[set];
                };
            };
            let mut exit: u32 = if (pm != 0) {
                pike_add(
                    &mut (*b),
                    PikeOp::Ahead {
                        mask: (pm ^ all),
                        inv: true,
                        to: to,
                    },
                )
            } else {
                to
            };
            if (max == usize::MAX) {
                let mut head: u32 = pike_add(
                    &mut (*b),
                    PikeOp::Loop {
                        first: exit,
                        second: exit,
                        exit: exit,
                    },
                );
                let mut inner: u32 =
                    pike_lower(&mut (*b), &(*parts), &(*sets), body, &(*masks), all, head);
                if !((*b).over) && ((head as usize) < ((*b).ops).len()) {
                    let mut op: PikeOp = if lazy {
                        PikeOp::Loop {
                            first: exit,
                            second: inner,
                            exit: exit,
                        }
                    } else {
                        PikeOp::Loop {
                            first: inner,
                            second: exit,
                            exit: exit,
                        }
                    };
                    ((*b).ops)[(head as usize)] = op;
                };
                let mut q = if (min == 0) { head } else { inner };
                for _k in 1..min {
                    q = pike_lower(&mut (*b), &(*parts), &(*sets), body, &(*masks), all, q);
                }
                q
            } else {
                let mut p: u32 = to;
                for _k in 0..(max - min) {
                    let mut step: u32 =
                        pike_lower(&mut (*b), &(*parts), &(*sets), body, &(*masks), all, p);
                    let mut op: PikeOp = if lazy {
                        PikeOp::Fork {
                            first: exit,
                            second: step,
                        }
                    } else {
                        PikeOp::Fork {
                            first: step,
                            second: exit,
                        }
                    };
                    p = pike_add(&mut (*b), op);
                }
                let mut q: u32 = p;
                for _k in 0..min {
                    q = pike_lower(&mut (*b), &(*parts), &(*sets), body, &(*masks), all, q);
                }
                q
            }
        }
    }
}

// pkg/regex/pike/compile.blood:486
pub fn pike_compile_prog_with_cap(
    mut parsed: &Parsed,
    mut masks: &Vec<usize>,
    mut count: usize,
    mut word_mask: usize,
    mut wrap_word: bool,
    mut wrap_uni: bool,
    mut raw_inner: InnerSkip,
    mut teddy_opt: Option<Teddy>,
    mut teddy_full: bool,
    mut max_ops: usize,
) -> Result<PikeProg, Refused> {
    Ok({
        let mut all: usize = if ((count + 1) >= 64) {
            usize::MAX
        } else {
            ((1usize << (count + 1)) - 1)
        };
        let mut b: PikeBuild = PikeBuild {
            ops: Vec::<PikeOp>::new(),
            byte_sets: Vec::<ByteMask256>::new(),
            raw_not_sets: Vec::<Set>::new(),
            max_ops: max_ops,
            over: false,
            strict_not: pat_strict_not(&(*parsed)),
            raw_ill: false,
        };
        let mut fin: u32 = pike_add(&mut (b), PikeOp::Match);
        let mut after_end: u32 = if wrap_word {
            pike_add(
                &mut (b),
                PikeOp::NextNotWord {
                    mask: word_mask,
                    inv: !(wrap_uni),
                    to: fin,
                },
            )
        } else {
            fin
        };
        let mut body: u32 = pike_lower(
            &mut (b),
            &((*parsed).parts),
            &((*parsed).sets),
            (*parsed).root,
            &(*masks),
            all,
            after_end,
        );
        let mut start: u32 = if wrap_word {
            pike_add(
                &mut (b),
                PikeOp::PrevNotWord {
                    mask: word_mask,
                    inv: !(wrap_uni),
                    to: body,
                },
            )
        } else {
            body
        };
        if b.over {
            return Err(Refused {
                from: 0,
                to: (*parsed).text_len,
                why: format!(
                    "the pattern exceeds the {} Pike instruction budget",
                    max_ops
                ),
            });
        };
        let mut has_names = pike_has_names(&((*parsed).capture_names));
        let mut lex: LeadExtract = if !((*parsed).anchored) {
            extract_lead(&(*parsed), wrap_word)
        } else {
            LeadExtract {
                lead: LeadSkip::None,
                lit: "".to_owned(),
            }
        };
        let mut skip: SkipKind = if !((*parsed).anchored) {
            extract_ast_skip(&(*parsed))
        } else {
            SkipKind::None
        };
        let mut inner: InnerSkip = if !((*parsed).anchored) && prefer_inner(lex.lead, raw_inner) {
            raw_inner
        } else {
            InnerSkip::None
        };
        let mut min_b: usize = (pf_bounds_mode(
            &((*parsed).parts),
            &((*parsed).sets),
            (*parsed).root,
            0,
            (*parsed).raw_ill,
        ))
        .min;
        PikeProg {
            ops: b.ops.clone(),
            byte_sets: b.byte_sets.clone(),
            raw_not_sets: b.raw_not_sets.clone(),
            raw_bytes: false,
            byte_mode: (*parsed).byte_mode,
            min_bytes: min_b,
            start: start,
            eof_cls: count,
            all_mask: all,
            anchored: (*parsed).anchored,
            captures: (*parsed).captures,
            names: pike_clone_names(&((*parsed).capture_names)),
            has_names: has_names,
            lead: lex.lead,
            lead_lit: lex.lit.to_owned(),
            skip: skip,
            inner: inner,
            teddy: teddy_opt.clone(),
            teddy_full: teddy_full,
            run: None,
            longest: false,
            raw_ill: false,
            accel_pc: 0xffff_ffffu32,
            accel_kind: 0u8,
            accel_len: 0u8,
            accel_sole_line: false,
            accel_lit: [0u8; 16],
        }
    })
}
