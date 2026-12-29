// Ported from apps/bgrep/file.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/file.blood:9
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum PathOrigin {
    Walked,
    Explicit,
}

// apps/bgrep/file.blood:16
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum SinkMode {
    Buffer,
    Flush,
    LineFlush,
}

// apps/bgrep/file.blood:23
#[inline]
pub fn should_flush(mut sink_mode: SinkMode, mut len: usize) -> bool {
    match sink_mode {
        SinkMode::Buffer => false,
        SinkMode::Flush => (len >= OUT_CHUNK),
        SinkMode::LineFlush => (len > 0),
    }
}

// apps/bgrep/file.blood:33
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum Shape {
    Quiet,
    Plain,
    Context,
}

// apps/bgrep/file.blood:42
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FileHit {
    pub matched: bool,
    pub matched_lines: usize,
    pub matches: usize,
    pub searched: usize,
    pub bytes_printed: usize,
    pub elapsed_ns: usize,
}

// apps/bgrep/file.blood:51
pub fn no_hit() -> FileHit {
    FileHit {
        matched: false,
        matched_lines: 0,
        matches: 0,
        searched: 0,
        bytes_printed: 0,
        elapsed_ns: 0,
    }
}

// apps/bgrep/file.blood:56
#[inline]
pub fn treat_as_binary(mut opts: &Options, mut origin: PathOrigin) -> bool {
    ((matches!(origin, PathOrigin::Explicit)) || (*opts).binary)
}

// apps/bgrep/file.blood:65
pub fn late_nul_named(mut opts: &Options, mut origin: PathOrigin) -> bool {
    ((((((((matches!(origin, PathOrigin::Explicit))
        || (matches!((*opts).mmap, MmapMode::Always)))
        && (matches!((*opts).mode, Mode::Lines)))
        && !((*opts).quiet))
        && !((*opts).text))
        && !((*opts).null_data))
        && !((*opts).multiline))
        && ((matches!((*opts).encoding, Encoding::Auto))
            || (matches!((*opts).encoding, Encoding::None))))
}

// apps/bgrep/file.blood:74
pub fn late_nul_buffered(mut opts: &Options, mut shape: Shape) -> bool {
    (((matches!(shape, Shape::Plain)) && !((*opts).passthru)) && !(binary_scans_full(&(*opts))))
}

// apps/bgrep/file.blood:81
pub fn late_nul_hold(mut opts: &Options, mut origin: PathOrigin, mut shape: Shape) -> usize {
    if (matches!(origin, PathOrigin::Explicit))
        && late_nul_named(&(*opts), origin)
        && late_nul_buffered(&(*opts), shape)
    {
        READ_BLOCK
    } else {
        0
    }
}

// apps/bgrep/file.blood:90
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum NamedRead {
    Mapped,
    Buffered { peek: bool },
    Streamed,
}

// apps/bgrep/file.blood:97
pub fn named_read(
    mut opts: &Options,
    mut origin: PathOrigin,
    mut shape: Shape,
    mut head: &[u8],
) -> NamedRead {
    let mut bom: BomKind = if let Encoding::None = ((*opts).encoding) {
        BomKind::None
    } else {
        detect_bom(head)
    };
    let mut buffered: bool = late_nul_buffered(&(*opts), shape);
    match bom {
        BomKind::None => {
            if let MmapMode::Always = ((*opts).mmap) {
                NamedRead::Mapped
            } else if (matches!(origin, PathOrigin::Explicit)) && buffered {
                NamedRead::Buffered { peek: true }
            } else {
                NamedRead::Streamed
            }
        }
        BomKind::Utf8 => {
            if (matches!(origin, PathOrigin::Explicit)) && buffered {
                NamedRead::Buffered { peek: false }
            } else {
                NamedRead::Streamed
            }
        }
        _ => NamedRead::Streamed,
    }
}

// apps/bgrep/file.blood:117
pub fn finish_late_nul(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut nul: usize,
    mut st: &mut StreamState,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut sink_mode: SinkMode,
    mut origin: PathOrigin,
) -> Result<Option<FileHit>, Many> {
    Ok({
        let mut size: usize = std_os_regular_file_size((*fd).clone());
        if ((nul < READ_BLOCK) || (size <= nul)) {
            return Ok(None);
        };
        let mut mapped: Option<std_ReadMap> = match (|| -> Result<_, Errno> {
            Ok({ Some((std_os_mmap_ro_fd((*fd).borrow(), size))?) })
        })() {
            Ok(value) => value,
            Err(Errno { .. }) => None,
        };
        let mut map: std_ReadMap = match mapped.clone() {
            Some(m) => m.clone(),
            None => return Ok(None),
        };
        defer!({
            let _ = std_ReadMap_close(map.clone());
            ();
        });
        let mut raw: &[u8] = std_ReadMap_view_of(&map);
        match named_read(&(*opts), origin, shape, &(&(raw)[0..4])) {
            NamedRead::Mapped => Some(
                (search_mapped_rest(
                    path,
                    &(*opts),
                    &(*e),
                    raw,
                    &mut (*st),
                    &mut (*carry),
                    &mut (*sink),
                    &mut (*ctx),
                    &(*paint),
                    shape,
                    &(*fd),
                    sink_mode,
                    origin,
                ))?,
            ),
            NamedRead::Buffered { peek: peek } => {
                let mut skip: usize = if peek { 0 } else { 3 };
                Some(
                    (search_buffered_rest(
                        path,
                        &(*opts),
                        &(*e),
                        &(&(raw)[skip..raw.len()]),
                        skip,
                        peek,
                        nul,
                        &mut (*st),
                        &mut (*carry),
                        &mut (*sink),
                        &mut (*ctx),
                        &(*paint),
                        shape,
                        &(*fd),
                        sink_mode,
                    ))?,
                )
            }
            NamedRead::Streamed => None,
        }
    })
}

