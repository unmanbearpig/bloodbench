// Ported from apps/bgrep/output/context.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/output/context.blood:5
#[derive(Clone, Debug, PartialEq)]
pub struct Paint {
    pub path: Bytes,
    pub raw_path: Bytes,
    pub field_sep: String,
    pub ctx_field_sep: String,
    pub fmt: Format,
    pub json: bool,
    pub only_matching: bool,
    pub vimgrep: bool,
    pub heading: bool,
    pub ctx_sep_on: bool,
    pub ctx_sep: String,
    pub with_filename: bool,
    pub invert: bool,
    pub word: bool,
    pub ignore_case: bool,
    pub fixed: bool,
    pub no_unicode: bool,
    pub query: String,
    pub patterns: Vec<String>,
    pub replace: Option<String>,
}

// apps/bgrep/output/context.blood:33
#[inline]
pub fn make_paint(mut path: &[u8], mut opts: &Options, mut color: bool, mut shape: Shape) -> Paint {
    let mut fmt: Format = fmt_for(&(*opts), color);
    let mut heading: bool = use_heading(&(*opts));
    let (ctx_sep_on, ctx_sep): (bool, String) = match (*opts).context_separator.clone() {
        Some(s) => (true, (s).to_owned()),
        None => (false, "".to_owned()),
    };
    let mut paint: Paint = Paint {
        path: Vec::<u8>::new(),
        raw_path: if (*opts).json {
            path_bytes(path)
        } else {
            Vec::<u8>::new()
        },
        field_sep: "".to_owned(),
        ctx_field_sep: ((*opts).field_context_sep).to_owned(),
        fmt: fmt,
        json: (*opts).json,
        only_matching: (*opts).only_matching,
        vimgrep: (*opts).vimgrep,
        heading: heading,
        ctx_sep_on: ctx_sep_on,
        ctx_sep: ctx_sep.to_owned(),
        with_filename: (*opts).with_filename,
        invert: (*opts).invert,
        word: ((*opts).word && !(query_no_unicode(&(*opts)))),
        ignore_case: (*opts).ignore_case,
        fixed: (*opts).fixed,
        no_unicode: (*opts).no_unicode,
        replace: None,
        query: "".to_owned(),
        patterns: Vec::<String>::new(),
    };
    if let Shape::Context = (shape) {
        paint.path = shown_path_bytes(path, (*opts).path_separator);
        paint.field_sep = ((*opts).field_sep).to_owned();
        paint.replace = match (*opts).replace.clone() {
            Some(t) => Some((t).to_owned()),
            None => None,
        };
        if (*opts).invert {
            paint.patterns = Vec::<String>::with_capacity(((*opts).patterns).len());
            for i in 0..((*opts).patterns).len() {
                (paint.patterns).push((((*opts).patterns)[i]).to_owned());
            }
            paint.query = ((*opts).query).to_owned();
        };
    };
    paint.clone()
}

// apps/bgrep/output/context.blood:65
#[derive(Clone, Debug, PartialEq)]
pub struct WindowLine {
    pub number: usize,
    pub offset: usize,
    pub text: Bytes,
    pub matched: bool,
    pub subs: Vec<Submatch>,
}

// apps/bgrep/output/context.blood:76
#[derive(Clone, Debug, PartialEq)]
pub struct Ctx {
    pub before: usize,
    pub after: usize,
    pub ring: Vec<WindowLine>,
    pub head: usize,
    pub count: usize,
    pub match_in_ring: usize,
    pub last_printed: usize,
    pub last_match: usize,
    pub printed_any: bool,
    pub started: bool,
    pub matched_lines: usize,
    pub matches: usize,
    pub last_end: usize,
    pub last_printed_end: usize,
}

// apps/bgrep/output/context.blood:93
pub fn Ctx_new(mut before: usize, mut after: usize) -> Ctx {
    let mut ring: Vec<WindowLine> = if (before > 0) {
        Vec::<WindowLine>::with_capacity(if (before <= 64usize) {
            (before + 2usize)
        } else {
            66usize
        })
    } else {
        Vec::<WindowLine>::new()
    };
    Ctx {
        before: before,
        after: after,
        ring: ring.clone(),
        head: 0,
        count: 0,
        match_in_ring: 0,
        last_printed: 0,
        last_match: 0,
        printed_any: false,
        started: false,
        matched_lines: 0,
        matches: 0,
        last_end: 0,
        last_printed_end: 0,
    }
}

