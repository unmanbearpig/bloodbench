// Ported from pkg/regex/pcre/parse.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pcre/parse.blood:6
pub fn pcre_is_brace_quant_syntax(mut text: &str, mut at: usize) -> bool {
    let mut k: usize = (at + 1);
    let mut d0: usize = k;
    while (k < (*text).len()) && ((text).as_bytes()[k] >= b'0') && ((text).as_bytes()[k] <= b'9') {
        k += 1;
    }
    let mut has_min: bool = (k > d0);
    let mut has_comma: bool = false;
    let mut has_max: bool = false;
    if (k < (*text).len()) && ((text).as_bytes()[k] == b',') {
        has_comma = true;
        k += 1;
        let mut m0: usize = k;
        while (k < (*text).len())
            && ((text).as_bytes()[k] >= b'0')
            && ((text).as_bytes()[k] <= b'9')
        {
            k += 1;
        }
        has_max = (k > m0);
    };
    (((k < (*text).len()) && ((text).as_bytes()[k] == b'}')) && (has_min || (has_comma && has_max)))
}

// pkg/regex/pcre/parse.blood:24
pub fn pcre_parse_bounds(
    mut p: &mut Parser,
    mut min: &mut usize,
    mut max: &mut usize,
) -> Result<(), Refused> {
    Ok({
        let mut from: usize = (*p).at;
        (*p).at += 1;
        let mut low: usize = (*p).at;
        let mut m: usize = (pat_decimal(&mut (*p)))?;
        let mut has_min: bool = ((*p).at > low);
        if has_min && (m > PCRE_MAX_REPEAT) {
            return Err(Refused {
                from: from,
                to: ((*p).at + 1),
                why: "number too big in {} quantifier".to_owned(),
            });
        };
        if (pat_peek(&mut (*p)) == b'}') {
            (*min) = m;
            (*max) = m;
            (*p).at += 1;
        } else {
            (*p).at += 1;
            (*min) = if has_min { m } else { 0 };
            (*max) = usize::MAX;
            if (pat_peek(&mut (*p)) != b'}') {
                (*max) = (pat_decimal(&mut (*p)))?;
                if ((*max) > PCRE_MAX_REPEAT) {
                    return Err(Refused {
                        from: from,
                        to: ((*p).at + 1),
                        why: "number too big in {} quantifier".to_owned(),
                    });
                };
            };
            (*p).at += 1;
            if ((*max) < (*min)) {
                return Err(Refused {
                    from: from,
                    to: (*p).at,
                    why: "a repetition bound ends before it starts".to_owned(),
                });
            };
        };
    })
}

// pkg/regex/pcre/parse.blood:55
pub fn pcre_skip_ws_and_empty_quotes(mut p: &mut Parser) -> () {
    {
        loop {
            pat_skip_ws(&mut (*p));
            if (((*p).at + 1) < (*p).text.len()) && (((*p).text).as_bytes()[(*p).at] == b'\\') {
                let mut nb: u8 = ((*p).text).as_bytes()[((*p).at + 1)];
                if (nb == b'E') {
                    (*p).at += 2;
                    continue;
                };
                if (nb == b'Q')
                    && (((*p).at + 3) < (*p).text.len())
                    && (((*p).text).as_bytes()[((*p).at + 2)] == b'\\')
                    && (((*p).text).as_bytes()[((*p).at + 3)] == b'E')
                {
                    (*p).at += 4;
                    continue;
                };
                if (nb == b'Q') && (((*p).at + 2) == (*p).text.len()) {
                    (*p).at += 2;
                    continue;
                };
            };
            break;
        }
    };
}

