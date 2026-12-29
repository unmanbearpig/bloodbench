// Ported from apps/bgrep/output/render.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/output/render.blood:5
pub fn json_begin(mut out: &mut Bytes, mut path: &[u8]) -> () {
    (*out).extend_from_slice(("{\"type\":\"begin\",\"data\":{\"path\":").as_bytes());
    json_data(&mut (*out), path);
    (*out).extend_from_slice(("}}\n").as_bytes());
}

// apps/bgrep/output/render.blood:11
pub fn json_line_record_impl(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut show_line: bool,
    mut number: usize,
    mut offset: usize,
    mut text: &[u8],
    mut subs: &[Submatch],
    mut kind: LineKind,
    mut replace: &Option<String>,
    mut e: &Engine,
    mut whole_text: bool,
) -> () {
    (*out).extend_from_slice(("{\"type\":").as_bytes());
    let mut tag: String = if let LineKind::Match = (kind) {
        "\"match\"".to_owned()
    } else {
        "\"context\"".to_owned()
    };
    (*out).extend_from_slice((tag).as_bytes());
    (*out).extend_from_slice((",\"data\":{\"path\":").as_bytes());
    json_data(&mut (*out), path);
    (*out).extend_from_slice((",\"lines\":").as_bytes());
    json_data(&mut (*out), text);
    (*out).extend_from_slice((",\"line_number\":").as_bytes());
    if show_line {
        push_num(&mut (*out), number);
    } else {
        (*out).extend_from_slice(("null").as_bytes());
    };
    (*out).extend_from_slice((",\"absolute_offset\":").as_bytes());
    push_num(&mut (*out), offset);
    (*out).extend_from_slice((",\"submatches\":[").as_bytes());
    let mut body: &[u8] = if whole_text {
        text
    } else {
        (&(text)[0..line_body_len(text)])
    };
    let mut caps: Vec<rx_Captures> = match (*replace).clone() {
        Some(tpl) => {
            if (subs.len() > 0) {
                line_captures_for(body, &(tpl), &(*e))
            } else {
                Vec::<rx_Captures>::new()
            }
        }
        None => Vec::<rx_Captures>::new(),
    };
    let mut rep: Bytes = Vec::<u8>::new();
    let mut pcre_cur: PcreReplayCursor = PcreReplayCursor {
        pos: 0,
        has_last_ne: false,
        last_ne_end: 0,
    };
    for k in 0..subs.len() {
        let mut sm: Submatch = (subs)[k];
        if (k > 0) {
            (*out).push(b',');
        };
        (*out).extend_from_slice(("{\"match\":").as_bytes());
        json_data(&mut (*out), &(&(text)[sm.start..sm.end]));
        if let Some(tpl) = ((*replace).clone()) {
            (rep).clear();
            push_expanded_match_cur(
                &mut (rep),
                body,
                sm,
                k,
                &(caps),
                &(tpl),
                &(*e),
                &mut (pcre_cur),
            );
            (*out).extend_from_slice((",\"replacement\":").as_bytes());
            json_data(&mut (*out), &((rep).as_slice()));
        };
        (*out).extend_from_slice((",\"start\":").as_bytes());
        push_num(&mut (*out), sm.start);
        (*out).extend_from_slice((",\"end\":").as_bytes());
        push_num(&mut (*out), sm.end);
        (*out).push(125u8);
    }
    (*out).extend_from_slice(("]}}\n").as_bytes());
}

// apps/bgrep/output/render.blood:52
pub fn json_line_record(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut show_line: bool,
    mut number: usize,
    mut offset: usize,
    mut text: &[u8],
    mut subs: &[Submatch],
    mut kind: LineKind,
    mut replace: &Option<String>,
    mut e: &Engine,
) -> () {
    json_line_record_impl(
        &mut (*out),
        path,
        show_line,
        number,
        offset,
        text,
        &(subs),
        kind,
        &(*replace),
        &(*e),
        false,
    );
}

// apps/bgrep/output/render.blood:58
pub fn json_line_record_multi(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut show_line: bool,
    mut number: usize,
    mut offset: usize,
    mut text: &[u8],
    mut subs: &[Submatch],
    mut kind: LineKind,
    mut replace: &Option<String>,
    mut e: &Engine,
) -> () {
    json_line_record_impl(
        &mut (*out),
        path,
        show_line,
        number,
        offset,
        text,
        &(subs),
        kind,
        &(*replace),
        &(*e),
        true,
    );
}

// apps/bgrep/output/render.blood:63
pub fn push_json_duration(mut out: &mut Bytes, mut total_ns: usize, mut human_first: bool) -> () {
    let mut secs: usize = (total_ns / 1_000_000_000usize);
    let mut nanos: usize = (total_ns % 1_000_000_000usize);
    if human_first {
        (*out).extend_from_slice(("{\"human\":\"").as_bytes());
        push_stats_secs(&mut (*out), total_ns);
        (*out).extend_from_slice(("s\",\"nanos\":").as_bytes());
        push_num(&mut (*out), nanos);
        (*out).extend_from_slice((",\"secs\":").as_bytes());
        push_num(&mut (*out), secs);
        (*out).push(125u8);
    } else {
        (*out).extend_from_slice(("{\"secs\":").as_bytes());
        push_num(&mut (*out), secs);
        (*out).extend_from_slice((",\"nanos\":").as_bytes());
        push_num(&mut (*out), nanos);
        (*out).extend_from_slice((",\"human\":\"").as_bytes());
        push_stats_secs(&mut (*out), total_ns);
        (*out).extend_from_slice(("s\"}").as_bytes());
    };
}

