// Ported from apps/bgrep/file/stream.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/file/stream.blood:7
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum BinaryCheck {
    Needed,
    Checked,
}

// apps/bgrep/file/stream.blood:13
pub fn skip_n_terms(mut data: &[u8], mut from: usize, mut n: usize, mut term: u8) -> usize {
    let mut at: usize = from;
    let mut left: usize = n;
    while (left > 0) && (at < data.len()) {
        let mut end: usize = std_bytes_find_byte(&(data), at, data.len(), term);
        at = if (end < data.len()) {
            (end + 1)
        } else {
            data.len()
        };
        left = (left - 1);
    }
    at
}

// apps/bgrep/file/stream.blood:25
pub fn skip_n_lines(mut data: &[u8], mut from: usize, mut n: usize) -> usize {
    skip_n_terms(data, from, n, NL)
}

// apps/bgrep/file/stream.blood:31
#[inline]
pub fn count_terms(mut data: &[u8], mut term: u8) -> usize {
    if (data.len() == 0) {
        return 0;
    };
    let mut n: usize = count_byte_avx2(data, term);
    if ((data)[(data.len() - 1)] == term) {
        n
    } else {
        (n + 1)
    }
}

// apps/bgrep/file/stream.blood:39
#[inline]
pub fn inverted_count_capped(mut total: usize, mut hits: usize, mut limit: Option<usize>) -> usize {
    let mut inv: usize = if (total > hits) { (total - hits) } else { 0 };
    clamp_limit(inv, limit)
}

// apps/bgrep/file/stream.blood:47
#[inline]
pub fn positive_spans(mut opts: &Options, mut color: bool) -> bool {
    ((((((((*opts).json || (*opts).only_matching) || (*opts).vimgrep) || (*opts).stats) || color)
        || (*opts).column)
        || (matches!((*opts).replace, Some(_))))
        || (matches!((*opts).mode, Mode::CountMatches)))
}

// apps/bgrep/file/stream.blood:61
pub fn extend_after_matches(
    mut data: &[u8],
    mut found: &mut Scan,
    mut opts: &Options,
    mut e: &Engine,
    mut spans: bool,
    mut after: usize,
) -> Result<(), Errno> {
    Ok({
        let mut n: usize = ((*found).lines).len();
        if ((n == 0) || (after == 0)) {
            return Ok(());
        };
        let mut term: u8 = record_term(&(*opts));
        let mut base_line: usize = (((*found).lines)[(n - 1)]).number;
        let mut tail_start: usize = (((*found).lines)[(n - 1)]).full_end;
        if (tail_start >= data.len()) {
            return Ok(());
        };
        let mut tail_end: usize = skip_n_terms(data, tail_start, after, term);
        if (tail_end <= tail_start) {
            return Ok(());
        };
        let mut extra: Scan = (scan_part(
            &(&(data)[tail_start..tail_end]),
            &(*opts),
            &(*e),
            None,
            spans,
        ))?;
        for i in 0..(extra.lines).len() {
            let mut em: LineMatch = (extra.lines)[i].clone();
            let mut subs: Vec<Submatch> =
                Vec::<Submatch>::with_capacity((((extra.lines)[i]).matches).len());
            for k in 0..(((extra.lines)[i]).matches).len() {
                (subs).push((((extra.lines)[i]).matches)[k]);
            }
            ((*found).lines).push(LineMatch {
                number: (base_line + em.number),
                start: (tail_start + em.start),
                text_end: (tail_start + em.text_end),
                full_end: (tail_start + em.full_end),
                matches: subs.clone(),
            });
        }
    })
}

// apps/bgrep/file/stream.blood:88
pub fn search_slice(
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
        if (*opts).null_data {
            let (mut tc, skip) = Transcoder_sniff((*opts).encoding, data);
            let mut decoded: Bytes = Vec::<u8>::new();
            let mut body: &[u8] = if Transcoder_needs_decode(tc) {
                if (data.len() > skip) {
                    Transcoder_decode_chunk(
                        &mut (tc),
                        &(&(data)[skip..data.len()]),
                        true,
                        &mut (decoded),
                    );
                };
                (decoded).as_slice()
            } else if let BomKind::Utf8 = (tc.bom) {
                (&(data)[skip..data.len()])
            } else {
                data
            };
            return Ok((search_slice_null_data(
                path,
                &(*opts),
                &(*e),
                color,
                body,
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
            ))?);
        };
        (search_slice_direct(
            path,
            &(*opts),
            &(*e),
            color,
            data,
            check,
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
        ))?
    })
}

