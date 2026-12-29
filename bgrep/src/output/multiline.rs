// Ported from apps/bgrep/output/multiline.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/output/multiline.blood:4
pub fn clip_span(
    mut sm: Submatch,
    mut rel_lo: usize,
    mut rel_hi: usize,
    mut include_end_empty: bool,
) -> Option<Submatch> {
    if (sm.start == sm.end) {
        if (sm.start >= rel_lo)
            && (if include_end_empty {
                (sm.start <= rel_hi)
            } else {
                (sm.start < rel_hi)
            })
        {
            Some(Submatch {
                start: (sm.start - rel_lo),
                end: (sm.end - rel_lo),
            })
        } else {
            None
        }
    } else if (sm.end > rel_lo) && (sm.start < rel_hi) {
        let mut lo: usize = if (sm.start > rel_lo) {
            (sm.start - rel_lo)
        } else {
            0
        };
        let mut hi: usize = if (sm.end < rel_hi) {
            (sm.end - rel_lo)
        } else {
            (rel_hi - rel_lo)
        };
        if (hi > lo) {
            Some(Submatch { start: lo, end: hi })
        } else {
            None
        }
    } else {
        None
    }
}

// apps/bgrep/output/multiline.blood:22
pub fn clip_subs_to_line(
    mut block_subs: &[Submatch],
    mut rel_lo: usize,
    mut rel_hi: usize,
) -> Vec<Submatch> {
    let mut out: Vec<Submatch> = Vec::<Submatch>::new();
    for k in 0..block_subs.len() {
        let mut sm: Submatch = (block_subs)[k];
        if (sm.end < rel_lo) {
            continue;
        };
        if (sm.start > rel_hi) {
            break;
        };
        if let Some(c) = (clip_span(sm, rel_lo, rel_hi, true)) {
            (out).push(c);
        };
    }
    out.clone()
}

// apps/bgrep/output/multiline.blood:34
pub fn line_has_span(mut block_subs: &[Submatch], mut rel_lo: usize, mut rel_hi: usize) -> bool {
    for k in 0..block_subs.len() {
        let mut sm: Submatch = (block_subs)[k];
        if (sm.end < rel_lo) {
            continue;
        };
        if (sm.start > rel_hi) {
            break;
        };
        if let Some(_) = (clip_span(sm, rel_lo, rel_hi, false)) {
            return true;
        };
    }
    false
}

// apps/bgrep/output/multiline.blood:46
pub fn line_spans(
    mut block_subs: &[Submatch],
    mut rel_lo: usize,
    mut rel_hi: usize,
) -> Vec<Submatch> {
    let mut out: Vec<Submatch> = Vec::<Submatch>::new();
    for k in 0..block_subs.len() {
        let mut sm: Submatch = (block_subs)[k];
        if (sm.end < rel_lo) {
            continue;
        };
        if (sm.start > rel_hi) {
            break;
        };
        if let Some(c) = (clip_span(sm, rel_lo, rel_hi, false)) {
            (out).push(c);
        };
    }
    out.clone()
}

// apps/bgrep/output/multiline.blood:57
pub fn push_group_sep(mut out: &mut Bytes, mut opts: &Options, mut fmt: Format) -> () {
    push_context_sep(&mut (*out), &((*opts).context_separator), fmt);
}

// apps/bgrep/output/multiline.blood:62
#[inline]
pub fn shown_prefix_path(mut path: &[u8], mut opts: &Options, mut fmt: Format) -> Bytes {
    if fmt.show_path {
        shown_path_bytes(path, (*opts).path_separator)
    } else {
        Vec::<u8>::new()
    }
}

// apps/bgrep/output/multiline.blood:67
pub fn emit_multi_physical_line(
    mut out: &mut Bytes,
    mut shown: &[u8],
    mut ln: usize,
    mut col: Option<usize>,
    mut offset: usize,
    mut text: &[u8],
    mut subs: &[Submatch],
    mut kind: LineKind,
    mut opts: &Options,
    mut fmt: Format,
    mut e: &Engine,
) -> () {
    push_prefix_at(
        &mut (*out),
        shown,
        ln,
        col,
        offset,
        kind,
        &((*opts).field_sep),
        &((*opts).field_context_sep),
        fmt,
    );
    push_line_body(&mut (*out), text, &(subs), kind, fmt, &(None), &(*e));
}

// apps/bgrep/output/multiline.blood:77
pub fn emit_multi_only_block(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut data: &[u8],
    mut blk: &MultiBlock,
    mut opts: &Options,
    mut fmt: Format,
    mut e: &Engine,
    mut allow_whole_fallback: bool,
) -> () {
    let mut chunk: &[u8] = (&(data)[(*blk).start..(*blk).full_end]);
    let mut shown: Bytes = shown_prefix_path(path, &(*opts), fmt);
    if (((*blk).subs).len() == 0) {
        if !(allow_whole_fallback) {
            return ();
        };
        let mut pos: usize = 0;
        let mut ln: usize = (*blk).first_line;
        while (pos < chunk.len()) {
            let mut nl: usize = std_bytes_find_byte(&(chunk), pos, chunk.len(), NL);
            let mut full_end: usize = if (nl < chunk.len()) {
                (nl + 1)
            } else {
                chunk.len()
            };
            let mut no_subs: &[Submatch] = &([]);
            emit_multi_physical_line(
                &mut (*out),
                &((shown).as_slice()),
                ln,
                None,
                ((*blk).start + pos),
                &(&(chunk)[pos..full_end]),
                &(no_subs),
                LineKind::Match,
                &(*opts),
                fmt,
                &(*e),
            );
            if (full_end == nl) && (nl == chunk.len()) {
                break;
            };
            pos = full_end;
            ln += 1;
        }
        return ();
    };
    let mut caps: Vec<rx_Captures> = match (*opts).replace.clone() {
        Some(tpl) => line_captures_for(chunk, &(tpl), &(*e)),
        None => Vec::<rx_Captures>::new(),
    };
    let mut tmp: Bytes = Vec::<u8>::new();
    let mut prev_off: usize = 0;
    let mut cur_ln: usize = (*blk).first_line;
    let mut pcre_cur: PcreReplayCursor = PcreReplayCursor {
        pos: 0,
        has_last_ne: false,
        last_ne_end: 0,
    };
    for k in 0..((*blk).subs).len() {
        let mut sm: Submatch = ((*blk).subs)[k];
        if (sm.start >= prev_off) {
            cur_ln += count_byte_avx2(&(&(chunk)[prev_off..sm.start]), NL);
        } else {
            cur_ln = ((*blk).first_line + count_byte_avx2(&(&(chunk)[0..sm.start]), NL));
        };
        prev_off = sm.start;
        let mut base_ln: usize = cur_ln;
        let mut first_col_val: usize = (sm.start + 1);
        let mut match_off: usize = ((*blk).start + sm.start);
        let mut span_bytes: &[u8] = match (*opts).replace.clone() {
            Some(tpl) => {
                (tmp).clear();
                push_expanded_match_cur(
                    &mut (tmp),
                    chunk,
                    sm,
                    k,
                    &(caps),
                    &(tpl),
                    &(*e),
                    &mut (pcre_cur),
                );
                (tmp).as_slice()
            }
            None => (&(chunk)[sm.start..sm.end]),
        };
        let mut mcol: bool = Format_has_match_color(fmt);
        let mut at: usize = 0;
        let mut seg_idx: usize = 0;
        {
            loop {
                let mut nl: usize = std_bytes_find_byte(&(span_bytes), at, span_bytes.len(), NL);
                let mut seg_end: usize = nl;
                if (*opts).crlf && (seg_end > at) && ((span_bytes)[(seg_end - 1)] == 13u8) {
                    seg_end -= 1;
                };
                let mut seg: &[u8] = if fmt.trim {
                    ltrim_ascii_ws(&(&(span_bytes)[at..seg_end]))
                } else {
                    (&(span_bytes)[at..seg_end])
                };
                if (matches!((*opts).replace, None)) && (sm.end > sm.start) && (seg_end == at) {
                    if (nl >= span_bytes.len()) {
                        break;
                    };
                    at = (nl + 1);
                    seg_idx += 1;
                    continue;
                };
                push_match_prefix(
                    &mut (*out),
                    &((shown).as_slice()),
                    (base_ln + seg_idx),
                    Some(first_col_val),
                    match_off,
                    &((*opts).field_sep),
                    fmt,
                );
                if let Some(max_col) = (fmt.max_columns) {
                    if (seg.len() > max_col) {
                        if fmt.max_columns_preview {
                            let mut cut: usize = preview_cut_pos(seg, max_col);
                            if mcol && (cut > 0) {
                                push_color_open(&mut (*out), fmt.colors.matched);
                            };
                            (*out).extend_from_slice(&(&(seg)[0..cut]));
                            if mcol && (cut > 0) {
                                (*out).extend_from_slice((ANSI_RESET).as_bytes());
                            };
                            (*out).extend_from_slice((" [... 0 more matches]").as_bytes());
                        } else {
                            (*out).extend_from_slice(("[Omitted long matching line]").as_bytes());
                        };
                    } else if (seg.len() > 0) {
                        if mcol {
                            push_color_open(&mut (*out), fmt.colors.matched);
                        };
                        (*out).extend_from_slice(seg);
                        if mcol {
                            (*out).extend_from_slice((ANSI_RESET).as_bytes());
                        };
                    };
                } else if (seg.len() > 0) {
                    if mcol {
                        push_color_open(&mut (*out), fmt.colors.matched);
                    };
                    (*out).extend_from_slice(seg);
                    if mcol {
                        (*out).extend_from_slice((ANSI_RESET).as_bytes());
                    };
                };
                push_line_term(&mut (*out), fmt);
                if (nl >= span_bytes.len()) {
                    break;
                };
                if ((nl + 1) == span_bytes.len()) {
                    break;
                };
                at = (nl + 1);
                seg_idx += 1;
            }
        };
    }
}