// apps/bgrep/output/render.blood:86
pub fn push_stats_secs(mut out: &mut Bytes, mut total_ns: usize) -> () {
    let mut secs: usize = (total_ns / 1_000_000_000usize);
    let mut nanos: usize = (total_ns % 1_000_000_000usize);
    let mut usec_raw: usize = ((nanos + 500usize) / 1000usize);
    let mut h_secs: usize = if (usec_raw >= 1_000_000usize) {
        (secs + 1usize)
    } else {
        secs
    };
    let mut h_usec: usize = if (usec_raw >= 1_000_000usize) {
        0usize
    } else {
        usec_raw
    };
    push_num(&mut (*out), h_secs);
    (*out).push(46u8);
    let mut d: usize = 100_000usize;
    while (d >= 1usize) {
        (*out).push(((48usize + ((h_usec / d) % 10usize)) as u8));
        d /= 10usize;
    }
}

// apps/bgrep/output/render.blood:102
pub fn push_human_stats(mut out: &mut Bytes, mut totals: Totals, mut total_ns: usize) -> () {
    (*out).push(NL);
    push_num(&mut (*out), totals.matches);
    (*out).extend_from_slice((" matches\n").as_bytes());
    push_num(&mut (*out), totals.lines);
    (*out).extend_from_slice((" matched lines\n").as_bytes());
    push_num(&mut (*out), totals.matched_files);
    (*out).extend_from_slice((" files contained matches\n").as_bytes());
    push_num(&mut (*out), totals.searches);
    (*out).extend_from_slice((" files searched\n").as_bytes());
    push_num(&mut (*out), totals.bytes_printed);
    (*out).extend_from_slice((" bytes printed\n").as_bytes());
    push_num(&mut (*out), totals.bytes);
    (*out).extend_from_slice((" bytes searched\n").as_bytes());
    push_stats_secs(&mut (*out), totals.elapsed_ns);
    (*out).extend_from_slice((" seconds spent searching\n").as_bytes());
    push_stats_secs(&mut (*out), total_ns);
    (*out).extend_from_slice((" seconds total\n").as_bytes());
}

// apps/bgrep/output/render.blood:124
#[inline]
pub fn elapsed_since(mut start_ns: usize) -> usize {
    if (start_ns == 0) {
        return 0;
    };
    let mut now: usize = std_perf_now_ns();
    if (now >= start_ns) {
        (now - start_ns)
    } else {
        0
    }
}

// apps/bgrep/output/render.blood:131
pub fn json_end_stats(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut searched: usize,
    mut matched_lines: usize,
    mut matches: usize,
    mut binary_offset: Option<usize>,
    mut bytes_printed: usize,
    mut elapsed_ns: usize,
    mut with_match: bool,
) -> () {
    (*out).extend_from_slice(("{\"type\":\"end\",\"data\":{\"path\":").as_bytes());
    json_data(&mut (*out), path);
    (*out).extend_from_slice((",\"binary_offset\":").as_bytes());
    match binary_offset {
        Some(off) => push_num(&mut (*out), off),
        None => (*out).extend_from_slice(("null").as_bytes()),
    };
    (*out).extend_from_slice((",\"stats\":{\"elapsed\":").as_bytes());
    push_json_duration(&mut (*out), elapsed_ns, false);
    (*out).extend_from_slice(
        (if with_match {
            ",\"searches\":1,\"searches_with_match\":1,\"bytes_searched\":".to_owned()
        } else {
            ",\"searches\":1,\"searches_with_match\":0,\"bytes_searched\":".to_owned()
        })
        .as_bytes(),
    );
    push_num(&mut (*out), searched);
    (*out).extend_from_slice((",\"bytes_printed\":").as_bytes());
    push_num(&mut (*out), bytes_printed);
    (*out).extend_from_slice((",\"matched_lines\":").as_bytes());
    push_num(&mut (*out), matched_lines);
    (*out).extend_from_slice((",\"matches\":").as_bytes());
    push_num(&mut (*out), matches);
    (*out).extend_from_slice(("}}}\n").as_bytes());
}