// apps/bgrep/file/stream.blood:112
pub fn emit_scanned_slice(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut data: &[u8],
    mut found: &mut Scan,
    mut limit: Option<usize>,
    mut passthru_on: bool,
    mut pos: bool,
    mut spans: bool,
    mut track_stats: bool,
    mut start_ns: usize,
    mut null_data: bool,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
) -> Result<FileHit, Many> {
    Ok({
        let mut budget_hit: bool =
            ((((*found).lines).len() > 0) && reached_limit(((*found).lines).len(), limit));
        let mut win_end: usize = if let Shape::Context = (shape) {
            window_end(&(*found), limit, (*opts).after)
        } else {
            0
        };
        let mut has_after_ctx: bool =
            ((matches!(shape, Shape::Context)) || (is_count_mode(&(*opts)) && !((*opts).passthru)));
        if has_after_ctx && budget_hit && ((*opts).after > 0) {
            (extend_after_matches(data, &mut (*found), &(*opts), &(*e), spans, (*opts).after))?;
        };
        let mut lines: usize = ((*found).lines).len();
        let mut matches: usize = if spans {
            submatch_total_for(&(*found), suppress_zero_span_floor(&(*opts)))
        } else {
            0
        };
        if pos {
            lines = if let Shape::Quiet = (shape) {
                inverted_count_capped(
                    count_terms(data, record_term(&(*opts))),
                    ((*found).lines).len(),
                    limit,
                )
            } else {
                0
            };
            matches = 0;
        };
        let mut searched: usize =
            if !(passthru_on) && !((*opts).invert) && (lines > 0) && budget_hit {
                (((*found).lines)[(lines - 1)]).full_end
            } else {
                data.len()
            };
        let mut matched: bool = (lines > 0);
        let mut bytes_printed: usize = 0;
        let mut elapsed_ns: usize = 0;
        if !(matches!(shape, Shape::Quiet)) {
            if passthru_on {
                let mut stop_at: usize = if budget_spent((*opts).limit) {
                    0
                } else {
                    data.len()
                };
                let mut j_before: usize = if track_stats { (*sink).len() } else { 0 };
                let mut pst: PassthruState = PassthruState {
                    started: false,
                    printed_any: (*ctx).printed_any,
                    remaining: limit,
                    matched_lines: 0,
                };
                render_passthru_block(
                    &mut (*sink),
                    path,
                    data,
                    &(*found),
                    1,
                    0,
                    &(*opts),
                    &(*e),
                    fmt_for(&(*opts), color),
                    stop_at,
                    &mut (pst),
                );
                (*ctx).printed_any = pst.printed_any;
                if pos {
                    lines = pst.matched_lines;
                    matched = (lines > 0);
                };
                if track_stats {
                    bytes_printed = stats_visible_len(
                        &(&((*sink).as_slice())[j_before..(*sink).len()]),
                        (color && !((*opts).json)),
                    );
                    elapsed_ns = elapsed_since(start_ns);
                    if (*opts).json && pst.started {
                        let mut jpath_5: Bytes = json_path(path, &(*opts));
                        json_end_stats(
                            &mut (*sink),
                            &((jpath_5).as_slice()),
                            searched,
                            lines,
                            matches,
                            None,
                            bytes_printed,
                            elapsed_ns,
                            true,
                        );
                    };
                };
            } else if let Shape::Context = (shape) {
                let mut j_before: usize = if track_stats { (*sink).len() } else { 0 };
                if (lines > 0) {
                    if null_data {
                        (feed_records(
                            &mut (*ctx),
                            &mut (*sink),
                            &(*paint),
                            &(*e),
                            data,
                            &(*found),
                            1,
                            0,
                            win_end,
                        ))?;
                    } else {
                        (feed_lines(
                            &mut (*ctx),
                            &mut (*sink),
                            &(*paint),
                            &(*e),
                            data,
                            &(*found),
                            1,
                            0,
                            win_end,
                        ))?;
                    };
                };
                (Ctx_finish_with(&mut (*ctx), &mut (*sink), &(*paint), &(*e)))?;
                if track_stats {
                    bytes_printed = stats_visible_len(
                        &(&((*sink).as_slice())[j_before..(*sink).len()]),
                        (color && !((*opts).json)),
                    );
                    elapsed_ns = elapsed_since(start_ns);
                    if (*opts).json && (*ctx).started {
                        let mut jpath_6: Bytes = json_path(path, &(*opts));
                        json_end_stats(
                            &mut (*sink),
                            &((jpath_6).as_slice()),
                            searched,
                            (*ctx).matched_lines,
                            (*ctx).matches,
                            None,
                            bytes_printed,
                            elapsed_ns,
                            true,
                        );
                    };
                };
            } else if (*opts).json {
                elapsed_ns = elapsed_since(start_ns);
                if (lines > 0) {
                    let mut j_before: usize = (*sink).len();
                    let mut jpath_7: Bytes = json_path(path, &(*opts));
                    json_begin(&mut (*sink), &((jpath_7).as_slice()));
                    render_scan_block(
                        &mut (*sink),
                        path,
                        data,
                        &(*found),
                        1,
                        0,
                        &(*opts),
                        &(*e),
                        color,
                    );
                    bytes_printed = ((*sink).len() - j_before);
                    elapsed_ns = elapsed_since(start_ns);
                    let mut jpath_8: Bytes = json_path(path, &(*opts));
                    json_end_stats(
                        &mut (*sink),
                        &((jpath_8).as_slice()),
                        searched,
                        lines,
                        matches,
                        None,
                        bytes_printed,
                        elapsed_ns,
                        true,
                    );
                };
            } else if ((is_count_mode(&(*opts)) || (matches!((*opts).mode, Mode::List)))
                || (matches!((*opts).mode, Mode::FilesWithoutMatch)))
            {
                matched =
                    emit_summary_mode(&mut (*sink), path, &(*opts), shape, lines, matches, color);
                if (*opts).stats {
                    elapsed_ns = elapsed_since(start_ns);
                };
            } else if (lines > 0) {
                let mut b_before: usize = if (*opts).stats { (*sink).len() } else { 0 };
                if use_heading(&(*opts)) {
                    let mut shown: Bytes = shown_path_bytes(path, (*opts).path_separator);
                    push_heading(
                        &mut (*sink),
                        &((shown).as_slice()),
                        fmt_for(&(*opts), color),
                        (*opts).with_filename,
                        heading_gap((*ctx).printed_any),
                    );
                    (*ctx).printed_any = true;
                };
                render_scan_block(
                    &mut (*sink),
                    path,
                    data,
                    &(*found),
                    1,
                    0,
                    &(*opts),
                    &(*e),
                    color,
                );
                if (*opts).stats {
                    bytes_printed =
                        stats_visible_len(&(&((*sink).as_slice())[b_before..(*sink).len()]), color);
                    elapsed_ns = elapsed_since(start_ns);
                };
            } else if (*opts).stats {
                elapsed_ns = elapsed_since(start_ns);
            };
        } else if let Mode::FilesWithoutMatch = ((*opts).mode) {
            matched = ((lines == 0) && !(budget_spent((*opts).limit)));
            if track_stats {
                elapsed_ns = elapsed_since(start_ns);
            };
        } else if track_stats {
            elapsed_ns = elapsed_since(start_ns);
        };
        FileHit {
            matched: matched,
            matched_lines: lines,
            matches: matches,
            searched: searched,
            bytes_printed: bytes_printed,
            elapsed_ns: elapsed_ns,
        }
    })
}

// apps/bgrep/file/stream.blood:214
pub fn search_slice_null_data(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut data: &[u8],
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
) -> Result<FileHit, Many> {
    Ok({
        let mut o: Options = copy_options(&(*opts));
        o.crlf = false;
        o.text = true;
        let mut limit: Option<usize> = file_limit(&(o));
        if is_count_only(&(o)) {
            let mut found: Scan = (scan_records(data, &(o), &(*e), limit, false))?;
            let mut lines: usize = (found.lines).len();
            let mut matched: bool =
                emit_summary_mode(&mut (*sink), path, &(o), shape, lines, 0, color);
            return Ok(FileHit {
                matched: matched,
                matched_lines: lines,
                matches: 0,
                searched: data.len(),
                bytes_printed: 0,
                elapsed_ns: 0,
            });
        };
        let mut track_stats: bool = (o.json || o.stats);
        let mut start_ns: usize = if track_stats { std_perf_now_ns() } else { 0 };
        let mut passthru_on: bool = (o.passthru && ((matches!(o.mode, Mode::Lines)) || o.json));
        let mut pos: bool = (passthru_on && o.invert);
        let mut spans: bool = if pos {
            positive_spans(&(o), color)
        } else {
            needs_spans(&(o), color)
        };
        let mut found: Scan = if pos {
            (scan_records_positive(data, &(o), &(*e), None, spans))?
        } else {
            (scan_records(data, &(o), &(*e), limit, spans))?
        };
        (emit_scanned_slice(
            path,
            &(o),
            &(*e),
            color,
            data,
            &mut (found),
            limit,
            passthru_on,
            pos,
            spans,
            track_stats,
            start_ns,
            true,
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
        ))?
    })
}

