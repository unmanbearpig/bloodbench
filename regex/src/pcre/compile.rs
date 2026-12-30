// Ported from pkg/regex/pcre/compile.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pcre/compile.blood:6
pub fn pcre_build_set(mut s: &Set) -> PcreSet {
    let mut ascii = set_to_mask(&(*s));
    let mut wide: Vec<Chars> = Vec::<Chars>::new();
    for i in 0..((*s).ranges).len() {
        let mut r = ((*s).ranges)[i];
        if (r.hi > 128) {
            let mut wlo: usize = if (r.lo > 128) { r.lo } else { 128 };
            (wide).push(Chars { lo: wlo, hi: r.hi });
        };
    }
    PcreSet {
        ascii_lo: ascii.lo,
        ascii_hi: ascii.hi,
        wide: wide,
    }
}

// pkg/regex/pcre/compile.blood:21
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PendingSub {
    pub sub_idx: u16,
    pub kind: PcreLookKind,
    pub body: usize,
}

// pkg/regex/pcre/compile.blood:28
#[derive(Clone, Debug, PartialEq)]
pub struct PcreCompiler {
    pub ops: Vec<PcreOp>,
    pub lit_pool: Vec<u8>,
    pub keep_cap: Vec<bool>,
    pub subs: Vec<PcreSub>,
    pub pending: Vec<PendingSub>,
    pub loop_slots: usize,
    pub atom_slots: usize,
    pub text_len: usize,
}

// pkg/regex/pcre/compile.blood:39
pub fn pcre_emit(mut cc: &mut PcreCompiler, mut op: PcreOp) -> Result<u32, Refused> {
    Ok({
        let mut idx: usize = ((*cc).ops).len();
        if (idx >= PCRE_MAX_OPS) {
            return Err(Refused {
                from: 0,
                to: (*cc).text_len,
                why: "pattern exceeds the 32768 instruction budget".to_owned(),
            });
        };
        ((*cc).ops).push(op);
        (idx as u32)
    })
}

// pkg/regex/pcre/compile.blood:48
pub fn pcre_add_lit(mut cc: &mut PcreCompiler, mut bytes: &[u8]) -> Result<(u32, u16), Refused> {
    Ok({
        let mut off: usize = ((*cc).lit_pool).len();
        if ((bytes.len() > 65535) || ((off + bytes.len()) > 1_048_576)) {
            return Err(Refused {
                from: 0,
                to: (*cc).text_len,
                why: "pattern literal pool exceeds budget".to_owned(),
            });
        };
        for i in 0..bytes.len() {
            ((*cc).lit_pool).push((bytes)[i]);
        }
        ((off as u32), (bytes.len() as u16))
    })
}