// apps/bgrep/output/multiline.blood:175
pub fn emit_multi_vimgrep_block(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut data: &[u8],
    mut blk: &MultiBlock,
    mut opts: &Options,
    mut fmt: Format,
    mut e: &Engine,
) -> () {
    let mut chunk: &[u8] = (&(data)[(*blk).start..(*blk).full_end]);
    let mut shown: Bytes = shown_prefix_path(path, &(*opts), fmt);
    let mut prev_off: usize = 0;
    let mut cur_ln: usize = (*blk).first_line;
    for k in 0..((*blk).subs).len() {
        let mut sm: Submatch = ((*blk).subs)[k];
        if (sm.start >= prev_off) {
            cur_ln += count_byte_avx2(&(&(chunk)[prev_off..sm.start]), NL);
        } else {
            cur_ln = ((*blk).first_line + count_byte_avx2(&(&(chunk)[0..sm.start]), NL));
        };
        prev_off = sm.start;
        let mut ln: usize = cur_ln;
        let mut ls: usize = line_begin(chunk, sm.start);
        let mut nl: usize = std_bytes_find_byte(&(chunk), ls, chunk.len(), NL);
        let mut full_le: usize = if (nl < chunk.len()) {
            (nl + 1)
        } else {
            chunk.len()
        };
        let mut line_slice: &[u8] = (&(chunk)[ls..full_le]);
        let mut rel_lo: usize = (sm.start - ls);
        let mut rel_hi: usize = if (sm.end < nl) {
            (sm.end - ls)
        } else {
            (nl - ls)
        };
        let mut row_sub: Vec<Submatch> = vec![Submatch {
            start: rel_lo,
            end: rel_hi,
        }];
        push_match_prefix(
            &mut (*out),
            &((shown).as_slice()),
            ln,
            Some((rel_lo + 1)),
            ((*blk).start + sm.start),
            &((*opts).field_sep),
            fmt,
        );
        push_line_body(
            &mut (*out),
            line_slice,
            &((row_sub).as_slice()),
            LineKind::Match,
            fmt,
            &(None),
            &(*e),
        );
    }
}

// apps/bgrep/output/multiline.blood:207
pub fn emit_multi_replace_line(
    mut out: &mut Bytes,
    mut shown: &[u8],
    mut ln: usize,
    mut col: Option<usize>,
    mut offset: usize,
    mut text: &[u8],
    mut subs: &[Submatch],
    mut opts: &Options,
    mut fmt: Format,
    mut e: &Engine,
    mut prefix: bool,
    mut term: bool,
) -> () {
    let mut mark: usize = (*out).len();
    if prefix {
        push_prefix_at(
            &mut (*out),
            shown,
            ln,
            col,
            offset,
            LineKind::Match,
            &((*opts).field_sep),
            &((*opts).field_context_sep),
            fmt,
        );
    };
    push_line_body(
        &mut (*out),
        text,
        &(subs),
        LineKind::Match,
        fmt,
        &(None),
        &(*e),
    );
    if !(term) && ((*out).len() > mark) {
        let mut n: usize = (*out).len();
        if (((*out).as_slice())[(n - 1)] == fmt.term) {
            n -= 1;
        };
        if fmt.crlf && (n > mark) && (((*out).as_slice())[(n - 1)] == 13u8) {
            n -= 1;
        };
        (*out).truncate(n);
    };
}