// apps/bgrep/output/render.blood:155
pub fn push_only_matching(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut number: usize,
    mut offset: usize,
    mut text: &[u8],
    mut subs: &[Submatch],
    mut kind: LineKind,
    mut field_sep: &str,
    mut fmt: Format,
    mut replace: &Option<String>,
    mut e: &Engine,
) -> () {
    if (subs.len() == 0) {
        push_prefix_at(
            &mut (*out),
            path,
            number,
            None,
            offset,
            kind,
            field_sep,
            field_sep,
            fmt,
        );
        push_line_body(&mut (*out), text, &(subs), kind, fmt, &(None), &(*e));
        return ();
    };
    let mut body: &[u8] = (&(text)[0..line_body_len_opt(text, fmt)]);
    let mut caps: Vec<rx_Captures> = match (*replace).clone() {
        Some(tpl) => line_captures_for(body, &(tpl), &(*e)),
        None => Vec::<rx_Captures>::new(),
    };
    let mut tmp: Bytes = Vec::<u8>::new();
    let mut rep_pos: usize = 0;
    let mut prev_end: usize = 0;
    let mut pcre_cur: PcreReplayCursor = PcreReplayCursor {
        pos: 0,
        has_last_ne: false,
        last_ne_end: 0,
    };
    for k in 0..subs.len() {
        let mut sm: Submatch = (subs)[k];
        let mut mcol: bool = Format_has_match_color(fmt);
        match (*replace).clone() {
            Some(tpl) => {
                if (sm.start > prev_end) {
                    rep_pos += (sm.start - prev_end);
                };
                let mut start_pos: usize = rep_pos;
                (tmp).clear();
                push_expanded_match_cur(
                    &mut (tmp),
                    body,
                    sm,
                    k,
                    &(caps),
                    &(tpl),
                    &(*e),
                    &mut (pcre_cur),
                );
                rep_pos += (tmp).len();
                prev_end = sm.end;
                push_prefix_at(
                    &mut (*out),
                    path,
                    number,
                    Some((start_pos + 1)),
                    (offset + start_pos),
                    kind,
                    field_sep,
                    field_sep,
                    fmt,
                );
                let mut tout: &[u8] = if fmt.trim {
                    ltrim_ascii_ws(&((tmp).as_slice()))
                } else {
                    (tmp).as_slice()
                };
                if let Some(max_col) = (fmt.max_columns) {
                    if (tout.len() > max_col) {
                        if fmt.max_columns_preview {
                            let mut tv: &[u8] = tout;
                            let mut cut: usize = preview_cut_pos(tv, max_col);
                            if mcol && (cut > 0) {
                                push_color_open(&mut (*out), fmt.colors.matched);
                            };
                            (*out).extend_from_slice(&(&(tv)[0..cut]));
                            if mcol && (cut > 0) {
                                (*out).extend_from_slice((ANSI_RESET).as_bytes());
                            };
                            (*out).extend_from_slice((" [... 0 more matches]").as_bytes());
                        } else {
                            (*out).extend_from_slice(("[Omitted long matching line]").as_bytes());
                        };
                    } else if (tout.len() > 0) {
                        if mcol {
                            push_color_open(&mut (*out), fmt.colors.matched);
                        };
                        (*out).extend_from_slice(tout);
                        if mcol {
                            (*out).extend_from_slice((ANSI_RESET).as_bytes());
                        };
                    };
                } else if (tout.len() > 0) {
                    if mcol {
                        push_color_open(&mut (*out), fmt.colors.matched);
                    };
                    (*out).extend_from_slice(tout);
                    if mcol {
                        (*out).extend_from_slice((ANSI_RESET).as_bytes());
                    };
                };
            }
            None => {
                push_prefix_at(
                    &mut (*out),
                    path,
                    number,
                    Some((sm.start + 1)),
                    (offset + sm.start),
                    kind,
                    field_sep,
                    field_sep,
                    fmt,
                );
                let mut span: &[u8] = if fmt.trim {
                    ltrim_ascii_ws(&(&(text)[sm.start..sm.end]))
                } else {
                    (&(text)[sm.start..sm.end])
                };
                if let Some(max_col) = (fmt.max_columns) {
                    if (span.len() > max_col) {
                        if fmt.max_columns_preview {
                            let mut cut: usize = preview_cut_pos(span, max_col);
                            if mcol && (cut > 0) {
                                push_color_open(&mut (*out), fmt.colors.matched);
                            };
                            (*out).extend_from_slice(&(&(span)[0..cut]));
                            if mcol && (cut > 0) {
                                (*out).extend_from_slice((ANSI_RESET).as_bytes());
                            };
                            (*out).extend_from_slice((" [... 0 more matches]").as_bytes());
                        } else {
                            (*out).extend_from_slice(("[Omitted long matching line]").as_bytes());
                        };
                    } else if (span.len() > 0) {
                        if mcol {
                            push_color_open(&mut (*out), fmt.colors.matched);
                        };
                        (*out).extend_from_slice(span);
                        if mcol {
                            (*out).extend_from_slice((ANSI_RESET).as_bytes());
                        };
                    };
                } else if (span.len() > 0) {
                    if mcol {
                        push_color_open(&mut (*out), fmt.colors.matched);
                    };
                    (*out).extend_from_slice(span);
                    if mcol {
                        (*out).extend_from_slice((ANSI_RESET).as_bytes());
                    };
                };
            }
        };
        push_line_term(&mut (*out), fmt);
    }
}

// apps/bgrep/output/render.blood:238
pub fn first_col(mut subs: &[Submatch]) -> Option<usize> {
    if (subs.len() > 0) {
        Some((((subs)[0]).start + 1))
    } else {
        None
    }
}

// apps/bgrep/output/render.blood:242
#[derive(Clone, Debug, PartialEq)]
pub struct VimgrepReplaced {
    pub rendered: Bytes,
    pub rep_subs: Vec<Submatch>,
    pub adj_subs: Vec<Submatch>,
    pub cut: usize,
    pub omitted: bool,
}

// apps/bgrep/output/render.blood:250
#[derive(Clone, Debug, PartialEq)]
pub struct VimgrepPlain {
    pub cut: usize,
    pub omitted: bool,
    pub vshift: Vec<Submatch>,
}

// apps/bgrep/output/render.blood:256
pub fn vimgrep_trim_cut(mut text: &[u8], mut fmt: Format) -> usize {
    let mut body_end: usize = line_body_len_opt(text, fmt);
    let mut cut: usize = 0;
    if fmt.trim {
        while (cut < body_end) && is_trim_ws((text)[cut]) {
            cut += 1;
        }
    };
    cut
}