// pkg/regex/pcre/compile.blood:58
pub fn pcre_lower(
    mut cc: &mut PcreCompiler,
    mut p: &mut Parser,
    mut u: &Unicode,
    mut ast: &PcreAst,
    mut node_id: usize,
    mut follow: FollowInfo,
    mut depth: usize,
) -> Result<(), Refused> {
    Ok({
        if (depth >= PCRE_MAX_AST_DEPTH) {
            return Err(Refused {
                from: 0,
                to: (*cc).text_len,
                why: "pattern nests too deeply".to_owned(),
            });
        };
        match &((*ast).nodes)[node_id] {
            Part::Nothing => (),
            Part::Sym { set: set } => {
                match literal_scalar(&(((*p).sets)[*set])) {
                    Some(c) => {
                        if (c < 128) {
                            let _ = (pcre_emit(&mut (*cc), PcreOp::Byte { b: (c as u8) }))?;
                        } else {
                            let _ = (pcre_emit(&mut (*cc), PcreOp::Char { ch: (c as u32) }))?;
                        };
                    }
                    None => {
                        match pcre_raw_byte(&(((*p).sets)[*set])) {
                            Some(b) => {
                                let _ = (pcre_emit(&mut (*cc), PcreOp::Byte { b: b }))?;
                            }
                            None => {
                                let _ = (pcre_emit(&mut (*cc), PcreOp::Set { id: (*set as u32) }))?;
                            }
                        };
                    }
                };
            }
            Part::AtStart => {
                let _ = (pcre_emit(
                    &mut (*cc),
                    PcreOp::Anchor {
                        kind: PcreAnchor::StartText,
                    },
                ))?;
            }
            Part::AtEnd => {
                let _ = (pcre_emit(
                    &mut (*cc),
                    PcreOp::Anchor {
                        kind: PcreAnchor::EndText,
                    },
                ))?;
            }
            Part::StartSearch => {
                let _ = (pcre_emit(
                    &mut (*cc),
                    PcreOp::Anchor {
                        kind: PcreAnchor::StartSearch,
                    },
                ))?;
            }
            Part::EndTextOptNl { crlf: crlf } => {
                let _ = (pcre_emit(
                    &mut (*cc),
                    PcreOp::Anchor {
                        kind: PcreAnchor::EndTextOptNl { crlf: *crlf },
                    },
                ))?;
            }
            Part::LineStart { crlf: crlf } => {
                let mut kind: PcreAnchor = if *crlf {
                    PcreAnchor::StartLineCrlf
                } else {
                    PcreAnchor::StartLine
                };
                let _ = (pcre_emit(&mut (*cc), PcreOp::Anchor { kind: kind }))?;
            }
            Part::LineEnd { crlf: crlf } => {
                let mut kind: PcreAnchor = if *crlf {
                    PcreAnchor::EndLineCrlf
                } else {
                    PcreAnchor::EndLine
                };
                let _ = (pcre_emit(&mut (*cc), PcreOp::Anchor { kind: kind }))?;
            }
            Part::Not { .. } => {
                return Err(Refused {
                    from: 0,
                    to: (*cc).text_len,
                    why: "unexpected single-symbol assertion in PCRE".to_owned(),
                });
            }
            Part::WordBound {
                set: set,
                kind: kind,
            } => {
                let mut negate = matches!(kind, WordBoundKind::NotBoundary);
                let _ = (pcre_emit(
                    &mut (*cc),
                    PcreOp::WordBound {
                        set_id: (*set as u32),
                        negate: negate,
                    },
                ))?;
            }
            Part::Series { kids: kids } => {
                let mut n: usize = (kids).len();
                let mut i: usize = 0;
                let mut run_b: Vec<u8> = Vec::<u8>::new();
                let mut tmp_b: Vec<u8> = Vec::<u8>::new();
                let mut cache_until: usize = 0usize;
                let mut cache_kf: FollowInfo = follow;
                while (i < n) {
                    (run_b).clear();
                    let mut rj: usize = i;
                    while (rj < n) {
                        (tmp_b).clear();
                        let mut exact_ok: bool = pcre_try_exact_bytes(
                            &(*ast),
                            &(*p),
                            &(((*cc).keep_cap).as_slice()),
                            (kids)[rj],
                            (depth + 1),
                            &mut (tmp_b),
                        );
                        if exact_ok && (((run_b).len() + (tmp_b).len()) <= 4096) {
                            for bk in 0..(tmp_b).len() {
                                (run_b).push((tmp_b)[bk]);
                            }
                            rj += 1;
                        } else {
                            break;
                        };
                    }
                    if (rj > i) {
                        if ((run_b).len() == 1) {
                            let _ = (pcre_emit(&mut (*cc), PcreOp::Byte { b: (run_b)[0] }))?;
                        } else if ((run_b).len() >= 2) {
                            let (off, len): (u32, u16) =
                                (pcre_add_lit(&mut (*cc), &((run_b).as_slice())))?;
                            let _ = (pcre_emit(&mut (*cc), PcreOp::Bytes { off: off, len: len }))?;
                        };
                        i = rj;
                        continue;
                    };
                    let mut kf: FollowInfo = if (i < cache_until) {
                        cache_kf
                    } else {
                        let mut found: FollowInfo = follow;
                        let mut j: usize = (i + 1);
                        while (j < n) {
                            let mut kj: usize = (kids)[j];
                            if pcre_is_follow_transparent(&(*ast), kj) {
                                j += 1;
                                continue;
                            };
                            if let Part::Look {
                                kind: kind,
                                body: body,
                            } = (((*ast).nodes)[kj])
                            {
                                if let PcreLookKind::PosAhead = (kind) {
                                    let mut f: FollowInfo =
                                        pcre_follow_of(&(*ast), body, 0, true, (depth + 1));
                                    if !(matches!(f, FollowInfo::Any)) {
                                        found = f;
                                        break;
                                    };
                                };
                                j += 1;
                                continue;
                            };
                            found = pcre_follow_of(&(*ast), kj, 0, true, (depth + 1));
                            break;
                        }
                        cache_until = j;
                        cache_kf = found;
                        found
                    };
                    (pcre_lower(
                        &mut (*cc),
                        &mut (*p),
                        &(*u),
                        &(*ast),
                        (kids)[i],
                        kf,
                        (depth + 1),
                    ))?;
                    i += 1;
                }
            }
            Part::Choice { kids: kids } => {
                (pcre_lower_alt(
                    &mut (*cc),
                    &mut (*p),
                    &(*u),
                    &(*ast),
                    &(kids),
                    follow,
                    (depth + 1),
                ))?;
            }
            Part::Capture {
                idx: idx,
                body: body,
                ..
            } => {
                let mut gu: usize = *idx;
                let mut keep: bool = ((gu < ((*cc).keep_cap).len()) && ((*cc).keep_cap)[gu]);
                if keep {
                    let mut g: u16 = (*idx as u16);
                    let _ = (pcre_emit(&mut (*cc), PcreOp::CapOpen { group: g }))?;
                    (pcre_lower(
                        &mut (*cc),
                        &mut (*p),
                        &(*u),
                        &(*ast),
                        *body,
                        follow,
                        (depth + 1),
                    ))?;
                    let _ = (pcre_emit(&mut (*cc), PcreOp::CapClose { group: g }))?;
                } else {
                    (pcre_lower(
                        &mut (*cc),
                        &mut (*p),
                        &(*u),
                        &(*ast),
                        *body,
                        follow,
                        (depth + 1),
                    ))?;
                };
            }
            Part::Atomic { body: body } => {
                let mut exact_b: Vec<u8> = Vec::<u8>::new();
                if pcre_try_exact_bytes(
                    &(*ast),
                    &(*p),
                    &(((*cc).keep_cap).as_slice()),
                    *body,
                    (depth + 1),
                    &mut (exact_b),
                ) {
                    if ((exact_b).len() == 1) {
                        let _ = (pcre_emit(&mut (*cc), PcreOp::Byte { b: (exact_b)[0] }))?;
                    } else if ((exact_b).len() >= 2) {
                        let (off, len): (u32, u16) =
                            (pcre_add_lit(&mut (*cc), &((exact_b).as_slice())))?;
                        let _ = (pcre_emit(&mut (*cc), PcreOp::Bytes { off: off, len: len }))?;
                    };
                } else {
                    let mut aid: usize = (*cc).atom_slots;
                    if (aid >= 65535) {
                        return Err(Refused {
                            from: 0,
                            to: (*cc).text_len,
                            why: "too many atomic groups or possessive quantifiers".to_owned(),
                        });
                    };
                    (*cc).atom_slots += 1;
                    let mut atom_slot: u16 = (aid as u16);
                    let _ = (pcre_emit(&mut (*cc), PcreOp::AtomSave { slot: atom_slot }))?;
                    (pcre_lower(
                        &mut (*cc),
                        &mut (*p),
                        &(*u),
                        &(*ast),
                        *body,
                        follow,
                        (depth + 1),
                    ))?;
                    let _ = (pcre_emit(&mut (*cc), PcreOp::AtomCut { slot: atom_slot }))?;
                };
            }
            Part::Repeat {
                body: body,
                min: min,
                max: max,
                lazy: lazy,
                possessive: possessive,
            } => {
                (pcre_lower_repeat(
                    &mut (*cc),
                    &mut (*p),
                    &(*u),
                    &(*ast),
                    *body,
                    *min,
                    *max,
                    *lazy,
                    *possessive,
                    follow,
                    (depth + 1),
                ))?;
            }
            Part::Backref {
                idx: idx,
                icase: icase,
                unicode: unicode,
            } => {
                let _ = (pcre_emit(
                    &mut (*cc),
                    PcreOp::Backref {
                        group: (*idx as u16),
                        icase: *icase,
                        unicode: *unicode,
                    },
                ))?;
            }
            Part::ResetStart => {
                let _ = (pcre_emit(&mut (*cc), PcreOp::Save { slot: 0u16 }))?;
            }
            Part::Grapheme => {
                let _ = (pcre_emit(
                    &mut (*cc),
                    PcreOp::Grapheme {
                        unicode: !(pcre_is_raw_grapheme(&(*ast), node_id)),
                    },
                ))?;
            }
            Part::Look {
                kind: kind,
                body: body,
            } => {
                let mut min_w: usize = 0;
                let mut max_w: usize = 0;
                let mut byte_units: bool = false;
                if let PcreLookKind::PosBehind | PcreLookKind::NegBehind = (kind) {
                    let mut wb: WidthBounds = pcre_width(
                        &(*ast),
                        &((*p).sets),
                        *body,
                        WidthUnit::Scalars,
                        0,
                        (depth + 1),
                    );
                    if (!(wb.bounded) || (wb.max > PCRE_MAX_LOOKBEHIND)) {
                        return Err(Refused {
                            from: 0,
                            to: (*cc).text_len,
                            why: "lookbehind must have a bounded width of at most 256 scalars"
                                .to_owned(),
                        });
                    };
                    min_w = wb.min;
                    max_w = wb.max;
                    if pcre_ast_raw_bytes(&(*ast), &((*p).sets), *body, 0, (depth + 1)) {
                        let mut bb: WidthBounds = pcre_width(
                            &(*ast),
                            &((*p).sets),
                            *body,
                            WidthUnit::Bytes,
                            0,
                            (depth + 1),
                        );
                        if !(bb.bounded) {
                            return Err(Refused {
                                from: 0,
                                to: (*cc).text_len,
                                why: "lookbehind over raw bytes must have a bounded byte width"
                                    .to_owned(),
                            });
                        };
                        byte_units = true;
                        min_w = bb.min;
                        max_w = bb.max;
                    };
                };
                let mut lit_b: Vec<u8> = Vec::<u8>::new();
                let mut is_exact: bool = pcre_try_exact_bytes(
                    &(*ast),
                    &(*p),
                    &(((*cc).keep_cap).as_slice()),
                    *body,
                    (depth + 1),
                    &mut (lit_b),
                );
                if is_exact
                    && ((lit_b).len() == 0)
                    && (matches!(kind, PcreLookKind::PosAhead | PcreLookKind::PosBehind))
                {
                    return Ok(());
                };
                if is_exact && ((lit_b).len() >= 1) && ((lit_b).len() <= 65535) {
                    let (off, len): (u32, u16) = (pcre_add_lit(&mut (*cc), &((lit_b).as_slice())))?;
                    if let PcreLookKind::PosAhead | PcreLookKind::NegAhead = (kind) {
                        let _ = (pcre_emit(
                            &mut (*cc),
                            PcreOp::LookAheadLit {
                                off: off,
                                len: len,
                                positive: matches!(kind, PcreLookKind::PosAhead),
                            },
                        ))?;
                    } else {
                        let _ = (pcre_emit(
                            &mut (*cc),
                            PcreOp::LookBehindLit {
                                off: off,
                                len: len,
                                positive: matches!(kind, PcreLookKind::PosBehind),
                            },
                        ))?;
                    };
                    return Ok(());
                };
                if let PcreLookKind::PosAhead | PcreLookKind::NegAhead = (kind) {
                    let mut ahead_set: Option<u32> = pcre_unwrap_sym(
                        &(*ast),
                        &(((*cc).keep_cap).as_slice()),
                        *body,
                        (depth + 1),
                    );
                    if let None = (ahead_set) {
                        if let Part::Repeat {
                            body: rbody,
                            min: rmin,
                            max: rmax,
                            ..
                        } = (((*ast).nodes)[*body])
                        {
                            if (rmin == 1) && (rmax >= 1) {
                                ahead_set = pcre_unwrap_sym(
                                    &(*ast),
                                    &(((*cc).keep_cap).as_slice()),
                                    rbody,
                                    (depth + 1),
                                );
                            };
                        };
                    };
                    if let Some(set_id) = (ahead_set) {
                        let _ = (pcre_emit(
                            &mut (*cc),
                            PcreOp::LookAheadSet {
                                set_id: set_id,
                                positive: matches!(kind, PcreLookKind::PosAhead),
                            },
                        ))?;
                        return Ok(());
                    };
                };
                if let PcreLookKind::PosBehind | PcreLookKind::NegBehind = (kind) {
                    if let Some(set_id) = (pcre_unwrap_sym(
                        &(*ast),
                        &(((*cc).keep_cap).as_slice()),
                        *body,
                        (depth + 1),
                    )) {
                        let _ = (pcre_emit(
                            &mut (*cc),
                            PcreOp::LookBehindSet {
                                set_id: set_id,
                                positive: matches!(kind, PcreLookKind::PosBehind),
                            },
                        ))?;
                        return Ok(());
                    };
                };
                let mut sub_idx: usize = ((*cc).subs).len();
                if (sub_idx >= 65535) {
                    return Err(Refused {
                        from: 0,
                        to: (*cc).text_len,
                        why: "too many lookarounds in pattern".to_owned(),
                    });
                };
                ((*cc).subs).push(PcreSub {
                    kind: *kind,
                    entry: 0u32,
                    min_width: min_w,
                    max_width: max_w,
                    arms_off: 0u32,
                    arms_len: 0u16,
                    byte_units: byte_units,
                });
                ((*cc).pending).push(PendingSub {
                    sub_idx: (sub_idx as u16),
                    kind: *kind,
                    body: *body,
                });
                let _ = (pcre_emit(
                    &mut (*cc),
                    PcreOp::Look {
                        sub_idx: (sub_idx as u16),
                    },
                ))?;
            }
        };
    })
}