// apps/bgrep/output/multiline.blood:227
pub fn emit_multi_replace_block(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut data: &[u8],
    mut blk: &MultiBlock,
    mut tpl: &str,
    mut opts: &Options,
    mut fmt: Format,
    mut e: &Engine,
    mut open_line: bool,
) -> bool {
    let mut chunk: &[u8] = (&(data)[(*blk).start..(*blk).full_end]);
    let mut caps: Vec<rx_Captures> = line_captures_for(chunk, tpl, &(*e));
    let mut rendered: Bytes = Vec::<u8>::with_capacity((chunk.len() + (*tpl).len()));
    let mut rep_subs: Vec<Submatch> = Vec::<Submatch>::with_capacity(((*blk).subs).len());
    let mut at: usize = 0;
    let mut pcre_cur: PcreReplayCursor = PcreReplayCursor {
        pos: 0,
        has_last_ne: false,
        last_ne_end: 0,
    };
    for k in 0..((*blk).subs).len() {
        let mut sm: Submatch = ((*blk).subs)[k];
        if (sm.start > at) {
            (rendered).extend_from_slice(&(&(chunk)[at..sm.start]));
        };
        let mut rs: usize = (rendered).len();
        push_expanded_match_cur(
            &mut (rendered),
            chunk,
            sm,
            k,
            &(caps),
            tpl,
            &(*e),
            &mut (pcre_cur),
        );
        (rep_subs).push(Submatch {
            start: rs,
            end: (rendered).len(),
        });
        at = sm.end;
    }
    if (at < chunk.len()) {
        (rendered).extend_from_slice(&(&(chunk)[at..chunk.len()]));
    };
    let mut rv: &[u8] = (rendered).as_slice();
    if ((rv).len() == 0) {
        return open_line;
    };
    let mut first_nl: usize = std_bytes_find_byte(&(rv), 0, (rv).len(), NL);
    let mut rep_col: Option<usize> = if ((rep_subs).len() > 0) {
        Some((((rep_subs)[0]).start + 1))
    } else {
        None
    };
    let mut shown: Bytes = if (!(open_line) || ((first_nl + 1) < (rv).len())) {
        shown_prefix_path(path, &(*opts), fmt)
    } else {
        Vec::<u8>::new()
    };
    let mut pos: usize = 0;
    let mut ln: usize = (*blk).first_line;
    let mut first: bool = true;
    while (pos < rv.len()) {
        let mut nl: usize = if first {
            first_nl
        } else {
            std_bytes_find_byte(&(rv), pos, (rv).len(), NL)
        };
        let mut full_end: usize = if (nl < rv.len()) { (nl + 1) } else { rv.len() };
        let mut te: usize = crlf_text_end(rv, pos, nl, fmt.crlf);
        let mut lsubs: Vec<Submatch> = clip_subs_to_line(&((rep_subs).as_slice()), pos, te);
        let mut tail_open: bool = ((full_end == rv.len()) && ((rv)[(rv.len() - 1)] != fmt.term));
        emit_multi_replace_line(
            &mut (*out),
            &((shown).as_slice()),
            ln,
            rep_col,
            ((*blk).start + pos),
            &(&(rv)[pos..full_end]),
            &((lsubs).as_slice()),
            &(*opts),
            fmt,
            &(*e),
            !(first && open_line),
            !(tail_open),
        );
        first = false;
        if (full_end == nl) && (nl == rv.len()) {
            break;
        };
        pos = full_end;
        ln += 1;
    }
    ((rv)[((rv).len() - 1)] != fmt.term)
}

// apps/bgrep/output/multiline.blood:273
pub fn emit_multi_json_block(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut data: &[u8],
    mut blk: &MultiBlock,
    mut opts: &Options,
    mut e: &Engine,
) -> () {
    let mut chunk: &[u8] = (&(data)[(*blk).start..(*blk).full_end]);
    let mut jpath: Bytes = json_path(path, &(*opts));
    let mut all: &[Submatch] = ((*blk).subs).as_slice();
    let mut no_subs: &[Submatch] = &([]);
    let mut pos: usize = 0;
    let mut ln: usize = (*blk).first_line;
    while (pos < chunk.len()) {
        let mut nl: usize = std_bytes_find_byte(&(chunk), pos, chunk.len(), NL);
        let mut full_end: usize = if (nl < chunk.len()) {
            (nl + 1)
        } else {
            chunk.len()
        };
        if !(line_has_span(&(all), pos, full_end)) {
            json_line_record(
                &mut (*out),
                &((jpath).as_slice()),
                (*opts).line_number,
                ln,
                ((*blk).start + pos),
                &(&(chunk)[pos..full_end]),
                &(no_subs),
                LineKind::Match,
                &((*opts).replace),
                &(*e),
            );
            ln += 1;
            pos = full_end;
        } else {
            let mut g_end: usize = full_end;
            let mut scan: usize = full_end;
            while (scan < chunk.len()) {
                let mut n2: usize = std_bytes_find_byte(&(chunk), scan, chunk.len(), NL);
                let mut f2: usize = if (n2 < chunk.len()) {
                    (n2 + 1)
                } else {
                    chunk.len()
                };
                if !(line_has_span(&(all), scan, f2)) {
                    break;
                };
                g_end = f2;
                scan = f2;
            }
            let mut gsubs: Vec<Submatch> = line_spans(&(all), pos, g_end);
            json_line_record_multi(
                &mut (*out),
                &((jpath).as_slice()),
                (*opts).line_number,
                ln,
                ((*blk).start + pos),
                &(&(chunk)[pos..g_end]),
                &((gsubs).as_slice()),
                LineKind::Match,
                &((*opts).replace),
                &(*e),
            );
            ln += count_lines(&(&(chunk)[pos..g_end]));
            pos = g_end;
        };
        if (full_end == nl) && (nl == chunk.len()) {
            break;
        };
    }
}

// apps/bgrep/output/multiline.blood:310
pub fn emit_multi_block_human(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut data: &[u8],
    mut blk: &MultiBlock,
    mut opts: &Options,
    mut fmt: Format,
    mut e: &Engine,
    mut allow_whole_fallback: bool,
    mut open_line: bool,
) -> bool {
    if (*opts).only_matching {
        if open_line {
            push_line_term(&mut (*out), fmt);
        };
        emit_multi_only_block(
            &mut (*out),
            path,
            data,
            &(*blk),
            &(*opts),
            fmt,
            &(*e),
            allow_whole_fallback,
        );
        return false;
    };
    if (*opts).vimgrep {
        if open_line {
            push_line_term(&mut (*out), fmt);
        };
        emit_multi_vimgrep_block(&mut (*out), path, data, &(*blk), &(*opts), fmt, &(*e));
        return false;
    };
    if let Some(tpl) = ((*opts).replace.clone()) {
        return emit_multi_replace_block(
            &mut (*out),
            path,
            data,
            &(*blk),
            &(tpl),
            &(*opts),
            fmt,
            &(*e),
            open_line,
        );
    };
    if open_line {
        push_line_term(&mut (*out), fmt);
    };
    let mut chunk: &[u8] = (&(data)[(*blk).start..(*blk).full_end]);
    let mut blk_col: Option<usize> = if (((*blk).subs).len() > 0) {
        Some(((((*blk).subs)[0]).start + 1))
    } else {
        None
    };
    let mut shown: Bytes = shown_prefix_path(path, &(*opts), fmt);
    let mut pos: usize = 0;
    let mut ln: usize = (*blk).first_line;
    while (pos < chunk.len()) {
        let mut nl: usize = std_bytes_find_byte(&(chunk), pos, chunk.len(), NL);
        let mut full_end: usize = if (nl < chunk.len()) {
            (nl + 1)
        } else {
            chunk.len()
        };
        let mut te: usize = crlf_text_end(chunk, pos, nl, fmt.crlf);
        let mut lsubs: Vec<Submatch> = if fmt.color {
            clip_subs_to_line(&(((*blk).subs).as_slice()), pos, te)
        } else {
            Vec::<Submatch>::new()
        };
        emit_multi_physical_line(
            &mut (*out),
            &((shown).as_slice()),
            ln,
            blk_col,
            ((*blk).start + pos),
            &(&(chunk)[pos..full_end]),
            &((lsubs).as_slice()),
            LineKind::Match,
            &(*opts),
            fmt,
            &(*e),
        );
        if (full_end == nl) && (nl == chunk.len()) {
            break;
        };
        pos = full_end;
        ln += 1;
    }
    false
}

// apps/bgrep/output/multiline.blood:347
pub fn walk_back_lines(mut data: &[u8], mut before_off: usize, mut n: usize) -> (usize, usize) {
    if ((n == 0) || (before_off == 0)) {
        return (before_off, 0);
    };
    let mut pos: usize = before_off;
    let mut moved: usize = 0;
    while (moved < n) && (pos > 0) {
        let mut prev_end: usize = if ((data)[(pos - 1)] == NL) {
            (pos - 1)
        } else {
            pos
        };
        pos = line_begin(data, prev_end);
        moved += 1;
    }
    (pos, moved)
}