// apps/bgrep/output/render.blood:265
pub fn shift_submatches(mut subs: &[Submatch], mut cut: usize) -> Vec<Submatch> {
    let mut shifted: Vec<Submatch> = Vec::<Submatch>::with_capacity(subs.len());
    for k in 0..subs.len() {
        let mut s: usize = if (((subs)[k]).start > cut) {
            (((subs)[k]).start - cut)
        } else {
            0
        };
        let mut e2: usize = if (((subs)[k]).end > cut) {
            (((subs)[k]).end - cut)
        } else {
            0
        };
        (shifted).push(Submatch { start: s, end: e2 });
    }
    shifted.clone()
}

// apps/bgrep/output/render.blood:275
pub fn prep_vimgrep_replaced(
    mut body: &[u8],
    mut suffix: &[u8],
    mut subs: &[Submatch],
    mut fmt: Format,
    mut tpl: &str,
    mut e: &Engine,
) -> VimgrepReplaced {
    let mut caps: Vec<rx_Captures> = line_captures_for(body, tpl, &(*e));
    let (mut rendered, rep_subs) = replace_line_with_spans(body, &(subs), &(caps), tpl, &(*e));
    if (suffix.len() > 0) {
        (rendered).extend_from_slice(suffix);
    };
    let mut rv_all: &[u8] = (rendered).as_slice();
    let mut cut: usize = vimgrep_trim_cut(rv_all, fmt);
    let mut adj_subs: Vec<Submatch> = shift_submatches(&((rep_subs).as_slice()), cut);
    let mut omitted: bool = exceeds_max_cols(&(&(rv_all)[cut..rv_all.len()]), fmt.max_columns);
    VimgrepReplaced {
        rendered: rendered.clone(),
        rep_subs: rep_subs.clone(),
        adj_subs: adj_subs.clone(),
        cut: cut,
        omitted: omitted,
    }
}

// apps/bgrep/output/render.blood:286
pub fn prep_vimgrep_plain(mut text: &[u8], mut subs: &[Submatch], mut fmt: Format) -> VimgrepPlain {
    let mut cut: usize = vimgrep_trim_cut(text, fmt);
    let mut omitted: bool = exceeds_max_cols(&(&(text)[cut..text.len()]), fmt.max_columns);
    let mut vshift: Vec<Submatch> = if omitted && fmt.max_columns_preview {
        shift_submatches(&(subs), cut)
    } else {
        Vec::<Submatch>::new()
    };
    VimgrepPlain {
        cut: cut,
        omitted: omitted,
        vshift: vshift.clone(),
    }
}

// apps/bgrep/output/render.blood:299
pub fn push_vimgrep_omitted(
    mut out: &mut Bytes,
    mut vtext: &[u8],
    mut vsubs: &[Submatch],
    mut match_count: usize,
    mut kind: LineKind,
    mut fmt: Format,
) -> () {
    if fmt.max_columns_preview {
        if let Some(max_col) = (fmt.max_columns) {
            let mut body: &[u8] = (&(vtext)[0..line_body_len_opt(vtext, fmt)]);
            push_preview_body(&mut (*out), body, &(vsubs), kind, fmt, max_col);
        };
    } else {
        push_omitted_line(&mut (*out), kind, match_count, fmt);
    };
}

// apps/bgrep/output/render.blood:310
pub fn push_vimgrep_replaced_body(
    mut out: &mut Bytes,
    mut rv: &[u8],
    mut suffix: &[u8],
    mut asm: Submatch,
    mut adj_subs: &[Submatch],
    mut omitted: bool,
    mut kind: LineKind,
    mut fmt: Format,
) -> () {
    if omitted {
        push_vimgrep_omitted(&mut (*out), rv, &(adj_subs), adj_subs.len(), kind, fmt);
    } else if Format_has_match_color(fmt) && (asm.end > asm.start) {
        if (asm.start > 0) {
            (*out).extend_from_slice(&(&(rv)[0..asm.start]));
        };
        push_color_open(&mut (*out), fmt.colors.matched);
        (*out).extend_from_slice(&(&(rv)[asm.start..asm.end]));
        (*out).extend_from_slice((ANSI_RESET).as_bytes());
        if (asm.end < rv.len()) {
            (*out).extend_from_slice(&(&(rv)[asm.end..rv.len()]));
        };
        finish_line_nl(&mut (*out), suffix, fmt);
    } else {
        (*out).extend_from_slice(rv);
        finish_line_nl(&mut (*out), suffix, fmt);
    };
}

// apps/bgrep/output/render.blood:326
pub fn push_vimgrep_plain_body(
    mut out: &mut Bytes,
    mut text: &[u8],
    mut vtext: &[u8],
    mut subs: &[Submatch],
    mut k: usize,
    mut vsubs: &[Submatch],
    mut omitted: bool,
    mut kind: LineKind,
    mut fmt: Format,
    mut e: &Engine,
) -> () {
    if omitted {
        push_vimgrep_omitted(&mut (*out), vtext, &(vsubs), subs.len(), kind, fmt);
    } else {
        push_line_body(
            &mut (*out),
            text,
            &(&(subs)[k..(k + 1)]),
            kind,
            fmt,
            &(None),
            &(*e),
        );
    };
}