// pkg/regex/pcre/compile.blood:298
pub fn pcre_lower_alt(
    mut cc: &mut PcreCompiler,
    mut p: &mut Parser,
    mut u: &Unicode,
    mut ast: &PcreAst,
    mut kids: &Vec<usize>,
    mut follow: FollowInfo,
    mut depth: usize,
) -> Result<(), Refused> {
    Ok({
        let mut n: usize = (*kids).len();
        if (n == 0) {
            return Ok(());
        };
        if (n == 1) {
            (pcre_lower(
                &mut (*cc),
                &mut (*p),
                &(*u),
                &(*ast),
                (*kids)[0],
                follow,
                depth,
            ))?;
            return Ok(());
        };
        let mut end_jumps: Vec<u32> = Vec::<u32>::new();
        for i in 0..(n - 1) {
            let mut split_pc: u32 = (pcre_emit(
                &mut (*cc),
                PcreOp::Split {
                    first: 0u32,
                    second: 0u32,
                },
            ))?;
            let mut arm_pc: u32 = (((*cc).ops).len() as u32);
            (pcre_lower(
                &mut (*cc),
                &mut (*p),
                &(*u),
                &(*ast),
                (*kids)[i],
                follow,
                depth,
            ))?;
            let mut jmp_pc: u32 = (pcre_emit(&mut (*cc), PcreOp::Jump { to: 0u32 }))?;
            (end_jumps).push(jmp_pc);
            let mut next_pc: u32 = (((*cc).ops).len() as u32);
            ((*cc).ops)[(split_pc as usize)] = PcreOp::Split {
                first: arm_pc,
                second: next_pc,
            };
        }
        (pcre_lower(
            &mut (*cc),
            &mut (*p),
            &(*u),
            &(*ast),
            (*kids)[(n - 1)],
            follow,
            depth,
        ))?;
        let mut exit_pc: u32 = (((*cc).ops).len() as u32);
        for i in 0..(end_jumps).len() {
            ((*cc).ops)[((end_jumps)[i] as usize)] = PcreOp::Jump { to: exit_pc };
        }
    })
}

