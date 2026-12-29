// Ported from pkg/regex/engine/parse_tree.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/engine/parse_tree.blood:8
pub fn pat_part(mut p: &mut Parser, mut v: Part) -> usize {
    let mut id: usize = ((*p).parts).len();
    ((*p).parts).push(v.clone());
    id
}

// pkg/regex/engine/parse_tree.blood:15
pub fn pat_set_hash(mut s: &Set) -> usize {
    let mut h: usize = FNV_BASIS;
    let mut n: usize = ((*s).ranges).len();
    h = (h ^ n).wrapping_mul(FNV_PRIME);
    for i in 0..n {
        let mut r: Chars = ((*s).ranges)[i];
        h = (h ^ r.lo).wrapping_mul(FNV_PRIME);
        h = (h ^ r.hi).wrapping_mul(FNV_PRIME);
    }
    h
}

// pkg/regex/engine/parse_tree.blood:28
pub fn pat_set_eq(mut a: &Set, mut b: &Set) -> bool {
    let mut n: usize = ((*a).ranges).len();
    if (n != ((*b).ranges).len()) {
        return false;
    };
    for i in 0..n {
        let mut ra: Chars = ((*a).ranges)[i];
        let mut rb: Chars = ((*b).ranges)[i];
        if ((ra.lo != rb.lo) || (ra.hi != rb.hi)) {
            return false;
        };
    }
    true
}

// pkg/regex/engine/parse_tree.blood:39
pub const PAT_SET_INDEX_MIN: usize = 16usize;

// pkg/regex/engine/parse_tree.blood:41
pub fn pat_set_index_rebuild(mut p: &mut Parser, mut cap: usize) -> () {
    let mut table: Vec<usize> = Vec::<usize>::new();
    (table).reserve(cap);
    for _i in 0..cap {
        (table).push(0usize);
    }
    let mut mask: usize = (cap - 1usize);
    let mut n: usize = ((*p).sets).len();
    for i in 0..n {
        let mut h: usize = ((*p).set_hashes)[i];
        let mut slot: usize = (h & mask);
        while ((table)[slot] != 0usize) {
            slot = ((slot + 1usize) & mask);
        }
        (table)[slot] = (i + 1usize);
    }
    (*p).set_index = table.clone();
}

// pkg/regex/engine/parse_tree.blood:58
pub fn pat_set(mut p: &mut Parser, mut s: Set) -> Result<usize, Refused> {
    Ok({
        let mut h: usize = pat_set_hash(&(s));
        let mut n: usize = ((*p).sets).len();
        let mut cap: usize = ((*p).set_index).len();
        let mut slot: usize = 0usize;
        if (cap == 0usize) {
            for i in 0..n {
                if (((*p).set_hashes)[i] == h) && pat_set_eq(&(((*p).sets)[i]), &(s)) {
                    return Ok(i);
                };
            }
        } else {
            let mut mask: usize = (cap - 1usize);
            slot = (h & mask);
            {
                loop {
                    let mut entry: usize = ((*p).set_index)[slot];
                    if (entry == 0usize) {
                        break;
                    };
                    let mut idx: usize = (entry - 1usize);
                    if (((*p).set_hashes)[idx] == h) && pat_set_eq(&(((*p).sets)[idx]), &(s)) {
                        return Ok(idx);
                    };
                    slot = ((slot + 1usize) & mask);
                }
            };
        };
        let mut max_atoms: usize = pat_max_atoms((*p).budget);
        if (n >= max_atoms) {
            return Err(Refused {
                from: 0,
                to: (*p).text.len(),
                why: format!("a pattern may name at most {} distinct atoms", max_atoms),
            });
        };
        ((*p).sets).push(s.clone());
        ((*p).set_hashes).push(h);
        if (cap == 0usize) {
            if ((n + 1usize) >= PAT_SET_INDEX_MIN) {
                pat_set_index_rebuild(&mut (*p), (PAT_SET_INDEX_MIN * 4usize));
            };
        } else {
            ((*p).set_index)[slot] = (n + 1usize);
            if (((n + 1usize) * 2usize) >= cap) && ((n + 1usize) < max_atoms) {
                pat_set_index_rebuild(&mut (*p), (cap * 2usize));
            };
        };
        n
    })
}

// pkg/regex/engine/parse_tree.blood:98
pub fn pat_symbol(mut p: &mut Parser, mut s: Set, mut from: usize) -> Result<usize, Refused> {
    Ok({
        let mut id: usize = (pat_set(&mut (*p), s.clone()))?;
        (pat_checked_part(&mut (*p), Part::Sym { set: id }, from))?
    })
}

// pkg/regex/engine/parse_tree.blood:105
pub fn pat_skip_ws(mut p: &mut Parser) -> () {
    if !((*p).flags.extended) {
        return ();
    };
    while ((*p).at < ((*p).text).len()) {
        let mut b = ((*p).text).as_bytes()[(*p).at];
        if (((b >= 9) && (b <= 13)) || (b == b' ')) {
            (*p).at += 1;
        } else if (b == b'#') {
            while ((*p).at < ((*p).text).len()) && (((*p).text).as_bytes()[(*p).at] != b'\n') {
                (*p).at += 1;
            }
        } else if (b >= 128)
            && !((*p).pcre_mode)
            && std_text_is_whitespace(BChar {
                value: ((*p).text).scalar_at((*p).at),
            })
        {
            (*p).at += std_text_scalar_len(b);
        } else {
            break;
        };
    }
}

// pkg/regex/engine/parse_tree.blood:122
pub fn pat_token_gap(mut p: &mut Parser) -> () {
    if !((*p).pcre_mode) {
        pat_skip_ws(&mut (*p));
    };
}

// pkg/regex/engine/parse_tree.blood:127
pub fn pat_is_flag(mut b: u8) -> bool {
    (((((((b == 105) || (b == 117)) || (b == 115)) || (b == 109)) || (b == 120)) || (b == 85))
        || (b == 45))
}

// pkg/regex/engine/parse_tree.blood:132
pub fn pat_alloc_capture(
    mut p: &mut Parser,
    mut open: usize,
    mut name: String,
) -> Result<usize, Refused> {
    Ok({
        let mut cap_limit: usize = pat_max_captures((*p).budget);
        if ((*p).captures >= cap_limit) {
            return Err(Refused {
                from: open,
                to: (open + 1),
                why: format!("a pattern may name at most {} capture groups", cap_limit),
            });
        };
        (*p).captures = ((*p).captures + 1);
        if (name.len() > 0usize) {
            if (((*p).capture_name_set).len() > 0usize) {
                let _ = ((*p).capture_name_set).insert((name).to_owned());
            } else if (((*p).capture_names).len() >= 16usize) {
                for i in 0..((*p).capture_names).len() {
                    let mut prev_n: String = ((*p).capture_names)[i].clone();
                    if (prev_n.len() > 0usize) {
                        let _ = ((*p).capture_name_set).insert((prev_n).to_owned());
                    };
                }
                let _ = ((*p).capture_name_set).insert((name).to_owned());
            };
        };
        ((*p).capture_names).push(name.to_owned());
        (*p).captures
    })
}