// apps/bgrep/output/multiline.blood:360
pub fn emit_multi_context_range(
    mut out: &mut Bytes,
    mut path: &[u8],
    mut data: &[u8],
    mut lo: usize,
    mut hi: usize,
    mut first_ln: usize,
    mut opts: &Options,
    mut fmt: Format,
    mut e: &Engine,
) -> () {
    if (lo >= hi) {
        return ();
    };
    let mut empty_subs: &[Submatch] = &([]);
    let mut jpath: Bytes = if (*opts).json {
        json_path(path, &(*opts))
    } else {
        Vec::<u8>::new()
    };
    let mut shown: Bytes = if (*opts).json {
        Vec::<u8>::new()
    } else {
        shown_prefix_path(path, &(*opts), fmt)
    };
    let mut pos: usize = lo;
    let mut ln: usize = first_ln;
    while (pos < hi) {
        let mut nl: usize = std_bytes_find_byte(&(data), pos, hi, NL);
        let mut full_end: usize = if (nl < hi) { (nl + 1) } else { hi };
        if (*opts).json {
            json_line_record(
                &mut (*out),
                &((jpath).as_slice()),
                (*opts).line_number,
                ln,
                pos,
                &(&(data)[pos..full_end]),
                &(empty_subs),
                LineKind::Context,
                &(None),
                &(*e),
            );
        } else {
            emit_multi_physical_line(
                &mut (*out),
                &((shown).as_slice()),
                ln,
                None,
                pos,
                &(&(data)[pos..full_end]),
                &(empty_subs),
                LineKind::Context,
                &(*opts),
                fmt,
                &(*e),
            );
        };
        if (full_end == nl) && (nl == hi) {
            break;
        };
        pos = full_end;
        ln += 1;
    }
}

// apps/bgrep/output/multiline.blood:386
pub fn build_positive_multiline_lines(mut data: &[u8], mut ms: &MultiScan, mut crlf: bool) -> Scan {
    let mut lines: Vec<LineMatch> = Vec::<LineMatch>::new();
    for bi in 0..((*ms).blocks).len() {
        let mut blk: MultiBlock = ((*ms).blocks)[bi].clone();
        let mut pos: usize = blk.start;
        let mut ln: usize = blk.first_line;
        while (pos < blk.full_end) {
            let mut nl: usize = std_bytes_find_byte(&(data), pos, blk.full_end, NL);
            let mut full_end: usize = if (nl < blk.full_end) {
                (nl + 1)
            } else {
                blk.full_end
            };
            let mut te: usize = crlf_text_end(data, pos, nl, crlf);
            (lines).push(LineMatch {
                number: ln,
                start: pos,
                text_end: te,
                full_end: full_end,
                matches: Vec::<Submatch>::new(),
            });
            if (full_end == nl) && (nl == blk.full_end) {
                break;
            };
            pos = full_end;
            ln += 1;
        }
    }
    Scan {
        lines: lines.clone(),
        binary: false,
    }
}

// apps/bgrep/output/multiline.blood:405
pub fn build_inverted_multiline_scan(
    mut data: &[u8],
    mut ms: &MultiScan,
    mut limit: Option<usize>,
    mut crlf: bool,
) -> Scan {
    let mut lines: Vec<LineMatch> = Vec::<LineMatch>::new();
    if (budget_spent(limit) || (data.len() == 0)) {
        return Scan {
            lines: lines.clone(),
            binary: false,
        };
    };
    let mut bi: usize = 0;
    let mut at: usize = 0;
    let mut ln: usize = 1;
    while (at < data.len()) {
        while (bi < ((*ms).blocks).len()) && ((((*ms).blocks)[bi]).full_end <= at) {
            bi += 1;
        }
        if (bi < ((*ms).blocks).len())
            && (at >= (((*ms).blocks)[bi]).start)
            && (at < (((*ms).blocks)[bi]).full_end)
        {
            ln += (((*ms).blocks)[bi]).line_count;
            at = (((*ms).blocks)[bi]).full_end;
            bi += 1;
            continue;
        };
        let mut nl: usize = std_bytes_find_byte(&(data), at, data.len(), NL);
        let mut full_end: usize = if (nl < data.len()) {
            (nl + 1)
        } else {
            data.len()
        };
        let mut te: usize = crlf_text_end(data, at, nl, crlf);
        (lines).push(LineMatch {
            number: ln,
            start: at,
            text_end: te,
            full_end: full_end,
            matches: Vec::<Submatch>::new(),
        });
        if (reached_limit((lines).len(), limit) || ((full_end == nl) && (nl == data.len()))) {
            break;
        };
        at = full_end;
        ln += 1;
    }
    Scan {
        lines: lines.clone(),
        binary: false,
    }
}

// apps/bgrep/output/multiline.blood:431
pub fn search_multiline_slice(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut data: &[u8],
    mut check: BinaryCheck,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
) -> Result<FileHit, Many> {
    Ok({
        (search_multiline_slice_with(
            path,
            &(*opts),
            &(*e),
            color,
            data,
            check,
            None,
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
        ))?
    })
}