// pkg/regex/pcre/compile.blood:330
pub fn pcre_alloc_loop(mut cc: &mut PcreCompiler) -> Result<u16, Refused> {
    Ok({
        let mut id: usize = (*cc).loop_slots;
        if (id >= 65535) {
            return Err(Refused {
                from: 0,
                to: (*cc).text_len,
                why: "too many loops in pattern".to_owned(),
            });
        };
        (*cc).loop_slots += 1;
        (id as u16)
    })
}

// pkg/regex/pcre/compile.blood:339
pub fn pcre_lower_repeat(
    mut cc: &mut PcreCompiler,
    mut p: &mut Parser,
    mut u: &Unicode,
    mut ast: &PcreAst,
    mut body: usize,
    mut min: usize,
    mut max: usize,
    mut lazy: bool,
    mut possessive: bool,
    mut follow: FollowInfo,
    mut depth: usize,
) -> Result<(), Refused> {
    Ok({
        if (min == 0) && (max == 0) {
            return Ok(());
        };
        if (min == max) && (min <= 64) {
            let mut fixed_b: Vec<u8> = Vec::<u8>::new();
            if pcre_try_exact_bytes(
                &(*ast),
                &(*p),
                &(((*cc).keep_cap).as_slice()),
                body,
                (depth + 1),
                &mut (fixed_b),
            ) {
                if ((fixed_b).len() == 0) {
                    return Ok(());
                };
                if ((min * (fixed_b).len()) <= 4096) {
                    let mut tot: Vec<u8> = Vec::<u8>::with_capacity((min * (fixed_b).len()));
                    for _r in 0..min {
                        for j in 0..(fixed_b).len() {
                            (tot).push((fixed_b)[j]);
                        }
                    }
                    if ((tot).len() == 1) {
                        let _ = (pcre_emit(&mut (*cc), PcreOp::Byte { b: (tot)[0] }))?;
                    } else {
                        let (off, len): (u32, u16) =
                            (pcre_add_lit(&mut (*cc), &((tot).as_slice())))?;
                        let _ = (pcre_emit(&mut (*cc), PcreOp::Bytes { off: off, len: len }))?;
                    };
                    return Ok(());
                };
            };
        };
        let mut eff_lazy: bool = (lazy && (min != max));
        if (min <= 65535) && ((max == usize::MAX) || (max <= 65535)) {
            if !(eff_lazy) {
                if let Some(set) =
                    (pcre_unwrap_sym(&(*ast), &(((*cc).keep_cap).as_slice()), body, (depth + 1)))
                {
                    let mut auto_poss: bool = ((possessive || (min == max))
                        || (pcre_follow_disjoint(&mut (*p), &(*u), set, follow))?);
                    let mut max_u32: u32 = if (max == usize::MAX) {
                        u32::MAX
                    } else {
                        (max as u32)
                    };
                    let _ = (pcre_emit(
                        &mut (*cc),
                        PcreOp::RepSet {
                            set_id: set,
                            min: (min as u32),
                            max: max_u32,
                            possessive: auto_poss,
                        },
                    ))?;
                    return Ok(());
                };
                let mut rep_b: Vec<u8> = Vec::<u8>::new();
                if pcre_try_exact_bytes(
                    &(*ast),
                    &(*p),
                    &(((*cc).keep_cap).as_slice()),
                    body,
                    (depth + 1),
                    &mut (rep_b),
                ) && ((rep_b).len() >= 2)
                    && ((rep_b).len() <= 65535)
                {
                    let (c0, w0): (usize, usize) = pcre_decode_utf8(&((rep_b).as_slice()), 0);
                    let mut b0: u8 = (rep_b)[0];
                    let mut raw_ok: bool = ((b0 < 128u8)
                        || (pcre_scalar_disjoint_follow(
                            &mut (*p),
                            &(*u),
                            pat_byte_to_raw_code((b0 as usize)),
                            follow,
                        ))?);
                    let mut auto_poss: bool = ((possessive || (min == max))
                        || (((w0 > 0) && raw_ok)
                            && (pcre_scalar_disjoint_follow(&mut (*p), &(*u), c0, follow))?));
                    let mut max_u32: u32 = if (max == usize::MAX) {
                        u32::MAX
                    } else {
                        (max as u32)
                    };
                    let (off, len): (u32, u16) = (pcre_add_lit(&mut (*cc), &((rep_b).as_slice())))?;
                    let _ = (pcre_emit(
                        &mut (*cc),
                        PcreOp::RepBytes {
                            off: off,
                            len: len,
                            min: (min as u32),
                            max: max_u32,
                            possessive: auto_poss,
                        },
                    ))?;
                    return Ok(());
                };
            } else if !(possessive) {
                if let Some(set) =
                    (pcre_unwrap_sym(&(*ast), &(((*cc).keep_cap).as_slice()), body, (depth + 1)))
                {
                    let mut max_u32: u32 = if (max == usize::MAX) {
                        u32::MAX
                    } else {
                        (max as u32)
                    };
                    let _ = (pcre_emit(
                        &mut (*cc),
                        PcreOp::RepSetLazy {
                            set_id: set,
                            min: (min as u32),
                            max: max_u32,
                        },
                    ))?;
                    return Ok(());
                };
            };
        };
        let mut atom_slot: u16 = 0u16;
        if possessive {
            let mut aid: usize = (*cc).atom_slots;
            if (aid >= 65535) {
                return Err(Refused {
                    from: 0,
                    to: (*cc).text_len,
                    why: "too many possessive quantifiers".to_owned(),
                });
            };
            (*cc).atom_slots += 1;
            atom_slot = (aid as u16);
            let _ = (pcre_emit(&mut (*cc), PcreOp::AtomSave { slot: atom_slot }))?;
        };
        let mut body_follow: FollowInfo = if (max == 1) { follow } else { FollowInfo::Any };
        if (min == 0) && (max == 1) {
            let mut split_pc: u32 = (pcre_emit(
                &mut (*cc),
                PcreOp::Split {
                    first: 0u32,
                    second: 0u32,
                },
            ))?;
            let mut body_pc: u32 = (((*cc).ops).len() as u32);
            (pcre_lower(
                &mut (*cc),
                &mut (*p),
                &(*u),
                &(*ast),
                body,
                body_follow,
                depth,
            ))?;
            let mut exit_pc: u32 = (((*cc).ops).len() as u32);
            ((*cc).ops)[(split_pc as usize)] = if lazy {
                PcreOp::Split {
                    first: exit_pc,
                    second: body_pc,
                }
            } else {
                PcreOp::Split {
                    first: body_pc,
                    second: exit_pc,
                }
            };
        } else if (min == 0) && (max == usize::MAX) {
            let mut lslot: u16 = (pcre_alloc_loop(&mut (*cc)))?;
            let mut loop_pc: u32 = (pcre_emit(
                &mut (*cc),
                PcreOp::Split {
                    first: 0u32,
                    second: 0u32,
                },
            ))?;
            let mut body_pc: u32 = (((*cc).ops).len() as u32);
            let _ = (pcre_emit(&mut (*cc), PcreOp::LoopEnter { slot: lslot }))?;
            (pcre_lower(
                &mut (*cc),
                &mut (*p),
                &(*u),
                &(*ast),
                body,
                FollowInfo::Any,
                depth,
            ))?;
            let mut lc_pc: u32 = (pcre_emit(
                &mut (*cc),
                PcreOp::LoopCheck {
                    slot: lslot,
                    exit: 0u32,
                },
            ))?;
            let _ = (pcre_emit(&mut (*cc), PcreOp::Jump { to: loop_pc }))?;
            let mut exit_pc: u32 = (((*cc).ops).len() as u32);
            ((*cc).ops)[(lc_pc as usize)] = PcreOp::LoopCheck {
                slot: lslot,
                exit: exit_pc,
            };
            ((*cc).ops)[(loop_pc as usize)] = if lazy {
                PcreOp::Split {
                    first: exit_pc,
                    second: body_pc,
                }
            } else {
                PcreOp::Split {
                    first: body_pc,
                    second: exit_pc,
                }
            };
        } else if (min == 1) && (max == usize::MAX) {
            let mut lslot: u16 = (pcre_alloc_loop(&mut (*cc)))?;
            let mut body_pc: u32 = (((*cc).ops).len() as u32);
            let _ = (pcre_emit(&mut (*cc), PcreOp::LoopEnter { slot: lslot }))?;
            (pcre_lower(
                &mut (*cc),
                &mut (*p),
                &(*u),
                &(*ast),
                body,
                FollowInfo::Any,
                depth,
            ))?;
            let mut split_pc: u32 = (pcre_emit(
                &mut (*cc),
                PcreOp::Split {
                    first: 0u32,
                    second: 0u32,
                },
            ))?;
            let mut again_pc: u32 = (((*cc).ops).len() as u32);
            let mut lc_pc: u32 = (pcre_emit(
                &mut (*cc),
                PcreOp::LoopCheck {
                    slot: lslot,
                    exit: 0u32,
                },
            ))?;
            let _ = (pcre_emit(&mut (*cc), PcreOp::Jump { to: body_pc }))?;
            let mut exit_pc: u32 = (((*cc).ops).len() as u32);
            ((*cc).ops)[(lc_pc as usize)] = PcreOp::LoopCheck {
                slot: lslot,
                exit: exit_pc,
            };
            ((*cc).ops)[(split_pc as usize)] = if lazy {
                PcreOp::Split {
                    first: exit_pc,
                    second: again_pc,
                }
            } else {
                PcreOp::Split {
                    first: again_pc,
                    second: exit_pc,
                }
            };
        } else {
            for _i in 0..min {
                (pcre_lower(
                    &mut (*cc),
                    &mut (*p),
                    &(*u),
                    &(*ast),
                    body,
                    body_follow,
                    depth,
                ))?;
            }
            if (max == usize::MAX) {
                let mut lslot: u16 = (pcre_alloc_loop(&mut (*cc)))?;
                let mut loop_pc: u32 = (pcre_emit(
                    &mut (*cc),
                    PcreOp::Split {
                        first: 0u32,
                        second: 0u32,
                    },
                ))?;
                let mut body_pc: u32 = (((*cc).ops).len() as u32);
                let _ = (pcre_emit(&mut (*cc), PcreOp::LoopEnter { slot: lslot }))?;
                (pcre_lower(
                    &mut (*cc),
                    &mut (*p),
                    &(*u),
                    &(*ast),
                    body,
                    FollowInfo::Any,
                    depth,
                ))?;
                let mut lc_pc: u32 = (pcre_emit(
                    &mut (*cc),
                    PcreOp::LoopCheck {
                        slot: lslot,
                        exit: 0u32,
                    },
                ))?;
                let _ = (pcre_emit(&mut (*cc), PcreOp::Jump { to: loop_pc }))?;
                let mut exit_pc: u32 = (((*cc).ops).len() as u32);
                ((*cc).ops)[(lc_pc as usize)] = PcreOp::LoopCheck {
                    slot: lslot,
                    exit: exit_pc,
                };
                ((*cc).ops)[(loop_pc as usize)] = if lazy {
                    PcreOp::Split {
                        first: exit_pc,
                        second: body_pc,
                    }
                } else {
                    PcreOp::Split {
                        first: body_pc,
                        second: exit_pc,
                    }
                };
            } else {
                let mut extra: usize = (max - min);
                let mut splits: Vec<u32> = Vec::<u32>::new();
                for _i in 0..extra {
                    let mut sp: u32 = (pcre_emit(
                        &mut (*cc),
                        PcreOp::Split {
                            first: 0u32,
                            second: 0u32,
                        },
                    ))?;
                    (splits).push(sp);
                    (pcre_lower(
                        &mut (*cc),
                        &mut (*p),
                        &(*u),
                        &(*ast),
                        body,
                        FollowInfo::Any,
                        depth,
                    ))?;
                }
                let mut exit_pc: u32 = (((*cc).ops).len() as u32);
                for i in 0..(splits).len() {
                    let mut sp: u32 = (splits)[i];
                    let mut body_pc: u32 = (sp + 1u32);
                    ((*cc).ops)[(sp as usize)] = if lazy {
                        PcreOp::Split {
                            first: exit_pc,
                            second: body_pc,
                        }
                    } else {
                        PcreOp::Split {
                            first: body_pc,
                            second: exit_pc,
                        }
                    };
                }
            };
        };
        if possessive {
            let _ = (pcre_emit(&mut (*cc), PcreOp::AtomCut { slot: atom_slot }))?;
        };
    })
}