// pkg/regex/engine/parse_tree.blood:155
pub fn pat_valid_name(mut name: &str) -> bool {
    let mut alpha = pat_none();
    let mut numbers = pat_none();
    if !(std_bytes_is_ascii((name).as_bytes())) {
        let Some(rs) = (lookup_script_chars("Alphabetic")) else {
            return false;
        };
        alpha = Set { ranges: rs.clone() };
        numbers = Set {
            ranges: general_ranges("N"),
        };
    };
    let mut i: usize = 0;
    while (i < (name).len()) {
        let mut b = (name).as_bytes()[i];
        if (b < 128) {
            if (b != b'_')
                && !(std_text_is_ascii_alpha(b))
                && ((i == 0)
                    || !(((std_text_is_ascii_digit(b) || (b == b'.')) || (b == b'['))
                        || (b == b']')))
            {
                return false;
            };
        } else {
            let mut c = ((name).scalar_at(i) as usize);
            if !(pat_holds(&(alpha), c)) && ((i == 0) || !(pat_holds(&(numbers), c))) {
                return false;
            };
        };
        i += std_text_scalar_len(b);
    }
    true
}

// pkg/regex/engine/parse_tree.blood:181
pub fn pat_cap_name(mut p: &mut Parser, mut open: usize) -> Result<String, Refused> {
    Ok({
        let mut start: usize = (*p).at;
        while (pat_peek(&mut (*p)) != 62) && (pat_peek(&mut (*p)) != PAT_END) {
            (*p).at = ((*p).at + 1);
        }
        if (pat_peek(&mut (*p)) != 62) {
            return Err(Refused {
                from: open,
                to: (*p).at,
                why: "a capture group name needs `>`".to_owned(),
            });
        };
        if ((*p).at == start) {
            return Err(Refused {
                from: open,
                to: ((*p).at + 1),
                why: "a capture group name may not be empty".to_owned(),
            });
        };
        if (*p).pcre_mode {
            for i in start..(*p).at {
                let mut c = ((*p).text).as_bytes()[i];
                if !(std_text_is_ascii_alpha(c))
                    && (c != b'_')
                    && ((i == start) || !(std_text_is_ascii_digit(c)))
                {
                    return Err(Refused {
                        from: start,
                        to: (*p).at,
                        why: "a capture group name must match [A-Za-z_][A-Za-z0-9_]*".to_owned(),
                    });
                };
            }
            let mut name = (&((*p).text)[start..(*p).at]).to_owned();
            (*p).at = ((*p).at + 1);
            return Ok(name.to_owned());
        };
        if !(pat_valid_name(&(&((*p).text)[start..(*p).at]))) {
            return Err(Refused {
                from: start,
                to: (*p).at,
                why: "invalid capture group name".to_owned(),
            });
        };
        let mut name: String = (&((*p).text)[start..(*p).at]).to_owned();
        if (((*p).capture_name_set).len() > 0usize) {
            if ((*p).capture_name_set).contains(&(name)) {
                return Err(Refused {
                    from: start,
                    to: (*p).at,
                    why: "duplicate capture group name".to_owned(),
                });
            };
        } else {
            for i in 0..((*p).capture_names).len() {
                if (((*p).capture_names)[i] == name) {
                    return Err(Refused {
                        from: start,
                        to: (*p).at,
                        why: "duplicate capture group name".to_owned(),
                    });
                };
            }
        };
        (*p).at = ((*p).at + 1);
        name.to_owned()
    })
}

// pkg/regex/engine/parse_tree.blood:223
pub fn pat_tree(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut ast: &mut PcreAst,
) -> Result<usize, Refused> {
    Ok({
        let mut stack = Vec::<Frame>::new();
        let mut frame = pat_frame(0, (*p).flags, FrameKind::Plain);
        {
            loop {
                pat_skip_ws(&mut (*p));
                let mut b: u8 = pat_peek(&mut (*p));
                if (b == PAT_END) {
                    if ((stack).len() > 0) {
                        return Err(Refused {
                            from: frame.open,
                            to: (*p).at,
                            why: "a group needs `)`".to_owned(),
                        });
                    };
                    return Ok((pat_frame_part(&mut (*p), &mut (frame)))?);
                } else if (b == b'|') {
                    (*p).at = ((*p).at + 1);
                    if let FrameKind::BranchReset {
                        base_caps: base_caps,
                        max_caps: max_caps,
                    } = (frame.kind)
                    {
                        let mut next_max: usize = if ((*p).captures > max_caps) {
                            (*p).captures
                        } else {
                            max_caps
                        };
                        (*p).captures = base_caps;
                        frame.kind = FrameKind::BranchReset {
                            base_caps: base_caps,
                            max_caps: next_max,
                        };
                    };
                    (frame.alts).push(Vec::<usize>::new());
                    continue;
                } else if (b == b'(') {
                    (pat_open(&mut (*p), &mut (stack), &mut (frame), &mut (*ast)))?;
                    continue;
                } else if (b == b')') {
                    frame = (pat_close(&mut (*p), &mut (stack), frame.clone(), &mut (*ast)))?;
                    continue;
                } else if (*p).pcre_mode
                    && (b == b'\\')
                    && (((*p).at + 1) < (*p).text.len())
                    && ((((*p).text).as_bytes()[((*p).at + 1)] == b'Q')
                        || (((*p).text).as_bytes()[((*p).at + 1)] == b'E'))
                {
                    (pcre_quote(&mut (*p), &(*u), &mut (frame)))?;
                    continue;
                };
                let mut atom_unicode: bool = (*p).flags.unicode;
                let mut atom = if (*p).pcre_mode && (b == b'\\') {
                    let mut in_look = pcre_in_lookaround(&(stack), frame.kind);
                    ({
                        let a_3 = (*p).at;
                        pcre_parse_backslash(&mut (*p), &(*u), &mut (*ast), a_3, in_look)
                    })?
                } else {
                    (pat_atom(&mut (*p), &(*u)))?
                };
                let mut part = (pat_quantified(&mut (*p), atom, 0, &mut (frame.repeat_depth)))?;
                if pat_single_symbol(&((*p).parts), part) {
                    frame.sym_unicode = atom_unicode;
                };
                pat_push_item(&mut (frame), part);
            }
        }
    })
}

// pkg/regex/engine/parse_tree.blood:266
pub fn pat_push_item(mut frame: &mut Frame, mut item: usize) -> () {
    let mut kids = ((*frame).alts).pop().expect("nonempty buffer");
    (kids).push(item);
    ((*frame).alts).push(kids.clone());
}

