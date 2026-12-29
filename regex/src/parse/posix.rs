// Ported from pkg/regex/parse/posix.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/parse/posix.blood:10
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum BrePos {
    Start,
    AfterCaret,
    Body,
}

// pkg/regex/parse/posix.blood:21
pub fn pat_posix_tree(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut bre: bool,
) -> Result<usize, Refused> {
    Ok({
        let mut stack: Vec<Frame> = Vec::<Frame>::new();
        let mut frame: Frame = pat_frame(0, (*p).flags, FrameKind::Plain);
        let mut pos: BrePos = BrePos::Start;
        {
            loop {
                let mut b: u8 = pat_peek(&mut (*p));
                if (b == PAT_END) {
                    if ((stack).len() > 0) {
                        let mut close_label: String = if bre {
                            "\\)".to_owned()
                        } else {
                            ")".to_owned()
                        };
                        return Err(Refused {
                            from: frame.open,
                            to: (*p).at,
                            why: format!("a group needs `{}`", close_label),
                        });
                    };
                    return Ok((pat_frame_part(&mut (*p), &mut (frame)))?);
                };
                if bre {
                    if (b == b'\\')
                        && (((*p).at + 1) < (*p).text.len())
                        && (((*p).text).as_bytes()[((*p).at + 1)] == b')')
                    {
                        if ((stack).len() == 0) {
                            return Err(Refused {
                                from: (*p).at,
                                to: ((*p).at + 2),
                                why: "an unmatched `\\)`".to_owned(),
                            });
                        };
                        frame = (pat_posix_close(&mut (*p), &mut (stack), frame.clone(), true))?;
                        pos = BrePos::Body;
                    } else {
                        pos = (pat_bre_step(&mut (*p), &(*u), &mut (stack), &mut (frame), pos, b))?;
                    };
                } else if (b == b')') && ((stack).len() > 0) {
                    frame = (pat_posix_close(&mut (*p), &mut (stack), frame.clone(), false))?;
                } else {
                    (pat_ere_step(&mut (*p), &(*u), &mut (stack), &mut (frame), b))?;
                };
            }
        }
    })
}

// pkg/regex/parse/posix.blood:52
pub fn pat_posix_open(
    mut p: &mut Parser,
    mut stack: &mut Vec<Frame>,
    mut frame: &mut Frame,
    mut delim_len: usize,
) -> Result<(), Refused> {
    Ok({
        let mut open: usize = (*p).at;
        if (((*stack).len() + 1) >= PAT_DEPTH) {
            return Err(Refused {
                from: open,
                to: (open + delim_len),
                why: "groups nest too deep".to_owned(),
            });
        };
        (*p).at = ((*p).at + delim_len);
        let mut idx: usize = match (|| -> Result<_, Refused> {
            Ok({ (pat_alloc_capture(&mut (*p), open, "".to_owned()))? })
        })() {
            Ok(value) => value,
            Err(Refused {
                from: from,
                to: to,
                why: why,
            }) => {
                let mut wide_to: usize = if (delim_len == 2)
                    && (from == open)
                    && (to == (open + 1))
                    && ((open + 2) <= (*p).text.len())
                {
                    (open + 2)
                } else {
                    to
                };
                return Err(Refused {
                    from: from,
                    to: wide_to,
                    why: why.to_owned(),
                });
            }
        };
        (*stack).push((*frame).clone());
        (*frame) = pat_frame(open, (*p).flags, FrameKind::Capture { idx: idx });
    })
}