// apps/bgrep/output/render.blood:336
pub fn push_vimgrep_line(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut number: usize,
    mut offset: usize,
    mut text: &[u8],
    mut subs: &[Submatch],
    mut kind: LineKind,
    mut field_sep: &str,
    mut fmt: Format,
    mut replace: &Option<String>,
    mut e: &Engine,
) -> () {
    if (subs.len() == 0) {
        push_prefix_at(
            &mut (*out),
            path,
            number,
            None,
            offset,
            kind,
            field_sep,
            field_sep,
            fmt,
        );
        push_line_body(&mut (*out), text, &(subs), kind, fmt, &(*replace), &(*e));
        return ();
    };
    match (*replace).clone() {
        Some(tpl) => {
            let mut body: &[u8] = (&(text)[0..line_body_len_opt(text, fmt)]);
            let mut suffix: &[u8] = (&(text)[body.len()..text.len()]);
            let mut prep: VimgrepReplaced =
                prep_vimgrep_replaced(body, suffix, &(subs), fmt, &(tpl), &(*e));
            let mut rv_all: &[u8] = (prep.rendered).as_slice();
            let mut rv: &[u8] = (&(rv_all)[prep.cut..rv_all.len()]);
            let mut adj_subs: &[Submatch] = (prep.adj_subs).as_slice();
            for k in 0..subs.len() {
                let mut rsm: Submatch = (prep.rep_subs)[k];
                push_prefix_at(
                    &mut (*out),
                    path,
                    number,
                    Some((rsm.start + 1)),
                    (offset + rsm.start),
                    kind,
                    field_sep,
                    field_sep,
                    fmt,
                );
                push_vimgrep_replaced_body(
                    &mut (*out),
                    rv,
                    suffix,
                    (adj_subs)[k],
                    &(adj_subs),
                    prep.omitted,
                    kind,
                    fmt,
                );
            }
        }
        None => {
            let mut prep: VimgrepPlain = prep_vimgrep_plain(text, &(subs), fmt);
            let mut vtext: &[u8] = (&(text)[prep.cut..text.len()]);
            let mut vsubs: &[Submatch] = (prep.vshift).as_slice();
            for k in 0..subs.len() {
                let mut sm: Submatch = (subs)[k];
                push_prefix_at(
                    &mut (*out),
                    path,
                    number,
                    Some((sm.start + 1)),
                    (offset + sm.start),
                    kind,
                    field_sep,
                    field_sep,
                    fmt,
                );
                push_vimgrep_plain_body(
                    &mut (*out),
                    text,
                    vtext,
                    &(subs),
                    k,
                    &(vsubs),
                    prep.omitted,
                    kind,
                    fmt,
                    &(*e),
                );
            }
        }
    };
}

// apps/bgrep/output/render.blood:372
#[inline]
pub fn seg_visible(mut seg: &[u8], mut vis: bool) -> usize {
    if vis {
        stats_visible_len(seg, true)
    } else {
        seg.len()
    }
}

// apps/bgrep/output/render.blood:379
pub fn push_vimgrep_line_live(
    mut sink: &mut Bytes,
    mut path: &[u8],
    mut number: usize,
    mut offset: usize,
    mut text: &[u8],
    mut subs: &[Submatch],
    mut kind: LineKind,
    mut field_sep: &str,
    mut fmt: Format,
    mut replace: &Option<String>,
    mut e: &Engine,
    mut track_visible: bool,
) -> Result<usize, Errno> {
    Ok({
        let mut vis: bool = (track_visible && fmt.color);
        let mut emitted: usize = 0;
        if (subs.len() == 0) {
            let mut bp: usize = (*sink).len();
            push_prefix_at(
                &mut (*sink),
                path,
                number,
                None,
                offset,
                kind,
                field_sep,
                field_sep,
                fmt,
            );
            emitted += seg_visible(&(&((*sink).as_slice())[bp..(*sink).len()]), vis);
            let mut bb: usize = (*sink).len();
            push_line_body(&mut (*sink), text, &(subs), kind, fmt, &(*replace), &(*e));
            emitted += seg_visible(&(&((*sink).as_slice())[bb..(*sink).len()]), vis);
            if ((*sink).len() >= OUT_CHUNK) {
                (flush(&mut (*sink)))?;
            };
            return Ok(emitted);
        };
        match (*replace).clone() {
            Some(tpl) => {
                let mut body: &[u8] = (&(text)[0..line_body_len_opt(text, fmt)]);
                let mut suffix: &[u8] = (&(text)[body.len()..text.len()]);
                let mut prep: VimgrepReplaced =
                    prep_vimgrep_replaced(body, suffix, &(subs), fmt, &(tpl), &(*e));
                let mut rv_all: &[u8] = (prep.rendered).as_slice();
                let mut rv: &[u8] = (&(rv_all)[prep.cut..rv_all.len()]);
                let mut adj_subs: &[Submatch] = (prep.adj_subs).as_slice();
                for k in 0..subs.len() {
                    let mut rsm: Submatch = (prep.rep_subs)[k];
                    let mut bp: usize = (*sink).len();
                    push_prefix_at(
                        &mut (*sink),
                        path,
                        number,
                        Some((rsm.start + 1)),
                        (offset + rsm.start),
                        kind,
                        field_sep,
                        field_sep,
                        fmt,
                    );
                    emitted += seg_visible(&(&((*sink).as_slice())[bp..(*sink).len()]), vis);
                    let mut bb: usize = (*sink).len();
                    push_vimgrep_replaced_body(
                        &mut (*sink),
                        rv,
                        suffix,
                        (adj_subs)[k],
                        &(adj_subs),
                        prep.omitted,
                        kind,
                        fmt,
                    );
                    emitted += seg_visible(&(&((*sink).as_slice())[bb..(*sink).len()]), vis);
                    if ((*sink).len() >= OUT_CHUNK) {
                        (flush(&mut (*sink)))?;
                    };
                }
            }
            None => {
                if (matches!(fmt.max_columns, None))
                    && !(fmt.color)
                    && !(fmt.trim)
                    && !(fmt.crlf)
                    && (fmt.term == NL)
                {
                    let mut needs_nl: bool =
                        ((text.len() == 0) || ((text)[(text.len() - 1)] != NL));
                    for k in 0..subs.len() {
                        let mut sm: Submatch = (subs)[k];
                        let mut bp: usize = (*sink).len();
                        push_prefix_at(
                            &mut (*sink),
                            path,
                            number,
                            Some((sm.start + 1)),
                            (offset + sm.start),
                            kind,
                            field_sep,
                            field_sep,
                            fmt,
                        );
                        emitted += ((*sink).len() - bp);
                        if (text.len() >= OUT_CHUNK) {
                            (write_bytes(&mut (*sink), text))?;
                        } else {
                            (*sink).extend_from_slice(text);
                        };
                        emitted += text.len();
                        if needs_nl {
                            (*sink).push(NL);
                            emitted += 1;
                        };
                        if ((*sink).len() >= OUT_CHUNK) {
                            (flush(&mut (*sink)))?;
                        };
                    }
                    return Ok(emitted);
                };
                let mut prep: VimgrepPlain = prep_vimgrep_plain(text, &(subs), fmt);
                let mut vtext: &[u8] = (&(text)[prep.cut..text.len()]);
                let mut vsubs: &[Submatch] = (prep.vshift).as_slice();
                for k in 0..subs.len() {
                    let mut sm: Submatch = (subs)[k];
                    let mut bp: usize = (*sink).len();
                    push_prefix_at(
                        &mut (*sink),
                        path,
                        number,
                        Some((sm.start + 1)),
                        (offset + sm.start),
                        kind,
                        field_sep,
                        field_sep,
                        fmt,
                    );
                    emitted += seg_visible(&(&((*sink).as_slice())[bp..(*sink).len()]), vis);
                    let mut bb: usize = (*sink).len();
                    push_vimgrep_plain_body(
                        &mut (*sink),
                        text,
                        vtext,
                        &(subs),
                        k,
                        &(vsubs),
                        prep.omitted,
                        kind,
                        fmt,
                        &(*e),
                    );
                    emitted += seg_visible(&(&((*sink).as_slice())[bb..(*sink).len()]), vis);
                    if ((*sink).len() >= OUT_CHUNK) {
                        (flush(&mut (*sink)))?;
                    };
                }
            }
        };
        emitted
    })
}