// pkg/regex/engine/parse_tree.blood:272
pub fn pat_capture_frame(
    mut p: &mut Parser,
    mut ast: &mut PcreAst,
    mut open: usize,
    mut name: String,
) -> Result<Frame, Refused> {
    Ok({
        let mut stored = (name).to_owned();
        let mut idx: usize = if (*p).pcre_mode {
            ((pcre_alloc_capture(&mut (*p), &mut (*ast), open, stored.to_owned()))? as usize)
        } else {
            (pat_alloc_capture(&mut (*p), open, stored.to_owned()))?
        };
        let mut frame = pat_frame(open, (*p).flags, FrameKind::Capture { idx: idx });
        frame.name = name.to_owned();
        frame.clone()
    })
}

// pkg/regex/engine/parse_tree.blood:285
pub fn pat_open(
    mut p: &mut Parser,
    mut stack: &mut Vec<Frame>,
    mut frame: &mut Frame,
    mut ast: &mut PcreAst,
) -> Result<(), Refused> {
    Ok({
        let mut open: usize = (*p).at;
        if !((*p).pcre_mode) && (((*stack).len() + 1) >= PAT_DEPTH) {
            return Err(Refused {
                from: open,
                to: (open + 1),
                why: "groups nest too deep".to_owned(),
            });
        };
        (*p).at = ((*p).at + 1);
        if (pat_peek(&mut (*p)) != b'?') {
            if (*p).pcre_mode {
                (pcre_check_nest((*stack).len(), open))?;
            };
            let mut capture = (pat_capture_frame(&mut (*p), &mut (*ast), open, "".to_owned()))?;
            (*stack).push((*frame).clone());
            (*frame) = capture.clone();
            return Ok(());
        };
        (*p).at = ((*p).at + 1);
        let mut kind: u8 = pat_peek(&mut (*p));
        if (*p).pcre_mode && (kind == b'#') {
            (*p).at = ((*p).at + 1);
            while ((*p).at < (*p).text.len()) {
                let mut cb: u8 = ((*p).text).as_bytes()[(*p).at];
                if (cb == b'\\') && (((*p).at + 1) < (*p).text.len()) {
                    (*p).at = ((*p).at + 2);
                } else if (cb == b')') {
                    (*p).at = ((*p).at + 1);
                    return Ok(());
                } else {
                    (*p).at = ((*p).at + 1);
                };
            }
            return Err(Refused {
                from: open,
                to: (*p).at,
                why: "an unclosed inline comment `(?#...)`".to_owned(),
            });
        };
        if (kind == b':') {
            if (*p).pcre_mode {
                (pcre_check_nest((*stack).len(), open))?;
            };
            (*p).at = ((*p).at + 1);
            (*stack).push((*frame).clone());
            (*frame) = pat_frame(open, (*p).flags, FrameKind::Plain);
            return Ok(());
        };
        if (pat_is_flag(kind) || (!((*p).pcre_mode) && (kind == b'R'))) {
            let mut next: Flags = ({
                let a_1 = (*p).flags;
                pat_flags(&mut (*p), a_1)
            })?;
            if (pat_peek(&mut (*p)) == b':') {
                if (*p).pcre_mode {
                    (pcre_check_nest((*stack).len(), open))?;
                };
                (*p).at = ((*p).at + 1);
                (*stack).push((*frame).clone());
                (*frame) = pat_frame(open, (*p).flags, FrameKind::Plain);
                (*p).flags = next;
            } else {
                (*p).at = ((*p).at + 1);
                (*p).flags = next;
            };
            return Ok(());
        };
        if (*p).pcre_mode {
            (pcre_check_nest((*stack).len(), open))?;
        };
        if (kind == b'=') {
            if !((*p).pcre_mode) {
                return Err(Refused {
                    from: open,
                    to: ((*p).at + 1),
                    why: "`(?=...)` is refused; only `(?!X)` with one symbol".to_owned(),
                });
            };
            (*p).at = ((*p).at + 1);
            (*stack).push((*frame).clone());
            (*frame) = pat_frame(
                open,
                (*p).flags,
                FrameKind::Look {
                    kind: PcreLookKind::PosAhead,
                },
            );
            return Ok(());
        };
        if (kind == b'!') {
            (*p).at = ((*p).at + 1);
            (*stack).push((*frame).clone());
            let mut assertion: FrameKind = if (*p).pcre_mode {
                FrameKind::Look {
                    kind: PcreLookKind::NegAhead,
                }
            } else {
                FrameKind::Not
            };
            (*frame) = pat_frame(open, (*p).flags, assertion);
            return Ok(());
        };
        if (*p).pcre_mode && (kind == b'>') {
            (*p).at = ((*p).at + 1);
            (*stack).push((*frame).clone());
            (*frame) = pat_frame(open, (*p).flags, FrameKind::Atomic);
            return Ok(());
        };
        if (*p).pcre_mode && (kind == b'|') {
            (*p).at = ((*p).at + 1);
            let mut bc: usize = (*p).captures;
            (*stack).push((*frame).clone());
            (*frame) = pat_frame(
                open,
                (*p).flags,
                FrameKind::BranchReset {
                    base_caps: bc,
                    max_caps: bc,
                },
            );
            return Ok(());
        };
        if (kind == b'<') {
            (*p).at = ((*p).at + 1);
            let mut after: u8 = pat_peek(&mut (*p));
            if !((*p).pcre_mode) && ((after == b'=') || (after == b'!')) {
                return Err(Refused {
                    from: open,
                    to: ((*p).at + 1),
                    why: "lookbehind is refused".to_owned(),
                });
            };
            if (after == b'=') {
                (*p).at = ((*p).at + 1);
                (*stack).push((*frame).clone());
                (*frame) = pat_frame(
                    open,
                    (*p).flags,
                    FrameKind::Look {
                        kind: PcreLookKind::PosBehind,
                    },
                );
                return Ok(());
            };
            if (after == b'!') {
                (*p).at = ((*p).at + 1);
                (*stack).push((*frame).clone());
                (*frame) = pat_frame(
                    open,
                    (*p).flags,
                    FrameKind::Look {
                        kind: PcreLookKind::NegBehind,
                    },
                );
                return Ok(());
            };
            let mut name = (pat_cap_name(&mut (*p), open))?;
            let mut capture = (pat_capture_frame(&mut (*p), &mut (*ast), open, name.to_owned()))?;
            (*stack).push((*frame).clone());
            (*frame) = capture.clone();
            return Ok(());
        };
        if (kind == b'P') {
            (*p).at = ((*p).at + 1);
            let mut pk: u8 = pat_peek(&mut (*p));
            if (*p).pcre_mode && (pk == b'=') {
                (*p).at = ((*p).at + 1);
                let mut nstart: usize = (*p).at;
                while (pat_peek(&mut (*p)) != b')') && (pat_peek(&mut (*p)) != PAT_END) {
                    (*p).at = ((*p).at + 1);
                }
                if ((pat_peek(&mut (*p)) != b')') || ((*p).at == nstart)) {
                    return Err(Refused {
                        from: open,
                        to: (*p).at,
                        why: "named backreference needs `(?P=name)`".to_owned(),
                    });
                };
                let mut name: String = (&((*p).text)[nstart..(*p).at]).to_owned();
                (*p).at = ((*p).at + 1);
                let mut nid = (pcre_push_ref(&mut (*p), &mut (*ast), 0, name.to_owned(), open))?;
                let mut part = (pat_quantified(&mut (*p), nid, 0, &mut ((*frame).repeat_depth)))?;
                pat_push_item(&mut (*frame), part);
                return Ok(());
            };
            if (pk != b'<') {
                if !((*p).pcre_mode) {
                    return Err(Refused {
                        from: open,
                        to: ((*p).at + 1),
                        why: "only `(?P<name>...)` is supported here".to_owned(),
                    });
                };
                return Err(Refused {
                    from: open,
                    to: ((*p).at + 1),
                    why: "only `(?P<name>...)` and `(?P=name)` are supported here".to_owned(),
                });
            };
            (*p).at = ((*p).at + 1);
            let mut name = (pat_cap_name(&mut (*p), open))?;
            let mut capture = (pat_capture_frame(&mut (*p), &mut (*ast), open, name.to_owned()))?;
            (*stack).push((*frame).clone());
            (*frame) = capture.clone();
            return Ok(());
        };
        return Err(Refused {
            from: open,
            to: ((*p).at + 1),
            why: "an unknown group prefix is refused".to_owned(),
        });
    })
}