// pkg/regex/parse/posix.blood:72
pub fn pat_posix_close(
    mut p: &mut Parser,
    mut stack: &mut Vec<Frame>,
    mut frame: Frame,
    mut bre: bool,
) -> Result<Frame, Refused> {
    Ok({
        let mut delim_len: usize = if bre { 2 } else { 1 };
        let mut nested: usize = frame.repeat_depth;
        let FrameKind::Capture { idx: idx } = (frame.kind) else {
            return Err(Refused {
                from: (*p).at,
                to: ((*p).at + delim_len),
                why: "an unmatched `)`".to_owned(),
            });
        };
        let mut body: usize = (pat_frame_part(&mut (*p), &mut (frame)))?;
        (*p).at = ((*p).at + delim_len);
        let mut wrapped: usize = pat_part(
            &mut (*p),
            Part::Capture {
                idx: idx,
                name: "".to_owned(),
                body: body,
            },
        );
        let mut parent: Frame = (*stack).pop().expect("nonempty buffer");
        let mut part: usize =
            (pat_posix_quantified(&mut (*p), bre, wrapped, nested, &mut (parent.repeat_depth)))?;
        pat_push_item(&mut (parent), part);
        parent.clone()
    })
}

// pkg/regex/parse/posix.blood:88
pub fn pat_bre_at_end(mut p: &Parser) -> bool {
    let mut next: usize = ((*p).at + 1);
    ((next >= (*p).text.len())
        || ((((next + 1) < (*p).text.len()) && (((*p).text).as_bytes()[next] == b'\\'))
            && (((*p).text).as_bytes()[(next + 1)] == b')')))
}

// pkg/regex/parse/posix.blood:93
pub fn pat_bre_step(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut stack: &mut Vec<Frame>,
    mut frame: &mut Frame,
    mut pos: BrePos,
    mut b: u8,
) -> Result<BrePos, Refused> {
    Ok({
        let mut from: usize = (*p).at;
        if (b == b'\\') {
            if ((from + 1) < (*p).text.len()) {
                let mut nb: u8 = ((*p).text).as_bytes()[(from + 1)];
                if (nb == b'(') {
                    (pat_posix_open(&mut (*p), &mut (*stack), &mut (*frame), 2))?;
                    return Ok(BrePos::Start);
                };
                if (nb == b'{') {
                    return Err(Refused {
                        from: from,
                        to: (from + 2),
                        why: "a repetition bound has nothing before it to repeat".to_owned(),
                    });
                };
                if (nb == b'}') {
                    return Err(Refused {
                        from: from,
                        to: (from + 2),
                        why: "an unmatched `\\}`".to_owned(),
                    });
                };
            };
            let mut atom: usize = (pat_posix_escape(&mut (*p), &(*u), from))?;
            let mut part: usize =
                (pat_posix_quantified(&mut (*p), true, atom, 0, &mut ((*frame).repeat_depth)))?;
            pat_push_item(&mut (*frame), part);
            return Ok(BrePos::Body);
        };
        if (b == b'^') && (matches!(pos, BrePos::Start)) {
            pat_push_item(&mut (*frame), pat_posix_anchor(&mut (*p), true));
            return Ok(BrePos::AfterCaret);
        };
        if (b == b'$') && pat_bre_at_end(&(*p)) {
            pat_push_item(&mut (*frame), pat_posix_anchor(&mut (*p), false));
            return Ok(BrePos::Body);
        };
        if (b == b'*') && (matches!(pos, BrePos::Body)) {
            return Err(Refused {
                from: from,
                to: (from + 1),
                why: "a repetition has nothing before it to repeat".to_owned(),
            });
        };
        let mut atom: usize = (pat_posix_basic_atom(&mut (*p), &(*u), from, b))?;
        let mut part: usize =
            (pat_posix_quantified(&mut (*p), true, atom, 0, &mut ((*frame).repeat_depth)))?;
        pat_push_item(&mut (*frame), part);
        BrePos::Body
    })
}