// apps/bgrep/output/render.blood:454
pub fn render_vimgrep(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut data: &[u8],
    mut scan: &Scan,
    mut first_line: usize,
    mut base: usize,
    mut field_sep: &str,
    mut fmt: Format,
    mut replace: &Option<String>,
    mut e: &Engine,
) -> () {
    for i in 0..((*scan).lines).len() {
        let mut lm: LineMatch = ((*scan).lines)[i].clone();
        let mut subs: &[Submatch] =
            (&((((*scan).lines)[i]).matches)[0..((((*scan).lines)[i]).matches).len()]);
        push_vimgrep_line(
            &mut (*out),
            path,
            ((first_line - 1) + lm.number),
            (base + lm.start),
            &(&(data)[lm.start..lm.full_end]),
            &(subs),
            LineKind::Match,
            field_sep,
            fmt,
            &(*replace),
            &(*e),
        );
    }
}

// apps/bgrep/output/render.blood:463
pub fn render_human(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut data: &[u8],
    mut scan: &Scan,
    mut first_line: usize,
    mut base: usize,
    mut field_sep: &str,
    mut fmt: Format,
    mut replace: &Option<String>,
    mut e: &Engine,
) -> () {
    if !(fmt.color)
        && !(fmt.null_sep)
        && !(fmt.show_col)
        && !(fmt.show_offset)
        && !(fmt.crlf)
        && (fmt.term == NL)
        && !(fmt.trim)
        && (matches!(fmt.max_columns, None))
        && (matches!((*replace), None))
    {
        let mut base_ln: usize = (first_line - 1);
        for i in 0..((*scan).lines).len() {
            let mut lm: LineMatch = ((*scan).lines)[i].clone();
            emit_human_line(
                &mut (*out),
                path,
                field_sep,
                fmt.show_path,
                fmt.show_line,
                (base_ln + lm.number),
                &(&(data)[lm.start..lm.full_end]),
                fmt.trim,
            );
        }
        return ();
    };
    for i in 0..((*scan).lines).len() {
        let mut lm: LineMatch = ((*scan).lines)[i].clone();
        let mut subs: &[Submatch] =
            (&((((*scan).lines)[i]).matches)[0..((((*scan).lines)[i]).matches).len()]);
        push_match_prefix(
            &mut (*out),
            path,
            ((first_line - 1) + lm.number),
            first_col(&(subs)),
            (base + lm.start),
            field_sep,
            fmt,
        );
        push_line_body(
            &mut (*out),
            &(&(data)[lm.start..lm.full_end]),
            &(subs),
            LineKind::Match,
            fmt,
            &(*replace),
            &(*e),
        );
    }
}

// apps/bgrep/output/render.blood:481
pub fn render_only_at(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut data: &[u8],
    mut scan: &Scan,
    mut first_line: usize,
    mut base: usize,
    mut field_sep: &str,
    mut fmt: Format,
    mut replace: &Option<String>,
    mut e: &Engine,
) -> () {
    for i in 0..((*scan).lines).len() {
        let mut lm: LineMatch = ((*scan).lines)[i].clone();
        let mut subs: &[Submatch] =
            (&((((*scan).lines)[i]).matches)[0..((((*scan).lines)[i]).matches).len()]);
        push_only_matching(
            &mut (*out),
            path,
            ((first_line - 1) + lm.number),
            (base + lm.start),
            &(&(data)[lm.start..lm.full_end]),
            &(subs),
            LineKind::Match,
            field_sep,
            fmt,
            &(*replace),
            &(*e),
        );
    }
}