// pkg/regex/engine/parse_tree.blood:429
pub fn pat_close(
    mut p: &mut Parser,
    mut stack: &mut Vec<Frame>,
    mut frame: Frame,
    mut ast: &mut PcreAst,
) -> Result<Frame, Refused> {
    Ok({
        if ((*stack).len() == 0) {
            return Err(Refused {
                from: (*p).at,
                to: ((*p).at + 1),
                why: "an unmatched `)`".to_owned(),
            });
        };
        let mut nested = frame.repeat_depth;
        let mut outer_flags: Flags = frame.outer;
        let mut kind: FrameKind = frame.kind;
        let mut had_top_alt: bool = ((frame.alts).len() > 1);
        let mut sym_unicode: bool = frame.sym_unicode;
        let mut body = (pat_frame_part(&mut (*p), &mut (frame)))?;
        (*p).at = ((*p).at + 1);
        (*p).flags = outer_flags;
        let mut wrapped: usize = match kind {
            FrameKind::Not => (pat_assert(&mut (*p), frame.open, body, sym_unicode))?,
            FrameKind::Plain => body,
            FrameKind::BranchReset {
                base_caps: _,
                max_caps: max_caps,
            } => {
                if (max_caps > (*p).captures) {
                    (*p).captures = max_caps;
                };
                body
            }
            FrameKind::Capture { idx: idx } => {
                if (*p).pcre_mode {
                    (pcre_record_body(&mut (*p), &mut (*ast), (idx - 1), body))?;
                };
                let mut name = frame.name.to_owned();
                ({
                    let a_2 = (*p).at;
                    pat_checked_part(
                        &mut (*p),
                        Part::Capture {
                            idx: idx,
                            name: name.to_owned(),
                            body: body,
                        },
                        a_2,
                    )
                })?
            }
            FrameKind::Atomic => {
                ({
                    let a_2 = (*p).at;
                    pat_checked_part(&mut (*p), Part::Atomic { body: body }, a_2)
                })?
            }
            FrameKind::Look { kind: lk } => {
                if had_top_alt && (matches!(lk, PcreLookKind::PosBehind | PcreLookKind::NegBehind))
                {
                    ((*ast).look_top_alts).push(body);
                    if (((*ast).look_top_alt_set).len() > 0usize) {
                        let _ = ((*ast).look_top_alt_set).insert(body);
                    } else if (((*ast).look_top_alts).len() > 16usize) {
                        for k in 0..((*ast).look_top_alts).len() {
                            let _ = ((*ast).look_top_alt_set).insert(((*ast).look_top_alts)[k]);
                        }
                    };
                };
                ({
                    let a_2 = (*p).at;
                    pat_checked_part(
                        &mut (*p),
                        Part::Look {
                            kind: lk,
                            body: body,
                        },
                        a_2,
                    )
                })?
            }
        };
        let mut parent = (*stack).pop().expect("nonempty buffer");
        let mut part = (pat_quantified(&mut (*p), wrapped, nested, &mut (parent.repeat_depth)))?;
        if (matches!(kind, FrameKind::Plain)) && pat_single_symbol(&((*p).parts), part) {
            parent.sym_unicode = sym_unicode;
        };
        pat_push_item(&mut (parent), part);
        parent.clone()
    })
}

// pkg/regex/engine/parse_tree.blood:481
pub fn pat_checked_part(
    mut p: &mut Parser,
    mut node: Part,
    mut at: usize,
) -> Result<usize, Refused> {
    Ok({
        if (*p).pcre_mode && (((*p).parts).len() >= PCRE_MAX_NODES) {
            return Err(Refused {
                from: at,
                to: at,
                why: "pattern exceeds the 16384 AST node budget".to_owned(),
            });
        };
        pat_part(&mut (*p), node.clone())
    })
}

// pkg/regex/engine/parse_tree.blood:489
pub fn pat_frame_part(mut p: &mut Parser, mut frame: &mut Frame) -> Result<usize, Refused> {
    Ok({
        let mut pending = Vec::<Vec<usize>>::new();
        for _i in 0..((*frame).alts).len() {
            (pending).push(((*frame).alts).pop().expect("nonempty buffer"));
        }
        let mut choices: Vec<usize> = Vec::<usize>::new();
        for _i in 0..(pending).len() {
            let mut kids = (pending).pop().expect("nonempty buffer");
            if ((kids).len() == 0) {
                (choices).push(
                    ({
                        let a_2 = (*p).at;
                        pat_checked_part(&mut (*p), Part::Nothing, a_2)
                    })?,
                );
            } else if ((kids).len() == 1) {
                (choices).push((kids)[0]);
            } else {
                (choices).push(
                    ({
                        let a_2 = (*p).at;
                        pat_checked_part(&mut (*p), Part::Series { kids: kids.clone() }, a_2)
                    })?,
                );
            };
        }
        if ((choices).len() == 1) {
            (choices)[0]
        } else {
            (*p).has_choice = true;
            ({
                let a_2 = (*p).at;
                pat_checked_part(
                    &mut (*p),
                    Part::Choice {
                        kids: choices.clone(),
                    },
                    a_2,
                )
            })?
        }
    })
}