// apps/bgrep/file.blood:148
pub fn open_late_nul_map(
    mut opts: &Options,
    mut origin: PathOrigin,
    mut shape: Shape,
    mut nul: usize,
    mut st_base: usize,
    mut fd: &std_os_Fd,
) -> Option<std_ReadMap> {
    let mut size: usize = std_os_regular_file_size((*fd).clone());
    if ((nul < READ_BLOCK) || (size <= nul)) {
        return None;
    };
    let mut mapped: Option<std_ReadMap> = match (|| -> Result<_, Errno> {
        Ok({ Some((std_os_mmap_ro_fd((*fd).borrow(), size))?) })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => None,
    };
    let mut map: std_ReadMap = match mapped.clone() {
        Some(m) => m.clone(),
        None => return None,
    };
    let mut ok: bool = {
        let mut raw: &[u8] = std_ReadMap_view_of(&map);
        ((((raw.len() >= 4) && (raw.len() > nul)) && (st_base <= raw.len()))
            && (matches!(
                named_read(&(*opts), origin, shape, &(&(raw)[0..4])),
                NamedRead::Mapped
            )))
    };
    if !(ok) {
        let _ = std_ReadMap_close(map.clone());
        return None;
    };
    Some(map.clone())
}

// apps/bgrep/file.blood:176
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PrintedNul {
    pub start: usize,
    pub at: usize,
    pub is_match: bool,
    pub owed: usize,
}

// apps/bgrep/file.blood:179
pub fn lines_back(mut data: &[u8], mut pos: usize, mut lines: usize) -> usize {
    let mut s: usize = pos;
    for _k in 0..lines {
        if (s == 0) {
            break;
        };
        s = line_begin(data, (s - 1));
    }
    s
}

// apps/bgrep/file.blood:189
pub fn lines_ahead(mut data: &[u8], mut pos: usize, mut lines: usize) -> usize {
    let mut e: usize = pos;
    for _k in 0..lines {
        if (e >= data.len()) {
            break;
        };
        let mut nl: usize = std_bytes_find_byte(&(data), e, data.len(), NL);
        e = if (nl < data.len()) {
            (nl + 1)
        } else {
            data.len()
        };
    }
    e
}

// apps/bgrep/file.blood:201
pub fn lines_end(mut data: &[u8], mut lo: usize, mut step: usize) -> usize {
    if ((data.len() - lo) <= step) {
        return data.len();
    };
    let mut cut: usize = last_line_end(&(&(data)[0..(lo + step)]), lo);
    if (cut > lo) {
        return cut;
    };
    let mut nl: usize = std_bytes_find_byte(&(data), (lo + step), data.len(), NL);
    if (nl < data.len()) {
        (nl + 1)
    } else {
        data.len()
    }
}

// apps/bgrep/file.blood:213
pub fn first_printed_nul(
    mut data: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut lo: usize,
    mut hi: usize,
    mut remaining: Option<usize>,
) -> Result<Option<PrintedNul>, Errno> {
    Ok({
        let mut from: usize = lines_back(data, lo, (*opts).after);
        let mut to: usize = lines_ahead(data, hi, (*opts).before);
        let mut found: Scan = (scan_block(&(&(data)[from..to]), &(*opts), &(*e), None, false))?;
        let mut n: usize = (found.lines).len();
        if (*opts).passthru {
            let mut at: usize = find_nul_range(data, lo, hi);
            if (at >= hi) {
                return Ok(None);
            };
            let mut start: usize = line_begin(data, at);
            let mut is_match: bool = 'done: {
                for j in 0..n {
                    if ((from + ((found.lines)[j]).start) == start) {
                        break 'done true;
                    };
                }
                { false }
            };
            return Ok(Some(PrintedNul {
                start: start,
                at: at,
                is_match: is_match,
                owed: start,
            }));
        };
        let mut budget: usize = match remaining {
            Some(left) => left,
            None => usize::MAX,
        };
        let mut spent: usize = 0;
        let mut seen: usize = lo;
        for k in 0..n {
            let mut ms: usize = (from + ((found.lines)[k]).start);
            if (ms >= lo) {
                if (spent == budget) {
                    break;
                };
                spent += 1;
            };
            let mut owed: usize = lines_back(data, ms, (*opts).before);
            let mut whi: usize =
                lines_ahead(data, (from + ((found.lines)[k]).full_end), (*opts).after);
            let mut a: usize = if (owed > seen) { owed } else { seen };
            let mut b: usize = if (whi < hi) { whi } else { hi };
            if (a < b) {
                let mut at: usize = find_nul_range(data, a, b);
                if (at < b) {
                    let mut start: usize = line_begin(data, at);
                    let mut is_match: bool = 'done: {
                        for j in 0..n {
                            if ((from + ((found.lines)[j]).start) == start) {
                                break 'done true;
                            };
                        }
                        { false }
                    };
                    return Ok(Some(PrintedNul {
                        start: start,
                        at: at,
                        is_match: is_match,
                        owed: owed,
                    }));
                };
            };
            if (whi > seen) {
                seen = whi;
            };
        }
        None
    })
}

// apps/bgrep/file.blood:260
pub fn step_mapped_chunk(
    mut path: &[u8],
    mut opts: &Options,
    mut text: &Options,
    mut e: &Engine,
    mut data: &[u8],
    mut st: &mut StreamState,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut sink_mode: SinkMode,
    mut origin: PathOrigin,
) -> Result<Option<FileHit>, Many> {
    Ok({
        let mut lo: usize = (*st).base;
        let mut hi: usize = lines_end(data, lo, CHUNK);
        if (matches!((*st).binary_offset, None)) && (find_nul_range(data, lo, hi) < hi) {
            let mut stop: Option<PrintedNul> =
                (first_printed_nul(data, &(*text), &(*e), lo, hi, (*st).remaining))?;
            if let Some(p) = (stop) {
                let mut explicit: bool = treat_as_binary(&(*opts), origin);
                if (!((*opts).json) || !(explicit)) {
                    (stream_part(
                        path,
                        &(*text),
                        &(*e),
                        &mut (*st),
                        &mut (*sink),
                        &mut (*ctx),
                        &(*paint),
                        shape,
                        &(&(data)[lo..p.start]),
                    ))?;
                    return Ok(Some(
                        (stop_mapped(
                            path,
                            &(*opts),
                            &(*e),
                            p,
                            &mut (*st),
                            &mut (*carry),
                            &mut (*sink),
                            &mut (*ctx),
                            &(*paint),
                            shape,
                            &(*fd),
                            sink_mode,
                            origin,
                        ))?,
                    ));
                };
                (*st).binary_offset = Some(p.at);
            };
        };
        (stream_part_live(
            path,
            &(*text),
            &(*e),
            &mut (*st),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            &(&(data)[lo..hi]),
            sink_mode,
        ))?;
        None
    })
}