// apps/bgrep/output/context.blood:99
pub fn Ctx_begin_file(mut c: &mut Ctx) -> () {
    (*c).head = 0;
    (*c).count = 0;
    (*c).match_in_ring = 0;
    (*c).last_printed = 0;
    (*c).last_match = 0;
    (*c).started = false;
    (*c).matched_lines = 0;
    (*c).matches = 0;
    (*c).last_end = 0;
    (*c).last_printed_end = 0;
}

// apps/bgrep/output/context.blood:112
pub fn make_inv_probe_opts(mut paint: &Paint) -> Options {
    let mut probe_opts: Options = Options_new();
    probe_opts.ignore_case = (*paint).ignore_case;
    probe_opts.word = (*paint).word;
    probe_opts.crlf = (*paint).fmt.crlf;
    probe_opts.fixed = (*paint).fixed;
    probe_opts.no_unicode = (*paint).no_unicode;
    probe_opts.query = ((*paint).query).to_owned();
    let mut pats: Vec<String> = Vec::<String>::with_capacity(((*paint).patterns).len());
    for i in 0..((*paint).patterns).len() {
        (pats).push((((*paint).patterns)[i]).to_owned());
    }
    probe_opts.patterns = pats.clone();
    probe_opts.replace = match (*paint).replace.clone() {
        Some(t) => Some((t).to_owned()),
        None => None,
    };
    probe_opts.clone()
}

// apps/bgrep/output/context.blood:130
pub fn emit_window_line(
    mut out: &mut Bytes,
    mut paint: &Paint,
    mut e: &Engine,
    mut number: usize,
    mut offset: usize,
    mut text: &[u8],
    mut matched: bool,
    mut subs: &[Submatch],
    mut printed_any: bool,
    mut last_printed: usize,
    mut last_printed_end: usize,
    mut started: bool,
) -> () {
    let mut kind: LineKind = if matched {
        LineKind::Match
    } else {
        LineKind::Context
    };
    let mut need_inv_ctx_subs: bool = (((*paint).invert && !(matched))
        && (((((*paint).json || (*paint).only_matching)
            || (matches!((*paint).replace, Some(_))))
            || (*paint).fmt.color)
            || (*paint).fmt.show_col));
    if (*paint).json {
        let mut jpath: &[u8] = if (((*paint).raw_path).len() > 0) {
            ((*paint).raw_path).as_slice()
        } else {
            ((*paint).path).as_slice()
        };
        if !(started) {
            json_begin(&mut (*out), jpath);
        };
        if need_inv_ctx_subs {
            let mut sc: Scan = match (|| -> Result<_, Errno> {
                Ok({
                    (scan_block(
                        text,
                        &(make_inv_probe_opts(&(*paint))),
                        &(*e),
                        Some(1),
                        true,
                    ))?
                })
            })() {
                Ok(value) => value,
                Err(Errno { .. }) => Scan {
                    lines: vec![],
                    binary: false,
                },
            };
            let mut csubs: &[Submatch] = if ((sc.lines).len() > 0) {
                (((sc.lines)[0]).matches).as_slice()
            } else {
                subs
            };
            json_line_record(
                &mut (*out),
                jpath,
                (*paint).fmt.show_line,
                number,
                offset,
                text,
                &(csubs),
                kind,
                &((*paint).replace),
                &(*e),
            );
        } else {
            json_line_record(
                &mut (*out),
                jpath,
                (*paint).fmt.show_line,
                number,
                offset,
                text,
                &(subs),
                kind,
                &((*paint).replace),
                &(*e),
            );
        };
    } else {
        if (*paint).heading && !(started) {
            push_heading(
                &mut (*out),
                &(((*paint).path).as_slice()),
                (*paint).fmt,
                (*paint).with_filename,
                heading_gap(printed_any),
            );
        } else if printed_any
            && (((last_printed == 0) && !((*paint).heading))
                || ((last_printed > 0) && (offset > last_printed_end)))
        {
            let mut sep: Option<String> = if (*paint).ctx_sep_on {
                Some(((*paint).ctx_sep).to_owned())
            } else {
                None
            };
            push_context_sep(&mut (*out), &(sep), (*paint).fmt);
        };
        if need_inv_ctx_subs {
            let mut sc: Scan = match (|| -> Result<_, Errno> {
                Ok({
                    (scan_block(
                        text,
                        &(make_inv_probe_opts(&(*paint))),
                        &(*e),
                        Some(1),
                        true,
                    ))?
                })
            })() {
                Ok(value) => value,
                Err(Errno { .. }) => Scan {
                    lines: vec![],
                    binary: false,
                },
            };
            let mut csubs: &[Submatch] = if ((sc.lines).len() > 0) {
                (((sc.lines)[0]).matches).as_slice()
            } else {
                subs
            };
            if (*paint).only_matching && (csubs.len() > 0) {
                push_only_matching(
                    &mut (*out),
                    &(((*paint).path).as_slice()),
                    number,
                    offset,
                    text,
                    &(csubs),
                    kind,
                    &((*paint).field_sep),
                    (*paint).fmt,
                    &((*paint).replace),
                    &(*e),
                );
            } else {
                push_prefix_at(
                    &mut (*out),
                    &(((*paint).path).as_slice()),
                    number,
                    first_col(&(csubs)),
                    offset,
                    kind,
                    &((*paint).field_sep),
                    &((*paint).ctx_field_sep),
                    (*paint).fmt,
                );
                push_line_body(
                    &mut (*out),
                    text,
                    &(csubs),
                    kind,
                    (*paint).fmt,
                    &((*paint).replace),
                    &(*e),
                );
            };
        } else if (*paint).only_matching && matched {
            push_only_matching(
                &mut (*out),
                &(((*paint).path).as_slice()),
                number,
                offset,
                text,
                &(subs),
                kind,
                &((*paint).field_sep),
                (*paint).fmt,
                &((*paint).replace),
                &(*e),
            );
        } else if (*paint).vimgrep && matched {
            push_vimgrep_line(
                &mut (*out),
                &(((*paint).path).as_slice()),
                number,
                offset,
                text,
                &(subs),
                kind,
                &((*paint).field_sep),
                (*paint).fmt,
                &((*paint).replace),
                &(*e),
            );
        } else {
            let mut col: Option<usize> = if matched { first_col(&(subs)) } else { None };
            push_prefix_at(
                &mut (*out),
                &(((*paint).path).as_slice()),
                number,
                col,
                offset,
                kind,
                &((*paint).field_sep),
                &((*paint).ctx_field_sep),
                (*paint).fmt,
            );
            push_line_body(
                &mut (*out),
                text,
                &(subs),
                kind,
                (*paint).fmt,
                &(if matched {
                    (*paint).replace.clone()
                } else {
                    None
                }),
                &(*e),
            );
        };
    };
}