// apps/bgrep/file/stream.blood:241
pub fn search_slice_direct(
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
        if (*opts).multiline {
            return Ok((search_multiline_slice(
                path,
                &(*opts),
                &(*e),
                color,
                data,
                check,
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
            ))?);
        };
        let mut limit: Option<usize> = file_limit(&(*opts));
        if is_count_only(&(*opts)) {
            if !((*opts).text) && (matches!(check, BinaryCheck::Needed)) && is_binary(data) {
                return Ok(skipped_binary_hit(&(*opts)));
            };
            let mut lines: usize = (count_block(data, &(*opts), &(*e), limit))?;
            let mut matched: bool =
                emit_summary_mode(&mut (*sink), path, &(*opts), shape, lines, 0, color);
            return Ok(FileHit {
                matched: matched,
                matched_lines: lines,
                matches: 0,
                searched: data.len(),
                bytes_printed: 0,
                elapsed_ns: 0,
            });
        };
        if (is_direct_human(&(*opts), color, shape)
            || is_direct_only_match(&(*opts), color, shape, &(*e)))
        {
            if !((*opts).text) && (matches!(check, BinaryCheck::Needed)) && is_binary(data) {
                return Ok(no_hit());
            };
            let mut path_buf: Bytes = display_path(path, (*opts).with_filename);
            let mut hh: HumanHit = (scan_human_block_reuse(
                data,
                &mut (path_buf),
                1,
                &(*opts),
                &(*e),
                limit,
                &mut (*sink),
            ))?;
            let mut searched: usize =
                if (hh.matched_lines > 0) && reached_limit(hh.matched_lines, limit) {
                    hh.last_full_end
                } else {
                    data.len()
                };
            return Ok(FileHit {
                matched: (hh.matched_lines > 0),
                matched_lines: hh.matched_lines,
                matches: hh.matches,
                searched: searched,
                bytes_printed: 0,
                elapsed_ns: 0,
            });
        };
        let mut track_stats: bool = ((*opts).json || (*opts).stats);
        let mut start_ns: usize = if track_stats { std_perf_now_ns() } else { 0 };
        let mut passthru_on: bool =
            ((*opts).passthru && ((matches!((*opts).mode, Mode::Lines)) || (*opts).json));
        let mut pos: bool = (passthru_on && (*opts).invert);
        let mut spans: bool = if pos {
            positive_spans(&(*opts), color)
        } else {
            needs_spans(&(*opts), color)
        };
        let mut found: Scan = if pos {
            if !(matches!(check, BinaryCheck::Checked)) && !((*opts).text) && is_binary(data) {
                Scan {
                    lines: Vec::<LineMatch>::new(),
                    binary: true,
                }
            } else {
                (scan_block_positive(data, &(*opts), &(*e), None, spans))?
            }
        } else if let BinaryCheck::Checked = (check) {
            (scan_block(data, &(*opts), &(*e), limit, spans))?
        } else {
            (scan_whole(data, &(*opts), &(*e), limit, spans))?
        };
        if found.binary {
            return Ok(skipped_binary_hit(&(*opts)));
        };
        (emit_scanned_slice(
            path,
            &(*opts),
            &(*e),
            color,
            data,
            &mut (found),
            limit,
            passthru_on,
            pos,
            spans,
            track_stats,
            start_ns,
            false,
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
        ))?
    })
}