// apps/bgrep/file.blood:286
pub fn search_mapped_rest(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut data: &[u8],
    mut st: &mut StreamState,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut sink_mode: SinkMode,
    mut origin: PathOrigin,
) -> Result<FileHit, Many> {
    Ok({
        (*carry).clear();
        let mut text: Options = copy_options(&(*opts));
        text.text = true;
        text.binary = false;
        (*st).binary_offset = None;
        while ((*st).base < data.len()) && !((*st).done) {
            if let Some(hit) = ((step_mapped_chunk(
                path,
                &(*opts),
                &(text),
                &(*e),
                data,
                &mut (*st),
                &mut (*carry),
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
                &(*fd),
                sink_mode,
                origin,
            ))?) {
                return Ok(hit);
            };
            if should_flush(sink_mode, (*sink).len()) {
                (flush(&mut (*sink)))?;
            };
        }
        (finish_stream_ok(
            path,
            &(text),
            &(*e),
            (*st),
            data.len(),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file.blood:306
pub fn stop_mapped(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut p: PrintedNul,
    mut st: &mut StreamState,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut sink_mode: SinkMode,
    mut origin: PathOrigin,
) -> Result<FileHit, Many> {
    Ok({
        if let Some(hit) = ((finish_before_binary(
            path,
            &(*opts),
            &(*e),
            &mut (*st),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            sink_mode,
        ))?) {
            return Ok(hit);
        };
        if let Shape::Context = (shape) {
            let mut jb: usize = (*sink).len();
            (Ctx_stop_at(&mut (*ctx), &mut (*sink), &(*paint), &(*e), p.owed))?;
            if ((*opts).json || (*opts).stats) {
                (*st).bytes_printed += stats_visible_len(
                    &(&((*sink).as_slice())[jb..(*sink).len()]),
                    ((*paint).fmt.color && !((*opts).json)),
                );
            };
        };
        let mut explicit: bool = treat_as_binary(&(*opts), origin);
        (*st).binary_offset = Some(p.at);
        if (!(explicit) || p.is_match) {
            (*st).base = p.at;
        };
        if p.is_match && explicit {
            (*st).matched_lines += 1;
            (*st).matches += 1;
        };
        if ((*st).matched_lines == 0) {
            if !(explicit) {
                let mut elapsed_ns: usize = if ((*opts).json || (*opts).stats) {
                    elapsed_since((*st).start_ns)
                } else {
                    0
                };
                if (*opts).json {
                    let mut started: bool = if let Shape::Context = (shape) {
                        (*ctx).started
                    } else {
                        (*st).started
                    };
                    if started {
                        let mut jpath: Bytes = json_path(path, &(*opts));
                        json_end_stats(
                            &mut (*sink),
                            &((jpath).as_slice()),
                            (*st).base,
                            0,
                            0,
                            (*st).binary_offset,
                            (*st).bytes_printed,
                            elapsed_ns,
                            false,
                        );
                    };
                };
                if should_flush(sink_mode, (*sink).len()) {
                    (flush(&mut (*sink)))?;
                };
                return Ok(FileHit {
                    matched: false,
                    matched_lines: 0,
                    matches: 0,
                    searched: (*st).base,
                    bytes_printed: (*st).bytes_printed,
                    elapsed_ns: elapsed_ns,
                });
            };
            let mut miss: FileHit = emit_explicit_binary_miss(
                path,
                &(*opts),
                (*paint).fmt.color,
                shape,
                (*st).base,
                &mut (*sink),
            );
            if should_flush(sink_mode, (*sink).len()) {
                (flush(&mut (*sink)))?;
            };
            return Ok(miss);
        };
        let mut tc: Transcoder = Transcoder_passthrough();
        (finish_stream_binary(
            path,
            &(*opts),
            &(*e),
            origin,
            p.at,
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

// apps/bgrep/file.blood:352
pub fn search_buffered_rest(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut data: &[u8],
    mut skip: usize,
    mut peek: bool,
    mut nul: usize,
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
        (*carry).clear();
        let mut start: usize = read_window_start(data, nul, peek);
        if (start > (*st).base) {
            ({
                let a_8 = &(&(data)[(*st).base..start]);
                stream_part(
                    path,
                    &(*opts),
                    &(*e),
                    &mut (*st),
                    &mut (*sink),
                    &mut (*ctx),
                    &(*paint),
                    shape,
                    a_8,
                )
            })?;
            if should_flush(sink_mode, (*sink).len()) {
                (flush(&mut (*sink)))?;
            };
        };
        if let Some(hit) = ((finish_before_binary(
            path,
            &(*opts),
            &(*e),
            &mut (*st),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            sink_mode,
        ))?) {
            return Ok(hit);
        };
        (*st).binary_offset = Some(nul);
        let _ = ((*fd).lseek((((*st).base + skip) as i64), sys::SEEK_SET))?;
        let mut tc: Transcoder = Transcoder_passthrough();
        if ((*st).matched_lines == 0) && !(budget_spent((*opts).limit)) {
            let (later, _searched) =
                (fd_has_match_tc(&(*opts), &(*e), &(*fd), &mut (tc), &mut (*carry)))?;
            let mut hit: FileHit = if later {
                emit_explicit_binary_hit(
                    path,
                    &(*opts),
                    (*paint).fmt.color,
                    shape,
                    nul,
                    (*st).base,
                    &mut (*sink),
                )
            } else {
                emit_explicit_binary_miss(
                    path,
                    &(*opts),
                    (*paint).fmt.color,
                    shape,
                    (*st).base,
                    &mut (*sink),
                )
            };
            if should_flush(sink_mode, (*sink).len()) {
                (flush(&mut (*sink)))?;
            };
            return Ok(hit);
        };
        if (*opts).stats {
            let (later, _searched) =
                (fd_has_match_tc(&(*opts), &(*e), &(*fd), &mut (tc), &mut (*carry)))?;
            if later {
                (*st).matched_lines += 1;
                (*st).matches += 1;
            };
        };
        (finish_stream_binary(
            path,
            &(*opts),
            &(*e),
            PathOrigin::Explicit,
            nul,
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

// apps/bgrep/file.blood:392
#[inline]
pub fn skipped_binary_hit(mut opts: &Options) -> FileHit {
    FileHit {
        matched: matches!((*opts).mode, Mode::FilesWithoutMatch),
        matched_lines: 0,
        matches: 0,
        searched: 0,
        bytes_printed: 0,
        elapsed_ns: 0,
    }
}

// apps/bgrep/file.blood:398
#[inline]
pub fn is_walked_list_invert(mut _opts: &Options, mut _origin: PathOrigin) -> bool {
    false
}

// apps/bgrep/file.blood:403
pub fn fd_has_nul_remaining(mut fd: &std_os_Fd, mut scratch: &mut Bytes) -> Result<bool, Errno> {
    Ok({
        if ((*scratch).capacity() < READ_BLOCK) {
            (*scratch).reserve(READ_BLOCK);
        };
        {
            loop {
                (*scratch).clear();
                let mut got: usize = ((*scratch).read_from_fd((*fd).clone(), READ_BLOCK))?;
                if (got == 0) {
                    return Ok(false);
                };
                if (find_nul_range(&((*scratch).as_slice()), 0, got) < got) {
                    return Ok(true);
                };
            }
        }
    })
}

// apps/bgrep/file.blood:415
pub fn file_shape(mut opts: &Options) -> Shape {
    if (*opts).quiet {
        Shape::Quiet
    } else if (*opts).passthru && (matches!((*opts).mode, Mode::Lines) || (*opts).json) {
        Shape::Plain
    } else if (((*opts).before > 0) || ((*opts).after > 0))
        && (matches!((*opts).mode, Mode::Lines) || (*opts).json)
    {
        Shape::Context
    } else {
        Shape::Plain
    }
}

// apps/bgrep/file.blood:431
#[inline]
pub fn is_count_only(mut opts: &Options) -> bool {
    (((((!(opts_count_keeps_window(&(*opts))) && !((*opts).multiline)) && !((*opts).json))
        && !((*opts).stats))
        && !((*opts).passthru && (matches!((*opts).mode, Mode::Lines))))
        && (((((*opts).quiet || (matches!((*opts).mode, Mode::List)))
            || (matches!((*opts).mode, Mode::FilesWithoutMatch)))
            || ((matches!((*opts).mode, Mode::Count))
                && (!((*opts).only_matching) || (*opts).invert)))
            || ((matches!((*opts).mode, Mode::CountMatches)) && (*opts).invert)))
}

// apps/bgrep/file.blood:444
#[inline]
pub fn opts_count_keeps_window(mut opts: &Options) -> bool {
    (((is_count_mode(&(*opts)) && ((*opts).after > 0)) && !((*opts).passthru))
        && (matches!((*opts).limit, Some(_))))
}

// apps/bgrep/file.blood:450
#[inline]
pub fn needs_spans(mut opts: &Options, mut color: bool) -> bool {
    ((((((((*opts).json || (*opts).only_matching) || (*opts).vimgrep)
        || ((*opts).stats && !((*opts).invert)))
        || color)
        || (*opts).column)
        || (matches!((*opts).replace, Some(_))))
        || ((matches!((*opts).mode, Mode::CountMatches)) && !((*opts).invert)))
}

// apps/bgrep/file.blood:463
#[inline]
pub fn is_plain_human_layout(mut opts: &Options, mut color: bool, mut shape: Shape) -> bool {
    ((((((((((((((((((!((*opts).null_data) && !((*opts).multiline))
        && (matches!(shape, Shape::Plain)))
        && (matches!((*opts).path_separator, None)))
        && (matches!((*opts).hyperlink, HyperlinkFormat::None)))
        && !((*opts).json))
        && !((*opts).vimgrep))
        && !((*opts).stats))
        && !((*opts).passthru))
        && !((*opts).crlf))
        && !(color))
        && !((*opts).only_matching))
        && !(use_heading(&(*opts))))
        && !((*opts).null_sep))
        && !((*opts).column))
        && !((*opts).byte_offset))
        && (matches!((*opts).replace, None)))
        && (matches!((*opts).max_columns, None)))
        && (matches!((*opts).mode, Mode::Lines)))
}

// apps/bgrep/file.blood:482
pub fn is_direct_human(mut opts: &Options, mut color: bool, mut shape: Shape) -> bool {
    is_plain_human_layout(&(*opts), color, shape)
}

// apps/bgrep/file.blood:488
pub fn is_direct_only_match(
    mut opts: &Options,
    mut color: bool,
    mut shape: Shape,
    mut e: &Engine,
) -> bool {
    if (((((!((*opts).only_matching) || (*opts).invert) || (*opts).trim) || (*opts).null_data)
        || (*opts).multiline)
        || !(matches!(shape, Shape::Plain)))
    {
        return false;
    };
    if ((((((((((((((!(matches!((*opts).path_separator, None))
        || !(matches!((*opts).hyperlink, HyperlinkFormat::None)))
        || (*opts).json)
        || (*opts).vimgrep)
        || (*opts).stats)
        || (*opts).passthru)
        || (*opts).crlf)
        || color)
        || use_heading(&(*opts)))
        || (*opts).null_sep)
        || (*opts).column)
        || (*opts).byte_offset)
        || !(matches!((*opts).replace, None)))
        || !(matches!((*opts).max_columns, None)))
        || !(matches!((*opts).mode, Mode::Lines)))
    {
        return false;
    };
    match (*e).clone() {
        Engine::Literal { needle: needle, .. } => ((needle).len() > 0usize),
        Engine::Literals {
            has_empty: has_empty,
            plan: plan,
            ..
        } => (!(has_empty) && (plan.min_len > 0usize)),
        Engine::Regex {
            min_one: min_one, ..
        } => min_one,
        Engine::Pcre { .. } => false,
    }
}

// apps/bgrep/file.blood:502
#[inline]
pub fn is_early_stream(mut opts: &Options, mut shape: Shape) -> bool {
    let mut passthru_on: bool =
        ((*opts).passthru && ((matches!((*opts).mode, Mode::Lines)) || (*opts).json));
    if ((((((*opts).null_data || (*opts).multiline) || (*opts).json) || (*opts).stats)
        || passthru_on)
        || (matches!(shape, Shape::Context)))
    {
        return false;
    };
    if (((*opts).quiet || (matches!((*opts).mode, Mode::List)))
        || (matches!((*opts).mode, Mode::FilesWithoutMatch)))
    {
        return true;
    };
    if let Mode::Lines = ((*opts).mode) {
        match (*opts).limit {
            Some(lim) => (lim == 1),
            None => false,
        }
    } else {
        false
    }
}

// apps/bgrep/file.blood:519
#[inline]
pub fn is_count_mode(mut opts: &Options) -> bool {
    ((matches!((*opts).mode, Mode::Count)) || (matches!((*opts).mode, Mode::CountMatches)))
}

// apps/bgrep/file.blood:525
#[inline]
pub fn binary_scans_full(mut opts: &Options) -> bool {
    (((*opts).json || is_count_mode(&(*opts)))
        || ((*opts).stats
            && ((matches!((*opts).mode, Mode::List))
                || (matches!((*opts).mode, Mode::FilesWithoutMatch)))))
}

// apps/bgrep/file.blood:532
#[inline]
pub fn count_value_for(mut opts: &Options, mut matched_lines: usize, mut matches: usize) -> usize {
    if (*opts).invert {
        matched_lines
    } else if ((matches!((*opts).mode, Mode::CountMatches)) || (*opts).only_matching) {
        matches
    } else {
        matched_lines
    }
}

// apps/bgrep/file.blood:544
pub fn emit_summary_mode(
    mut sink: &mut Bytes,
    mut path: &[u8],
    mut opts: &Options,
    mut shape: Shape,
    mut matched_lines: usize,
    mut matches: usize,
    mut color: bool,
) -> bool {
    if let Mode::FilesWithoutMatch = ((*opts).mode) {
        if (matched_lines == 0) && !(budget_spent((*opts).limit)) {
            if !(matches!(shape, Shape::Quiet)) {
                push_path(&mut (*sink), path, &(*opts), color);
            };
            return true;
        };
        return false;
    };
    if !(matches!(shape, Shape::Quiet)) {
        if is_count_mode(&(*opts)) && ((matched_lines > 0) || (*opts).include_zero) {
            push_count(
                &mut (*sink),
                path,
                count_value_for(&(*opts), matched_lines, matches),
                &(*opts),
                color,
            );
        } else if (matched_lines > 0) && (matches!((*opts).mode, Mode::List)) {
            push_path(&mut (*sink), path, &(*opts), color);
        };
    };
    (matched_lines > 0)
}

// apps/bgrep/file.blood:564
pub fn file_limit(mut opts: &Options) -> Option<usize> {
    if budget_spent((*opts).limit) {
        Some(0)
    } else if !((*opts).stats)
        && !((*opts).json)
        && (((*opts).quiet || (matches!((*opts).mode, Mode::List)))
            || (matches!((*opts).mode, Mode::FilesWithoutMatch)))
    {
        Some(1)
    } else {
        (*opts).limit
    }
}

// apps/bgrep/file.blood:577
pub fn replace_nul_with_nl(mut buf: &mut Bytes, mut from: usize) -> () {
    let mut n: usize = (*buf).len();
    let mut at: usize = from;
    while (at < n) {
        if ((at + 32) <= n) {
            let mut blk: Lane<32> = Lane::<32>::load(&((*buf).as_slice()), at);
            if (((blk).eqv(Lane::splat(0u8))).bitmask() == 0xffff_ffffu32) {
                let mut _run: &mut [u8] = {
                    let end = (at + 32);
                    &mut (*buf)[at..end]
                };
                let mut k: usize = 0;
                while (k < 32) {
                    (_run)[k] = NL;
                    k = (k + 1);
                }
                at = (at + 32);
                continue;
            };
        };
        let mut pos: usize = find_nul_range(&((*buf).as_slice()), at, n);
        if (pos >= n) {
            break;
        };
        let mut _sl: &mut [u8] = {
            let end = (pos + 1);
            &mut (*buf)[pos..end]
        };
        (_sl)[0] = NL;
        at = (pos + 1);
    }
}

// apps/bgrep/file.blood:601
pub fn fd_has_match_tc(
    mut opts: &Options,
    mut e: &Engine,
    mut fd: &std_os_Fd,
    mut tc: &mut Transcoder,
    mut carry: &mut Bytes,
) -> Result<(bool, usize), Errno> {
    Ok({
        let mut one: Option<usize> = Some(1);
        let mut raw: Bytes = if Transcoder_needs_decode((*tc)) {
            Vec::<u8>::with_capacity(READ_BLOCK)
        } else {
            Vec::<u8>::new()
        };
        let mut searched: usize = 0;
        let mut from: usize = 0;
        if ((*carry).len() > 0) {
            replace_nul_with_nl(&mut (*carry), 0);
        };
        {
            loop {
                let mut cut: usize = last_line_end(&((*carry).as_slice()), from);
                if (cut > 0) {
                    searched += cut;
                    if ((count_block(&(&((*carry).as_slice())[0..cut]), &(*opts), &(*e), one))? > 0)
                    {
                        (*carry).clear();
                        return Ok((true, searched));
                    };
                    (*carry).consume(cut);
                };
                from = (*carry).len();
                let mut prev: usize = (*carry).len();
                let mut eof: bool = (Transcoder_read_decoded(
                    &mut (*tc),
                    &(*fd),
                    READ_BLOCK,
                    &mut (raw),
                    &mut (*carry),
                ))?;
                if ((*carry).len() > prev) {
                    replace_nul_with_nl(&mut (*carry), prev);
                };
                if eof {
                    if ((*carry).len() > 0) {
                        searched += (*carry).len();
                        let mut hit: bool =
                            ((count_block(&((*carry).as_slice()), &(*opts), &(*e), one))? > 0);
                        (*carry).clear();
                        return Ok((hit, searched));
                    };
                    return Ok((false, searched));
                };
            }
        }
    })
}

// apps/bgrep/file.blood:636
pub fn emit_explicit_binary_hit(
    mut path: &[u8],
    mut opts: &Options,
    mut color: bool,
    mut shape: Shape,
    mut at: usize,
    mut searched: usize,
    mut sink: &mut Bytes,
) -> FileHit {
    if let Mode::FilesWithoutMatch = ((*opts).mode) {
        return FileHit {
            matched: false,
            matched_lines: 1,
            matches: 1,
            searched: searched,
            bytes_printed: 0,
            elapsed_ns: 0,
        };
    };
    let mut bp: usize = 0;
    if !(matches!(shape, Shape::Quiet)) {
        if (*opts).json {
            let mut jpath_1: Bytes = json_path(path, &(*opts));
            json_begin(&mut (*sink), &((jpath_1).as_slice()));
            let mut jpath_2: Bytes = json_path(path, &(*opts));
            json_end_stats(
                &mut (*sink),
                &((jpath_2).as_slice()),
                searched,
                0,
                0,
                Some(at),
                0,
                0,
                true,
            );
        } else if let Mode::List = ((*opts).mode) {
            push_path(&mut (*sink), path, &(*opts), color);
        } else if is_count_mode(&(*opts)) {
            push_count(&mut (*sink), path, 1, &(*opts), color);
        } else {
            let mut b0: usize = if (*opts).stats { (*sink).len() } else { 0 };
            let mut fmt: Format = fmt_for(&(*opts), color);
            fmt.show_path = (*opts).with_filename;
            let mut shown: Bytes = shown_path_bytes(path, (*opts).path_separator);
            push_binary_notice(
                &mut (*sink),
                &((shown).as_slice()),
                fmt,
                BinaryNotice::Matches,
                at,
            );
            if (*opts).stats {
                bp = stats_visible_len(&(&((*sink).as_slice())[b0..(*sink).len()]), color);
            };
        };
    };
    FileHit {
        matched: true,
        matched_lines: 1,
        matches: 1,
        searched: searched,
        bytes_printed: bp,
        elapsed_ns: 0,
    }
}

// apps/bgrep/file.blood:666
pub fn emit_explicit_binary_miss(
    mut path: &[u8],
    mut opts: &Options,
    mut color: bool,
    mut shape: Shape,
    mut searched: usize,
    mut sink: &mut Bytes,
) -> FileHit {
    if let Mode::FilesWithoutMatch = ((*opts).mode) {
        if !(matches!(shape, Shape::Quiet)) {
            push_path(&mut (*sink), path, &(*opts), color);
        };
        return FileHit {
            matched: true,
            matched_lines: 0,
            matches: 0,
            searched: searched,
            bytes_printed: 0,
            elapsed_ns: 0,
        };
    };
    FileHit {
        matched: false,
        matched_lines: 0,
        matches: 0,
        searched: searched,
        bytes_printed: 0,
        elapsed_ns: 0,
    }
}

// apps/bgrep/file.blood:679
pub fn fd_has_match_from_start(
    mut opts: &Options,
    mut e: &Engine,
    mut fd: &std_os_Fd,
    mut carry: &mut Bytes,
) -> Result<(bool, usize), Errno> {
    Ok({
        (*carry).clear();
        let mut raw: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
        let mut first: usize = (read_append(&(*fd), &mut (raw), READ_BLOCK, READ_BLOCK))?;
        if (first == 0) {
            return Ok((false, 0));
        };
        let (mut tc0, bskip) = Transcoder_sniff((*opts).encoding, &((raw).as_slice()));
        let mut tc: Transcoder = tc0;
        let mut rv: &[u8] = (raw).as_slice();
        if (rv.len() > bskip) {
            Transcoder_decode_chunk(&mut (tc), &(&(rv)[bskip..rv.len()]), false, &mut (*carry));
        };
        (fd_has_match_tc(&(*opts), &(*e), &(*fd), &mut (tc), &mut (*carry)))?
    })
}

// apps/bgrep/file.blood:691
pub fn search_binary_fd(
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
        if budget_spent((*opts).limit) {
            (*scratch).clear();
            return Ok(no_hit());
        };
        if (*opts).multiline {
            return Ok((search_multiline_binary_fd(
                path,
                &(*opts),
                &(*e),
                color,
                shape,
                at,
                &(*fd),
                &mut (*scratch),
                &mut (*sink),
                &mut (*ctx),
                sink_mode,
            ))?);
        };
        if binary_scans_full(&(*opts)) {
            (*scratch).clear();
            let _ = ((*fd).lseek(0, sys::SEEK_SET)).ok();
            let mut start_ns: usize = if ((*opts).json || (*opts).stats) {
                std_perf_now_ns()
            } else {
                0
            };
            let mut paint: Paint = make_paint(path, &(*opts), color, shape);
            let mut init_st: StreamState = StreamState {
                base: 0,
                line_no: 1,
                remaining: file_limit(&(*opts)),
                matched_lines: 0,
                matches: 0,
                started: false,
                stopped: None,
                stop_line: 0,
                done: false,
                binary_offset: Some(at),
                bytes_printed: 0,
                start_ns: start_ns,
            };
            return Ok((huge_search_serial_from(
                path,
                &(*opts),
                &(*e),
                init_st,
                &mut (*scratch),
                &mut (*sink),
                &mut (*ctx),
                &(paint),
                shape,
                &(*fd),
                0,
                PathOrigin::Explicit,
                CHUNK,
                sink_mode,
            ))?);
        };
        if !((*opts).quiet) && (((*opts).before > 0) || (*opts).passthru) {
            let mut lim: usize = if (at < (*scratch).len()) {
                at
            } else {
                (*scratch).len()
            };
            let mut one: Option<usize> = Some(1);
            let mut hit: bool = ((lim > 0)
                && ((count_block(&(&((*scratch).as_slice())[0..lim]), &(*opts), &(*e), one))? > 0));
            (*scratch).clear();
            if hit {
                return Ok(emit_explicit_binary_hit(
                    path,
                    &(*opts),
                    color,
                    shape,
                    at,
                    lim,
                    &mut (*sink),
                ));
            };
            return Ok(emit_explicit_binary_miss(
                path,
                &(*opts),
                color,
                shape,
                lim,
                &mut (*sink),
            ));
        };
        if ((*scratch).len() > 0) {
            replace_nul_with_nl(&mut (*scratch), 0);
            let mut one: Option<usize> = Some(1);
            let mut cut: usize = last_line_end(&((*scratch).as_slice()), 0);
            if (cut > 0)
                && ((count_block(&(&((*scratch).as_slice())[0..cut]), &(*opts), &(*e), one))? > 0)
            {
                (*scratch).clear();
                let mut searched: usize = if (cut > at) { at } else { cut };
                return Ok(emit_explicit_binary_hit(
                    path,
                    &(*opts),
                    color,
                    shape,
                    at,
                    searched,
                    &mut (*sink),
                ));
            };
        };
        (*scratch).clear();
        let _ = ((*fd).lseek(0, sys::SEEK_SET)).ok();
        let mut res: (bool, usize) =
            (fd_has_match_from_start(&(*opts), &(*e), &(*fd), &mut (*scratch)))?;
        let mut searched: usize = if (res.1 > at) { at } else { res.1 };
        if res.0 {
            emit_explicit_binary_hit(path, &(*opts), color, shape, at, searched, &mut (*sink))
        } else {
            emit_explicit_binary_miss(path, &(*opts), color, shape, searched, &mut (*sink))
        }
    })
}

// apps/bgrep/file.blood:758
#[inline]
pub fn reports_walked_binary_prefix(mut opts: &Options, mut at: usize) -> bool {
    (((((at < HEAD_MAX) && !((*opts).multiline)) && !((*opts).passthru))
        && !(is_count_mode(&(*opts))))
        && !(matches!((*opts).mode, Mode::FilesWithoutMatch)))
}

// apps/bgrep/file.blood:770
pub fn search_walked_binary_prefix_fd(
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
        let mut prefix: usize = line_begin(&((*scratch).as_slice()), at);
        if (prefix == 0) {
            (*scratch).clear();
            return Ok(no_hit());
        };
        let mut paint: Paint = make_paint(path, &(*opts), color, shape);
        let mut start_ns: usize = if ((*opts).json || (*opts).stats) {
            std_perf_now_ns()
        } else {
            0
        };
        let mut st: StreamState = StreamState {
            base: 0,
            line_no: 1,
            remaining: file_limit(&(*opts)),
            matched_lines: 0,
            matches: 0,
            started: false,
            stopped: None,
            stop_line: 0,
            done: false,
            binary_offset: Some(at),
            bytes_printed: 0,
            start_ns: start_ns,
        };
        {
            let mut part: &[u8] = (*scratch).as_slice();
            (stream_part(
                path,
                &(*opts),
                &(*e),
                &mut (st),
                &mut (*sink),
                &mut (*ctx),
                &(paint),
                shape,
                &(&(part)[0..prefix]),
            ))?;
        };
        (*scratch).consume(prefix);
        let mut tc: Transcoder = Transcoder_passthrough();
        (finish_stream_binary(
            path,
            &(*opts),
            &(*e),
            PathOrigin::Walked,
            at,
            &mut (tc),
            &mut (st),
            &mut (*scratch),
            &mut (*sink),
            &mut (*ctx),
            &(paint),
            shape,
            &(*fd),
            sink_mode,
        ))?
    })
}

// apps/bgrep/file.blood:797
pub fn finish_before_binary(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut st: &mut StreamState,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut sink_mode: SinkMode,
) -> Result<Option<FileHit>, Many> {
    Ok({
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
        if !((*st).done) {
            return Ok(None);
        };
        (*st).binary_offset = None;
        Some(
            (finish_stream_ok(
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
            ))?,
        )
    })
}

// apps/bgrep/file.blood:811
pub fn search_walked_binary_prefix(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut at: usize,
    mut scratch: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut fd: std_os_Fd = (open_read_bytes(path))?;
        defer!(std_os_close_quiet(fd.clone()));
        (search_walked_binary_prefix_fd(
            path,
            &(*opts),
            &(*e),
            color,
            shape,
            at,
            &(fd),
            &mut (*scratch),
            &mut (*sink),
            &mut (*ctx),
            sink_mode,
        ))?
    })
}

// apps/bgrep/file.blood:822
pub fn search_binary_explicit(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut at: usize,
    mut scratch: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        if budget_spent((*opts).limit) {
            (*scratch).clear();
            return Ok(no_hit());
        };
        let mut fd: std_os_Fd = (open_read_bytes(path))?;
        defer!(std_os_close_quiet(fd.clone()));
        (search_binary_fd(
            path,
            &(*opts),
            &(*e),
            color,
            shape,
            at,
            &(fd),
            &mut (*scratch),
            &mut (*sink),
            &mut (*ctx),
            sink_mode,
        ))?
    })
}

// apps/bgrep/file.blood:835
pub fn stream_file_64k(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut origin: PathOrigin,
    mut shape: Shape,
    mut scratch: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        if budget_spent((*opts).limit) {
            (*scratch).clear();
            return Ok(no_hit());
        };
        if ((*scratch).capacity() > READ_BLOCK) {
            (*scratch) = Vec::<u8>::with_capacity(READ_BLOCK);
        } else {
            (*scratch).clear();
        };
        let mut raw_fd: i32 = std_os_into_raw((open_read_bytes(path))?);
        let mut fd: std_os_Fd = std_os_from_raw(raw_fd);
        defer!(std_os_close_quiet(fd.clone()));
        let mut paint: Paint = make_paint(path, &(*opts), color, shape);
        let mut workers: usize = par_threads((*opts).threads);
        if !(matches!(sink_mode, SinkMode::LineFlush)) {
            let mut size: usize = std_os_regular_file_size(fd.clone());
            if (size >= PAR_HUGE_MIN) {
                let mut sf_w: usize = single_file_workers(&(*opts), workers, size, &(*e));
                let mut bool_skip_nul: bool =
                    matches!(huge_nul_skip(&(*opts), origin, &(*e)), NulSkip::Verdict);
                let mut got: usize = (read_append(&(fd), &mut (*scratch), READ_BLOCK, READ_BLOCK))?;
                let mut has_bom: bool = !(matches!(
                    (resolve_head_encoding((*opts).encoding, &((*scratch).as_slice()))).0,
                    BomKind::None
                ));
                let mut has_nul: bool = (has_bom
                    || (!((*opts).text)
                        && (find_nul_range(&((*scratch).as_slice()), 0, got) < got)));
                if !(has_nul) {
                    let mut cut: usize = last_line_end(&((*scratch).as_slice()), 0);
                    if (cut == 0) && (got == READ_BLOCK) && (size <= MMAP_LONGLINE_MAX) {
                        if let Some(hit) = ((try_search_huge_mapped(
                            path,
                            &(*opts),
                            &(*e),
                            raw_fd,
                            size,
                            got,
                            &mut (*sink),
                            &mut (*ctx),
                            &(paint),
                            shape,
                            sink_mode,
                        ))?) {
                            (*scratch).clear();
                            return Ok(hit);
                        };
                    };
                    if (sf_w > 1)
                        && !((*opts).passthru)
                        && !(matches!(shape, Shape::Context))
                        && (matches!((*opts).limit, None))
                    {
                        let mut early_hit: bool = ((cut > 0)
                            && ((count_block(
                                &(&((*scratch).as_slice())[0..cut]),
                                &(*opts),
                                &(*e),
                                Some(1),
                            ))? > 0));
                        if !(early_hit) {
                            (*scratch).clear();
                            return Ok((huge_search_par(
                                path,
                                &(*opts),
                                &(*e),
                                sf_w,
                                origin,
                                &mut (*scratch),
                                &mut (*sink),
                                &mut (*ctx),
                                &(paint),
                                shape,
                                &(fd),
                                raw_fd,
                                size,
                                sink_mode,
                            ))?);
                        };
                    };
                };
                if (sf_w <= 1) && bool_skip_nul && !(has_bom) {
                    return Ok((huge_search_serial(
                        path,
                        &(*opts),
                        &(*e),
                        &mut (*scratch),
                        &mut (*sink),
                        &mut (*ctx),
                        &(paint),
                        shape,
                        &(fd),
                        size,
                        origin,
                        CHUNK,
                        sink_mode,
                    ))?);
                };
                let _ = ((fd).lseek(0, sys::SEEK_SET))?;
                (*scratch).clear();
            };
        };
        let mut late_size: usize = if late_nul_named(&(*opts), origin) {
            std_os_regular_file_size(fd.clone())
        } else {
            0
        };
        (huge_search_serial(
            path,
            &(*opts),
            &(*e),
            &mut (*scratch),
            &mut (*sink),
            &mut (*ctx),
            &(paint),
            shape,
            &(fd),
            late_size,
            origin,
            READ_BLOCK,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file.blood:888
pub fn search_medium_par(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut workers: usize,
    mut color: bool,
    mut data: &[u8],
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut start_ns: usize = if ((*opts).json || (*opts).stats) {
            std_perf_now_ns()
        } else {
            0
        };
        let mut st: StreamState = StreamState {
            base: 0,
            line_no: 1,
            remaining: file_limit(&(*opts)),
            matched_lines: 0,
            matches: 0,
            started: false,
            stopped: None,
            stop_line: 0,
            done: false,
            binary_offset: None,
            bytes_printed: 0,
            start_ns: start_ns,
        };
        let mut prev_started: bool = st.started;
        let mut parts: Vec<Bytes> = (stream_window_par(
            path,
            &(*opts),
            &(*e),
            workers,
            &mut (st),
            &mut (*sink),
            heading_gap((*ctx).printed_any),
            color,
            shape,
            data,
        ))?;
        if !(prev_started) && st.started && use_heading(&(*opts)) {
            (*ctx).printed_any = true;
        };
        for k in 0..(parts).len() {
            if (((parts)[k]).len() == 0) {
                continue;
            };
            if ((*opts).json || (*opts).stats) {
                st.bytes_printed +=
                    stats_visible_len(&(((parts)[k]).as_slice()), (color && !((*opts).json)));
            };
            if let SinkMode::Flush = (sink_mode) {
                (write_bytes(&mut (*sink), &(((parts)[k]).as_slice())))?;
            } else {
                (*sink).extend_from_slice(&(((parts)[k]).as_slice()));
            };
        }
        (finish_stream_ok(
            path,
            &(*opts),
            &(*e),
            st,
            data.len(),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file.blood:903
pub fn read_to_eof(mut fd: &std_os_Fd, mut into: &mut Bytes) -> Result<(), Errno> {
    Ok({
        {
            loop {
                if ((((*into).read_from_fd((*fd).clone(), READ_BLOCK))?) == 0) {
                    return Ok(());
                };
            }
        };
    })
}

// apps/bgrep/file.blood:914
pub fn search_file_null_data(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut scratch: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        if budget_spent((*opts).limit) {
            return Ok(no_hit());
        };
        let mut o: Options = copy_options(&(*opts));
        o.crlf = false;
        o.text = true;
        let mut shape: Shape = file_shape(&(o));
        let mut paint: Paint = make_paint(path, &(o), color, shape);
        (*scratch).clear();
        let mut fd: std_os_Fd = (open_read_bytes(path))?;
        defer!(std_os_close_quiet(fd.clone()));
        (huge_search_serial(
            path,
            &(o),
            &(*e),
            &mut (*scratch),
            &mut (*sink),
            &mut (*ctx),
            &(paint),
            shape,
            &(fd),
            std_os_regular_file_size(fd.clone()),
            PathOrigin::Explicit,
            READ_BLOCK,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file.blood:936
pub fn finish_zip_binary(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut data: &[u8],
    mut origin: PathOrigin,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
    mut start_ns: usize,
) -> Result<FileHit, Many> {
    Ok({
        if !(matches!(origin, PathOrigin::Explicit)) {
            return Ok(skipped_binary_hit(&(*opts)));
        };
        let mut at: usize = find_nul(data);
        if binary_scans_full(&(*opts)) {
            let mut paint: Paint = make_paint(path, &(*opts), color, shape);
            let mut st: StreamState = StreamState {
                base: 0,
                line_no: 1,
                remaining: file_limit(&(*opts)),
                matched_lines: 0,
                matches: 0,
                started: false,
                stopped: None,
                stop_line: 0,
                done: false,
                binary_offset: Some(at),
                bytes_printed: 0,
                start_ns: start_ns,
            };
            (stream_part(
                path,
                &(*opts),
                &(*e),
                &mut (st),
                &mut (*sink),
                &mut (*ctx),
                &(paint),
                shape,
                data,
            ))?;
            return Ok((finish_stream_ok(
                path,
                &(*opts),
                &(*e),
                st,
                data.len(),
                &mut (*sink),
                &mut (*ctx),
                &(paint),
                shape,
                sink_mode,
            ))?);
        };
        let mut buf: Bytes = Vec::<u8>::with_capacity(data.len());
        (buf).extend_from_slice(data);
        replace_nul_with_nl(&mut (buf), 0);
        let mut one: Option<usize> = Some(1);
        if ((count_block(&((buf).as_slice()), &(*opts), &(*e), one))? > 0) {
            emit_explicit_binary_hit(path, &(*opts), color, shape, at, (buf).len(), &mut (*sink))
        } else {
            emit_explicit_binary_miss(path, &(*opts), color, shape, (buf).len(), &mut (*sink))
        }
    })
}

// apps/bgrep/file.blood:970
pub fn finish_zip_search(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut data: &[u8],
    mut origin: PathOrigin,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
    mut start_ns: usize,
) -> Result<FileHit, Many> {
    Ok({
        let mut paint: Paint = make_paint(path, &(*opts), color, shape);
        if let Shape::Context = (shape) {
            Ctx_begin_file(&mut (*ctx));
        };
        if !((*opts).text) && is_binary(data) {
            return Ok((finish_zip_binary(
                path,
                &(*opts),
                &(*e),
                color,
                shape,
                data,
                origin,
                &mut (*sink),
                &mut (*ctx),
                sink_mode,
                start_ns,
            ))?);
        };
        let mut hit: FileHit = (search_slice_live(
            path,
            &(*opts),
            &(*e),
            color,
            data,
            BinaryCheck::Needed,
            &mut (*sink),
            &mut (*ctx),
            &(paint),
            shape,
            sink_mode,
        ))?;
        if ((*opts).json || (*opts).stats) {
            hit.elapsed_ns = (std_perf_now_ns() - start_ns);
        };
        if should_flush(sink_mode, (*sink).len()) {
            (flush(&mut (*sink)))?;
        };
        hit
    })
}

// apps/bgrep/file.blood:994
pub fn search_file(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut origin: PathOrigin,
    mut scratch: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut shape: Shape = file_shape(&(*opts));
        if let Shape::Context = (shape) {
            Ctx_begin_file(&mut (*ctx));
        };
        if (*opts).null_data {
            return Ok((search_file_null_data(
                path,
                &(*opts),
                &(*e),
                color,
                &mut (*scratch),
                &mut (*sink),
                &mut (*ctx),
                sink_mode,
            ))?);
        };
        if is_early_stream(&(*opts), shape) {
            return Ok((stream_file_64k(
                path,
                &(*opts),
                &(*e),
                color,
                origin,
                shape,
                &mut (*scratch),
                &mut (*sink),
                &mut (*ctx),
                sink_mode,
            ))?);
        };
        if ((*scratch).capacity() < READ_BLOCK) {
            (*scratch) = Vec::<u8>::with_capacity(READ_BLOCK);
        };
        let mut load: Load = read_lean(path, &mut (*scratch), read_policy(&(*opts)));
        match load.clone() {
            Load::Binary {
                at: at,
                stream: stream,
            } => {
                let mut can_stream: bool = (stream || (at >= READ_BLOCK));
                if (at >= READ_BLOCK) && late_nul_named(&(*opts), origin) {
                    let mut fd: std_os_Fd = (open_read_bytes(path))?;
                    defer!(std_os_close_quiet(fd.clone()));
                    let mut paint: Paint = make_paint(path, &(*opts), color, shape);
                    let mut start_ns: usize = if ((*opts).json || (*opts).stats) {
                        std_perf_now_ns()
                    } else {
                        0
                    };
                    let mut st: StreamState = StreamState {
                        base: 0,
                        line_no: 1,
                        remaining: file_limit(&(*opts)),
                        matched_lines: 0,
                        matches: 0,
                        started: false,
                        stopped: None,
                        stop_line: 0,
                        done: false,
                        binary_offset: None,
                        bytes_printed: 0,
                        start_ns: start_ns,
                    };
                    if let Some(hit) = ((finish_late_nul(
                        path,
                        &(*opts),
                        &(*e),
                        at,
                        &mut (st),
                        &mut (*scratch),
                        &mut (*sink),
                        &mut (*ctx),
                        &(paint),
                        shape,
                        &(fd),
                        sink_mode,
                        origin,
                    ))?) {
                        return Ok(hit);
                    };
                };
                if treat_as_binary(&(*opts), origin) {
                    if can_stream && (!(binary_scans_full(&(*opts))) || (*opts).multiline) {
                        (stream_file_64k(
                            path,
                            &(*opts),
                            &(*e),
                            color,
                            origin,
                            shape,
                            &mut (*scratch),
                            &mut (*sink),
                            &mut (*ctx),
                            sink_mode,
                        ))?
                    } else {
                        (search_binary_explicit(
                            path,
                            &(*opts),
                            &(*e),
                            color,
                            shape,
                            at,
                            &mut (*scratch),
                            &mut (*sink),
                            &mut (*ctx),
                            sink_mode,
                        ))?
                    }
                } else if let Mode::FilesWithoutMatch = ((*opts).mode) {
                    skipped_binary_hit(&(*opts))
                } else if can_stream {
                    (stream_file_64k(
                        path,
                        &(*opts),
                        &(*e),
                        color,
                        origin,
                        shape,
                        &mut (*scratch),
                        &mut (*sink),
                        &mut (*ctx),
                        sink_mode,
                    ))?
                } else if reports_walked_binary_prefix(&(*opts), at) {
                    (search_walked_binary_prefix(
                        path,
                        &(*opts),
                        &(*e),
                        color,
                        shape,
                        at,
                        &mut (*scratch),
                        &mut (*sink),
                        &mut (*ctx),
                        sink_mode,
                    ))?
                } else {
                    no_hit()
                }
            }
            Load::Failed { code: code } => return Err(Errno { code: code }.into()),
            Load::Whole => {
                let mut workers: usize = par_threads((*opts).threads);
                if (matches!(origin, PathOrigin::Explicit))
                    && !((*opts).passthru)
                    && !(!(matches!(sink_mode, SinkMode::Buffer))
                        && ((*opts).json || (*opts).vimgrep))
                    && (workers > 1)
                    && ((*scratch).len() >= 524288)
                    && !(matches!(shape, Shape::Context))
                    && !(matches!(sink_mode, SinkMode::LineFlush))
                    && (matches!((*opts).limit, None))
                    && engine_wants_par(&(*opts), &(*e))
                {
                    let mut paint: Paint = make_paint(path, &(*opts), color, shape);
                    return Ok((search_medium_par(
                        path,
                        &(*opts),
                        &(*e),
                        workers,
                        color,
                        &((*scratch).as_slice()),
                        &mut (*sink),
                        &mut (*ctx),
                        &(paint),
                        shape,
                        sink_mode,
                    ))?);
                };
                if (is_direct_human(&(*opts), color, shape)
                    || is_direct_only_match(&(*opts), color, shape, &(*e)))
                {
                    let mut data: &[u8] = (*scratch).as_slice();
                    let mut limit: Option<usize> = file_limit(&(*opts));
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
                let mut paint: Paint = make_paint(path, &(*opts), color, shape);
                (search_slice_live(
                    path,
                    &(*opts),
                    &(*e),
                    color,
                    &((*scratch).as_slice()),
                    BinaryCheck::Checked,
                    &mut (*sink),
                    &mut (*ctx),
                    &(paint),
                    shape,
                    sink_mode,
                ))?
            }
            Load::Huge { fd: fd, size: size } => {
                let mut paint: Paint = make_paint(path, &(*opts), color, shape);
                (search_huge(
                    path,
                    &(*opts),
                    &(*e),
                    fd.clone(),
                    size,
                    origin,
                    &mut (*scratch),
                    &mut (*sink),
                    &mut (*ctx),
                    &(paint),
                    shape,
                    sink_mode,
                ))?
            }
            Load::HugeBom {
                fd: fd,
                size: size,
                tc: tc,
            } => {
                defer!(std_os_close_quiet(fd.clone()));
                let mut paint: Paint = make_paint(path, &(*opts), color, shape);
                (search_huge_bom(
                    path,
                    &(*opts),
                    &(*e),
                    tc,
                    &(fd),
                    size,
                    origin,
                    &mut (*scratch),
                    &mut (*sink),
                    &mut (*ctx),
                    &(paint),
                    shape,
                    sink_mode,
                ))?
            }
        }
    })
}

// apps/bgrep/file.blood:1075
pub fn search_stdin(
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut scratch: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut path: &[u8] = ("<stdin>").as_bytes();
        let mut shape: Shape = file_shape(&(*opts));
        let mut paint: Paint = make_paint(path, &(*opts), color, shape);
        if let Shape::Context = (shape) {
            Ctx_begin_file(&mut (*ctx));
        };
        (*scratch).clear();
        let mut fd0: std_os_Fd = std_os_from_raw(0);
        defer!({
            let mut _raw: i32 = std_os_into_raw(fd0.clone());
            ();
        });
        if (*opts).null_data && !((*opts).search_zip) {
            let mut o: Options = copy_options(&(*opts));
            o.crlf = false;
            o.text = true;
            return Ok((huge_search_serial(
                path,
                &(o),
                &(*e),
                &mut (*scratch),
                &mut (*sink),
                &mut (*ctx),
                &(paint),
                shape,
                &(fd0),
                0,
                PathOrigin::Explicit,
                READ_BLOCK,
                sink_mode,
            ))?);
        };
        if (*opts).search_zip {
            (read_to_eof(&(fd0), &mut (*scratch)))?;
            let mut head: Vec<u8> = Vec::<u8>::with_capacity(16);
            let mut probe: usize = std::cmp::min((*scratch).len(), 16);
            for i in 0..probe {
                (head).push(((*scratch).as_slice())[i]);
            }
            let mut kind: Compression = detect_compression(&((head).as_slice()), b"-");
            if let Compression::None = (kind) {
                if !((*opts).text) && !((*opts).null_data) && is_binary(&((*scratch).as_slice())) {
                    return Ok(skipped_binary_hit(&(*opts)));
                };
                let mut hit: FileHit = (search_slice_live(
                    path,
                    &(*opts),
                    &(*e),
                    color,
                    &((*scratch).as_slice()),
                    BinaryCheck::Needed,
                    &mut (*sink),
                    &mut (*ctx),
                    &(paint),
                    shape,
                    sink_mode,
                ))?;
                if should_flush(sink_mode, (*sink).len()) {
                    (flush(&mut (*sink)))?;
                };
                return Ok(hit);
            };
            let mut bytes: Bytes = (*scratch).clone();
            (*scratch) = Vec::<u8>::new();
            return Ok((search_compressed_stdin(
                path,
                &(*opts),
                &(*e),
                color,
                shape,
                bytes.clone(),
                &((head).as_slice()),
                &mut (*sink),
                &mut (*ctx),
                sink_mode,
            ))?);
        };
        (huge_search_serial(
            path,
            &(*opts),
            &(*e),
            &mut (*scratch),
            &mut (*sink),
            &mut (*ctx),
            &(paint),
            shape,
            &(fd0),
            0,
            PathOrigin::Explicit,
            65536,
            sink_mode,
        ))?
    })
}