// apps/bgrep/output/context.blood:173
pub fn Ctx_decide_with(
    mut c: &mut Ctx,
    mut out: &mut Bytes,
    mut paint: &Paint,
    mut e: &Engine,
) -> Result<(), NotFound> {
    Ok({
        if ((*c).count == 0) {
            return Err(NotFound {});
        };
        let mut idx: usize = (*c).head;
        let mut cap: usize = ((*c).ring).len();
        let mut number: usize = (((*c).ring)[idx]).number;
        let mut offset: usize = (((*c).ring)[idx]).offset;
        let mut matched: bool = (((*c).ring)[idx]).matched;
        if matched && ((*c).match_in_ring > 0) {
            (*c).match_in_ring = ((*c).match_in_ring - 1);
        };
        let mut before_hit: bool = ((*c).match_in_ring > 0);
        (*c).count = ((*c).count - 1);
        (*c).head = if ((*c).count == 0) {
            0
        } else if ((idx + 1) == cap) {
            0
        } else {
            (idx + 1)
        };
        let mut after_hit: bool = ((((*c).last_match > 0) && (number > (*c).last_match))
            && ((number - (*c).last_match) <= (*c).after));
        if ((matched || after_hit) || before_hit) {
            ({
                let a_6 = &c.ring[idx].text.clone();
                let a_8 = &c.ring[idx].subs.clone();
                Ctx_emit_and_record(
                    &mut (*c),
                    &mut (*out),
                    &(*paint),
                    &(*e),
                    number,
                    offset,
                    a_6,
                    matched,
                    a_8,
                )
            })?;
        };
    })
}

// apps/bgrep/output/context.blood:190
pub fn Ctx_emit_and_record(
    mut c: &mut Ctx,
    mut out: &mut Bytes,
    mut paint: &Paint,
    mut e: &Engine,
    mut number: usize,
    mut offset: usize,
    mut text: &[u8],
    mut matched: bool,
    mut subs: &[Submatch],
) -> Result<(), NotFound> {
    Ok({
        emit_window_line(
            &mut (*out),
            &(*paint),
            &(*e),
            number,
            offset,
            text,
            matched,
            &(subs),
            (*c).printed_any,
            (*c).last_printed,
            (*c).last_printed_end,
            (*c).started,
        );
        (*c).started = true;
        if !((*paint).json) {
            (*c).printed_any = true;
        };
        (*c).last_printed = number;
        (*c).last_printed_end = (offset + text.len());
        if matched {
            (*c).last_match = number;
            (*c).matched_lines = ((*c).matched_lines + 1);
            (*c).matches = ((*c).matches + subs.len());
            (*c).last_end = (offset + text.len());
        };
    })
}