// pkg/regex/engine/parse_tree.blood:512
pub fn pat_assert(
    mut p: &mut Parser,
    mut open: usize,
    mut inner: usize,
    mut unicode: bool,
) -> Result<usize, Refused> {
    Ok({
        let mut set: usize = 0;
        if pat_single_symbol(&((*p).parts), inner) {
            match ((*p).parts)[inner].clone() {
                Part::Sym { set: s } => set = s,
                _ => set = 0,
            };
        } else {
            return Err(Refused {
                from: open,
                to: (*p).at,
                why: "an assertion may name one class or scalar, no more".to_owned(),
            });
        };
        pat_part(
            &mut (*p),
            Part::Not {
                set: set,
                unicode: unicode,
            },
        )
    })
}

// pkg/regex/engine/parse_tree.blood:526
pub fn pat_single_symbol(mut parts: &Vec<Part>, mut i: usize) -> bool {
    match (*parts)[i].clone() {
        Part::Sym { set: _ } => true,
        _ => false,
    }
}

// pkg/regex/engine/parse_tree.blood:535
pub fn pat_flags(mut p: &mut Parser, mut cur: Flags) -> Result<Flags, Refused> {
    Ok({
        let mut f: Flags = cur;
        let mut negate: bool = false;
        let mut seen_after_dash: bool = false;
        let mut seen: usize = 0;
        {
            loop {
                let mut b: u8 = pat_peek(&mut (*p));
                if !((*p).pcre_mode) && (b != b'-') && (pat_is_flag(b) || (b == b'R')) {
                    let mut bit: usize = (1 << ((b as usize) & 63));
                    if ((seen & bit) != 0) {
                        return Err(Refused {
                            from: (*p).at,
                            to: ((*p).at + 1),
                            why: "duplicate flag".to_owned(),
                        });
                    };
                    seen |= bit;
                };
                if (b == 105) {
                    f.icase = !(negate);
                    if negate {
                        seen_after_dash = true;
                    };
                    (*p).at = ((*p).at + 1);
                } else if (b == 117) {
                    f.unicode = !(negate);
                    if negate {
                        seen_after_dash = true;
                    };
                    (*p).at = ((*p).at + 1);
                } else if (b == 115) {
                    f.dotall = !(negate);
                    if negate {
                        seen_after_dash = true;
                    };
                    (*p).at = ((*p).at + 1);
                } else if (b == 109) {
                    f.multiline = !(negate);
                    if negate {
                        seen_after_dash = true;
                    };
                    (*p).at = ((*p).at + 1);
                } else if (b == b'R') && !((*p).pcre_mode) {
                    f.crlf = !(negate);
                    if negate {
                        seen_after_dash = true;
                    };
                    (*p).at += 1;
                } else if (b == 120) {
                    f.extended = !(negate);
                    if negate {
                        seen_after_dash = true;
                    };
                    (*p).at = ((*p).at + 1);
                } else if (b == 85) {
                    f.swap_greed = !(negate);
                    if negate {
                        seen_after_dash = true;
                    };
                    (*p).at = ((*p).at + 1);
                } else if (b == 45) {
                    if negate {
                        return Err(Refused {
                            from: (*p).at,
                            to: ((*p).at + 1),
                            why: "flag negation `-` may appear only once".to_owned(),
                        });
                    };
                    negate = true;
                    (*p).at = ((*p).at + 1);
                } else if ((b == 58) || (b == 41)) {
                    if negate && !(seen_after_dash) {
                        return Err(Refused {
                            from: ((*p).at - 1),
                            to: (*p).at,
                            why: "dangling flag negation `-`".to_owned(),
                        });
                    };
                    break f;
                } else {
                    return Err(Refused {
                        from: (*p).at,
                        to: ((*p).at + 1),
                        why: "only `i`, `m`, `R`, `s`, `u`, `x` and `U` are flags here".to_owned(),
                    });
                };
                continue;
            }
        }
    })
}

// pkg/regex/engine/parse_tree.blood:597
pub fn pat_has_capture(mut parts: &Vec<Part>, mut id: usize) -> bool {
    match (*parts)[id].clone() {
        Part::Capture { .. } => true,
        Part::Series { kids: kids } | Part::Choice { kids: kids } => {
            for k in 0..(kids).len() {
                if pat_has_capture(&(*parts), (kids)[k]) {
                    return true;
                };
            }
            false
        }
        Part::Repeat { body: body, .. } => pat_has_capture(&(*parts), body),
        _ => false,
    }
}

// pkg/regex/engine/parse_tree.blood:613
pub const PAT_REPEAT_DEPTH: usize = 250;