// apps/bgrep/output/multiline.blood:438
pub fn search_multiline_slice_with(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut data: &[u8],
    mut check: BinaryCheck,
    mut bin_off: Option<usize>,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
) -> Result<FileHit, Many> {
    Ok({
        if !((*opts).text) && (matches!(check, BinaryCheck::Needed)) {
            let mut head_lim: usize = if (data.len() < READ_BLOCK) {
                data.len()
            } else {
                READ_BLOCK
            };
            if (find_nul_range(data, 0, head_lim) < head_lim) {
                return Ok(skipped_binary_hit(&(*opts)));
            };
        };
        let mut track_stats: bool = ((*opts).json || (*opts).stats);
        let mut start_ns: usize = if track_stats { std_perf_now_ns() } else { 0 };
        let mut limit: Option<usize> = file_limit(&(*opts));
        if !((*opts).invert)
            && !((*opts).json)
            && ((((matches!(shape, Shape::Quiet)) || is_count_mode(&(*opts)))
                || (matches!((*opts).mode, Mode::List)))
                || (matches!((*opts).mode, Mode::FilesWithoutMatch)))
        {
            let mut sum: MultiSummary =
                (scan_multiline_summary(data, &(*opts), &(*e), shape, limit, track_stats))?;
            let mut matched_lines: usize = sum.total_lines;
            let mut matches: usize = sum.total_matches;
            let mut searched: usize = if sum.budget_hit && (sum.blocks > 0) {
                sum.last_full_end
            } else {
                data.len()
            };
            let mut elapsed_ns: usize = if track_stats {
                elapsed_since(start_ns)
            } else {
                0
            };
            if let Shape::Quiet = (shape) {
                let mut m_q: bool = if let Mode::FilesWithoutMatch = ((*opts).mode) {
                    ((sum.blocks == 0) && !(budget_spent((*opts).limit)))
                } else {
                    (sum.blocks > 0)
                };
                return Ok(FileHit {
                    matched: m_q,
                    matched_lines: matched_lines,
                    matches: matches,
                    searched: searched,
                    bytes_printed: 0,
                    elapsed_ns: elapsed_ns,
                });
            };
            let mut count_lines_for_c: usize = if let Mode::Count = ((*opts).mode) {
                matches
            } else {
                matched_lines
            };
            let mut matched: bool = emit_summary_mode(
                &mut (*sink),
                path,
                &(*opts),
                shape,
                count_lines_for_c,
                matches,
                color,
            );
            return Ok(FileHit {
                matched: matched,
                matched_lines: matched_lines,
                matches: matches,
                searched: searched,
                bytes_printed: 0,
                elapsed_ns: elapsed_ns,
            });
        };
        let mut fmt: Format = fmt_for(&(*opts), color);
        if is_plain_multiline_human(&(*opts), fmt, shape) {
            return Ok((scan_multiline_plain_human(data, &(*opts), &(*e), limit, &mut (*sink)))?);
        };
        let mut raw_spans: Vec<MSpan> = (collect_multiline_spans(data, &(*opts), &(*e)))?;
        let mut ms: MultiScan =
            build_multi_scan(data, &((raw_spans).as_slice()), limit, !((*opts).invert));
        if (*opts).invert {
            let mut inv: Scan = build_inverted_multiline_scan(data, &(ms), limit, (*opts).crlf);
            let mut lines: usize = (inv.lines).len();
            let mut matched: bool = (lines > 0);
            let mut searched: usize = match bin_off {
                Some(at) => {
                    if (*opts).json && (at < data.len()) {
                        at
                    } else {
                        data.len()
                    }
                }
                None => data.len(),
            };
            let mut bp: usize = 0;
            let mut elapsed_ns: usize = 0;
            if !(matches!(shape, Shape::Quiet)) {
                if ((is_count_mode(&(*opts)) || (matches!((*opts).mode, Mode::List)))
                    || (matches!((*opts).mode, Mode::FilesWithoutMatch)))
                {
                    let mut m_res: bool =
                        emit_summary_mode(&mut (*sink), path, &(*opts), shape, lines, lines, color);
                    if track_stats {
                        elapsed_ns = elapsed_since(start_ns);
                    };
                    return Ok(FileHit {
                        matched: m_res,
                        matched_lines: lines,
                        matches: lines,
                        searched: searched,
                        bytes_printed: 0,
                        elapsed_ns: elapsed_ns,
                    });
                };
                let mut b0: usize = if track_stats { (*sink).len() } else { 0 };
                if (*opts).passthru && (matches!((*opts).mode, Mode::Lines) || (*opts).json) {
                    let mut pos_lines: Scan =
                        build_positive_multiline_lines(data, &(ms), (*opts).crlf);
                    let mut stop_at: usize = if budget_spent((*opts).limit) {
                        0
                    } else {
                        data.len()
                    };
                    let mut pst: PassthruState = PassthruState {
                        started: false,
                        printed_any: (*ctx).printed_any,
                        remaining: None,
                        matched_lines: 0,
                    };
                    render_passthru_block(
                        &mut (*sink),
                        path,
                        data,
                        &(pos_lines),
                        1,
                        0,
                        &(*opts),
                        &(*e),
                        fmt,
                        stop_at,
                        &mut (pst),
                    );
                    (*ctx).printed_any = pst.printed_any;
                    lines = pst.matched_lines;
                    matched = (lines > 0);
                    if track_stats {
                        bp = stats_visible_len(
                            &(&((*sink).as_slice())[b0..(*sink).len()]),
                            (color && !((*opts).json)),
                        );
                        elapsed_ns = elapsed_since(start_ns);
                        if (*opts).json && pst.started {
                            let mut jpath_2: Bytes = json_path(path, &(*opts));
                            json_end_stats(
                                &mut (*sink),
                                &((jpath_2).as_slice()),
                                searched,
                                lines,
                                0,
                                bin_off,
                                bp,
                                elapsed_ns,
                                true,
                            );
                        };
                    };
                } else if let Shape::Context = (shape) {
                    let mut win_end: usize = window_end(&(inv), limit, (*opts).after);
                    if (lines > 0) {
                        (feed_lines(
                            &mut (*ctx),
                            &mut (*sink),
                            &(*paint),
                            &(*e),
                            data,
                            &(inv),
                            1,
                            0,
                            win_end,
                        ))?;
                    };
                    (Ctx_finish_with(&mut (*ctx), &mut (*sink), &(*paint), &(*e)))?;
                    if track_stats {
                        bp = stats_visible_len(
                            &(&((*sink).as_slice())[b0..(*sink).len()]),
                            (color && !((*opts).json)),
                        );
                        elapsed_ns = elapsed_since(start_ns);
                        if (*opts).json && (*ctx).started {
                            let mut jpath_3: Bytes = json_path(path, &(*opts));
                            json_end_stats(
                                &mut (*sink),
                                &((jpath_3).as_slice()),
                                searched,
                                (*ctx).matched_lines,
                                (*ctx).matches,
                                bin_off,
                                bp,
                                elapsed_ns,
                                true,
                            );
                        };
                    };
                } else if (*opts).json {
                    if (lines > 0) {
                        let mut jpath_4: Bytes = json_path(path, &(*opts));
                        json_begin(&mut (*sink), &((jpath_4).as_slice()));
                        let mut jpath_5: Bytes = json_path(path, &(*opts));
                        render_json_matches(
                            &mut (*sink),
                            &((jpath_5).as_slice()),
                            (*opts).line_number,
                            data,
                            &(inv),
                            1,
                            0,
                            &(None),
                            &(*e),
                        );
                        bp = ((*sink).len() - b0);
                        elapsed_ns = elapsed_since(start_ns);
                        let mut jpath_6: Bytes = json_path(path, &(*opts));
                        json_end_stats(
                            &mut (*sink),
                            &((jpath_6).as_slice()),
                            searched,
                            lines,
                            0,
                            bin_off,
                            bp,
                            elapsed_ns,
                            true,
                        );
                    } else {
                        elapsed_ns = elapsed_since(start_ns);
                    };
                } else if (lines > 0) {
                    if use_heading(&(*opts)) {
                        push_heading_display(
                            &mut (*sink),
                            path,
                            (*opts).path_separator,
                            fmt,
                            (*opts).with_filename,
                            heading_gap((*ctx).printed_any),
                        );
                        (*ctx).printed_any = true;
                    };
                    render_scan_block(
                        &mut (*sink),
                        path,
                        data,
                        &(inv),
                        1,
                        0,
                        &(*opts),
                        &(*e),
                        color,
                    );
                    if track_stats {
                        bp = stats_visible_len(&(&((*sink).as_slice())[b0..(*sink).len()]), color);
                        elapsed_ns = elapsed_since(start_ns);
                    };
                };
            } else if let Mode::FilesWithoutMatch = ((*opts).mode) {
                if track_stats {
                    elapsed_ns = elapsed_since(start_ns);
                };
                return Ok(FileHit {
                    matched: ((lines == 0) && !(budget_spent((*opts).limit))),
                    matched_lines: lines,
                    matches: 0,
                    searched: searched,
                    bytes_printed: 0,
                    elapsed_ns: elapsed_ns,
                });
            } else if track_stats {
                elapsed_ns = elapsed_since(start_ns);
            };
            return Ok(FileHit {
                matched: matched,
                matched_lines: lines,
                matches: 0,
                searched: searched,
                bytes_printed: bp,
                elapsed_ns: elapsed_ns,
            });
        };
        let mut matched_lines: usize = ms.total_lines;
        let mut matches: usize = ms.total_matches;
        let mut raw_searched: usize = if ms.budget_hit && ((ms.blocks).len() > 0) {
            ((ms.blocks)[((ms.blocks).len() - 1)]).full_end
        } else {
            data.len()
        };
        let mut searched: usize = match bin_off {
            Some(at) => {
                if (*opts).json && (at < raw_searched) {
                    at
                } else {
                    raw_searched
                }
            }
            None => raw_searched,
        };
        if let Shape::Quiet = (shape) {
            let mut m_q: bool = if let Mode::FilesWithoutMatch = ((*opts).mode) {
                (((ms.blocks).len() == 0) && !(budget_spent((*opts).limit)))
            } else {
                ((ms.blocks).len() > 0)
            };
            let mut elapsed_ns: usize = if track_stats {
                elapsed_since(start_ns)
            } else {
                0
            };
            return Ok(FileHit {
                matched: m_q,
                matched_lines: matched_lines,
                matches: matches,
                searched: searched,
                bytes_printed: 0,
                elapsed_ns: elapsed_ns,
            });
        };
        if !((*opts).json)
            && ((is_count_mode(&(*opts)) || (matches!((*opts).mode, Mode::List)))
                || (matches!((*opts).mode, Mode::FilesWithoutMatch)))
        {
            let mut count_lines_for_c: usize = if let Mode::Count = ((*opts).mode) {
                matches
            } else {
                matched_lines
            };
            let mut matched: bool = emit_summary_mode(
                &mut (*sink),
                path,
                &(*opts),
                shape,
                count_lines_for_c,
                matches,
                color,
            );
            let mut elapsed_ns: usize = if track_stats {
                elapsed_since(start_ns)
            } else {
                0
            };
            return Ok(FileHit {
                matched: matched,
                matched_lines: matched_lines,
                matches: matches,
                searched: searched,
                bytes_printed: 0,
                elapsed_ns: elapsed_ns,
            });
        };
        let mut b0: usize = if track_stats { (*sink).len() } else { 0 };
        if (*opts).passthru && (matches!((*opts).mode, Mode::Lines) || (*opts).json) {
            let mut started: bool = false;
            let mut pos: usize = 0;
            let mut ln: usize = 1;
            let mut open_line: bool = false;
            for bi in 0..(ms.blocks).len() {
                let mut blk: MultiBlock = (ms.blocks)[bi].clone();
                if (pos < blk.start) {
                    if !(started) {
                        if (*opts).json {
                            let mut jpath_7: Bytes = json_path(path, &(*opts));
                            json_begin(&mut (*sink), &((jpath_7).as_slice()));
                        } else if use_heading(&(*opts)) {
                            push_heading_display(
                                &mut (*sink),
                                path,
                                (*opts).path_separator,
                                fmt,
                                (*opts).with_filename,
                                heading_gap((*ctx).printed_any),
                            );
                            (*ctx).printed_any = true;
                        };
                        started = true;
                    };
                    if open_line {
                        push_line_term(&mut (*sink), fmt);
                        open_line = false;
                    };
                    emit_multi_context_range(
                        &mut (*sink),
                        path,
                        data,
                        pos,
                        blk.start,
                        ln,
                        &(*opts),
                        fmt,
                        &(*e),
                    );
                };
                if !(started) {
                    if (*opts).json {
                        let mut jpath_8: Bytes = json_path(path, &(*opts));
                        json_begin(&mut (*sink), &((jpath_8).as_slice()));
                    } else if use_heading(&(*opts)) {
                        push_heading_display(
                            &mut (*sink),
                            path,
                            (*opts).path_separator,
                            fmt,
                            (*opts).with_filename,
                            heading_gap((*ctx).printed_any),
                        );
                        (*ctx).printed_any = true;
                    };
                    started = true;
                };
                if (*opts).json {
                    emit_multi_json_block(&mut (*sink), path, data, &(blk), &(*opts), &(*e));
                } else {
                    open_line = emit_multi_block_human(
                        &mut (*sink),
                        path,
                        data,
                        &(blk),
                        &(*opts),
                        fmt,
                        &(*e),
                        (ms.total_matches == 0),
                        open_line,
                    );
                };
                pos = blk.full_end;
                ln = (blk.first_line + blk.line_count);
            }
            if (pos < data.len()) {
                if !(started) {
                    if (*opts).json {
                        let mut jpath_9: Bytes = json_path(path, &(*opts));
                        json_begin(&mut (*sink), &((jpath_9).as_slice()));
                    } else if use_heading(&(*opts)) {
                        push_heading_display(
                            &mut (*sink),
                            path,
                            (*opts).path_separator,
                            fmt,
                            (*opts).with_filename,
                            heading_gap((*ctx).printed_any),
                        );
                        (*ctx).printed_any = true;
                    };
                    started = true;
                };
                if open_line {
                    push_line_term(&mut (*sink), fmt);
                    open_line = false;
                };
                emit_multi_context_range(
                    &mut (*sink),
                    path,
                    data,
                    pos,
                    data.len(),
                    ln,
                    &(*opts),
                    fmt,
                    &(*e),
                );
            };
            if open_line {
                push_line_term(&mut (*sink), fmt);
            };
            let mut bp: usize = if track_stats {
                stats_visible_len(
                    &(&((*sink).as_slice())[b0..(*sink).len()]),
                    (color && !((*opts).json)),
                )
            } else {
                0
            };
            let mut elapsed_ns: usize = if track_stats {
                elapsed_since(start_ns)
            } else {
                0
            };
            if (*opts).json && started {
                let mut jpath_10: Bytes = json_path(path, &(*opts));
                json_end_stats(
                    &mut (*sink),
                    &((jpath_10).as_slice()),
                    searched,
                    matched_lines,
                    matches,
                    bin_off,
                    bp,
                    elapsed_ns,
                    true,
                );
            };
            return Ok(FileHit {
                matched: ((ms.blocks).len() > 0),
                matched_lines: matched_lines,
                matches: matches,
                searched: searched,
                bytes_printed: bp,
                elapsed_ns: elapsed_ns,
            });
        };
        if ((ms.blocks).len() == 0) {
            let mut elapsed_ns: usize = if track_stats {
                elapsed_since(start_ns)
            } else {
                0
            };
            return Ok(FileHit {
                matched: false,
                matched_lines: 0,
                matches: 0,
                searched: searched,
                bytes_printed: 0,
                elapsed_ns: elapsed_ns,
            });
        };
        let mut has_ctx: bool =
            ((matches!(shape, Shape::Context)) && (((*opts).before > 0) || ((*opts).after > 0)));
        if (*opts).json {
            let mut jpath_11: Bytes = json_path(path, &(*opts));
            json_begin(&mut (*sink), &((jpath_11).as_slice()));
        } else if use_heading(&(*opts)) {
            push_heading_display(
                &mut (*sink),
                path,
                (*opts).path_separator,
                fmt,
                (*opts).with_filename,
                heading_gap((*ctx).printed_any),
            );
            (*ctx).printed_any = true;
        } else if has_ctx && (*ctx).printed_any {
            push_group_sep(&mut (*sink), &(*opts), fmt);
        };
        let mut emitted_end: usize = 0;
        let mut emitted_ln: usize = 1;
        let mut emitted_any_in_file: bool = false;
        let mut open_line: bool = false;
        for bi in 0..(ms.blocks).len() {
            let mut blk: MultiBlock = (ms.blocks)[bi].clone();
            if has_ctx && ((*opts).before > 0) && (blk.start > emitted_end) {
                let (b_start, b_cnt) = walk_back_lines(data, blk.start, (*opts).before);
                let mut actual_start: usize = if (b_start < emitted_end) {
                    emitted_end
                } else {
                    b_start
                };
                let mut actual_ln: usize = if (b_start < emitted_end) {
                    emitted_ln
                } else {
                    (blk.first_line - b_cnt)
                };
                if !((*opts).json) && emitted_any_in_file && (actual_start > emitted_end) {
                    if open_line {
                        push_line_term(&mut (*sink), fmt);
                        open_line = false;
                    };
                    push_group_sep(&mut (*sink), &(*opts), fmt);
                };
                if (actual_start < blk.start) {
                    if open_line {
                        push_line_term(&mut (*sink), fmt);
                        open_line = false;
                    };
                    emit_multi_context_range(
                        &mut (*sink),
                        path,
                        data,
                        actual_start,
                        blk.start,
                        actual_ln,
                        &(*opts),
                        fmt,
                        &(*e),
                    );
                    emitted_end = blk.start;
                    emitted_ln = blk.first_line;
                    emitted_any_in_file = true;
                };
            } else if !((*opts).json) && has_ctx && emitted_any_in_file && (blk.start > emitted_end)
            {
                if open_line {
                    push_line_term(&mut (*sink), fmt);
                    open_line = false;
                };
                push_group_sep(&mut (*sink), &(*opts), fmt);
            };
            if (*opts).json {
                emit_multi_json_block(&mut (*sink), path, data, &(blk), &(*opts), &(*e));
            } else {
                if open_line && (blk.start > emitted_end) {
                    push_line_term(&mut (*sink), fmt);
                    open_line = false;
                };
                open_line = emit_multi_block_human(
                    &mut (*sink),
                    path,
                    data,
                    &(blk),
                    &(*opts),
                    fmt,
                    &(*e),
                    (ms.total_matches == 0),
                    open_line,
                );
            };
            emitted_end = blk.full_end;
            emitted_ln = (blk.first_line + blk.line_count);
            emitted_any_in_file = true;
            if has_ctx && ((*opts).after > 0) && (emitted_end < data.len()) {
                let mut next_blk_start: usize = if ((bi + 1) < (ms.blocks).len()) {
                    ((ms.blocks)[(bi + 1)]).start
                } else {
                    data.len()
                };
                let mut after_stop: usize = skip_n_lines(data, emitted_end, (*opts).after);
                let mut lim_end: usize = if (after_stop < next_blk_start) {
                    after_stop
                } else {
                    next_blk_start
                };
                if (lim_end > emitted_end) {
                    if open_line {
                        push_line_term(&mut (*sink), fmt);
                        open_line = false;
                    };
                    emit_multi_context_range(
                        &mut (*sink),
                        path,
                        data,
                        emitted_end,
                        lim_end,
                        emitted_ln,
                        &(*opts),
                        fmt,
                        &(*e),
                    );
                    emitted_ln += count_lines(&(&(data)[emitted_end..lim_end]));
                    emitted_end = lim_end;
                };
            };
        }
        if open_line {
            push_line_term(&mut (*sink), fmt);
        };
        if !((*opts).json) && has_ctx && emitted_any_in_file {
            (*ctx).printed_any = true;
        };
        let mut bp: usize = if track_stats {
            stats_visible_len(
                &(&((*sink).as_slice())[b0..(*sink).len()]),
                (color && !((*opts).json)),
            )
        } else {
            0
        };
        let mut elapsed_ns: usize = if track_stats {
            elapsed_since(start_ns)
        } else {
            0
        };
        if (*opts).json {
            let mut jpath_12: Bytes = json_path(path, &(*opts));
            json_end_stats(
                &mut (*sink),
                &((jpath_12).as_slice()),
                searched,
                matched_lines,
                matches,
                bin_off,
                bp,
                elapsed_ns,
                true,
            );
        };
        FileHit {
            matched: true,
            matched_lines: matched_lines,
            matches: matches,
            searched: searched,
            bytes_printed: bp,
            elapsed_ns: elapsed_ns,
        }
    })
}