// pkg/regex/pcre/compile.blood:502
pub fn pcre_sorted_folds() -> Vec<Fold> {
    simple_folds()
}

// pkg/regex/pcre/compile.blood:508
pub fn pcre_parser_raw_bytes(mut p: &Parser) -> bool {
    for i in 0..((*p).sets).len() {
        if pcre_set_has_raw_bytes(&(((*p).sets)[i])) {
            return true;
        };
    }
    false
}

// pkg/regex/pcre/compile.blood:516
pub fn pcre_compile_ast(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut ast: PcreAst,
    mut root: usize,
    mut need_captures: bool,
) -> Result<PcreMatcher, Refused> {
    Ok({
        let mut sets: Vec<PcreSet> = Vec::<PcreSet>::with_capacity(((*p).sets).len());
        for i in 0..((*p).sets).len() {
            (sets).push(pcre_build_set(&(((*p).sets)[i])));
        }
        let mut keep_cap: Vec<bool> = vec![need_captures; ((*p).captures + 1)];
        let mut active_captures: usize = if need_captures { (*p).captures } else { 0 };
        if !(need_captures) && ((*p).captures > 0) {
            for i in 0..(ast.nodes).len() {
                if let Part::Backref { idx: idx, .. } = ((ast.nodes)[i]) {
                    let mut g: usize = (idx as usize);
                    if (g <= (*p).captures) {
                        (keep_cap)[g] = true;
                        if (g > active_captures) {
                            active_captures = g;
                        };
                    };
                };
            }
        };
        let mut cc: PcreCompiler = PcreCompiler {
            ops: Vec::<PcreOp>::new(),
            lit_pool: Vec::<u8>::new(),
            keep_cap: keep_cap,
            subs: Vec::<PcreSub>::new(),
            pending: Vec::<PendingSub>::new(),
            loop_slots: 0,
            atom_slots: 0,
            text_len: (*p).text.len(),
        };
        (pcre_lower(
            &mut (cc),
            &mut (*p),
            &(*u),
            &(ast),
            root,
            FollowInfo::Any,
            0,
        ))?;
        let _ = (pcre_emit(&mut (cc), PcreOp::Match))?;
        let mut look_arms: Vec<PcreLookArm> = Vec::<PcreLookArm>::new();
        let mut qi: usize = 0;
        while (qi < (cc.pending).len()) {
            let mut sub: PendingSub = (cc.pending)[qi];
            qi += 1;
            let mut prev: PcreSub = (cc.subs)[(sub.sub_idx as usize)];
            let mut handled_multi: bool = false;
            if (matches!(sub.kind, PcreLookKind::PosBehind | PcreLookKind::NegBehind))
                && (prev.min_width != prev.max_width)
                && pcre_is_look_top_alt(&(ast), sub.body)
            {
                if let Part::Choice { kids: kids } = (&(ast.nodes)[sub.body]) {
                    if ((kids).len() >= 2) && (((look_arms).len() + (kids).len()) <= 65535) {
                        let mut arms_off: u32 = ((look_arms).len() as u32);
                        let mut arms_len: u16 = ((kids).len() as u16);
                        for k in 0..(kids).len() {
                            let mut kid: usize = (kids)[k];
                            let mut unit: WidthUnit = if prev.byte_units {
                                WidthUnit::Bytes
                            } else {
                                WidthUnit::Scalars
                            };
                            let mut wb: WidthBounds =
                                pcre_width(&(ast), &((*p).sets), kid, unit, 0, 0);
                            let mut arm_entry: u32 = ((cc.ops).len() as u32);
                            (pcre_lower(
                                &mut (cc),
                                &mut (*p),
                                &(*u),
                                &(ast),
                                kid,
                                FollowInfo::Any,
                                0,
                            ))?;
                            let _ = (pcre_emit(&mut (cc), PcreOp::MatchAtTarget))?;
                            (look_arms).push(PcreLookArm {
                                entry: arm_entry,
                                min_width: (wb.min as u16),
                                max_width: (wb.max as u16),
                            });
                        }
                        (cc.subs)[(sub.sub_idx as usize)] = PcreSub {
                            kind: prev.kind,
                            entry: 0u32,
                            min_width: prev.min_width,
                            max_width: prev.max_width,
                            arms_off: arms_off,
                            arms_len: arms_len,
                            byte_units: prev.byte_units,
                        };
                        handled_multi = true;
                    };
                };
            };
            if !(handled_multi) {
                let mut entry: u32 = ((cc.ops).len() as u32);
                (cc.subs)[(sub.sub_idx as usize)] = PcreSub {
                    kind: prev.kind,
                    entry: entry,
                    min_width: prev.min_width,
                    max_width: prev.max_width,
                    arms_off: 0u32,
                    arms_len: 0u16,
                    byte_units: prev.byte_units,
                };
                (pcre_lower(
                    &mut (cc),
                    &mut (*p),
                    &(*u),
                    &(ast),
                    sub.body,
                    FollowInfo::Any,
                    0,
                ))?;
                if let PcreLookKind::PosBehind | PcreLookKind::NegBehind = (sub.kind) {
                    let _ = (pcre_emit(&mut (cc), PcreOp::MatchAtTarget))?;
                } else {
                    let _ = (pcre_emit(&mut (cc), PcreOp::Match))?;
                };
            };
        }
        let mut anchored: bool = pcre_is_anchored(&(ast), root, 0);
        let mut anchored_search: bool = pcre_is_anchored_search(&(ast), root, 0);
        let mut plan: PcrePlan = pcre_extract_plan(&(ast), &((*p).sets), &(sets), root, anchored);
        if !(ast.has_reset_start) && !(ast.has_start_search) {
            plan.anchor = pcre_extract_run_anchor(&(cc.ops), &(cc.lit_pool), &(sets));
        };
        let mut is_linear: bool = ((((!(ast.has_reset_start) && (active_captures == 0))
            && (cc.loop_slots == 0))
            && (cc.atom_slots == 0))
            && ((cc.subs).len() == 0));
        let mut pc0_targeted: bool = false;
        for i in 0..(cc.ops).len() {
            match (cc.ops)[i] {
                PcreOp::Jump { to: to } => {
                    is_linear = false;
                    if (to == 0u32) {
                        pc0_targeted = true;
                    };
                }
                PcreOp::Split {
                    first: first,
                    second: second,
                } => {
                    is_linear = false;
                    if ((first == 0u32) || (second == 0u32)) {
                        pc0_targeted = true;
                    };
                }
                PcreOp::RepSet {
                    possessive: possessive,
                    ..
                }
                | PcreOp::RepBytes {
                    possessive: possessive,
                    ..
                } => {
                    if !(possessive) {
                        is_linear = false;
                    };
                }
                PcreOp::Byte { .. }
                | PcreOp::Bytes { .. }
                | PcreOp::Char { .. }
                | PcreOp::Set { .. }
                | PcreOp::Anchor { .. }
                | PcreOp::WordBound { .. }
                | PcreOp::LookAheadLit { .. }
                | PcreOp::LookBehindLit { .. }
                | PcreOp::LookAheadSet { .. }
                | PcreOp::LookBehindSet { .. }
                | PcreOp::Match => (),
                _ => {
                    is_linear = false;
                }
            };
        }
        let mut lit_covers_masks: bool = false;
        let mut lit_skip_pc: u32 = 0u32;
        let mut lit_skip_bytes: usize = 0;
        if !(anchored) && !(anchored_search) && !(ast.has_start_search) {
            if let PcreStartScan::Lit {
                lit: lit,
                behind_shift: behind_shift,
            } = (&plan.start_scan)
            {
                let mut lv: &[u8] = (lit.bytes).as_slice();
                if (*behind_shift == 0) && !(lit.any_fold) && (lv.len() > 0) {
                    if (lv.len() >= (plan.pos_masks.len as usize))
                        && ByteMask_allows(plan.start_mask, (lv)[0])
                        && pcre_pos_masks_ok(plan.pos_masks, lv, 0)
                    {
                        lit_covers_masks = true;
                    };
                    if !(pc0_targeted) && ((cc.ops).len() > 0) {
                        match (cc.ops)[0] {
                            PcreOp::Byte { b: b } => {
                                if ((lv)[0] == b) {
                                    lit_skip_pc = 1u32;
                                    lit_skip_bytes = 1;
                                };
                            }
                            PcreOp::Bytes { off: off, len: len } => {
                                let mut o: usize = (off as usize);
                                let mut l: usize = (len as usize);
                                if (l <= lv.len())
                                    && pcre_exact_holds(
                                        lv,
                                        0,
                                        &(&((cc.lit_pool).as_slice())[o..(o + l)]),
                                    )
                                {
                                    lit_skip_pc = 1u32;
                                    lit_skip_bytes = l;
                                };
                            }
                            _ => (),
                        };
                    };
                };
            };
        };
        let mut folds: Vec<Fold> = if ast.has_icase_u_backref {
            pcre_sorted_folds()
        } else {
            Vec::<Fold>::new()
        };
        let mut raw_bytes: bool = (pcre_parser_raw_bytes(&(*p)) || ((ast.raw_graphemes).len() > 0));
        PcreMatcher {
            ops: cc.ops,
            lit_pool: cc.lit_pool,
            sets: sets,
            subs: cc.subs,
            look_arms: look_arms,
            folds: folds,
            capture_names: pike_clone_names(&((*p).capture_names)),
            cap_aliases: ast.cap_aliases,
            captures: (*p).captures,
            active_captures: active_captures,
            loop_slots: cc.loop_slots,
            atom_slots: cc.atom_slots,
            lit_skip_pc: lit_skip_pc,
            lit_skip_bytes: lit_skip_bytes,
            anchored: anchored,
            anchored_search: anchored_search,
            has_start_search: ast.has_start_search,
            has_reset_start: ast.has_reset_start,
            is_linear: is_linear,
            unicode: ((*p).flags.unicode && !(raw_bytes)),
            lit_covers_masks: lit_covers_masks,
            plan: plan,
        }
    })
}