// pkg/regex/pcre/parse.blood:78
pub fn pcre_alloc_capture(
    mut p: &mut Parser,
    mut ast: &mut PcreAst,
    mut open: usize,
    mut name: String,
) -> Result<u32, Refused> {
    Ok({
        if ((*p).captures >= pat_max_captures((*p).budget)) {
            return Err(Refused {
                from: open,
                to: (open + 1),
                why: "too many capture groups".to_owned(),
            });
        };
        let mut slot0: usize = (*p).captures;
        (*p).captures += 1;
        let mut idx: u32 = ((*p).captures as u32);
        if (name.len() > 0) {
            match ((*ast).cap_alias_map).get::<str>(&(name)).cloned() {
                Some(prev_idx) => {
                    if (prev_idx != idx) {
                        return Err(Refused {
                            from: open,
                            to: (*p).at,
                            why: "duplicate capture group name".to_owned(),
                        });
                    };
                }
                None => {
                    ((*ast).cap_alias_map).insert((name).to_owned(), idx);
                    ((*ast).cap_aliases).push(PcreCapAlias {
                        name: (name).to_owned(),
                        idx: idx,
                    });
                }
            };
        };
        if (slot0 < ((*p).capture_names).len()) {
            if (name.len() > 0) && ((((*p).capture_names)[slot0]).len() == 0) {
                ((*p).capture_names)[slot0] = name.to_owned();
            };
        } else {
            ((*p).capture_names).push(name.to_owned());
        };
        if (slot0 >= ((*ast).group_bodies).len()) {
            ((*ast).group_bodies).push(None);
        };
        idx
    })
}

// pkg/regex/pcre/parse.blood:112
#[derive(Clone, Debug, PartialEq)]
pub struct PcreRefCheck {
    pub node: usize,
    pub idx: u32,
    pub name: String,
    pub from: usize,
    pub to: usize,
}

// pkg/regex/pcre/parse.blood:122
#[derive(Clone, Debug, PartialEq)]
pub struct PcreAst {
    pub nodes: Vec<Part>,
    pub refs: Vec<PcreRefCheck>,
    pub cap_aliases: Vec<PcreCapAlias>,
    pub cap_alias_map: HashMap<String, u32>,
    pub group_bodies: Vec<Option<usize>>,
    pub look_top_alts: Vec<usize>,
    pub look_top_alt_set: HashSet<usize>,
    pub raw_graphemes: Vec<usize>,
    pub raw_grapheme_set: HashSet<usize>,
    pub has_icase_u_backref: bool,
    pub has_reset_start: bool,
    pub has_start_search: bool,
}

// pkg/regex/pcre/parse.blood:139
pub fn pcre_ast_new() -> PcreAst {
    PcreAst {
        nodes: Vec::<Part>::new(),
        refs: Vec::<PcreRefCheck>::new(),
        cap_aliases: Vec::<PcreCapAlias>::new(),
        cap_alias_map: HashMap::new(),
        group_bodies: Vec::<Option<usize>>::new(),
        look_top_alts: Vec::<usize>::new(),
        look_top_alt_set: HashSet::new(),
        raw_graphemes: Vec::<usize>::new(),
        raw_grapheme_set: HashSet::new(),
        has_icase_u_backref: false,
        has_reset_start: false,
        has_start_search: false,
    }
}

// pkg/regex/pcre/parse.blood:156
pub fn pcre_is_look_top_alt(mut ast: &PcreAst, mut node_id: usize) -> bool {
    if (((*ast).look_top_alt_set).len() > 0usize) {
        return ((*ast).look_top_alt_set).contains(&(node_id));
    };
    for i in 0..((*ast).look_top_alts).len() {
        if (((*ast).look_top_alts)[i] == node_id) {
            return true;
        };
    }
    false
}

// pkg/regex/pcre/parse.blood:168
pub fn pcre_is_raw_grapheme(mut ast: &PcreAst, mut node_id: usize) -> bool {
    if (((*ast).raw_grapheme_set).len() > 0usize) {
        return ((*ast).raw_grapheme_set).contains(&(node_id));
    };
    for i in 0..((*ast).raw_graphemes).len() {
        if (((*ast).raw_graphemes)[i] == node_id) {
            return true;
        };
    }
    false
}

// pkg/regex/pcre/parse.blood:179
pub fn pcre_record_body(
    mut p: &mut Parser,
    mut ast: &mut PcreAst,
    mut slot: usize,
    mut body: usize,
) -> Result<(), Refused> {
    Ok({
        if let Some(prev) = (((*ast).group_bodies)[slot]) {
            let mut kids = vec![prev];
            (kids).push(body);
            ((*ast).group_bodies)[slot] = Some(
                ({
                    let a_2 = (*p).at;
                    pat_checked_part(&mut (*p), Part::Choice { kids: kids.clone() }, a_2)
                })?,
            );
        } else {
            ((*ast).group_bodies)[slot] = Some(body);
        };
    })
}