// pkg/regex/parse/posix.blood:138
pub fn pat_ere_step(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut stack: &mut Vec<Frame>,
    mut frame: &mut Frame,
    mut b: u8,
) -> Result<(), Refused> {
    Ok({
        let mut from: usize = (*p).at;
        if (b == b'|') {
            (*p).at = (from + 1);
            ((*frame).alts).push(Vec::<usize>::new());
            return Ok(());
        };
        if (b == b'(') {
            (pat_posix_open(&mut (*p), &mut (*stack), &mut (*frame), 1))?;
            return Ok(());
        };
        if ((b == b'^') || (b == b'$')) {
            pat_push_item(&mut (*frame), pat_posix_anchor(&mut (*p), (b == b'^')));
            return Ok(());
        };
        if (((b == b'*') || (b == b'+')) || (b == b'?')) {
            return Err(Refused {
                from: from,
                to: (from + 1),
                why: "a repetition has nothing before it to repeat".to_owned(),
            });
        };
        if (b == b'{') {
            return Err(Refused {
                from: from,
                to: (from + 1),
                why: "a repetition bound has nothing before it to repeat".to_owned(),
            });
        };
        let mut atom: usize = if (b == b'\\') {
            (pat_posix_escape(&mut (*p), &(*u), from))?
        } else {
            (pat_posix_basic_atom(&mut (*p), &(*u), from, b))?
        };
        let mut part: usize =
            (pat_posix_quantified(&mut (*p), false, atom, 0, &mut ((*frame).repeat_depth)))?;
        pat_push_item(&mut (*frame), part);
    })
}

// pkg/regex/parse/posix.blood:174
pub fn pat_posix_basic_atom(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut from: usize,
    mut b: u8,
) -> Result<usize, Refused> {
    Ok({
        if (b == b'[') {
            let mut s: Set = (pat_posix_class(&mut (*p), &(*u)))?;
            (pat_symbol(&mut (*p), s.clone(), from))?
        } else if (b == b'.') {
            (pat_posix_dot(&mut (*p), from))?
        } else {
            (pat_posix_literal(&mut (*p), &(*u), from))?
        }
    })
}

// pkg/regex/parse/posix.blood:185
pub fn pat_posix_anchor(mut p: &mut Parser, mut is_start: bool) -> usize {
    (*p).at = ((*p).at + 1);
    let mut anchor: Part = if (*p).flags.multiline {
        (*p).has_multiline = true;
        if is_start {
            Part::LineStart {
                crlf: (*p).flags.crlf,
            }
        } else {
            Part::LineEnd {
                crlf: (*p).flags.crlf,
            }
        }
    } else if is_start {
        Part::AtStart
    } else {
        Part::AtEnd
    };
    pat_part(&mut (*p), anchor.clone())
}