// pkg/regex/engine/parse_tree.blood:615
pub fn pat_quantified(
    mut p: &mut Parser,
    mut atom: usize,
    mut nested: usize,
    mut deepest: &mut usize,
) -> Result<usize, Refused> {
    Ok({
        let mut depth = nested;
        let mut cur: usize = atom;
        {
            loop {
                if (*p).pcre_mode {
                    pcre_skip_ws_and_empty_quotes(&mut (*p));
                } else {
                    pat_skip_ws(&mut (*p));
                };
                let mut b: u8 = pat_peek(&mut (*p));
                let mut min: usize = 1;
                let mut max: usize = 1;
                let mut bounded: bool = (b == 123);
                if (b == 63) {
                    min = 0;
                    (*p).at = ((*p).at + 1);
                } else if (b == 42) {
                    min = 0;
                    max = usize::MAX;
                    (*p).at = ((*p).at + 1);
                } else if (b == 43) {
                    max = usize::MAX;
                    (*p).at = ((*p).at + 1);
                } else if bounded
                    && (!((*p).pcre_mode) || pcre_is_brace_quant_syntax(&((*p).text), (*p).at))
                {
                    min = 0;
                    max = 0;
                    if (*p).pcre_mode {
                        (pcre_parse_bounds(&mut (*p), &mut (min), &mut (max)))?;
                    } else {
                        (pat_bounds(&mut (*p), &mut (min), &mut (max)))?;
                    };
                } else {
                    break;
                };
                pat_skip_ws(&mut (*p));
                if !((*p).pcre_mode) && (depth >= PAT_REPEAT_DEPTH) {
                    return Err(Refused {
                        from: ((*p).at - 1),
                        to: (*p).at,
                        why: "repetitions nest too deep".to_owned(),
                    });
                };
                depth += 1;
                let mut q: u8 = pat_peek(&mut (*p));
                let mut possessive = ((q == b'+')
                    && ((*p).pcre_mode || !(matches!((*p).budget, BudgetMode::Runtime))));
                let mut has_qmark: bool = (q == 63);
                if (possessive || has_qmark) {
                    (*p).at = ((*p).at + 1);
                };
                if possessive && !((*p).pcre_mode) && !(pat_single_symbol(&((*p).parts), cur)) {
                    return Err(Refused {
                        from: ((*p).at - 1),
                        to: (*p).at,
                        why: "a possessive repeat needs one class or scalar, not a group"
                            .to_owned(),
                    });
                };
                let mut lazy: bool = if possessive {
                    false
                } else if has_qmark {
                    !((*p).flags.swap_greed)
                } else {
                    (*p).flags.swap_greed
                };
                if (*p).pcre_mode {
                    pcre_skip_ws_and_empty_quotes(&mut (*p));
                    let mut after = pat_peek(&mut (*p));
                    if ((((after == b'*') || (after == b'+')) || (after == b'?'))
                        || ((after == b'{') && pcre_is_brace_quant_syntax(&((*p).text), (*p).at)))
                    {
                        return Err(Refused {
                            from: (*p).at,
                            to: ((*p).at + 1),
                            why: "quantifier does not follow a repeatable item".to_owned(),
                        });
                    };
                    return Ok(({
                        let a_2 = (*p).at;
                        pat_checked_part(
                            &mut (*p),
                            Part::Repeat {
                                body: cur,
                                min: min,
                                max: max,
                                lazy: lazy,
                                possessive: possessive,
                            },
                            a_2,
                        )
                    })?);
                };
                if lazy {
                    (*p).has_lazy = true;
                };
                if (matches!((*p).budget, BudgetMode::Runtime))
                    && (matches!(((*p).parts)[cur], Part::Nothing))
                {
                    ();
                } else if (matches!((*p).budget, BudgetMode::Runtime))
                    && !(possessive)
                    && (min == max)
                    && (min != usize::MAX)
                {
                    let mut collapsed: bool = false;
                    if let Part::Repeat {
                        body: ib,
                        min: imin,
                        max: imax,
                        possessive: false,
                        lazy: ilazy,
                    } = (((*p).parts)[cur].clone())
                    {
                        if (imin == imax)
                            && (imin != usize::MAX)
                            && !(pat_has_capture(&((*p).parts), ib))
                        {
                            let mut prod: usize = pat_saturating_mul(imin, min);
                            cur = pat_part(
                                &mut (*p),
                                Part::Repeat {
                                    body: ib,
                                    min: prod,
                                    max: prod,
                                    possessive: false,
                                    lazy: (lazy || ilazy),
                                },
                            );
                            collapsed = true;
                        };
                    };
                    if !(collapsed) {
                        cur = pat_part(
                            &mut (*p),
                            Part::Repeat {
                                body: cur,
                                min: min,
                                max: max,
                                possessive: possessive,
                                lazy: lazy,
                            },
                        );
                    };
                } else {
                    cur = pat_part(
                        &mut (*p),
                        Part::Repeat {
                            body: cur,
                            min: min,
                            max: max,
                            possessive: possessive,
                            lazy: lazy,
                        },
                    );
                };
                if !(matches!((*p).budget, BudgetMode::Runtime)) {
                    break;
                };
            }
        };
        if (depth > (*deepest)) {
            (*deepest) = depth;
        };
        cur
    })
}

// pkg/regex/engine/parse_tree.blood:692
pub fn pat_bound_space(mut p: &mut Parser) -> () {
    pat_skip_ws(&mut (*p));
    while ((*p).at < ((*p).text).len())
        && std_text_is_whitespace(BChar {
            value: ((*p).text).scalar_at((*p).at),
        })
    {
        (*p).at += std_text_scalar_len(((*p).text).as_bytes()[(*p).at]);
    }
}

// pkg/regex/engine/parse_tree.blood:700
pub fn pat_bounds(
    mut p: &mut Parser,
    mut min: &mut usize,
    mut max: &mut usize,
) -> Result<(), Refused> {
    Ok({
        let mut from: usize = (*p).at;
        (*p).at = ((*p).at + 1);
        pat_bound_space(&mut (*p));
        let mut low: usize = (*p).at;
        let mut m: usize = (pat_decimal(&mut (*p)))?;
        let mut has_min: bool = ((*p).at > low);
        pat_bound_space(&mut (*p));
        if (pat_peek(&mut (*p)) == 125) {
            if !(has_min) {
                return Err(Refused {
                    from: from,
                    to: ((*p).at + 1),
                    why: "a repetition bound needs a number".to_owned(),
                });
            };
            (*min) = m;
            (*max) = m;
            (*p).at = ((*p).at + 1);
        } else if (pat_peek(&mut (*p)) == 44) {
            if !(has_min) {
                return Err(Refused {
                    from: from,
                    to: ((*p).at + 1),
                    why: "a repetition bound needs a number".to_owned(),
                });
            };
            (*p).at = ((*p).at + 1);
            pat_skip_ws(&mut (*p));
            (*min) = m;
            (*max) = usize::MAX;
            if (pat_peek(&mut (*p)) != b'}') {
                pat_bound_space(&mut (*p));
                let mut start = (*p).at;
                (*max) = (pat_decimal(&mut (*p)))?;
                if (start == (*p).at) {
                    return Err(Refused {
                        from: from,
                        to: (*p).at,
                        why: "a repetition bound needs a number".to_owned(),
                    });
                };
                pat_bound_space(&mut (*p));
            };
            if (pat_peek(&mut (*p)) != 125) {
                return Err(Refused {
                    from: from,
                    to: (*p).at,
                    why: "a repetition bound needs `}`".to_owned(),
                });
            };
            (*p).at = ((*p).at + 1);
            if ((*max) < (*min)) {
                return Err(Refused {
                    from: from,
                    to: (*p).at,
                    why: "a repetition bound ends before it starts".to_owned(),
                });
            };
            if !(matches!((*p).budget, BudgetMode::Runtime))
                && ((*max) != usize::MAX)
                && (((*max) - (*min)) > PAT_UNROLL)
            {
                return Err(Refused {
                    from: from,
                    to: (*p).at,
                    why: format!(
                        "a repetition is unrolled and may span at most {}",
                        PAT_UNROLL
                    ),
                });
            };
        } else {
            return Err(Refused {
                from: from,
                to: (*p).at,
                why: "a repetition bound needs `}`".to_owned(),
            });
        };
        if !(matches!((*p).budget, BudgetMode::Runtime)) && ((*min) > PAT_UNROLL) {
            return Err(Refused {
                from: from,
                to: (*p).at,
                why: format!(
                    "a repetition is unrolled and may span at most {}",
                    PAT_UNROLL
                ),
            });
        };
    })
}