// apps/bgrep/output/multiline.blood:715
pub fn open_read_map_fd(mut fd: &std_os_Fd, mut len: usize) -> Result<std_ReadMap, Errno> {
    Ok({ (std_os_mmap_ro_fd((*fd).borrow(), len))? })
}

// apps/bgrep/output/multiline.blood:719
pub fn try_map_multiline_fd(mut fd: &std_os_Fd, mut len: usize) -> Option<std_ReadMap> {
    match (|| -> Result<_, Errno> { Ok({ Some((open_read_map_fd(&(*fd), len))?) }) })() {
        Ok(value) => value,
        Err(Errno { .. }) => None,
    }
}

// apps/bgrep/output/multiline.blood:729
pub fn search_multiline_fd(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut init_tc: Transcoder,
    mut fd: &std_os_Fd,
    mut origin: PathOrigin,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut known: usize = std_os_regular_file_size((*fd).clone());
        if (matches!(init_tc.bom, BomKind::None))
            && !(Transcoder_needs_decode(init_tc))
            && ((*carry).len() >= READ_BLOCK)
            && (known > (*carry).len())
        {
            let mut head_ok: bool = ((*opts).text
                || (find_nul_range(&((*carry).as_slice()), 0, READ_BLOCK) == READ_BLOCK));
            if head_ok {
                let mut map_opt: Option<std_ReadMap> = try_map_multiline_fd(&(*fd), known);
                match map_opt.clone() {
                    Some(map) => {
                        defer!({
                            let _ = std_ReadMap_close(map.clone());
                            ();
                        });
                        let mut mapped: &[u8] = std_ReadMap_view_of(&map);
                        if (mapped.len() == known) {
                            (*carry).clear();
                            let mut stop: Option<(usize, usize)> =
                                (multiline_nul_stop(mapped, &(*opts), &(*e), origin, shape))?;
                            let mut hit: FileHit = (search_multiline_until(
                                path,
                                &(*opts),
                                &(*e),
                                (*paint).fmt.color,
                                mapped,
                                stop,
                                &mut (*sink),
                                &mut (*ctx),
                                &(*paint),
                                shape,
                            ))?;
                            if should_flush(sink_mode, (*sink).len()) {
                                (flush(&mut (*sink)))?;
                            };
                            return Ok(hit);
                        };
                    }
                    None => (),
                };
            };
        };
        let mut tc: Transcoder = init_tc;
        let mut raw: Bytes = if Transcoder_needs_decode(tc) {
            Vec::<u8>::with_capacity(READ_BLOCK)
        } else {
            Vec::<u8>::new()
        };
        if (matches!(tc.bom, BomKind::None)) && ((*carry).len() == 0) {
            if ((raw).capacity() < READ_BLOCK) {
                (raw).reserve(READ_BLOCK);
            };
            let mut first: usize = (read_append(&(*fd), &mut (raw), READ_BLOCK, READ_BLOCK))?;
            if (first > 0) {
                let (sniffed, bskip) = Transcoder_sniff((*opts).encoding, &((raw).as_slice()));
                tc = sniffed;
                let mut rv: &[u8] = (raw).as_slice();
                if !(Transcoder_needs_decode(tc)) && (bskip == 0) && (known > rv.len()) {
                    (raw).reserve((known - rv.len()));
                    (*carry) = raw.clone();
                    raw = Vec::<u8>::new();
                } else if (rv.len() > bskip) {
                    if !(Transcoder_needs_decode(tc)) && (known > bskip) {
                        (*carry).reserve((known - bskip));
                    };
                    Transcoder_decode_chunk(
                        &mut (tc),
                        &(&(rv)[bskip..rv.len()]),
                        false,
                        &mut (*carry),
                    );
                };
            };
        } else if !(Transcoder_needs_decode(tc)) && (known > (*carry).len()) {
            (*carry).reserve((known - (*carry).len()));
        };
        let mut read_step: usize = if !(Transcoder_needs_decode(tc)) {
            CHUNK
        } else {
            READ_BLOCK
        };
        while !((Transcoder_read_decoded(&mut (tc), &(*fd), read_step, &mut (raw), &mut (*carry)))?)
        {
        }
        if !((*opts).text) {
            let mut head_lim: usize = if ((*carry).len() < READ_BLOCK) {
                (*carry).len()
            } else {
                READ_BLOCK
            };
            let mut nul: usize = find_nul_range(&((*carry).as_slice()), 0, head_lim);
            if (nul < head_lim) {
                if !(treat_as_binary(&(*opts), origin)) {
                    (*carry).clear();
                    return Ok(skipped_binary_hit(&(*opts)));
                };
                let mut hit: FileHit = (run_multiline_binary_buf(
                    path,
                    &(*opts),
                    &(*e),
                    (*paint).fmt.color,
                    shape,
                    nul,
                    &mut (*carry),
                    &mut (*sink),
                    &mut (*ctx),
                ))?;
                if should_flush(sink_mode, (*sink).len()) {
                    (flush(&mut (*sink)))?;
                };
                return Ok(hit);
            };
        };
        let mut stop: Option<(usize, usize)> =
            (multiline_nul_stop(&((*carry).as_slice()), &(*opts), &(*e), origin, shape))?;
        let mut hit: FileHit = (search_multiline_until(
            path,
            &(*opts),
            &(*e),
            (*paint).fmt.color,
            &((*carry).as_slice()),
            stop,
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
        ))?;
        if should_flush(sink_mode, (*sink).len()) {
            (flush(&mut (*sink)))?;
        };
        hit
    })
}