// apps/bgrep/file/stream.blood:284
pub fn search_slice_live(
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
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut live: bool = ((((((((!(matches!(sink_mode, SinkMode::Buffer))
            && ((*opts).json || (*opts).vimgrep))
            && !((*opts).multiline))
            && !((*opts).passthru))
            && !(matches!(shape, Shape::Context)))
            && !(matches!(shape, Shape::Quiet)))
            && !(is_count_mode(&(*opts))))
            && !(matches!((*opts).mode, Mode::List)))
            && !(matches!((*opts).mode, Mode::FilesWithoutMatch)));
        if !(live) {
            let mut hit: FileHit = (search_slice(
                path,
                &(*opts),
                &(*e),
                color,
                data,
                check,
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
        let mut decoded: Bytes = Vec::<u8>::new();
        let mut slice_data: &[u8] = if (*opts).null_data {
            let (mut tc, skip) = Transcoder_sniff((*opts).encoding, data);
            if Transcoder_needs_decode(tc) {
                if (data.len() > skip) {
                    Transcoder_decode_chunk(
                        &mut (tc),
                        &(&(data)[skip..data.len()]),
                        true,
                        &mut (decoded),
                    );
                };
                (decoded).as_slice()
            } else if let BomKind::Utf8 = (tc.bom) {
                (&(data)[skip..data.len()])
            } else {
                data
            }
        } else {
            data
        };
        let mut o: Options = if (*opts).null_data {
            let mut n_o: Options = copy_options(&(*opts));
            n_o.crlf = false;
            n_o.text = true;
            n_o.clone()
        } else {
            (*opts).clone()
        };
        let mut limit: Option<usize> = file_limit(&(o));
        let mut start_ns: usize = std_perf_now_ns();
        let mut spans: bool = needs_spans(&(o), color);
        let mut found: Scan = if o.null_data {
            (scan_records(slice_data, &(o), &(*e), limit, spans))?
        } else if let BinaryCheck::Checked = (check) {
            (scan_block(slice_data, &(o), &(*e), limit, spans))?
        } else {
            (scan_whole(slice_data, &(o), &(*e), limit, spans))?
        };
        if found.binary {
            return Ok(skipped_binary_hit(&(o)));
        };
        let mut budget_hit: bool =
            (((found.lines).len() > 0) && reached_limit((found.lines).len(), limit));
        let mut lines: usize = (found.lines).len();
        let mut matches: usize = if spans {
            submatch_total_for(&(found), suppress_zero_span_floor(&(o)))
        } else {
            0
        };
        let mut searched: usize = if !(o.invert) && (lines > 0) && budget_hit {
            ((found.lines)[(lines - 1)]).full_end
        } else {
            slice_data.len()
        };
        let mut bytes_printed: usize = 0;
        let mut elapsed_ns: usize = 0;
        if o.json {
            if (lines > 0) {
                let mut jb: usize = (*sink).len();
                let mut jpath_9: Bytes = json_path(path, &(o));
                json_begin(&mut (*sink), &((jpath_9).as_slice()));
                let mut head: usize = ((*sink).len() - jb);
                let mut body: usize = (render_scan_block_live(
                    &mut (*sink),
                    path,
                    slice_data,
                    &(found),
                    1,
                    0,
                    &(o),
                    &(*e),
                    color,
                    sink_mode,
                ))?;
                bytes_printed = (head + body);
                elapsed_ns = elapsed_since(start_ns);
                let mut jpath_10: Bytes = json_path(path, &(o));
                json_end_stats(
                    &mut (*sink),
                    &((jpath_10).as_slice()),
                    searched,
                    lines,
                    matches,
                    None,
                    bytes_printed,
                    elapsed_ns,
                    true,
                );
            } else {
                elapsed_ns = elapsed_since(start_ns);
            };
        } else if (lines > 0) {
            let mut emitted: usize = (render_scan_block_live(
                &mut (*sink),
                path,
                slice_data,
                &(found),
                1,
                0,
                &(o),
                &(*e),
                color,
                sink_mode,
            ))?;
            if o.stats {
                bytes_printed = emitted;
                elapsed_ns = elapsed_since(start_ns);
            };
        } else if o.stats {
            elapsed_ns = elapsed_since(start_ns);
        };
        if should_flush(sink_mode, (*sink).len()) {
            (flush(&mut (*sink)))?;
        };
        FileHit {
            matched: (lines > 0),
            matched_lines: lines,
            matches: matches,
            searched: searched,
            bytes_printed: bytes_printed,
            elapsed_ns: elapsed_ns,
        }
    })
}

// apps/bgrep/file/stream.blood:363
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct StreamState {
    pub base: usize,
    pub line_no: usize,
    pub remaining: Option<usize>,
    pub matched_lines: usize,
    pub matches: usize,
    pub started: bool,
    pub stopped: Option<usize>,
    pub stop_line: usize,
    pub done: bool,
    pub binary_offset: Option<usize>,
    pub bytes_printed: usize,
    pub start_ns: usize,
}

// apps/bgrep/file/stream.blood:384
pub fn spend_budget(
    mut st: &mut StreamState,
    mut n: usize,
    mut record_stop: bool,
    mut stop_off: usize,
    mut stop_line: usize,
) -> () {
    if (n == 0) {
        return ();
    };
    if let Some(left) = ((*st).remaining) {
        let mut now: usize = if (left > n) { (left - n) } else { 0 };
        (*st).remaining = Some(now);
        if (now == 0) {
            if record_stop {
                (*st).stopped = Some(stop_off);
            };
            if (stop_line > 0) {
                (*st).stop_line = stop_line;
            } else {
                (*st).done = true;
            };
        };
    };
}

// apps/bgrep/file/stream.blood:402
pub fn stream_part(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut st: &mut StreamState,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut part: &[u8],
) -> Result<(), Many> {
    Ok({
        let mut term: u8 = record_term(&(*opts));
        if is_count_only(&(*opts)) {
            let mut n: usize = (count_part(part, &(*opts), &(*e), (*st).remaining))?;
            (*st).matched_lines = ((*st).matched_lines + n);
            spend_budget(&mut (*st), n, false, 0, 0);
            (*st).base = ((*st).base + part.len());
            return Ok(());
        };
        if (is_direct_human(&(*opts), (*paint).fmt.color, shape)
            || is_direct_only_match(&(*opts), (*paint).fmt.color, shape, &(*e)))
        {
            let mut path_buf: Bytes = display_path(path, (*opts).with_filename);
            let mut hh: HumanHit = (scan_human_block_reuse(
                part,
                &mut (path_buf),
                (*st).line_no,
                &(*opts),
                &(*e),
                (*st).remaining,
                &mut (*sink),
            ))?;
            let mut n: usize = hh.matched_lines;
            (*st).matched_lines = ((*st).matched_lines + n);
            (*st).matches += hh.matches;
            {
                let a_3 = ((*st).base + hh.last_full_end);
                spend_budget(&mut (*st), n, true, a_3, 0)
            };
            (*st).base = ((*st).base + part.len());
            if (*opts).line_number && !((*st).done) {
                (*st).line_no =
                    (hh.number + count_byte_avx2(&(&(part)[hh.counted_at..part.len()]), NL));
            };
            return Ok(());
        };
        let mut passthru_on: bool =
            ((*opts).passthru && ((matches!((*opts).mode, Mode::Lines)) || (*opts).json));
        let mut pos: bool = (passthru_on && (*opts).invert);
        let mut spans: bool = if pos {
            positive_spans(&(*opts), (*paint).fmt.color)
        } else {
            needs_spans(&(*opts), (*paint).fmt.color)
        };
        let mut has_after_ctx: bool =
            ((matches!(shape, Shape::Context)) || (is_count_mode(&(*opts)) && !((*opts).passthru)));
        let mut in_after_tail: bool = (has_after_ctx && ((*st).stop_line > 0));
        if in_after_tail {
            if ((*st).line_no <= (*st).stop_line) {
                let mut owed: usize = (((*st).stop_line - (*st).line_no) + 1);
                let mut tail_end: usize = skip_n_terms(part, 0, owed, term);
                let mut sub: &[u8] = (&(part)[0..tail_end]);
                let mut found: Scan = (scan_part(sub, &(*opts), &(*e), None, spans))?;
                let mut n: usize = (found.lines).len();
                let mut matches: usize = if spans {
                    submatch_total_for(&(found), suppress_zero_span_floor(&(*opts)))
                } else {
                    0
                };
                if let Shape::Context = (shape) {
                    let mut jb: usize = if ((*opts).json || (*opts).stats) {
                        (*sink).len()
                    } else {
                        0
                    };
                    if (*opts).null_data {
                        (feed_records(
                            &mut (*ctx),
                            &mut (*sink),
                            &(*paint),
                            &(*e),
                            sub,
                            &(found),
                            (*st).line_no,
                            (*st).base,
                            (*st).stop_line,
                        ))?;
                    } else {
                        (feed_lines(
                            &mut (*ctx),
                            &mut (*sink),
                            &(*paint),
                            &(*e),
                            sub,
                            &(found),
                            (*st).line_no,
                            (*st).base,
                            (*st).stop_line,
                        ))?;
                    };
                    if ((*opts).json || (*opts).stats) {
                        (*st).bytes_printed += stats_visible_len(
                            &(&((*sink).as_slice())[jb..(*sink).len()]),
                            ((*paint).fmt.color && !((*opts).json)),
                        );
                    };
                };
                (*st).matched_lines = ((*st).matched_lines + n);
                (*st).matches = ((*st).matches + matches);
                if (n > 0) {
                    (*st).stopped = Some(((*st).base + ((found.lines)[(n - 1)]).full_end));
                };
            };
            (*st).base = ((*st).base + part.len());
            (*st).line_no = ((*st).line_no + count_byte_avx2(part, term));
            if ((*st).line_no > (*st).stop_line) {
                (*st).done = true;
            };
            return Ok(());
        };
        let mut found: Scan = if pos {
            (scan_part_positive(part, &(*opts), &(*e), None, spans))?
        } else {
            (scan_part(part, &(*opts), &(*e), (*st).remaining, spans))?
        };
        let mut raw_n: usize = (found.lines).len();
        let mut stop: usize = (*st).stop_line;
        let mut hit_now: bool = false;
        if has_after_ctx && ((*opts).after > 0) {
            if let Some(left) = ((*st).remaining) {
                if (left > 0) && (left <= raw_n) {
                    stop = sat_add(
                        ((*st).line_no - 1),
                        window_end(&(found), Some(left), (*opts).after),
                    );
                    hit_now = true;
                };
            };
        };
        if hit_now {
            (extend_after_matches(part, &mut (found), &(*opts), &(*e), spans, (*opts).after))?;
        };
        let mut n: usize = (found.lines).len();
        let mut matches: usize = if spans {
            submatch_total_for(&(found), suppress_zero_span_floor(&(*opts)))
        } else {
            0
        };
        let mut need_line_no: bool = (((((*opts).line_number || (*opts).json) || passthru_on)
            || (matches!(shape, Shape::Context)))
            || (has_after_ctx && ((*opts).after > 0)));
        let mut term_bytes: usize = if (need_line_no || (pos && (matches!(shape, Shape::Quiet)))) {
            count_byte_avx2(part, term)
        } else {
            0usize
        };
        if pos {
            n = if let Shape::Quiet = (shape) {
                let mut total: usize = if (part.len() == 0) {
                    0
                } else if ((part)[(part.len() - 1)] == term) {
                    term_bytes
                } else {
                    (term_bytes + 1)
                };
                inverted_count_capped(total, raw_n, (*st).remaining)
            } else {
                0
            };
            matches = 0;
        };
        let mut track_stats: bool = ((*opts).json || (*opts).stats);
        let mut line_no_done: bool = false;
        if !(matches!(shape, Shape::Quiet)) {
            if passthru_on {
                let mut stop_at: usize = if budget_spent((*opts).limit) {
                    0
                } else {
                    part.len()
                };
                let mut jb: usize = if track_stats { (*sink).len() } else { 0 };
                let mut pst: PassthruState = PassthruState {
                    started: (*st).started,
                    printed_any: (*ctx).printed_any,
                    remaining: (*st).remaining,
                    matched_lines: 0,
                };
                render_passthru_block(
                    &mut (*sink),
                    path,
                    part,
                    &(found),
                    (*st).line_no,
                    (*st).base,
                    &(*opts),
                    &(*e),
                    (*paint).fmt,
                    stop_at,
                    &mut (pst),
                );
                (*st).started = pst.started;
                (*ctx).printed_any = pst.printed_any;
                if pos {
                    (*st).remaining = pst.remaining;
                    n = pst.matched_lines;
                };
                if track_stats {
                    (*st).bytes_printed += stats_visible_len(
                        &(&((*sink).as_slice())[jb..(*sink).len()]),
                        ((*paint).fmt.color && !((*opts).json)),
                    );
                };
            } else if let Shape::Context = (shape) {
                if (n == 0)
                    && (stop == 0)
                    && (matches!((*opts).limit, None))
                    && !((*opts).null_data)
                {
                    let mut exact_ln: bool = ((*opts).line_number || (*opts).json);
                    let mut next_ln: usize = (*st).line_no;
                    if skip_zero_hit_context(
                        &mut (*ctx),
                        part,
                        &mut (next_ln),
                        (*st).base,
                        exact_ln,
                    ) {
                        (*st).line_no = next_ln;
                        line_no_done = true;
                    };
                };
                if !(line_no_done) {
                    let mut jb: usize = if track_stats { (*sink).len() } else { 0 };
                    if (*opts).null_data {
                        (feed_records(
                            &mut (*ctx),
                            &mut (*sink),
                            &(*paint),
                            &(*e),
                            part,
                            &(found),
                            (*st).line_no,
                            (*st).base,
                            stop,
                        ))?;
                    } else {
                        (feed_lines(
                            &mut (*ctx),
                            &mut (*sink),
                            &(*paint),
                            &(*e),
                            part,
                            &(found),
                            (*st).line_no,
                            (*st).base,
                            stop,
                        ))?;
                    };
                    if track_stats {
                        (*st).bytes_printed += stats_visible_len(
                            &(&((*sink).as_slice())[jb..(*sink).len()]),
                            ((*paint).fmt.color && !((*opts).json)),
                        );
                    };
                };
            } else if (*opts).json {
                if (n > 0) {
                    let mut jb: usize = (*sink).len();
                    if !((*st).started) {
                        let mut jpath_11: Bytes = json_path(path, &(*opts));
                        json_begin(&mut (*sink), &((jpath_11).as_slice()));
                        (*st).started = true;
                    };
                    render_scan_block(
                        &mut (*sink),
                        path,
                        part,
                        &(found),
                        (*st).line_no,
                        (*st).base,
                        &(*opts),
                        &(*e),
                        (*paint).fmt.color,
                    );
                    (*st).bytes_printed += ((*sink).len() - jb);
                };
            } else if ((is_count_mode(&(*opts)) || (matches!((*opts).mode, Mode::List)))
                || (matches!((*opts).mode, Mode::FilesWithoutMatch)))
            {
                ();
            } else if (n > 0) {
                let mut jb: usize = if (*opts).stats { (*sink).len() } else { 0 };
                if use_heading(&(*opts)) && !((*st).started) {
                    let mut shown: Bytes = shown_path_bytes(path, (*opts).path_separator);
                    push_heading(
                        &mut (*sink),
                        &((shown).as_slice()),
                        (*paint).fmt,
                        (*paint).with_filename,
                        heading_gap((*ctx).printed_any),
                    );
                    (*st).started = true;
                    (*ctx).printed_any = true;
                };
                render_scan_block(
                    &mut (*sink),
                    path,
                    part,
                    &(found),
                    (*st).line_no,
                    (*st).base,
                    &(*opts),
                    &(*e),
                    (*paint).fmt.color,
                );
                if (*opts).stats {
                    (*st).bytes_printed += stats_visible_len(
                        &(&((*sink).as_slice())[jb..(*sink).len()]),
                        (*paint).fmt.color,
                    );
                };
            };
        };
        (*st).matched_lines = ((*st).matched_lines + n);
        (*st).matches = ((*st).matches + matches);
        if (n > 0) {
            if passthru_on {
                if (!(pos) || (matches!(shape, Shape::Quiet))) {
                    let mut spent: usize = if pos { n } else { raw_n };
                    if let Some(left) = ((*st).remaining) {
                        (*st).remaining = Some(if (left > spent) { (left - spent) } else { 0 });
                    };
                };
            } else {
                {
                    let a_3 = ((*st).base + ((found.lines)[(n - 1)]).full_end);
                    spend_budget(&mut (*st), raw_n, true, a_3, stop)
                };
            };
        };
        (*st).base = ((*st).base + part.len());
        if !(line_no_done) && need_line_no {
            (*st).line_no = ((*st).line_no + term_bytes);
        };
        if ((*st).stop_line > 0) && ((*st).line_no > (*st).stop_line) {
            (*st).done = true;
        };
    })
}

// apps/bgrep/file/stream.blood:572
pub fn stream_part_live(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut st: &mut StreamState,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut part: &[u8],
    mut sink_mode: SinkMode,
) -> Result<(), Many> {
    Ok({
        let mut live: bool = ((((((((!(matches!(sink_mode, SinkMode::Buffer))
            && ((*opts).json || (*opts).vimgrep))
            && !((*opts).multiline))
            && !((*opts).passthru))
            && !(matches!(shape, Shape::Context)))
            && !(matches!(shape, Shape::Quiet)))
            && !(is_count_mode(&(*opts))))
            && !(matches!((*opts).mode, Mode::List)))
            && !(matches!((*opts).mode, Mode::FilesWithoutMatch)));
        if !(live) {
            (stream_part(
                path,
                &(*opts),
                &(*e),
                &mut (*st),
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
                part,
            ))?;
            return Ok(());
        };
        let mut spans: bool = needs_spans(&(*opts), (*paint).fmt.color);
        let mut found: Scan = (scan_part(part, &(*opts), &(*e), (*st).remaining, spans))?;
        let mut n: usize = (found.lines).len();
        let mut matches: usize = if spans {
            submatch_total_for(&(found), suppress_zero_span_floor(&(*opts)))
        } else {
            0
        };
        if (*opts).json {
            if (n > 0) {
                let mut head: usize = 0;
                if !((*st).started) {
                    let mut jb: usize = (*sink).len();
                    let mut jpath_12: Bytes = json_path(path, &(*opts));
                    json_begin(&mut (*sink), &((jpath_12).as_slice()));
                    head = ((*sink).len() - jb);
                    (*st).started = true;
                };
                let mut body: usize = (render_scan_block_live(
                    &mut (*sink),
                    path,
                    part,
                    &(found),
                    (*st).line_no,
                    (*st).base,
                    &(*opts),
                    &(*e),
                    (*paint).fmt.color,
                    sink_mode,
                ))?;
                (*st).bytes_printed += (head + body);
            };
        } else if (n > 0) {
            let mut emitted: usize = (render_scan_block_live(
                &mut (*sink),
                path,
                part,
                &(found),
                (*st).line_no,
                (*st).base,
                &(*opts),
                &(*e),
                (*paint).fmt.color,
                sink_mode,
            ))?;
            if (*opts).stats {
                (*st).bytes_printed += emitted;
            };
        };
        (*st).matched_lines = ((*st).matched_lines + n);
        (*st).matches = ((*st).matches + matches);
        let mut stop: usize = (*st).stop_line;
        if (n > 0) {
            {
                let a_3 = ((*st).base + ((found.lines)[(n - 1)]).full_end);
                spend_budget(&mut (*st), n, true, a_3, stop)
            };
        };
        (*st).base = ((*st).base + part.len());
        if ((*opts).line_number || (*opts).json) {
            (*st).line_no = ((*st).line_no + count_byte_avx2(part, record_term(&(*opts))));
        };
        if ((*st).stop_line > 0) && ((*st).line_no > (*st).stop_line) {
            (*st).done = true;
        };
    })
}

// apps/bgrep/file/stream.blood:616
pub fn finish_stream_ok(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut st: StreamState,
    mut size: usize,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut searched: usize = hit_search(st, size);
        let mut matched: bool = (st.matched_lines > 0);
        let mut bp: usize = st.bytes_printed;
        let mut elapsed_ns: usize = 0;
        let mut track_stats: bool = ((*opts).json || (*opts).stats);
        if !(matches!(shape, Shape::Quiet)) {
            if let Shape::Context = (shape) {
                let mut jb: usize = if track_stats { (*sink).len() } else { 0 };
                (Ctx_finish_with(&mut (*ctx), &mut (*sink), &(*paint), &(*e)))?;
                if track_stats {
                    bp += stats_visible_len(
                        &(&((*sink).as_slice())[jb..(*sink).len()]),
                        ((*paint).fmt.color && !((*opts).json)),
                    );
                    elapsed_ns = elapsed_since(st.start_ns);
                    if (*opts).json && (*ctx).started {
                        let mut jpath_13: Bytes = json_path(path, &(*opts));
                        json_end_stats(
                            &mut (*sink),
                            &((jpath_13).as_slice()),
                            searched,
                            (*ctx).matched_lines,
                            (*ctx).matches,
                            st.binary_offset,
                            bp,
                            elapsed_ns,
                            true,
                        );
                    };
                };
            } else if (*opts).json {
                elapsed_ns = elapsed_since(st.start_ns);
                if st.started {
                    let mut jpath_14: Bytes = json_path(path, &(*opts));
                    json_end_stats(
                        &mut (*sink),
                        &((jpath_14).as_slice()),
                        searched,
                        st.matched_lines,
                        st.matches,
                        st.binary_offset,
                        bp,
                        elapsed_ns,
                        true,
                    );
                };
            } else if ((is_count_mode(&(*opts)) || (matches!((*opts).mode, Mode::List)))
                || (matches!((*opts).mode, Mode::FilesWithoutMatch)))
            {
                matched = emit_summary_mode(
                    &mut (*sink),
                    path,
                    &(*opts),
                    shape,
                    st.matched_lines,
                    st.matches,
                    (*paint).fmt.color,
                );
                if (*opts).stats {
                    elapsed_ns = elapsed_since(st.start_ns);
                };
            } else if (*opts).stats {
                elapsed_ns = elapsed_since(st.start_ns);
            };
        } else if let Mode::FilesWithoutMatch = ((*opts).mode) {
            matched = ((st.matched_lines == 0) && !(budget_spent((*opts).limit)));
            if track_stats {
                elapsed_ns = elapsed_since(st.start_ns);
            };
        } else if track_stats {
            elapsed_ns = elapsed_since(st.start_ns);
        };
        if should_flush(sink_mode, (*sink).len()) {
            (flush(&mut (*sink)))?;
        };
        FileHit {
            matched: matched,
            matched_lines: st.matched_lines,
            matches: st.matches,
            searched: searched,
            bytes_printed: bp,
            elapsed_ns: elapsed_ns,
        }
    })
}