// apps/bgrep/output/render.blood:490
pub fn render_json_matches(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut show_line: bool,
    mut data: &[u8],
    mut scan: &Scan,
    mut first_line: usize,
    mut base: usize,
    mut replace: &Option<String>,
    mut e: &Engine,
) -> () {
    for i in 0..((*scan).lines).len() {
        let mut lm: LineMatch = ((*scan).lines)[i].clone();
        json_line_record(
            &mut (*out),
            path,
            show_line,
            ((first_line - 1) + lm.number),
            (base + lm.start),
            &(&(data)[lm.start..lm.full_end]),
            &(&((((*scan).lines)[i]).matches)[0..((((*scan).lines)[i]).matches).len()]),
            LineKind::Match,
            &(*replace),
            &(*e),
        );
    }
}

// apps/bgrep/output/render.blood:499
pub fn render_scan_block(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut data: &[u8],
    mut scan: &Scan,
    mut first_line: usize,
    mut base: usize,
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
) -> () {
    let mut shown: Bytes = shown_path_bytes(path, (*opts).path_separator);
    if (*opts).json {
        render_json_matches(
            &mut (*out),
            path,
            (*opts).line_number,
            data,
            &(*scan),
            first_line,
            base,
            &((*opts).replace),
            &(*e),
        );
    } else if (*opts).only_matching {
        render_only_at(
            &mut (*out),
            &((shown).as_slice()),
            data,
            &(*scan),
            first_line,
            base,
            &((*opts).field_sep),
            fmt_for(&(*opts), color),
            &((*opts).replace),
            &(*e),
        );
    } else if (*opts).vimgrep {
        render_vimgrep(
            &mut (*out),
            &((shown).as_slice()),
            data,
            &(*scan),
            first_line,
            base,
            &((*opts).field_sep),
            fmt_for(&(*opts), color),
            &((*opts).replace),
            &(*e),
        );
    } else {
        render_human(
            &mut (*out),
            &((shown).as_slice()),
            data,
            &(*scan),
            first_line,
            base,
            &((*opts).field_sep),
            fmt_for(&(*opts), color),
            &((*opts).replace),
            &(*e),
        );
    };
}

// apps/bgrep/output/render.blood:517
pub fn render_scan_block_live(
    mut sink: &mut Bytes,
    mut path: &[u8],
    mut data: &[u8],
    mut scan: &Scan,
    mut first_line: usize,
    mut base: usize,
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut sink_mode: SinkMode,
) -> Result<usize, Errno> {
    Ok({
        if let SinkMode::Buffer = (sink_mode) {
            let mut b0: usize = (*sink).len();
            render_scan_block(
                &mut (*sink),
                path,
                data,
                &(*scan),
                first_line,
                base,
                &(*opts),
                &(*e),
                color,
            );
            return Ok(if (*opts).stats && !((*opts).json) {
                stats_visible_len(&(&((*sink).as_slice())[b0..(*sink).len()]), color)
            } else {
                ((*sink).len() - b0)
            });
        };
        if (*opts).json {
            let mut emitted: usize = 0;
            for i in 0..((*scan).lines).len() {
                let mut lm: LineMatch = ((*scan).lines)[i].clone();
                let mut subs: &[Submatch] =
                    (&((((*scan).lines)[i]).matches)[0..((((*scan).lines)[i]).matches).len()]);
                emitted += (stream_json_line_record(
                    &mut (*sink),
                    path,
                    (*opts).line_number,
                    ((first_line - 1) + lm.number),
                    (base + lm.start),
                    &(&(data)[lm.start..lm.full_end]),
                    &(subs),
                    &((*opts).replace),
                    &(*e),
                ))?;
                if let SinkMode::LineFlush = (sink_mode)
                    && ((*sink).len() > 0)
                {
                    (flush(&mut (*sink)))?;
                };
            }
            return Ok(emitted);
        };
        if !((*opts).only_matching) && (*opts).vimgrep {
            let mut shown: Bytes = shown_path_bytes(path, (*opts).path_separator);
            let mut fmt: Format = fmt_for(&(*opts), color);
            let mut emitted: usize = 0;
            for i in 0..((*scan).lines).len() {
                let mut lm: LineMatch = ((*scan).lines)[i].clone();
                let mut subs: &[Submatch] =
                    (&((((*scan).lines)[i]).matches)[0..((((*scan).lines)[i]).matches).len()]);
                emitted += (push_vimgrep_line_live(
                    &mut (*sink),
                    &((shown).as_slice()),
                    ((first_line - 1) + lm.number),
                    (base + lm.start),
                    &(&(data)[lm.start..lm.full_end]),
                    &(subs),
                    LineKind::Match,
                    &((*opts).field_sep),
                    fmt,
                    &((*opts).replace),
                    &(*e),
                    (*opts).stats,
                ))?;
                if let SinkMode::LineFlush = (sink_mode)
                    && ((*sink).len() > 0)
                {
                    (flush(&mut (*sink)))?;
                };
            }
            return Ok(emitted);
        };
        let mut b0: usize = (*sink).len();
        render_scan_block(
            &mut (*sink),
            path,
            data,
            &(*scan),
            first_line,
            base,
            &(*opts),
            &(*e),
            color,
        );
        let mut emitted: usize = if (*opts).stats {
            stats_visible_len(&(&((*sink).as_slice())[b0..(*sink).len()]), color)
        } else {
            ((*sink).len() - b0)
        };
        if should_flush(sink_mode, (*sink).len()) {
            (flush(&mut (*sink)))?;
        };
        emitted
    })
}