// pkg/regex/pcre/parse.blood:190
pub fn pcre_quote(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut frame: &mut Frame,
) -> Result<(), Refused> {
    Ok({
        let mut qb = ((*p).text).as_bytes()[((*p).at + 1)];
        (*p).at = ((*p).at + 2);
        if (qb == b'E') {
            return Ok(());
        };
        let mut last: Option<usize> = None;
        while ((*p).at < (*p).text.len()) {
            if (((*p).text).as_bytes()[(*p).at] == b'\\')
                && (((*p).at + 1) < (*p).text.len())
                && (((*p).text).as_bytes()[((*p).at + 1)] == b'E')
            {
                (*p).at = ((*p).at + 2);
                break;
            };
            if let Some(prev) = (last) {
                pat_push_item(&mut (*frame), prev);
            };
            let mut from = (*p).at;
            let mut c = (((*p).text).scalar_at(from) as usize);
            (*p).at = ((*p).at + std_text_scalar_len(((*p).text).as_bytes()[from]));
            let mut s = (pat_folded(&mut (*p), &(pat_one(c)), &(*u)))?;
            last = Some((pat_symbol(&mut (*p), s.clone(), from))?);
        }
        if let Some(id) = (last) {
            let mut part = (pat_quantified(&mut (*p), id, 0, &mut ((*frame).repeat_depth)))?;
            pat_push_item(&mut (*frame), part);
        };
    })
}

// pkg/regex/pcre/parse.blood:213
pub fn pcre_in_lookaround(mut stack: &Vec<Frame>, mut cur_kind: FrameKind) -> bool {
    if let FrameKind::Look { .. } = (cur_kind) {
        return true;
    };
    for i in 0..(*stack).len() {
        if let FrameKind::Look { .. } = (((*stack)[i]).kind) {
            return true;
        };
    }
    false
}

// pkg/regex/pcre/parse.blood:222
pub fn pcre_check_nest(mut stack_len: usize, mut open: usize) -> Result<(), Refused> {
    Ok({
        if ((stack_len + 1) >= PCRE_MAX_DEPTH) {
            return Err(Refused {
                from: open,
                to: (open + 1),
                why: "parentheses are too deeply nested".to_owned(),
            });
        };
    })
}

// pkg/regex/pcre/parse.blood:230
pub fn pcre_push_ref(
    mut p: &mut Parser,
    mut ast: &mut PcreAst,
    mut idx: u32,
    mut name: String,
    mut from: usize,
) -> Result<usize, Refused> {
    Ok({
        let mut fl = (*p).flags;
        let mut to = (*p).at;
        if fl.icase && fl.unicode {
            (*ast).has_icase_u_backref = true;
        };
        let mut nid: usize = (pat_checked_part(
            &mut (*p),
            Part::Backref {
                idx: idx,
                icase: fl.icase,
                unicode: fl.unicode,
            },
            from,
        ))?;
        ((*ast).refs).push(PcreRefCheck {
            node: nid,
            idx: idx,
            name: name.to_owned(),
            from: from,
            to: to,
        });
        nid
    })
}

// pkg/regex/pcre/parse.blood:248
pub fn pcre_octal_part(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut v: usize,
    mut from: usize,
) -> Result<usize, Refused> {
    Ok({
        if !((*p).flags.unicode) && (v > 0xFF) {
            return Err(Refused {
                from: from,
                to: (*p).at,
                why: "octal escape value is greater than 0xFF".to_owned(),
            });
        };
        let mut c: usize = if pat_runtime_bytes(&(*p)) && (v >= 128) {
            (PAT_RAW_BASE + (v - 128))
        } else {
            v
        };
        let mut s: Set = (pat_folded(&mut (*p), &(pat_one(c)), &(*u)))?;
        let mut sid: usize = (pat_set(&mut (*p), s.clone()))?;
        return Ok((pat_checked_part(&mut (*p), Part::Sym { set: sid }, from))?);
    })
}