// apps/bgrep/file/stream.blood:657
pub fn finish_stream_binary(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut origin: PathOrigin,
    mut nul_abs: usize,
    mut tc: &mut Transcoder,
    mut st: &mut StreamState,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut explicit: bool = treat_as_binary(&(*opts), origin);
        if !(explicit) && (matches!((*opts).mode, Mode::FilesWithoutMatch)) {
            (*carry).clear();
            return Ok(skipped_binary_hit(&(*opts)));
        };
        if !(explicit) && (matches!((*opts).mode, Mode::List)) && (*opts).invert {
            (*carry).clear();
            return Ok(no_hit());
        };
        let mut drain_prefix: bool = if let PathOrigin::Explicit = (origin) {
            (nul_abs >= READ_BLOCK)
        } else {
            reports_walked_binary_prefix(&(*opts), nul_abs)
        };
        if drain_prefix
            && !(Transcoder_needs_decode((*tc)))
            && (nul_abs > (*st).base)
            && !((*st).done)
        {
            let mut nul_rel: usize = (nul_abs - (*st).base);
            let mut lim: usize = if (nul_rel <= (*carry).len()) {
                nul_rel
            } else {
                (*carry).len()
            };
            let mut pre_cut: usize = last_line_end(&(&((*carry).as_slice())[0..lim]), 0);
            if (pre_cut > 0) {
                {
                    let mut part: &[u8] = (*carry).as_slice();
                    (stream_part(
                        path,
                        &(*opts),
                        &(*e),
                        &mut (*st),
                        &mut (*sink),
                        &mut (*ctx),
                        &(*paint),
                        shape,
                        &(&(part)[0..pre_cut]),
                    ))?;
                };
                if should_flush(sink_mode, (*sink).len()) {
                    (flush(&mut (*sink)))?;
                };
                (*carry).consume(pre_cut);
            };
            if let Some(left) = ((*st).remaining) {
                let mut passthru_on: bool =
                    ((*opts).passthru && ((matches!((*opts).mode, Mode::Lines)) || (*opts).json));
                if (left == 0)
                    && ((*st).stop_line == 0)
                    && (!(passthru_on) || budget_spent((*opts).limit))
                {
                    (*st).done = true;
                };
            };
            if (*st).done {
                (*carry).clear();
                (*st).binary_offset = None;
                return Ok((finish_stream_ok(
                    path,
                    &(*opts),
                    &(*e),
                    (*st),
                    (*st).base,
                    &mut (*sink),
                    &mut (*ctx),
                    &(*paint),
                    shape,
                    sink_mode,
                ))?);
            };
        };
        if ((*st).matched_lines > 0) {
            if let Mode::FilesWithoutMatch = ((*opts).mode) {
                (*carry).clear();
                return Ok(FileHit {
                    matched: false,
                    matched_lines: (*st).matched_lines,
                    matches: (*st).matches,
                    searched: (*st).base,
                    bytes_printed: 0,
                    elapsed_ns: 0,
                });
            };
            (*carry).clear();
            let mut bp: usize = (*st).bytes_printed;
            let mut elapsed_ns: usize = 0;
            if !(matches!(shape, Shape::Quiet)) {
                if let Shape::Context = (shape) {
                    let mut jb: usize = if (*opts).json { (*sink).len() } else { 0 };
                    (Ctx_finish_with(&mut (*ctx), &mut (*sink), &(*paint), &(*e)))?;
                    if (*opts).json {
                        bp += ((*sink).len() - jb);
                        elapsed_ns = elapsed_since((*st).start_ns);
                        if (*ctx).started {
                            let mut jpath_15: Bytes = json_path(path, &(*opts));
                            json_end_stats(
                                &mut (*sink),
                                &((jpath_15).as_slice()),
                                (*st).base,
                                (*ctx).matched_lines,
                                (*ctx).matches,
                                (*st).binary_offset,
                                bp,
                                elapsed_ns,
                                true,
                            );
                        };
                    };
                } else if (*opts).json {
                    elapsed_ns = elapsed_since((*st).start_ns);
                    if (*st).started {
                        let mut jpath_16: Bytes = json_path(path, &(*opts));
                        json_end_stats(
                            &mut (*sink),
                            &((jpath_16).as_slice()),
                            (*st).base,
                            (*st).matched_lines,
                            (*st).matches,
                            (*st).binary_offset,
                            bp,
                            elapsed_ns,
                            true,
                        );
                    };
                } else if is_count_mode(&(*opts)) {
                    if !(explicit) {
                        return Ok(no_hit());
                    };
                    push_count(
                        &mut (*sink),
                        path,
                        count_value_for(&(*opts), (*st).matched_lines, (*st).matches),
                        &(*opts),
                        (*paint).fmt.color,
                    );
                } else if let Mode::List = ((*opts).mode) {
                    push_path(&mut (*sink), path, &(*opts), (*paint).fmt.color);
                };
                if !((*opts).json) && (matches!((*opts).mode, Mode::Lines)) {
                    let mut nb0: usize = if (*opts).stats { (*sink).len() } else { 0 };
                    let mut fmt: Format = fmt_for(&(*opts), (*paint).fmt.color);
                    fmt.show_path = (*opts).with_filename;
                    let mut notice: BinaryNotice = if explicit {
                        BinaryNotice::Matches
                    } else {
                        BinaryNotice::StoppedAfterMatch
                    };
                    let mut shown: Bytes = shown_path_bytes(path, (*opts).path_separator);
                    push_binary_notice(&mut (*sink), &((shown).as_slice()), fmt, notice, nul_abs);
                    if (*opts).stats {
                        bp += stats_visible_len(
                            &(&((*sink).as_slice())[nb0..(*sink).len()]),
                            (*paint).fmt.color,
                        );
                        elapsed_ns = elapsed_since((*st).start_ns);
                    };
                } else if (*opts).stats && !((*opts).json) {
                    elapsed_ns = elapsed_since((*st).start_ns);
                };
            } else if ((*opts).json || (*opts).stats) {
                elapsed_ns = elapsed_since((*st).start_ns);
            };
            if should_flush(sink_mode, (*sink).len()) {
                (flush(&mut (*sink)))?;
            };
            return Ok(FileHit {
                matched: true,
                matched_lines: (*st).matched_lines,
                matches: (*st).matches,
                searched: (*st).base,
                bytes_printed: bp,
                elapsed_ns: elapsed_ns,
            });
        };
        if (!(explicit) || budget_spent((*opts).limit)) {
            (*carry).clear();
            let mut elapsed_ns: usize = if ((*opts).json || (*opts).stats) {
                elapsed_since((*st).start_ns)
            } else {
                0
            };
            return Ok(FileHit {
                matched: false,
                matched_lines: 0,
                matches: 0,
                searched: (*st).base,
                bytes_printed: 0,
                elapsed_ns: elapsed_ns,
            });
        };
        // binary_tests.blood:1002 and :1159 require a notice for a later match
        // in an explicit context search. Keep scanning without printing those lines.
        if (nul_abs < READ_BLOCK || !matches!(origin, PathOrigin::Explicit) || (*opts).passthru)
            && !((*opts).quiet)
            && (matches!((*opts).mode, Mode::Lines))
            && (((*opts).before > 0) || (*opts).passthru)
        {
            let mut lim: usize = if (nul_abs <= (*st).base) {
                0
            } else if ((nul_abs - (*st).base) < (*carry).len()) {
                (nul_abs - (*st).base)
            } else {
                (*carry).len()
            };
            let mut one: Option<usize> = Some(1);
            let mut hit: bool = ((lim > 0)
                && ((count_block(&(&((*carry).as_slice())[0..lim]), &(*opts), &(*e), one))? > 0));
            let mut searched: usize = ((*st).base + lim);
            (*carry).clear();
            let mut out_hit: FileHit = if hit {
                emit_explicit_binary_hit(
                    path,
                    &(*opts),
                    (*paint).fmt.color,
                    shape,
                    nul_abs,
                    searched,
                    &mut (*sink),
                )
            } else {
                emit_explicit_binary_miss(
                    path,
                    &(*opts),
                    (*paint).fmt.color,
                    shape,
                    searched,
                    &mut (*sink),
                )
            };
            if should_flush(sink_mode, (*sink).len()) {
                (flush(&mut (*sink)))?;
            };
            return Ok(out_hit);
        };
        let mut res: (bool, usize) =
            (fd_has_match_tc(&(*opts), &(*e), &(*fd), &mut (*tc), &mut (*carry)))?;
        let mut hit: FileHit = if res.0 {
            emit_explicit_binary_hit(
                path,
                &(*opts),
                (*paint).fmt.color,
                shape,
                nul_abs,
                nul_abs,
                &mut (*sink),
            )
        } else {
            emit_explicit_binary_miss(
                path,
                &(*opts),
                (*paint).fmt.color,
                shape,
                nul_abs,
                &mut (*sink),
            )
        };
        if should_flush(sink_mode, (*sink).len()) {
            (flush(&mut (*sink)))?;
        };
        hit
    })
}