// pkg/regex/engine/parse_tree.blood:751
pub fn pat_decimal(mut p: &mut Parser) -> Result<usize, Refused> {
    Ok({
        let mut from: usize = (*p).at;
        let mut v: usize = 0;
        while (pat_peek(&mut (*p)) >= 48) && (pat_peek(&mut (*p)) <= 57) {
            if (v > 429_496_729) {
                return Err(Refused {
                    from: from,
                    to: ((*p).at + 1),
                    why: "number too big in {} quantifier".to_owned(),
                });
            };
            v = (((v * 10) + (pat_peek(&mut (*p)) as usize)) - 48);
            if (v > 4_294_967_295) {
                return Err(Refused {
                    from: from,
                    to: ((*p).at + 1),
                    why: "number too big in {} quantifier".to_owned(),
                });
            };
            (*p).at += 1;
            pat_token_gap(&mut (*p));
        }
        v
    })
}

// pkg/regex/engine/parse_tree.blood:769
pub fn pat_atom(mut p: &mut Parser, mut u: &Unicode) -> Result<usize, Refused> {
    Ok({
        let mut b: u8 = pat_peek(&mut (*p));
        let mut from: usize = (*p).at;
        if (b == 91) {
            let mut s: Set = (pat_class(&mut (*p), &(*u)))?;
            (pat_symbol(&mut (*p), s.clone(), from))?
        } else if (b == 46) {
            (*p).at = ((*p).at + 1);
            let mut s: Set = if (*p).flags.dotall {
                if pat_runtime_bytes(&(*p)) {
                    pat_byte_all()
                } else {
                    pat_single(0, PAT_SCALARS)
                }
            } else {
                let mut breaks = if (*p).flags.crlf {
                    pat_union(&(pat_one(('\n' as usize))), &(pat_one(('\r' as usize))))
                } else {
                    pat_one(('\n' as usize))
                };
                if pat_runtime_bytes(&(*p)) {
                    pat_byte_complement(&(breaks))
                } else {
                    pat_complement(&(breaks))
                }
            };
            (pat_symbol(&mut (*p), s.clone(), from))?
        } else if ((b == b'$') || (b == b'^')) {
            (*p).at = ((*p).at + 1);
            let mut anchor: Part = if (*p).flags.multiline {
                (*p).has_multiline = true;
                if (b == b'^') {
                    Part::LineStart {
                        crlf: (*p).flags.crlf,
                    }
                } else {
                    Part::LineEnd {
                        crlf: (*p).flags.crlf,
                    }
                }
            } else if (b == b'^') {
                Part::AtStart
            } else if (*p).pcre_mode {
                Part::EndTextOptNl {
                    crlf: (*p).flags.crlf,
                }
            } else {
                Part::AtEnd
            };
            (pat_checked_part(&mut (*p), anchor.clone(), from))?
        } else if (b == b'\\') {
            if (((*p).at + 1) < (*p).text.len()) {
                let mut nb: u8 = ((*p).text).as_bytes()[((*p).at + 1)];
                if (nb == 65) {
                    (*p).at = ((*p).at + 2);
                    return Ok((pat_checked_part(&mut (*p), Part::AtStart, from))?);
                } else if (nb == 122) {
                    (*p).at = ((*p).at + 2);
                    return Ok((pat_checked_part(&mut (*p), Part::AtEnd, from))?);
                } else if (((nb == 98) || (nb == 66))
                    || (!((*p).pcre_mode) && ((nb == 60) || (nb == 62))))
                {
                    (*p).at = ((*p).at + 2);
                    let mut ws: Set = (pat_word(&mut (*p), &(*u)))?;
                    if ((ws.ranges).len() == 0) {
                        return Err(Refused {
                            from: from,
                            to: (*p).at,
                            why: "the pinned Unicode rows name no scalar for this class".to_owned(),
                        });
                    };
                    let mut id: usize = (pat_set(&mut (*p), ws.clone()))?;
                    let mut kind: WordBoundKind = if (nb == 98) {
                        WordBoundKind::Boundary
                    } else if (nb == 66) {
                        WordBoundKind::NotBoundary
                    } else if (nb == 60) {
                        WordBoundKind::Start
                    } else {
                        WordBoundKind::End
                    };
                    if (nb == 98) && (pat_peek(&mut (*p)) == 123) {
                        let mut open: usize = (*p).at;
                        let mut end: usize = (open + 1);
                        while (end < (*p).text.len())
                            && ((end - open) <= 11)
                            && (((*p).text).as_bytes()[end] != 125)
                        {
                            end = (end + 1);
                        }
                        if (end < (*p).text.len()) && (((*p).text).as_bytes()[end] == 125) {
                            let mut name: String = ((*p).text)[(open + 1)..end].to_owned();
                            if (name == "start") {
                                kind = WordBoundKind::Start;
                                (*p).at = (end + 1);
                            } else if (name == "end") {
                                kind = WordBoundKind::End;
                                (*p).at = (end + 1);
                            } else if (name == "start-half") {
                                kind = WordBoundKind::StartHalf;
                                (*p).at = (end + 1);
                            } else if (name == "end-half") {
                                kind = WordBoundKind::EndHalf;
                                (*p).at = (end + 1);
                            };
                        };
                    };
                    return Ok((pat_checked_part(
                        &mut (*p),
                        Part::WordBound {
                            set: id,
                            kind: kind,
                        },
                        from,
                    ))?);
                };
            };
            let mut item: ClassItem = (pat_escape(&mut (*p), &(*u), true))?;
            (pat_symbol(&mut (*p), item.set.clone(), from))?
        } else if (((b == 42) || (b == 43)) || (b == 63)) {
            return Err(Refused {
                from: from,
                to: (from + 1),
                why: "a repetition has nothing before it to repeat".to_owned(),
            });
        } else if (b == b'{')
            && (!((*p).pcre_mode) || pcre_is_brace_quant_syntax(&((*p).text), from))
        {
            return Err(Refused {
                from: from,
                to: (from + 1),
                why: "a repetition bound has nothing before it to repeat".to_owned(),
            });
        } else if (b == PAT_END) {
            return Err(Refused {
                from: from,
                to: from,
                why: "the pattern ends where an atom belongs".to_owned(),
            });
        } else {
            let mut c: usize = (((*p).text).scalar_at((*p).at) as usize);
            (*p).at = ((*p).at + std_text_scalar_len(((*p).text).as_bytes()[(*p).at]));
            if !((*p).pcre_mode) {
                pat_note_scalar(&mut (*p), c);
                pat_note_nl(&mut (*p), from, c);
                pat_note_cr(&mut (*p), from, c);
                pat_note_nul(&mut (*p), from, c);
            };
            let mut s: Set = (pat_folded(&mut (*p), &(pat_one(c)), &(*u)))?;
            (pat_symbol(&mut (*p), s.clone(), from))?
        }
    })
}