// apps/bgrep/output/context.blood:209
pub fn Ctx_push_with(
    mut c: &mut Ctx,
    mut out: &mut Bytes,
    mut paint: &Paint,
    mut e: &Engine,
    mut number: usize,
    mut offset: usize,
    mut text: &[u8],
    mut matched: bool,
    mut subs: &Vec<Submatch>,
) -> Result<(), NotFound> {
    Ok({
        if ((*c).before == 0) {
            let mut after_hit: bool = ((((*c).last_match > 0) && (number > (*c).last_match))
                && ((number - (*c).last_match) <= (*c).after));
            if (matched || after_hit) {
                (Ctx_emit_and_record(
                    &mut (*c),
                    &mut (*out),
                    &(*paint),
                    &(*e),
                    number,
                    offset,
                    text,
                    matched,
                    &((*subs).as_slice()),
                ))?;
            };
            return Ok(());
        };
        if ((*c).count == ((*c).ring).len()) {
            let mut owned: Bytes = Vec::<u8>::with_capacity(text.len());
            (owned).extend_from_slice(text);
            let mut svec: Vec<Submatch> = Vec::<Submatch>::with_capacity((*subs).len());
            for k in 0..(*subs).len() {
                (svec).push(Submatch {
                    start: ((*subs)[k]).start,
                    end: ((*subs)[k]).end,
                });
            }
            ((*c).ring).push(WindowLine {
                number: number,
                offset: offset,
                text: owned.clone(),
                matched: matched,
                subs: svec.clone(),
            });
        } else {
            let mut cap: usize = ((*c).ring).len();
            let mut raw_slot: usize = ((*c).head + (*c).count);
            let mut slot: usize = if (raw_slot >= cap) {
                (raw_slot - cap)
            } else {
                raw_slot
            };
            (((*c).ring)[slot]).number = number;
            (((*c).ring)[slot]).offset = offset;
            ((((*c).ring)[slot]).text).clear();
            ((((*c).ring)[slot]).text).extend_from_slice(text);
            (((*c).ring)[slot]).matched = matched;
            ((((*c).ring)[slot]).subs).clear();
            for k in 0..(*subs).len() {
                ((((*c).ring)[slot]).subs).push(Submatch {
                    start: ((*subs)[k]).start,
                    end: ((*subs)[k]).end,
                });
            }
        };
        (*c).count = ((*c).count + 1);
        if matched {
            (*c).match_in_ring = ((*c).match_in_ring + 1);
        };
        while ((*c).count > (*c).before) {
            (Ctx_decide_with(&mut (*c), &mut (*out), &(*paint), &(*e)))?;
        }
    })
}

// apps/bgrep/output/context.blood:249
pub fn Ctx_stop_at(
    mut c: &mut Ctx,
    mut out: &mut Bytes,
    mut paint: &Paint,
    mut e: &Engine,
    mut owed: usize,
) -> Result<(), NotFound> {
    Ok({
        while ((*c).count > 0) {
            if ((*c).match_in_ring == 0) && ((((*c).ring)[(*c).head]).offset >= owed) {
                (*c).match_in_ring = 1;
            };
            (Ctx_decide_with(&mut (*c), &mut (*out), &(*paint), &(*e)))?;
        }
        (*c).match_in_ring = 0;
    })
}

// apps/bgrep/output/context.blood:258
pub fn Ctx_finish_with(
    mut c: &mut Ctx,
    mut out: &mut Bytes,
    mut paint: &Paint,
    mut e: &Engine,
) -> Result<(), NotFound> {
    Ok({
        while ((*c).count > 0) {
            (Ctx_decide_with(&mut (*c), &mut (*out), &(*paint), &(*e)))?;
        }
    })
}

// apps/bgrep/output/context.blood:267
#[inline]
pub fn ctx_is_idle(mut c: &Ctx, mut first_line: usize) -> bool {
    if ((*c).match_in_ring > 0) {
        return false;
    };
    if ((*c).last_match > 0) {
        if (first_line <= (*c).count) {
            return false;
        };
        let mut oldest: usize = (first_line - (*c).count);
        if (oldest <= sat_add((*c).last_match, (*c).after)) {
            return false;
        };
    };
    true
}