// apps/bgrep/output/render.blood:555
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PassthruState {
    pub started: bool,
    pub printed_any: bool,
    pub remaining: Option<usize>,
    pub matched_lines: usize,
}

// apps/bgrep/output/render.blood:560
#[inline]
pub fn take_invert_kind(mut pst: &mut PassthruState) -> LineKind {
    if let Some(left) = ((*pst).remaining) {
        if (left == 0) {
            return LineKind::Context;
        };
        (*pst).remaining = Some((left - 1));
    };
    (*pst).matched_lines += 1;
    LineKind::Match
}

// apps/bgrep/output/render.blood:574
pub fn render_passthru_block(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut data: &[u8],
    mut scan: &Scan,
    mut first_line: usize,
    mut base: usize,
    mut opts: &Options,
    mut e: &Engine,
    mut fmt: Format,
    mut stop_at: usize,
    mut pst: &mut PassthruState,
) -> () {
    let mut shown: Bytes = shown_path_bytes(path, (*opts).path_separator);
    let mut lim: usize = if (stop_at < data.len()) {
        stop_at
    } else {
        data.len()
    };
    if (lim == 0) {
        return ();
    };
    let mut k: usize = 0;
    let mut at: usize = 0;
    let mut number: usize = first_line;
    let mut empty_subs: &[Submatch] = &([]);
    while (at < lim) {
        let mut end: usize = std_bytes_find_byte(&(data), at, lim, fmt.term);
        let mut full_end: usize = if (end < lim) { (end + 1) } else { end };
        let mut local: usize = ((number - first_line) + 1);
        let mut text: &[u8] = (&(data)[at..full_end]);
        let mut has_pat: bool =
            ((k < ((*scan).lines).len()) && ((((*scan).lines)[k]).number == local));
        let mut kind: LineKind = if (*opts).invert {
            if has_pat {
                LineKind::Context
            } else {
                take_invert_kind(&mut (*pst))
            }
        } else {
            if has_pat {
                LineKind::Match
            } else {
                LineKind::Context
            }
        };
        let mut sep: String = if let LineKind::Match = (kind) {
            (*opts).field_sep.to_owned()
        } else {
            (*opts).field_context_sep.to_owned()
        };
        if (*opts).json {
            if !((*pst).started) {
                json_begin(&mut (*out), path);
                (*pst).started = true;
            };
            if has_pat {
                let mut subs: &[Submatch] =
                    (&((((*scan).lines)[k]).matches)[0..((((*scan).lines)[k]).matches).len()]);
                json_line_record(
                    &mut (*out),
                    path,
                    (*opts).line_number,
                    number,
                    (base + at),
                    text,
                    &(subs),
                    kind,
                    &((*opts).replace),
                    &(*e),
                );
                k += 1;
            } else {
                json_line_record(
                    &mut (*out),
                    path,
                    (*opts).line_number,
                    number,
                    (base + at),
                    text,
                    &(empty_subs),
                    kind,
                    &(None),
                    &(*e),
                );
            };
        } else {
            if use_heading(&(*opts)) && !((*pst).started) {
                push_heading(
                    &mut (*out),
                    &((shown).as_slice()),
                    fmt,
                    (*opts).with_filename,
                    heading_gap((*pst).printed_any),
                );
                (*pst).started = true;
                (*pst).printed_any = true;
            };
            if has_pat {
                let mut subs: &[Submatch] =
                    (&((((*scan).lines)[k]).matches)[0..((((*scan).lines)[k]).matches).len()]);
                if (*opts).only_matching {
                    push_only_matching(
                        &mut (*out),
                        &((shown).as_slice()),
                        number,
                        (base + at),
                        text,
                        &(subs),
                        kind,
                        &(sep),
                        fmt,
                        &((*opts).replace),
                        &(*e),
                    );
                } else if (*opts).vimgrep {
                    push_vimgrep_line(
                        &mut (*out),
                        &((shown).as_slice()),
                        number,
                        (base + at),
                        text,
                        &(subs),
                        kind,
                        &(sep),
                        fmt,
                        &((*opts).replace),
                        &(*e),
                    );
                } else {
                    push_prefix_at(
                        &mut (*out),
                        &((shown).as_slice()),
                        number,
                        first_col(&(subs)),
                        (base + at),
                        kind,
                        &((*opts).field_sep),
                        &((*opts).field_context_sep),
                        fmt,
                    );
                    push_line_body(
                        &mut (*out),
                        text,
                        &(subs),
                        kind,
                        fmt,
                        &((*opts).replace),
                        &(*e),
                    );
                };
                k += 1;
            } else {
                push_prefix_at(
                    &mut (*out),
                    &((shown).as_slice()),
                    number,
                    None,
                    (base + at),
                    kind,
                    &((*opts).field_sep),
                    &((*opts).field_context_sep),
                    fmt,
                );
                push_line_body(&mut (*out), text, &(empty_subs), kind, fmt, &(None), &(*e));
            };
        };
        if (full_end == end) && (end == lim) {
            break;
        };
        at = full_end;
        number += 1;
    }
}