// pkg/regex/pcre/parse.blood:260
pub fn pcre_parse_backslash(
    mut p: &mut Parser,
    mut u: &Unicode,
    mut ast: &mut PcreAst,
    mut from: usize,
    mut in_look: bool,
) -> Result<usize, Refused> {
    Ok({
        if (((*p).at + 1) < (*p).text.len()) {
            let mut nb: u8 = ((*p).text).as_bytes()[((*p).at + 1)];
            if (nb == b'A') {
                (*p).at += 2;
                return Ok((pat_checked_part(&mut (*p), Part::AtStart, from))?);
            };
            if (nb == b'z') {
                (*p).at += 2;
                return Ok((pat_checked_part(&mut (*p), Part::AtEnd, from))?);
            };
            if (nb == b'Z') {
                (*p).at += 2;
                return Ok(({
                    let a_1 = Part::EndTextOptNl {
                        crlf: (*p).flags.crlf,
                    };
                    pat_checked_part(&mut (*p), a_1, from)
                })?);
            };
            if (nb == b'G') {
                (*p).at += 2;
                (*ast).has_start_search = true;
                return Ok((pat_checked_part(&mut (*p), Part::StartSearch, from))?);
            };
            if (nb == b'X') {
                (*p).at += 2;
                let mut nid: usize = (pat_checked_part(&mut (*p), Part::Grapheme, from))?;
                if !((*p).flags.unicode) {
                    ((*ast).raw_graphemes).push(nid);
                    if (((*ast).raw_grapheme_set).len() > 0usize) {
                        let _ = ((*ast).raw_grapheme_set).insert(nid);
                    } else if (((*ast).raw_graphemes).len() > 16usize) {
                        for g in 0..((*ast).raw_graphemes).len() {
                            let _ = ((*ast).raw_grapheme_set).insert(((*ast).raw_graphemes)[g]);
                        }
                    };
                };
                return Ok(nid);
            };
            if (nb == b'R') {
                (*p).at += 2;
                let mut cr_id: usize = (pat_set(&mut (*p), pat_one(13)))?;
                let mut lf_id: usize = (pat_set(&mut (*p), pat_one(10)))?;
                let mut vs_id: usize = ({
                    let a_1 = pat_pcre_vspace((*p).flags.unicode);
                    pat_set(&mut (*p), a_1)
                })?;
                let mut cr_n: usize =
                    (pat_checked_part(&mut (*p), Part::Sym { set: cr_id }, from))?;
                let mut lf_n: usize =
                    (pat_checked_part(&mut (*p), Part::Sym { set: lf_id }, from))?;
                let mut seq_k = Vec::<usize>::new();
                (seq_k).push(cr_n);
                (seq_k).push(lf_n);
                let mut crlf_n: usize = (pat_checked_part(
                    &mut (*p),
                    Part::Series {
                        kids: seq_k.clone(),
                    },
                    from,
                ))?;
                let mut vs_n: usize =
                    (pat_checked_part(&mut (*p), Part::Sym { set: vs_id }, from))?;
                let mut alt_k = Vec::<usize>::new();
                (alt_k).push(crlf_n);
                (alt_k).push(vs_n);
                let mut alt_n: usize = (pat_checked_part(
                    &mut (*p),
                    Part::Choice {
                        kids: alt_k.clone(),
                    },
                    from,
                ))?;
                return Ok((pat_checked_part(&mut (*p), Part::Atomic { body: alt_n }, from))?);
            };
            if (nb == b'K') {
                if in_look {
                    return Err(Refused {
                        from: from,
                        to: ((*p).at + 2),
                        why: "\\K is not allowed in lookarounds".to_owned(),
                    });
                };
                (*p).at += 2;
                (*ast).has_reset_start = true;
                return Ok((pat_checked_part(&mut (*p), Part::ResetStart, from))?);
            };
            if ((nb == b'b') || (nb == b'B')) {
                (*p).at += 2;
                let mut ws: Set = (pat_word(&mut (*p), &(*u)))?;
                let mut sid: usize = (pat_set(&mut (*p), ws.clone()))?;
                let mut kind: WordBoundKind = if (nb == b'B') {
                    WordBoundKind::NotBoundary
                } else {
                    WordBoundKind::Boundary
                };
                return Ok((pat_checked_part(
                    &mut (*p),
                    Part::WordBound {
                        set: sid,
                        kind: kind,
                    },
                    from,
                ))?);
            };
            if (nb == b'0') {
                let (next, v) = pcre_octal(&((*p).text), ((*p).at + 1));
                (*p).at = next;
                return Ok((pcre_octal_part(&mut (*p), &(*u), v, from))?);
            };
            if (nb >= b'1') && (nb <= b'9') {
                let mut k: usize = ((*p).at + 1);
                let mut n: usize = 0;
                let mut over: bool = false;
                while (k < (*p).text.len())
                    && (((*p).text).as_bytes()[k] >= b'0')
                    && (((*p).text).as_bytes()[k] <= b'9')
                {
                    let mut d: usize = ((((*p).text).as_bytes()[k] - b'0') as usize);
                    if ((n > 65535) || (((n * 10) + d) > 65535)) {
                        over = true;
                    } else {
                        n = ((n * 10) + d);
                    };
                    k += 1;
                }
                if (((n < 10) || (nb >= b'8')) || (!(over) && (n <= (*p).captures))) {
                    if over {
                        return Err(Refused {
                            from: from,
                            to: k,
                            why: "subpattern number is too big".to_owned(),
                        });
                    };
                    (*p).at = k;
                    return Ok((pcre_push_ref(
                        &mut (*p),
                        &mut (*ast),
                        (n as u32),
                        "".to_owned(),
                        from,
                    ))?);
                };
                let (next, v) = pcre_octal(&((*p).text), ((*p).at + 1));
                (*p).at = next;
                return Ok((pcre_octal_part(&mut (*p), &(*u), v, from))?);
            };
            if (nb == b'g') && (((*p).at + 2) < (*p).text.len()) {
                let mut g0: u8 = ((*p).text).as_bytes()[((*p).at + 2)];
                if ((g0 == b'<') || (g0 == b'\'')) {
                    return Err(Refused {
                        from: from,
                        to: ((*p).at + 3),
                        why: "subroutine calls (`\\g<...>` / `\\g'...'`) are not supported"
                            .to_owned(),
                    });
                };
                if (((((g0 >= b'0') && (g0 <= b'9')) || (g0 == b'+')) || (g0 == b'-'))
                    || (g0 == b'{'))
                {
                    (*p).at += 2;
                    let mut gb: u8 = ((*p).text).as_bytes()[(*p).at];
                    let mut delim: u8 = 0u8;
                    if (gb == b'{') {
                        delim = gb;
                        (*p).at += 1;
                    };
                    let mut close: u8 = if (delim == b'{') { b'}' } else { 0u8 };
                    let mut signed: bool = false;
                    let mut neg: bool = false;
                    let mut digits: bool = false;
                    if ((*p).at < (*p).text.len()) {
                        let mut sb: u8 = ((*p).text).as_bytes()[(*p).at];
                        if ((sb == b'+') || (sb == b'-')) {
                            signed = true;
                            neg = (sb == b'-');
                            (*p).at += 1;
                        } else if (sb >= b'0') && (sb <= b'9') {
                            digits = true;
                        };
                    };
                    if (digits || signed) {
                        let mut num_at: usize = (*p).at;
                        let mut num: usize = 0;
                        let mut over: bool = false;
                        while ((*p).at < (*p).text.len())
                            && (((*p).text).as_bytes()[(*p).at] >= b'0')
                            && (((*p).text).as_bytes()[(*p).at] <= b'9')
                        {
                            let mut d: usize = ((((*p).text).as_bytes()[(*p).at] - b'0') as usize);
                            if ((num > 65535) || (((num * 10) + d) > 65535)) {
                                over = true;
                            } else {
                                num = ((num * 10) + d);
                            };
                            (*p).at += 1;
                        }
                        if ((*p).at == num_at) {
                            return Err(Refused {
                                from: from,
                                to: (*p).at,
                                why: "a `\\g` backreference needs a group number or name"
                                    .to_owned(),
                            });
                        };
                        if over {
                            return Err(Refused {
                                from: from,
                                to: (*p).at,
                                why: "subpattern number is too big".to_owned(),
                            });
                        };
                        if (delim != 0u8) {
                            if (pat_peek(&mut (*p)) != close) {
                                return Err(Refused {
                                    from: from,
                                    to: (*p).at,
                                    why: "a `\\g` backreference needs a closing delimiter"
                                        .to_owned(),
                                });
                            };
                            (*p).at += 1;
                        };
                        if (num == 0) {
                            return Err(Refused {
                                from: from,
                                to: (*p).at,
                                why: "a `\\g` backreference needs a nonzero group number"
                                    .to_owned(),
                            });
                        };
                        let mut idx: usize = num;
                        if signed {
                            if neg {
                                if (num > (*p).captures) {
                                    return Err(Refused {
                                        from: from,
                                        to: (*p).at,
                                        why: "backreference to non-existent capture group"
                                            .to_owned(),
                                    });
                                };
                                idx = (((*p).captures + 1) - num);
                            } else {
                                idx = ((*p).captures + num);
                            };
                        };
                        if ((idx == 0) || (idx > 65535)) {
                            return Err(Refused {
                                from: from,
                                to: (*p).at,
                                why: "a `\\g` backreference needs a nonzero group number"
                                    .to_owned(),
                            });
                        };
                        return Ok((pcre_push_ref(
                            &mut (*p),
                            &mut (*ast),
                            (idx as u32),
                            "".to_owned(),
                            from,
                        ))?);
                    };
                    if (delim == 0u8) {
                        return Err(Refused {
                            from: from,
                            to: (*p).at,
                            why: "a `\\g` backreference needs a group number or name".to_owned(),
                        });
                    };
                    let mut nstart: usize = (*p).at;
                    while (pat_peek(&mut (*p)) != close) && (pat_peek(&mut (*p)) != PAT_END) {
                        (*p).at += 1;
                    }
                    if ((pat_peek(&mut (*p)) != close) || ((*p).at == nstart)) {
                        return Err(Refused {
                            from: from,
                            to: (*p).at,
                            why: "a `\\g` backreference needs a group number or name".to_owned(),
                        });
                    };
                    let mut name: String = (&((*p).text)[nstart..(*p).at]).to_owned();
                    (*p).at += 1;
                    return Ok((pcre_push_ref(
                        &mut (*p),
                        &mut (*ast),
                        0u32,
                        name.to_owned(),
                        from,
                    ))?);
                };
            };
            if (nb == b'k') && (((*p).at + 2) < (*p).text.len()) {
                let mut delim: u8 = ((*p).text).as_bytes()[((*p).at + 2)];
                if (((delim == b'<') || (delim == b'\'')) || (delim == b'{')) {
                    let mut close: u8 = if (delim == b'<') {
                        b'>'
                    } else if (delim == b'{') {
                        b'}'
                    } else {
                        b'\''
                    };
                    (*p).at += 3;
                    let mut nstart: usize = (*p).at;
                    while (pat_peek(&mut (*p)) != close) && (pat_peek(&mut (*p)) != PAT_END) {
                        (*p).at += 1;
                    }
                    if ((pat_peek(&mut (*p)) != close) || ((*p).at == nstart)) {
                        return Err(Refused {
                            from: from,
                            to: (*p).at,
                            why: "named backreference needs `\\k<name>` or `\\k'name'`".to_owned(),
                        });
                    };
                    let mut name: String = (&((*p).text)[nstart..(*p).at]).to_owned();
                    (*p).at += 1;
                    return Ok((pcre_push_ref(&mut (*p), &mut (*ast), 0, name.to_owned(), from))?);
                };
            };
        };
        let mut item: ClassItem = (pat_escape(&mut (*p), &(*u), true))?;
        (pat_symbol(&mut (*p), item.set.clone(), from))?
    })
}