// apps/bgrep/output/context.blood:279
pub fn replace_context_tail(
    mut c: &mut Ctx,
    mut tail: &[u8],
    mut tail_first_line: usize,
    mut tail_base: usize,
) -> () {
    (*c).head = 0;
    (*c).count = 0;
    (*c).match_in_ring = 0;
    let mut at: usize = 0;
    let mut num: usize = tail_first_line;
    let mut slot: usize = 0;
    while (at < tail.len()) && (slot < (*c).before) {
        let mut end: usize = std_bytes_find_byte(&(tail), at, tail.len(), NL);
        let mut full_end: usize = if (end < tail.len()) { (end + 1) } else { end };
        let mut txt: &[u8] = (&(tail)[at..full_end]);
        if (slot == ((*c).ring).len()) {
            let mut owned: Bytes = Vec::<u8>::with_capacity(txt.len());
            (owned).extend_from_slice(txt);
            ((*c).ring).push(WindowLine {
                number: num,
                offset: (tail_base + at),
                text: owned.clone(),
                matched: false,
                subs: Vec::<Submatch>::new(),
            });
        } else {
            (((*c).ring)[slot]).number = num;
            (((*c).ring)[slot]).offset = (tail_base + at);
            ((((*c).ring)[slot]).text).clear();
            ((((*c).ring)[slot]).text).extend_from_slice(txt);
            (((*c).ring)[slot]).matched = false;
            ((((*c).ring)[slot]).subs).clear();
        };
        (*c).count += 1;
        slot += 1;
        at = full_end;
        num += 1;
    }
}

// apps/bgrep/output/context.blood:310
pub fn tail_lines_start(mut data: &[u8], mut want: usize) -> (usize, usize) {
    let mut pos: usize = data.len();
    let mut found: usize = 0;
    while (found < want) && (pos > 0) {
        let mut probe: usize = if ((data)[(pos - 1)] == NL) {
            (pos - 1)
        } else {
            pos
        };
        pos = line_begin(data, probe);
        found += 1;
    }
    (found, pos)
}

// apps/bgrep/output/context.blood:325
pub fn skip_zero_hit_context(
    mut c: &mut Ctx,
    mut part: &[u8],
    mut line_no: &mut usize,
    mut base: usize,
    mut exact_line_no: bool,
) -> bool {
    let mut first_line: usize = (*line_no);
    if ((part.len() == 0) || !(ctx_is_idle(&(*c), first_line))) {
        return false;
    };
    if ((*c).before == 0) {
        if exact_line_no {
            (*line_no) = (first_line + count_byte_avx2(part, NL));
        } else {
            (*line_no) = sat_add(first_line, 2);
        };
        return true;
    };
    let mut pos: usize = part.len();
    let mut found_lines: usize = 0;
    while (found_lines < (*c).before) && (pos > 0) {
        let mut probe: usize = if ((part)[(pos - 1)] == NL) {
            (pos - 1)
        } else {
            pos
        };
        pos = line_begin(part, probe);
        found_lines += 1;
    }
    if (found_lines < (*c).before) {
        return false;
    };
    if !(exact_line_no) && (pos == 0) {
        return false;
    };
    let mut tail_first_line: usize = if exact_line_no {
        let mut nl_total: usize = count_byte_avx2(part, NL);
        let mut total_lines: usize = if ((part)[(part.len() - 1)] == NL) {
            nl_total
        } else {
            (nl_total + 1)
        };
        (*line_no) = (first_line + nl_total);
        (first_line + (total_lines - (*c).before))
    } else {
        let mut tf: usize = sat_add(first_line, 1);
        (*line_no) = sat_add(tf, (*c).before);
        tf
    };
    replace_context_tail(
        &mut (*c),
        &(&(part)[pos..part.len()]),
        tail_first_line,
        (base + pos),
    );
    true
}