// apps/bgrep/output/multiline.blood:802
pub fn multiline_nul_stop(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut origin: PathOrigin,
    mut shape: Shape,
) -> Result<Option<(usize, usize)>, Errno> {
    Ok({
        if (((((((((((*opts).text || !(matches!(origin, PathOrigin::Explicit)))
            || !(matches!((*opts).mode, Mode::Lines)))
            || (*opts).quiet)
            || (*opts).json)
            || (*opts).passthru)
            || (*opts).invert)
            || !(matches!(shape, Shape::Plain)))
            || (matches!((*opts).limit, Some(_))))
            || (data.len() <= READ_BLOCK))
            || (find_nul_range(data, READ_BLOCK, data.len()) == data.len()))
        {
            return Ok(None);
        };
        let mut spans: Vec<MSpan> = (collect_multiline_spans(data, &(*opts), &(*e)))?;
        for k in 0..(spans).len() {
            let mut lo: usize = line_begin(data, ((spans)[k]).start);
            let mut at: usize = find_nul_range(data, lo, ((spans)[k]).block_end);
            if (at < ((spans)[k]).block_end) {
                return Ok(Some((lo, at)));
            };
        }
        None
    })
}

// apps/bgrep/output/multiline.blood:819
pub fn search_multiline_until(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut data: &[u8],
    mut stop: Option<(usize, usize)>,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
) -> Result<FileHit, Many> {
    Ok({
        match stop {
            None => {
                (search_multiline_slice(
                    path,
                    &(*opts),
                    &(*e),
                    color,
                    data,
                    BinaryCheck::Checked,
                    &mut (*sink),
                    &mut (*ctx),
                    &(*paint),
                    shape,
                ))?
            }
            Some(cut_at) => {
                let (cut, at): (usize, usize) = cut_at;
                let mut pre: FileHit = (search_multiline_slice(
                    path,
                    &(*opts),
                    &(*e),
                    color,
                    &(&(data)[0..cut]),
                    BinaryCheck::Checked,
                    &mut (*sink),
                    &mut (*ctx),
                    &(*paint),
                    shape,
                ))?;
                let mut note: FileHit =
                    emit_explicit_binary_hit(path, &(*opts), color, shape, at, at, &mut (*sink));
                FileHit {
                    matched: true,
                    matched_lines: (pre.matched_lines + 1),
                    matches: (pre.matches + 1),
                    searched: at,
                    bytes_printed: (pre.bytes_printed + note.bytes_printed),
                    elapsed_ns: pre.elapsed_ns,
                }
            }
        }
    })
}