// pkg/regex/pcre/parse.blood:467
pub fn pcre_validate_refs(mut p: &Parser, mut ast: &mut PcreAst) -> Result<(), Refused> {
    Ok({
        for i in 0..((*ast).refs).len() {
            let mut from: usize = (((*ast).refs)[i]).from;
            let mut to: usize = (((*ast).refs)[i]).to;
            let mut node_id: usize = (((*ast).refs)[i]).node;
            let mut idx: usize = ((((*ast).refs)[i]).idx as usize);
            if (idx == 0) {
                let mut found: usize = match ((*ast).cap_alias_map)
                    .get::<str>(&((((*ast).refs)[i]).name))
                    .cloned()
                {
                    Some(v) => (v as usize),
                    None => 0usize,
                };
                if (found == 0) {
                    return Err(Refused {
                        from: from,
                        to: to,
                        why: "backreference to unknown capture group name".to_owned(),
                    });
                };
                idx = found;
                match ((*ast).nodes)[node_id].clone() {
                    Part::Backref {
                        icase: icase,
                        unicode: unicode,
                        ..
                    } => {
                        ((*ast).nodes)[node_id] = Part::Backref {
                            idx: (idx as u32),
                            icase: icase,
                            unicode: unicode,
                        };
                    }
                    _ => (),
                };
            } else if (idx > (*p).captures) {
                return Err(Refused {
                    from: from,
                    to: to,
                    why: "backreference to non-existent capture group".to_owned(),
                });
            };
        }
    })
}