// apps/bgrep/file/stream.blood:787
pub fn finish_huge_nul(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut origin: PathOrigin,
    mut nul_abs: usize,
    mut from_in: usize,
    mut st: &mut StreamState,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut size: usize,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut from: usize = from_in;
        let mut clean_abs: usize = ((nul_abs / READ_BLOCK) * READ_BLOCK);
        let mut blk_abs: usize = ((((*st).base / READ_BLOCK) + 1) * READ_BLOCK);
        while !((*st).done) && (blk_abs <= clean_abs) {
            let mut blk_end: usize = (blk_abs - (*st).base);
            let mut bcut: usize = last_line_end(&(&((*carry).as_slice())[0..blk_end]), from);
            if (bcut > 0) {
                {
                    let mut part: &[u8] = (*carry).as_slice();
                    (stream_part(
                        path,
                        &(*opts),
                        &(*e),
                        &mut (*st),
                        &mut (*sink),
                        &mut (*ctx),
                        &(*paint),
                        shape,
                        &(&(part)[0..bcut]),
                    ))?;
                };
                if should_flush(sink_mode, (*sink).len()) {
                    (flush(&mut (*sink)))?;
                };
                (*carry).consume(bcut);
            };
            from = (blk_abs - (*st).base);
            blk_abs += READ_BLOCK;
        }
        if let Some(left) = ((*st).remaining) {
            if (left == 0) && ((*st).stop_line == 0) {
                (*st).done = true;
            };
        };
        if (*st).done {
            return Ok((finish_stream_ok(
                path,
                &(*opts),
                &(*e),
                (*st),
                size,
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
                sink_mode,
            ))?);
        };
        (*st).binary_offset = Some(nul_abs);
        let mut tc: Transcoder = Transcoder_passthrough();
        (finish_stream_binary(
            path,
            &(*opts),
            &(*e),
            origin,
            nul_abs,
            &mut (tc),
            &mut (*st),
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            &(*fd),
            sink_mode,
        ))?
    })
}