// apps/bgrep/output/multiline.blood:838
pub fn run_multiline_binary_buf(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut at: usize,
    mut buf: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<FileHit, Many> {
    Ok({
        if binary_scans_full(&(*opts)) {
            let mut paint: Paint = make_paint(path, &(*opts), color, shape);
            return Ok((search_multiline_slice_with(
                path,
                &(*opts),
                &(*e),
                color,
                &((*buf).as_slice()),
                BinaryCheck::Checked,
                Some(at),
                &mut (*sink),
                &mut (*ctx),
                &(paint),
                shape,
            ))?);
        };
        let mut matched: bool = if (*opts).invert {
            let mut spans: Vec<MSpan> =
                (collect_multiline_spans(&((*buf).as_slice()), &(*opts), &(*e)))?;
            let mut ms: MultiScan =
                build_multi_scan(&((*buf).as_slice()), &((spans).as_slice()), None, false);
            (((build_inverted_multiline_scan(&((*buf).as_slice()), &(ms), Some(1), (*opts).crlf))
                .lines)
                .len()
                > 0)
        } else {
            (((scan_multiline_summary(
                &((*buf).as_slice()),
                &(*opts),
                &(*e),
                Shape::Quiet,
                Some(1),
                false,
            ))?)
            .blocks
                > 0)
        };
        let mut searched: usize = (*buf).len();
        (*buf).clear();
        if matched {
            emit_explicit_binary_hit(path, &(*opts), color, shape, at, searched, &mut (*sink))
        } else {
            emit_explicit_binary_miss(path, &(*opts), color, shape, searched, &mut (*sink))
        }
    })
}

// apps/bgrep/output/multiline.blood:863
pub fn search_multiline_binary_fd(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut at: usize,
    mut fd: &std_os_Fd,
    mut scratch: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        (*scratch).clear();
        match ((*fd).lseek(0, sys::SEEK_SET)) {
            Ok(_) => (),
            Err(err) => {
                if (err.code != sys::ESPIPE) {
                    return Err(err.into());
                }
            }
        };
        let mut paint: Paint = make_paint(path, &(*opts), color, shape);
        (search_multiline_fd(
            path,
            &(*opts),
            &(*e),
            Transcoder_passthrough(),
            &(*fd),
            PathOrigin::Explicit,
            &mut (*scratch),
            &mut (*sink),
            &mut (*ctx),
            &(paint),
            shape,
            sink_mode,
        ))?
    })
}