// pkg/regex/parse/posix.blood:198
pub fn pat_posix_dot(mut p: &mut Parser, mut from: usize) -> Result<usize, Refused> {
    Ok({
        (*p).at = ((*p).at + 1);
        let mut s: Set = if (*p).flags.dotall {
            if pat_runtime_bytes(&(*p)) {
                pat_byte_all()
            } else {
                pat_single(0, PAT_SCALARS)
            }
        } else {
            let mut breaks: Set = if (*p).flags.crlf {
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
    })
}

// pkg/regex/parse/posix.blood:209
pub fn pat_posix_literal(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut from: usize,
) -> Result<usize, Refused> {
    Ok({
        let mut c: usize = (((*p).text).scalar_at((*p).at) as usize);
        (*p).at = ((*p).at + std_text_scalar_len(((*p).text).as_bytes()[(*p).at]));
        pat_note_scalar(&mut (*p), c);
        pat_note_nl(&mut (*p), from, c);
        pat_note_cr(&mut (*p), from, c);
        pat_note_nul(&mut (*p), from, c);
        let mut s: Set = (pat_folded(&mut (*p), &(pat_one(c)), &(*u)))?;
        (pat_symbol(&mut (*p), s.clone(), from))?
    })
}

// pkg/regex/parse/posix.blood:222
pub fn pat_posix_escape(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut from: usize,
) -> Result<usize, Refused> {
    Ok({
        if ((from + 1) >= (*p).text.len()) {
            return Err(Refused {
                from: from,
                to: (*p).text.len(),
                why: "trailing backslash".to_owned(),
            });
        };
        let mut nb: u8 = ((*p).text).as_bytes()[(from + 1)];
        if (nb >= b'1') && (nb <= b'9') {
            return Err(Refused {
                from: from,
                to: (from + 2),
                why: "backreferences are not supported in POSIX dialect".to_owned(),
            });
        };
        (*p).at = (from + 1);
        (pat_posix_literal(&mut (*p), &(*u), from))?
    })
}

// pkg/regex/parse/posix.blood:236
pub fn pat_posix_quantified(
    mut p: &mut Parser,
    mut bre: bool,
    mut atom: usize,
    mut nested: usize,
    mut deepest: &mut usize,
) -> Result<usize, Refused> {
    Ok({
        let mut b: u8 = pat_peek(&mut (*p));
        let mut from: usize = (*p).at;
        let mut min: usize = 1;
        let mut max: usize = 1;
        let mut matched: bool = false;
        if (b == b'*') {
            min = 0;
            max = usize::MAX;
            (*p).at = (from + 1);
            matched = true;
        } else if !(bre) && (b == b'+') {
            max = usize::MAX;
            (*p).at = (from + 1);
            matched = true;
        } else if !(bre) && (b == b'?') {
            min = 0;
            (*p).at = (from + 1);
            matched = true;
        } else if bre
            && (b == b'\\')
            && ((from + 1) < (*p).text.len())
            && (((*p).text).as_bytes()[(from + 1)] == b'{')
        {
            (pat_posix_bounds(&mut (*p), true, &mut (min), &mut (max)))?;
            matched = true;
        } else if !(bre) && (b == b'{') {
            (pat_posix_bounds(&mut (*p), false, &mut (min), &mut (max)))?;
            matched = true;
        };
        if !(matched) {
            if (nested > (*deepest)) {
                (*deepest) = nested;
            };
            return Ok(atom);
        };
        if (nested >= PAT_REPEAT_DEPTH) {
            return Err(Refused {
                from: from,
                to: (*p).at,
                why: "repetitions nest too deep".to_owned(),
            });
        };
        let mut depth: usize = (nested + 1);
        if (depth > (*deepest)) {
            (*deepest) = depth;
        };
        pat_part(
            &mut (*p),
            Part::Repeat {
                body: atom,
                min: min,
                max: max,
                possessive: false,
                lazy: false,
            },
        )
    })
}

// pkg/regex/parse/posix.blood:274
pub fn pat_posix_at_bound_end(mut p: &Parser, mut bre: bool) -> bool {
    if bre {
        (((((*p).at + 1) < (*p).text.len()) && (((*p).text).as_bytes()[(*p).at] == b'\\'))
            && (((*p).text).as_bytes()[((*p).at + 1)] == b'}'))
    } else {
        (((*p).at < (*p).text.len()) && (((*p).text).as_bytes()[(*p).at] == b'}'))
    }
}

// pkg/regex/parse/posix.blood:282
pub fn pat_posix_decimal(mut p: &mut Parser) -> Result<usize, Refused> {
    Ok({
        let mut from: usize = (*p).at;
        let mut v: usize = 0;
        while (pat_peek(&mut (*p)) >= b'0') && (pat_peek(&mut (*p)) <= b'9') {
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
            (*p).at = ((*p).at + 1);
        }
        v
    })
}

// pkg/regex/parse/posix.blood:299
pub fn pat_posix_bounds(
    mut p: &mut Parser,
    mut bre: bool,
    mut min: &mut usize,
    mut max: &mut usize,
) -> Result<(), Refused> {
    Ok({
        let mut close_label: String = if bre {
            "\\}".to_owned()
        } else {
            "}".to_owned()
        };
        let mut delim_len: usize = if bre { 2 } else { 1 };
        let mut from: usize = (*p).at;
        (*p).at = (from + delim_len);
        let mut low: usize = (*p).at;
        let mut m: usize = (pat_posix_decimal(&mut (*p)))?;
        if ((*p).at == low) {
            let mut err_to: usize = if ((*p).at < (*p).text.len()) {
                ((*p).at + 1)
            } else {
                (*p).at
            };
            return Err(Refused {
                from: from,
                to: err_to,
                why: "a repetition bound needs a number".to_owned(),
            });
        };
        if pat_posix_at_bound_end(&(*p), bre) {
            (*min) = m;
            (*max) = m;
            (*p).at = ((*p).at + delim_len);
        } else if (pat_peek(&mut (*p)) == b',') {
            (*p).at = ((*p).at + 1);
            (*min) = m;
            (*max) = usize::MAX;
            if !(pat_posix_at_bound_end(&(*p), bre)) {
                let mut hi_start: usize = (*p).at;
                (*max) = (pat_posix_decimal(&mut (*p)))?;
                if ((*p).at == hi_start) {
                    return Err(Refused {
                        from: from,
                        to: (*p).at,
                        why: "a repetition bound needs a number".to_owned(),
                    });
                };
                if !(pat_posix_at_bound_end(&(*p), bre)) {
                    return Err(Refused {
                        from: from,
                        to: (*p).at,
                        why: format!("a repetition bound needs `{}`", close_label),
                    });
                };
            };
            (*p).at = ((*p).at + delim_len);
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
                why: format!("a repetition bound needs `{}`", close_label),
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

// pkg/regex/parse/posix.blood:343
pub fn pat_posix_find_bracket_end(mut text: &str, mut from: usize, mut kind: u8) -> Option<usize> {
    let mut i: usize = from;
    while ((i + 1) < (*text).len()) {
        if ((text).as_bytes()[i] == kind) && ((text).as_bytes()[(i + 1)] == b']') {
            return Some(i);
        };
        i = (i + 1);
    }
    None
}

// pkg/regex/parse/posix.blood:354
pub fn pat_posix_class_item(mut p: &mut Parser, mut u: &Unicode) -> Result<ClassItem, Refused> {
    Ok({
        let mut at: usize = (*p).at;
        let mut b: u8 = ((*p).text).as_bytes()[at];
        if (b == b'[') && ((at + 1) < (*p).text.len()) {
            let mut kind: u8 = ((*p).text).as_bytes()[(at + 1)];
            if ((kind == b'.') || (kind == b'=')) {
                let mut to: usize = match pat_posix_find_bracket_end(&((*p).text), (at + 2), kind) {
                    Some(close) => (close + 2),
                    None => (*p).text.len(),
                };
                let mut why: String = if (kind == b'.') {
                    "collating symbols are not supported".to_owned()
                } else {
                    "equivalence classes are not supported".to_owned()
                };
                return Err(Refused {
                    from: at,
                    to: to,
                    why: why.to_owned(),
                });
            };
            if (kind == b':') {
                let Some(close) = (pat_posix_find_bracket_end(&((*p).text), (at + 2), b':')) else {
                    return Err(Refused {
                        from: at,
                        to: (*p).text.len(),
                        why: "an unclosed POSIX character class".to_owned(),
                    });
                };
                if ((at + 2) < close) && (((*p).text).as_bytes()[(at + 2)] == b'^') {
                    return Err(Refused {
                        from: at,
                        to: (close + 2),
                        why: "negated POSIX character classes `[:^...:]` are not supported"
                            .to_owned(),
                    });
                };
                let Some(set) = ((pat_try_posix(&mut (*p), &(*u)))?) else {
                    return Err(Refused {
                        from: at,
                        to: (close + 2),
                        why: "unknown POSIX character class".to_owned(),
                    });
                };
                return Ok(ClassItem {
                    set: set.clone(),
                    is_scalar: false,
                });
            };
        };
        let mut c: usize = (((*p).text).scalar_at(at) as usize);
        (*p).at = (at + std_text_scalar_len(b));
        if pat_runtime_bytes(&(*p)) && (c >= 128) {
            return Err(Refused {
                from: at,
                to: (*p).at,
                why: "Unicode scalar is not allowed in byte class".to_owned(),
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
    })
}

// pkg/regex/parse/posix.blood:401
pub fn pat_posix_class(mut p: &mut Parser, mut u: &Unicode) -> Result<Set, Refused> {
    Ok({
        let mut open: usize = (*p).at;
        (*p).at = (open + 1);
        let mut negated: bool = (pat_peek(&mut (*p)) == b'^');
        if negated {
            (*p).at = ((*p).at + 1);
        };
        let mut prev_neg: bool = (*p).in_neg_class;
        let mut prev_nl: Option<usize> = (*p).literal_newline_at;
        let mut prev_cr: Option<usize> = (*p).literal_cr_at;
        let mut prev_nul: Option<usize> = (*p).literal_nul_at;
        (*p).in_neg_class = (prev_neg || negated);
        let mut cur: ClassAcc = pat_acc_new();
        let mut first: bool = true;
        {
            loop {
                let mut b: u8 = pat_peek(&mut (*p));
                if (b == PAT_END) {
                    (*p).in_neg_class = prev_neg;
                    return Err(Refused {
                        from: open,
                        to: (*p).at,
                        why: "an unclosed character class".to_owned(),
                    });
                };
                if (b == b']') && !(first) {
                    break;
                };
                let mut head: ClassItem = (pat_posix_class_item(&mut (*p), &(*u)))?;
                first = false;
                let mut dash: usize = (*p).at;
                if (pat_peek(&mut (*p)) == b'-')
                    && ((dash + 1) < (*p).text.len())
                    && (((*p).text).as_bytes()[(dash + 1)] != b']')
                {
                    if !(head.is_scalar) {
                        return Err(Refused {
                            from: dash,
                            to: (dash + 1),
                            why: "a class range needs one scalar on each side, in order".to_owned(),
                        });
                    };
                    (*p).at = (dash + 1);
                    let mut tail: ClassItem = (pat_posix_class_item(&mut (*p), &(*u)))?;
                    if !(tail.is_scalar) {
                        return Err(Refused {
                            from: dash,
                            to: (*p).at,
                            why: "a class range needs one scalar on each side, in order".to_owned(),
                        });
                    };
                    let mut lo_sc: usize = ((head.set.ranges)[0]).lo;
                    let mut hi_sc: usize = ((tail.set.ranges)[0]).lo;
                    if (hi_sc < lo_sc) {
                        return Err(Refused {
                            from: dash,
                            to: (*p).at,
                            why: "a class range needs one scalar on each side, in order".to_owned(),
                        });
                    };
                    if !((*p).in_neg_class) {
                        if (lo_sc <= 10) && (10 <= hi_sc) {
                            pat_note_nl(&mut (*p), dash, 10);
                        };
                        if (lo_sc <= 13) && (13 <= hi_sc) {
                            pat_note_cr(&mut (*p), dash, 13);
                        };
                    };
                    let mut range_set: Set = if pat_runtime_bytes(&(*p)) {
                        pat_byte_range((lo_sc as u8), (hi_sc as u8))
                    } else {
                        pat_single(lo_sc, (hi_sc + 1))
                    };
                    pat_push_set(&mut (cur), (pat_folded(&mut (*p), &(range_set), &(*u)))?);
                } else if head.is_scalar {
                    pat_push_set(&mut (cur), (pat_folded(&mut (*p), &(head.set), &(*u)))?);
                } else {
                    pat_push_set(&mut (cur), head.set.clone());
                };
            }
        };
        (*p).in_neg_class = prev_neg;
        (*p).at = ((*p).at + 1);
        let mut res: Set = pat_acc_finish(cur.clone());
        let mut final_set: Set = if negated {
            if pat_runtime_bytes(&(*p)) {
                pat_byte_complement(&(res))
            } else {
                pat_complement(&(res))
            }
        } else {
            res.clone()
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
        final_set.clone()
    })
}