// pkg/regex/engine/parse_tree.blood:868
pub fn pat_posix(mut name: &str) -> Set {
    if (name == "digit") {
        return pat_ascii_digit();
    };
    if (name == "space") {
        return pat_ascii_space();
    };
    if (name == "word") {
        return pat_ascii_word();
    };
    if (name == "ascii") {
        return pat_single(0, 128);
    };
    if (name == "lower") {
        return pat_single(97, 123);
    };
    if (name == "upper") {
        return pat_single(65, 91);
    };
    if (name == "graph") {
        return pat_single(33, 127);
    };
    if (name == "print") {
        return pat_single(32, 127);
    };
    let mut out: Vec<Chars> = Vec::<Chars>::new();
    if (name == "alnum") {
        (out).push(Chars { lo: 48, hi: 58 });
        (out).push(Chars { lo: 65, hi: 91 });
        (out).push(Chars { lo: 97, hi: 123 });
    } else if (name == "alpha") {
        (out).push(Chars { lo: 65, hi: 91 });
        (out).push(Chars { lo: 97, hi: 123 });
    } else if (name == "blank") {
        (out).push(Chars { lo: 9, hi: 10 });
        (out).push(Chars { lo: 32, hi: 33 });
    } else if (name == "cntrl") {
        (out).push(Chars { lo: 0, hi: 32 });
        (out).push(Chars { lo: 127, hi: 128 });
    } else if (name == "punct") {
        (out).push(Chars { lo: 33, hi: 48 });
        (out).push(Chars { lo: 58, hi: 65 });
        (out).push(Chars { lo: 91, hi: 97 });
        (out).push(Chars { lo: 123, hi: 127 });
    } else if (name == "xdigit") {
        (out).push(Chars { lo: 48, hi: 58 });
        (out).push(Chars { lo: 65, hi: 71 });
        (out).push(Chars { lo: 97, hi: 103 });
    };
    Set {
        ranges: out.clone(),
    }
}

// pkg/regex/engine/parse_tree.blood:896
pub fn pat_posix_ucp(mut p: &mut Parser, mut name: &str, mut u: &Unicode) -> Result<Set, Refused> {
    Ok({
        if (name == "alpha") {
            (*p).ascii_fast = false;
            return Ok((pat_general(&mut (*p), "L", &(*u)))?);
        };
        if (name == "alnum") {
            (*p).ascii_fast = false;
            return Ok(pat_union(
                &((pat_general(&mut (*p), "L", &(*u)))?),
                &((pat_general(&mut (*p), "N", &(*u)))?),
            ));
        };
        if (name == "ascii") {
            return Ok(pat_single(0, 128));
        };
        if (name == "blank") {
            (*p).ascii_fast = false;
            return Ok(pat_pcre_hspace(true));
        };
        if (name == "cntrl") {
            (*p).ascii_fast = false;
            return Ok((pat_general(&mut (*p), "Cc", &(*u)))?);
        };
        if (name == "digit") {
            (*p).ascii_fast = false;
            return Ok((pat_digit(&mut (*p), &(*u)))?);
        };
        if (name == "graph") {
            (*p).ascii_fast = false;
            return Ok(Set {
                ranges: pcre_graph_ranges(),
            });
        };
        if (name == "lower") {
            (*p).ascii_fast = false;
            return Ok((pat_general(&mut (*p), "Ll", &(*u)))?);
        };
        if (name == "print") {
            (*p).ascii_fast = false;
            return Ok(Set {
                ranges: pcre_print_ranges(),
            });
        };
        if (name == "punct") {
            (*p).ascii_fast = false;
            return Ok(pat_union(
                &((pat_general(&mut (*p), "P", &(*u)))?),
                &(pat_posix("punct")),
            ));
        };
        if (name == "space") {
            (*p).ascii_fast = false;
            return Ok((pat_space(&mut (*p), &(*u)))?);
        };
        if (name == "upper") {
            (*p).ascii_fast = false;
            return Ok((pat_general(&mut (*p), "Lu", &(*u)))?);
        };
        if (name == "word") {
            (*p).ascii_fast = false;
            return Ok((pat_word(&mut (*p), &(*u)))?);
        };
        if (name == "xdigit") {
            (*p).ascii_fast = false;
            return Ok(Set {
                ranges: hex_digit_ranges(),
            });
        };
        pat_none()
    })
}

// pkg/regex/engine/parse_tree.blood:922
#[derive(Clone, Debug, PartialEq)]
pub struct ClassItem {
    pub set: Set,
    pub is_scalar: bool,
}

// pkg/regex/engine/parse_tree.blood:924
pub fn pat_try_posix(mut p: &mut Parser, mut u: &Unicode) -> Result<Option<Set>, Refused> {
    Ok({
        let mut start: usize = (*p).at;
        if ((((start + 1) >= (*p).text.len()) || (((*p).text).as_bytes()[start] != 91))
            || (((*p).text).as_bytes()[(start + 1)] != 58))
        {
            return Ok(None);
        };
        let mut j: usize = (start + 2);
        let mut neg: bool = ((j < (*p).text.len()) && (((*p).text).as_bytes()[j] == 94));
        if neg {
            j = (j + 1);
        };
        let mut name_start: usize = j;
        while (j < (*p).text.len()) {
            let mut b: u8 = ((*p).text).as_bytes()[j];
            if ((((b == 58) || (b == 93)) || (b == 91)) || (b == 10)) {
                break;
            };
            j = (j + 1);
        }
        if ((((j + 1) >= (*p).text.len()) || (((*p).text).as_bytes()[j] != 58))
            || (((*p).text).as_bytes()[(j + 1)] != 93))
        {
            return Ok(None);
        };
        let mut name: String = ((*p).text)[name_start..j].to_owned();
        let mut base: Set = if (*p).flags.unicode && ((*p).pcre_mode || (*p).posix_ucp) {
            (pat_posix_ucp(&mut (*p), &(name), &(*u)))?
        } else {
            pat_posix(&(name))
        };
        if ((base.ranges).len() == 0) {
            return Err(Refused {
                from: start,
                to: (j + 2),
                why: "unknown POSIX character class".to_owned(),
            });
        };
        (*p).at = (j + 2);
        if !((*p).flags.icase) && (name == "upper") {
            (*p).has_upper = true;
        };
        let mut folded: Set = (pat_folded(&mut (*p), &(base), &(*u)))?;
        let mut res: Set = if neg {
            if (*p).flags.unicode {
                pat_complement(&(folded))
            } else if pat_runtime_bytes(&(*p)) {
                pat_byte_complement(&(folded))
            } else {
                pat_complement_to(&(folded), 128)
            }
        } else {
            folded.clone()
        };
        Some(res.clone())
    })
}