// apps/bgrep/file/stream.blood:818
pub fn search_huge(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut fd: std_os_Fd,
    mut size: usize,
    mut origin: PathOrigin,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut raw_fd: i32 = std_os_into_raw(fd.clone());
        let mut owned_fd: std_os_Fd = std_os_from_raw(raw_fd);
        defer!(std_os_close_quiet(owned_fd.clone()));
        let mut step: usize = if (size == 0) { READ_BLOCK } else { CHUNK };
        (huge_search_step(
            path,
            &(*opts),
            &(*e),
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            &(owned_fd),
            raw_fd,
            size,
            origin,
            step,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file/stream.blood:827
pub const MMAP_LONGLINE_MAX: usize = 67108864;

// apps/bgrep/file/stream.blood:831
pub fn stream_human_mapped(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut data: &[u8],
    mut limit: Option<usize>,
    mut sink: &mut Bytes,
) -> Result<FileHit, Errno> {
    Ok({
        let mut found: Scan = (scan_block(data, &(*opts), &(*e), limit, false))?;
        let mut n: usize = (found.lines).len();
        let mut fmt: Format = fmt_for(&(*opts), false);
        for i in 0..n {
            let mut lm: LineMatch = (found.lines)[i].clone();
            let mut line: &[u8] = (&(data)[lm.start..lm.full_end]);
            if fmt.trim {
                let mut body_end: usize = if (line.len() > 0) && ((line)[(line.len() - 1)] == NL) {
                    (line.len() - 1)
                } else {
                    line.len()
                };
                let mut start: usize = 0;
                while (start < body_end) && is_trim_ws((line)[start]) {
                    start += 1;
                }
                line = (&(line)[start..line.len()]);
            };
            if (line.len() >= OUT_CHUNK) {
                if fmt.show_path {
                    (*sink).extend_from_slice(path);
                    (*sink).extend_from_slice(((*opts).field_sep).as_bytes());
                };
                if fmt.show_line {
                    (*sink).push_u64(lm.number);
                    (*sink).extend_from_slice(((*opts).field_sep).as_bytes());
                };
                (flush(&mut (*sink)))?;
                (std_os_write_raw_all(1, line))?;
                if ((line)[(line.len() - 1)] != NL) {
                    (*sink).push(NL);
                };
            } else {
                emit_human_line(
                    &mut (*sink),
                    path,
                    &((*opts).field_sep),
                    fmt.show_path,
                    fmt.show_line,
                    lm.number,
                    line,
                    fmt.trim,
                );
                if ((*sink).len() >= OUT_CHUNK) {
                    (flush(&mut (*sink)))?;
                };
            };
        }
        let mut budget_hit: bool = ((n > 0) && reached_limit(n, limit));
        let mut searched: usize = if budget_hit {
            ((found.lines)[(n - 1)]).full_end
        } else {
            data.len()
        };
        FileHit {
            matched: (n > 0),
            matched_lines: n,
            matches: 0,
            searched: searched,
            bytes_printed: 0,
            elapsed_ns: 0,
        }
    })
}

// apps/bgrep/file/stream.blood:870
pub fn engine_literal_no_nul(mut e: &Engine) -> bool {
    match *e {
        Engine::Literal {
            needle: ref needle, ..
        } => {
            (((needle).len() > 0)
                && (find_nul_range(&((needle).as_slice()), 0, (needle).len()) == (needle).len()))
        }
        Engine::Literals {
            plan: ref plan,
            has_empty: has_empty,
            ..
        } => {
            (!(has_empty)
                && 'done: {
                    for i in 0..(plan.needles).len() {
                        let mut n: &[u8] = ((plan.needles)[i]).as_slice();
                        if ((n.len() == 0) || (find_nul_range(n, 0, n.len()) < n.len())) {
                            break 'done false;
                        };
                    }
                    { true }
                })
        }
        Engine::Regex { .. } | Engine::Pcre { .. } => false,
    }
}

// apps/bgrep/file/stream.blood:882
pub fn open_read_map(mut path: &[u8]) -> Result<std_ReadMap, Errno> {
    Ok({
        let mut fd: std_os_Fd = (open_read_bytes(path))?;
        defer!(std_os_close_quiet(fd.clone()));
        (std_os_mmap_ro_fd((fd).borrow(), std_os_regular_file_size(fd.clone())))?
    })
}