// apps/bgrep/output/context.blood:367
pub fn feed_lines(
    mut c: &mut Ctx,
    mut out: &mut Bytes,
    mut paint: &Paint,
    mut e: &Engine,
    mut data: &[u8],
    mut scan: &Scan,
    mut first_line: usize,
    mut base: usize,
    mut last_line: usize,
) -> Result<(), NotFound> {
    Ok({
        let mut k: usize = 0;
        let mut at: usize = 0;
        let mut number: usize = first_line;
        while (at < data.len()) {
            if (last_line > 0) && (number > last_line) {
                break;
            };
            if ctx_is_idle(&(*c), number) {
                if (k < ((*scan).lines).len()) {
                    let mut lm_start: usize = (((*scan).lines)[k]).start;
                    let mut next_num: usize = ((first_line - 1) + (((*scan).lines)[k]).number);
                    if (lm_start > at) {
                        if ((*c).before == 0) {
                            (*c).head = 0;
                            (*c).count = 0;
                            at = lm_start;
                            number = next_num;
                            continue;
                        };
                        let (found_b, rel_off) =
                            tail_lines_start(&(&(data)[at..lm_start]), (*c).before);
                        if (rel_off > 0) {
                            (*c).head = 0;
                            (*c).count = 0;
                            at = (at + rel_off);
                            number = (next_num - found_b);
                            continue;
                        };
                    };
                } else {
                    if ((*c).before == 0) {
                        break;
                    };
                    if (last_line > 0) {
                        break;
                    };
                    let (found_b, rel_off) =
                        tail_lines_start(&(&(data)[at..data.len()]), (*c).before);
                    if (rel_off > 0) {
                        let mut skipped_nl: usize = if ((*paint).fmt.show_line || (*paint).json) {
                            count_byte_avx2(&(&(data)[at..(at + rel_off)]), NL)
                        } else {
                            sat_add(found_b, 2)
                        };
                        (*c).head = 0;
                        (*c).count = 0;
                        at = (at + rel_off);
                        number = sat_add(number, skipped_nl);
                        continue;
                    };
                };
            };
            let mut end: usize = std_bytes_find_byte(&(data), at, data.len(), NL);
            let mut full_end: usize = if (end < data.len()) { (end + 1) } else { end };
            let mut local: usize = ((number - first_line) + 1);
            let mut text: &[u8] = (&(data)[at..full_end]);
            if (k < ((*scan).lines).len()) && ((((*scan).lines)[k]).number == local) {
                (Ctx_push_with(
                    &mut (*c),
                    &mut (*out),
                    &(*paint),
                    &(*e),
                    number,
                    (base + at),
                    text,
                    true,
                    &((((*scan).lines)[k]).matches),
                ))?;
                k = (k + 1);
            } else {
                let mut none: Vec<Submatch> = Vec::<Submatch>::new();
                (Ctx_push_with(
                    &mut (*c),
                    &mut (*out),
                    &(*paint),
                    &(*e),
                    number,
                    (base + at),
                    text,
                    false,
                    &(none),
                ))?;
            };
            if (full_end == end) && (end == data.len()) {
                break;
            };
            at = full_end;
            number = (number + 1);
        }
    })
}

// apps/bgrep/output/context.blood:432
pub fn feed_records(
    mut c: &mut Ctx,
    mut out: &mut Bytes,
    mut paint: &Paint,
    mut e: &Engine,
    mut data: &[u8],
    mut scan: &Scan,
    mut first_line: usize,
    mut base: usize,
    mut last_line: usize,
) -> Result<(), NotFound> {
    Ok({
        let mut term: u8 = (*paint).fmt.term;
        let mut k: usize = 0;
        let mut at: usize = 0;
        let mut number: usize = first_line;
        while (at < data.len()) {
            if (last_line > 0) && (number > last_line) {
                break;
            };
            let mut end: usize = std_bytes_find_byte(&(data), at, data.len(), term);
            let mut full_end: usize = if (end < data.len()) { (end + 1) } else { end };
            let mut local: usize = ((number - first_line) + 1);
            let mut text: &[u8] = (&(data)[at..full_end]);
            if (k < ((*scan).lines).len()) && ((((*scan).lines)[k]).number == local) {
                (Ctx_push_with(
                    &mut (*c),
                    &mut (*out),
                    &(*paint),
                    &(*e),
                    number,
                    (base + at),
                    text,
                    true,
                    &((((*scan).lines)[k]).matches),
                ))?;
                k = (k + 1);
            } else {
                let mut none: Vec<Submatch> = Vec::<Submatch>::new();
                (Ctx_push_with(
                    &mut (*c),
                    &mut (*out),
                    &(*paint),
                    &(*e),
                    number,
                    (base + at),
                    text,
                    false,
                    &(none),
                ))?;
            };
            if (full_end == end) && (end == data.len()) {
                break;
            };
            at = full_end;
            number = (number + 1);
        }
    })
}
