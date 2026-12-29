// Ported from apps/bgrep/file/huge.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/file/huge.blood:7
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum NulSkip {
    Scan,
    Verdict,
    Count,
}

// apps/bgrep/file/huge.blood:9
pub fn huge_nul_skip(mut opts: &Options, mut origin: PathOrigin, mut e: &Engine) -> NulSkip {
    if ((*opts).json || (*opts).stats) {
        return NulSkip::Scan;
    };
    let mut literal: bool = ((matches!(origin, PathOrigin::Explicit)) && !((*opts).invert));
    if !((*opts).passthru)
        && (((*opts).quiet || (matches!((*opts).mode, Mode::List)))
            || (matches!((*opts).mode, Mode::FilesWithoutMatch)))
        && ((*opts).text || (literal && engine_literal_no_nul(&(*e))))
    {
        return NulSkip::Verdict;
    };
    if (matches!((*opts).mode, Mode::Count))
        && !((*opts).only_matching)
        && !((*opts).passthru)
        && ((*opts).text || (matches!(origin, PathOrigin::Explicit)))
    {
        return NulSkip::Count;
    };
    NulSkip::Scan
}

// apps/bgrep/file/huge.blood:22
pub fn try_search_huge_mapped(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut _raw_fd: i32,
    mut size: usize,
    mut checked: usize,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut sink_mode: SinkMode,
) -> Result<Option<FileHit>, Many> {
    Ok({
        let mut map_opt: Option<std_ReadMap> =
            match (|| -> Result<_, Errno> { Ok({ Some((open_read_map(path))?) }) })() {
                Ok(value) => value,
                Err(Errno { .. }) => None,
            };
        let mut map: std_ReadMap = match map_opt.clone() {
            Some(m) => m.clone(),
            None => return Ok(None),
        };
        defer!({
            let _ = std_ReadMap_close(map.clone());
            ();
        });
        let mut data: &[u8] = std_ReadMap_view_of(&map);
        if (data.len() != size) {
            return Ok(None);
        };
        if !((*opts).text)
            && (checked < data.len())
            && (find_nul_range(data, checked, data.len()) < data.len())
        {
            return Ok(None);
        };
        let mut limit: Option<usize> = file_limit(&(*opts));
        let mut color: bool = (*paint).fmt.color;
        if is_count_only(&(*opts)) {
            let mut lines: usize = (count_block(data, &(*opts), &(*e), limit))?;
            let mut matched: bool = emit_summary_mode(
                &mut (*sink),
                path,
                &(*opts),
                shape,
                lines,
                0,
                (*paint).fmt.color,
            );
            if should_flush(sink_mode, (*sink).len()) {
                (flush(&mut (*sink)))?;
            };
            return Ok(Some(FileHit {
                matched: matched,
                matched_lines: lines,
                matches: 0,
                searched: data.len(),
                bytes_printed: 0,
                elapsed_ns: 0,
            }));
        };
        if (matches!(sink_mode, SinkMode::Flush)) && is_plain_human_layout(&(*opts), color, shape) {
            let mut hit: FileHit =
                (stream_human_mapped(path, &(*opts), &(*e), data, limit, &mut (*sink)))?;
            if should_flush(sink_mode, (*sink).len()) {
                (flush(&mut (*sink)))?;
            };
            return Ok(Some(hit));
        };
        if (matches!(sink_mode, SinkMode::Flush))
            && (*opts).json
            && !(matches!(shape, Shape::Quiet))
            && !(matches!(shape, Shape::Context))
        {
            let mut start_ns: usize = std_perf_now_ns();
            let mut found: Scan = (scan_block(data, &(*opts), &(*e), limit, true))?;
            let mut lines: usize = (found.lines).len();
            let mut matches: usize = submatch_total_for(&(found), true);
            let mut budget_hit: bool = ((lines > 0) && reached_limit(lines, limit));
            let mut searched: usize = if budget_hit {
                ((found.lines)[(lines - 1)]).full_end
            } else {
                data.len()
            };
            let mut bp: usize = 0;
            if (lines > 0) {
                let mut jb: usize = (*sink).len();
                let mut jpath_1: Bytes = json_path(path, &(*opts));
                json_begin(&mut (*sink), &((jpath_1).as_slice()));
                bp += ((*sink).len() - jb);
                for i in 0..lines {
                    let mut lm: LineMatch = (found.lines)[i].clone();
                    let mut subs: &[Submatch] =
                        (&(((found.lines)[i]).matches)[0..(((found.lines)[i]).matches).len()]);
                    let mut jpath_2: Bytes = json_path(path, &(*opts));
                    bp += (stream_json_line_record(
                        &mut (*sink),
                        &((jpath_2).as_slice()),
                        (*opts).line_number,
                        lm.number,
                        lm.start,
                        &(&(data)[lm.start..lm.full_end]),
                        &(subs),
                        &((*opts).replace),
                        &(*e),
                    ))?;
                }
                let mut elapsed_ns: usize = elapsed_since(start_ns);
                let mut jpath_3: Bytes = json_path(path, &(*opts));
                json_end_stats(
                    &mut (*sink),
                    &((jpath_3).as_slice()),
                    searched,
                    lines,
                    matches,
                    None,
                    bp,
                    elapsed_ns,
                    true,
                );
                if should_flush(sink_mode, (*sink).len()) {
                    (flush(&mut (*sink)))?;
                };
                return Ok(Some(FileHit {
                    matched: true,
                    matched_lines: lines,
                    matches: matches,
                    searched: searched,
                    bytes_printed: bp,
                    elapsed_ns: elapsed_ns,
                }));
            };
            let mut elapsed_ns: usize = elapsed_since(start_ns);
            return Ok(Some(FileHit {
                matched: false,
                matched_lines: 0,
                matches: 0,
                searched: searched,
                bytes_printed: 0,
                elapsed_ns: elapsed_ns,
            }));
        };
        let mut hit: FileHit = (search_slice_live(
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
            sink_mode,
        ))?;
        if should_flush(sink_mode, (*sink).len()) {
            (flush(&mut (*sink)))?;
        };
        Some(hit)
    })
}

// apps/bgrep/file/huge.blood:87
pub const MMAP_STREAM_MAX: usize = 536_870_912usize;

// apps/bgrep/file/huge.blood:92
pub const WALK_MMAP_MAX: usize = 134_217_728usize;

// apps/bgrep/file/huge.blood:98
pub fn try_search_huge_mapped_lines(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut fd: &std_os_Fd,
    mut size: usize,
    mut origin: PathOrigin,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut sink_mode: SinkMode,
) -> Result<Option<FileHit>, Many> {
    Ok({
        if ((((((((size < HUGE) || (size > MMAP_STREAM_MAX)) || (*opts).binary)
            || (*opts).multiline)
            || (*opts).null_data)
            || (*opts).json)
            || (*opts).stats)
            || (matches!(sink_mode, SinkMode::LineFlush)))
        {
            return Ok(None);
        };
        if (!(matches!((*opts).mmap, MmapMode::Always))
            || !(matches!(origin, PathOrigin::Explicit)))
        {
            return Ok(None);
        };
        if !((matches!((*opts).encoding, Encoding::Auto))
            || (matches!((*opts).encoding, Encoding::None)))
        {
            return Ok(None);
        };
        (search_mapped_lines_inner(
            path,
            &(*opts),
            &(*e),
            &(*fd),
            size,
            origin,
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file/huge.blood:114
pub fn try_search_walked_mapped(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut fd: &std_os_Fd,
    mut size: usize,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut sink_mode: SinkMode,
) -> Result<Option<FileHit>, Many> {
    Ok({
        if ((!(std_os_linux()) || !((*opts).walk_mmap)) || !((*opts).text)) {
            return Ok(None);
        };
        if ((((((((size < HUGE) || (size > WALK_MMAP_MAX)) || (*opts).binary)
            || (*opts).multiline)
            || (*opts).null_data)
            || (*opts).json)
            || (*opts).stats)
            || (matches!(sink_mode, SinkMode::LineFlush)))
        {
            return Ok(None);
        };
        if !(matches!((*opts).fragments, None)) {
            return Ok(None);
        };
        if !((matches!((*opts).encoding, Encoding::Auto))
            || (matches!((*opts).encoding, Encoding::None)))
        {
            return Ok(None);
        };
        (search_mapped_lines_inner(
            path,
            &(*opts),
            &(*e),
            &(*fd),
            size,
            PathOrigin::Walked,
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file/huge.blood:129
#[inline]
pub fn align_up_read_block(mut pos: usize, mut size: usize) -> usize {
    if (pos >= size) {
        return size;
    };
    let mut r: usize = ((((pos + READ_BLOCK) - 1usize) / READ_BLOCK) * READ_BLOCK);
    if (r < size) { r } else { size }
}

// apps/bgrep/file/huge.blood:137
pub fn try_search_walked_huge_mapped(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut fd: &std_os_Fd,
    mut size: usize,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut sink_mode: SinkMode,
) -> Result<Option<FileHit>, Many> {
    Ok({
        if (*opts).text {
            return Ok((try_search_walked_mapped(
                path,
                &(*opts),
                &(*e),
                &(*fd),
                size,
                &mut (*carry),
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
                sink_mode,
            ))?);
        };
        (search_mapped_lines_core(
            path,
            &(*opts),
            &(*e),
            &(*fd),
            size,
            PathOrigin::Walked,
            true,
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file/huge.blood:149
pub fn search_mapped_lines_inner(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut fd: &std_os_Fd,
    mut size: usize,
    mut origin: PathOrigin,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut sink_mode: SinkMode,
) -> Result<Option<FileHit>, Many> {
    Ok({
        (search_mapped_lines_core(
            path,
            &(*opts),
            &(*e),
            &(*fd),
            size,
            origin,
            false,
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file/huge.blood:157
pub fn search_mapped_lines_core(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut fd: &std_os_Fd,
    mut size: usize,
    mut origin: PathOrigin,
    mut check_walked_nul: bool,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut sink_mode: SinkMode,
) -> Result<Option<FileHit>, Many> {
    Ok({
        if ((((((((size < HUGE) || (size > MMAP_STREAM_MAX)) || (*opts).binary)
            || (*opts).multiline)
            || (*opts).null_data)
            || (*opts).json)
            || (*opts).stats)
            || (matches!(sink_mode, SinkMode::LineFlush)))
        {
            return Ok(None);
        };
        if !((matches!((*opts).encoding, Encoding::Auto))
            || (matches!((*opts).encoding, Encoding::None)))
        {
            return Ok(None);
        };
        if (matches!(origin, PathOrigin::Walked))
            && ((((!(std_os_linux()) || !((*opts).walk_mmap))
                || (!((*opts).text) && !(check_walked_nul)))
                || (size > WALK_MMAP_MAX))
                || !(matches!((*opts).fragments, None)))
        {
            return Ok(None);
        };
        if (matches!(origin, PathOrigin::Explicit)) && !(matches!((*opts).mmap, MmapMode::Always)) {
            return Ok(None);
        };
        let mut nul_skip: NulSkip = huge_nul_skip(&(*opts), origin, &(*e));
        let mut skip_nul: bool = ((*opts).text || !(matches!(nul_skip, NulSkip::Scan)));
        let mut walked_nul: bool = (check_walked_nul && !(skip_nul));
        let mut direct_count: bool = is_count_only(&(*opts));
        let mut direct_human: bool = (!(direct_count)
            && (is_direct_human(&(*opts), (*paint).fmt.color, shape)
                || is_direct_only_match(&(*opts), (*paint).fmt.color, shape, &(*e))));
        if !(direct_count && (skip_nul || walked_nul))
            && !(direct_human
                && (!((*opts).only_matching) || (matches!(origin, PathOrigin::Explicit))))
        {
            return Ok(None);
        };
        let mut map_opt: Option<std_ReadMap> = match (|| -> Result<_, Errno> {
            Ok({ Some((std_os_mmap_ro_fd((*fd).borrow(), size))?) })
        })() {
            Ok(value) => value,
            Err(Errno { .. }) => None,
        };
        let mut map: std_ReadMap = match map_opt.clone() {
            Some(m) => m.clone(),
            None => return Ok(None),
        };
        defer!({
            let mut _closed: bool = match (|| -> Result<_, Errno> {
                Ok({
                    (std_ReadMap_close(map.clone()))?;
                    true
                })
            })() {
                Ok(value) => value,
                Err(Errno { .. }) => false,
            };
            ();
        });
        let mut data: &[u8] = std_ReadMap_view_of(&map);
        if ((data).len() != size) {
            return Ok(None);
        };
        let mut checked: usize = (*carry).len();
        if walked_nul {
            if (checked > size) {
                return Ok(None);
            };
            let mut head_lim: usize = if (checked < READ_BLOCK) {
                READ_BLOCK
            } else {
                align_up_read_block(checked, size)
            };
            if (head_lim > checked) {
                if (find_nul_range(data, checked, head_lim) < head_lim) {
                    return Ok(None);
                };
                checked = head_lim;
            };
        };
        let mut st: StreamState = StreamState {
            base: 0usize,
            line_no: 1usize,
            remaining: file_limit(&(*opts)),
            matched_lines: 0usize,
            matches: 0usize,
            started: false,
            stopped: None,
            stop_line: 0usize,
            done: false,
            binary_offset: None,
            bytes_printed: 0usize,
            start_ns: 0usize,
        };
        if direct_count {
            if !(walked_nul) {
                let mut n: usize = (count_part(data, &(*opts), &(*e), st.remaining))?;
                st.matched_lines = n;
                spend_budget(&mut (st), n, false, 0usize, 0usize);
                st.base = size;
            } else {
                while (st.base < size) && !(st.done) {
                    if let Some(left) = (st.remaining)
                        && (left == 0usize)
                    {
                        st.done = true;
                        break;
                    };
                    let mut lo: usize = st.base;
                    let mut hi: usize = lines_end(data, lo, CHUNK);
                    if (hi <= lo) {
                        break;
                    };
                    let mut nul_hi: usize = align_up_read_block(hi, size);
                    if (nul_hi > checked) {
                        if (find_nul_range(data, checked, nul_hi) < nul_hi) {
                            return Ok(None);
                        };
                        checked = nul_hi;
                    };
                    let mut n: usize =
                        (count_part(&(&(data)[lo..hi]), &(*opts), &(*e), st.remaining))?;
                    st.matched_lines += n;
                    spend_budget(&mut (st), n, false, 0usize, 0usize);
                    st.base = hi;
                }
            };
        } else {
            let mut direct_path: Bytes = display_path(path, (*opts).with_filename);
            let mut passthru_on: bool = ((*opts).passthru && (matches!((*opts).mode, Mode::Lines)));
            let mut sink_mark_file: usize = (*sink).len();
            if !(skip_nul) && !(walked_nul) {
                let mut head_lim: usize = if (READ_BLOCK < size) {
                    READ_BLOCK
                } else {
                    size
                };
                if (checked < head_lim) && (find_nul_range(data, checked, head_lim) < head_lim) {
                    return Ok(Some(
                        (search_mapped_rest(
                            path,
                            &(*opts),
                            &(*e),
                            data,
                            &mut (st),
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
                if (head_lim > checked) {
                    checked = head_lim;
                };
            };
            let mut counted_abs: usize = 0usize;
            while (st.base < size) && !(st.done) {
                if let Some(left) = (st.remaining) {
                    if (left == 0usize)
                        && (st.stop_line == 0usize)
                        && (!(passthru_on) || budget_spent((*opts).limit))
                    {
                        st.done = true;
                        break;
                    };
                };
                let mut lo: usize = st.base;
                let mut hi: usize = lines_end(data, lo, CHUNK);
                if (hi <= lo) {
                    break;
                };
                if walked_nul {
                    let mut nul_hi: usize = align_up_read_block(hi, size);
                    if (nul_hi > checked) {
                        if (find_nul_range(data, checked, nul_hi) < nul_hi) {
                            (*sink).truncate(sink_mark_file);
                            return Ok(None);
                        };
                        checked = nul_hi;
                    };
                };
                let mut seg: &[u8] = (&(data)[lo..hi]);
                let mut sink_mark: usize = (*sink).len();
                let mut need_reline: bool = ((*opts).line_number && (counted_abs < lo));
                let mut scan_res: Result<HumanHit, i32> = match (|| -> Result<_, Errno> {
                    Ok({
                        Ok((scan_human_block_reuse(
                            seg,
                            &mut (direct_path),
                            st.line_no,
                            &(*opts),
                            &(*e),
                            st.remaining,
                            &mut (*sink),
                        ))?)
                    })
                })() {
                    Ok(value) => value,
                    Err(Errno { code: code }) => Err(code),
                };
                let mut scan_err: Option<i32> = None;
                let mut hh: HumanHit = match scan_res.clone() {
                    Ok(h) => h,
                    Err(code) => {
                        scan_err = Some(code);
                        HumanHit {
                            matched_lines: 0usize,
                            last_full_end: 0usize,
                            counted_at: 0usize,
                            number: st.line_no,
                            matches: 0usize,
                        }
                    }
                };
                if (!(matches!(scan_err, None)) || (hh.matched_lines > 0usize)) {
                    if !(skip_nul) && !(walked_nul) && (hi > checked) {
                        let mut chk_lo: usize = if (lo > checked) { lo } else { checked };
                        if (find_nul_range(data, chk_lo, hi) < hi) {
                            (*sink).truncate(sink_mark);
                            if need_reline {
                                st.line_no =
                                    (st.line_no + count_byte_avx2(&(&(data)[counted_abs..lo]), NL));
                            };
                            return Ok(Some(
                                (search_mapped_rest(
                                    path,
                                    &(*opts),
                                    &(*e),
                                    data,
                                    &mut (st),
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
                    };
                    if need_reline && ((matches!(scan_err, None)) || ((*sink).len() > sink_mark)) {
                        (*sink).truncate(sink_mark);
                        st.line_no =
                            (st.line_no + count_byte_avx2(&(&(data)[counted_abs..lo]), NL));
                        counted_abs = lo;
                        hh = (scan_human_block_reuse(
                            seg,
                            &mut (direct_path),
                            st.line_no,
                            &(*opts),
                            &(*e),
                            st.remaining,
                            &mut (*sink),
                        ))?;
                    };
                    if let Some(code) = (scan_err) {
                        return Err(Errno { code: code }.into());
                    };
                };
                let mut n: usize = hh.matched_lines;
                st.matched_lines += n;
                st.matches += hh.matches;
                spend_budget(&mut (st), n, true, (lo + hh.last_full_end), 0usize);
                st.base = hi;
                if (*opts).line_number
                    && !(st.done)
                    && (n > 0usize)
                    && (hh.counted_at <= (seg).len())
                {
                    st.line_no =
                        (hh.number + count_byte_avx2(&(&(seg)[hh.counted_at..(seg).len()]), NL));
                    counted_abs = hi;
                };
                if should_flush(sink_mode, (*sink).len()) {
                    if walked_nul && (checked < size) {
                        if (find_nul_range(data, checked, size) < size) {
                            (*sink).truncate(sink_mark_file);
                            return Ok(None);
                        };
                        checked = size;
                    };
                    (flush(&mut (*sink)))?;
                };
            }
        };
        (*carry).clear();
        let mut hit: FileHit = (finish_stream_ok(
            path,
            &(*opts),
            &(*e),
            st,
            size,
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            sink_mode,
        ))?;
        if should_flush(sink_mode, (*sink).len()) {
            (flush(&mut (*sink)))?;
        };
        Some(hit)
    })
}

// apps/bgrep/file/huge.blood:320
pub fn search_multiline_raw_carry(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut size: usize,
    mut origin: PathOrigin,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        if (size == 0) && ((*carry).len() > 0) && !(matches!((*opts).encoding, Encoding::None)) {
            let (mut tc0, bskip) = Transcoder_sniff((*opts).encoding, &((*carry).as_slice()));
            if Transcoder_needs_decode(tc0) {
                let mut decoded: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
                let mut rv: &[u8] = (*carry).as_slice();
                if (rv.len() > bskip) {
                    Transcoder_decode_chunk(
                        &mut (tc0),
                        &(&(rv)[bskip..rv.len()]),
                        false,
                        &mut (decoded),
                    );
                };
                (*carry).clear();
                return Ok((search_multiline_fd(
                    path,
                    &(*opts),
                    &(*e),
                    tc0,
                    &(*fd),
                    origin,
                    &mut (decoded),
                    &mut (*sink),
                    &mut (*ctx),
                    &(*paint),
                    shape,
                    sink_mode,
                ))?);
            };
        };
        (search_multiline_fd(
            path,
            &(*opts),
            &(*e),
            Transcoder_passthrough(),
            &(*fd),
            origin,
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file/huge.blood:338
pub fn huge_search_step(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut raw_fd: i32,
    mut size: usize,
    mut origin: PathOrigin,
    mut read_step: usize,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        if (*opts).multiline {
            return Ok((search_multiline_raw_carry(
                path,
                &(*opts),
                &(*e),
                &mut (*carry),
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
                &(*fd),
                size,
                origin,
                sink_mode,
            ))?);
        };
        let mut huge_line: bool =
            (((*carry).len() >= READ_BLOCK) && (last_line_end(&((*carry).as_slice()), 0) == 0));
        if (size >= HUGE)
            && (size <= MMAP_LONGLINE_MAX)
            && huge_line
            && !(matches!(sink_mode, SinkMode::LineFlush))
            && !((*opts).null_data)
        {
            let mut checked: usize = (*carry).len();
            if let Some(hit) = ((try_search_huge_mapped(
                path,
                &(*opts),
                &(*e),
                raw_fd,
                size,
                checked,
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
                sink_mode,
            ))?) {
                (*carry).clear();
                return Ok(hit);
            };
        };
        let mut workers: usize =
            single_file_workers(&(*opts), par_threads((*opts).threads), size, &(*e));
        let mut ctx_ok: bool = (!(matches!(shape, Shape::Context))
            || (((*opts).before <= 64) && ((*opts).after <= 64)));
        if (workers > 1)
            && !((*opts).passthru)
            && !(huge_line && ((*opts).json || (*opts).vimgrep))
            && (size >= PAR_HUGE_MIN)
            && ctx_ok
            && !(matches!(sink_mode, SinkMode::LineFlush))
            && (matches!((*opts).limit, None))
        {
            return Ok((huge_search_par(
                path,
                &(*opts),
                &(*e),
                workers,
                origin,
                &mut (*carry),
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
                &(*fd),
                raw_fd,
                size,
                sink_mode,
            ))?);
        };
        if let Some(hit) = ((try_search_huge_mapped_lines(
            path,
            &(*opts),
            &(*e),
            &(*fd),
            size,
            origin,
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            sink_mode,
        ))?) {
            return Ok(hit);
        };
        (huge_search_serial(
            path,
            &(*opts),
            &(*e),
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            &(*fd),
            size,
            origin,
            read_step,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file/huge.blood:363
pub fn huge_search_serial(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut size: usize,
    mut origin: PathOrigin,
    mut read_step: usize,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut acc: FragmentAccum = FragmentAccum {
            active: false,
            valid: 0u16,
            need_mask: 0u16,
            bits: [0u32; 8],
        };
        let (hit, _) = (huge_search_serial_core(
            path,
            &(*opts),
            &(*e),
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            &(*fd),
            size,
            origin,
            read_step,
            sink_mode,
            &mut (acc),
        ))?;
        hit
    })
}

// apps/bgrep/file/huge.blood:371
pub fn huge_search_serial_learn(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut size: usize,
    mut origin: PathOrigin,
    mut read_step: usize,
    mut sink_mode: SinkMode,
    mut acc: &mut FragmentAccum,
    mut key: Option<FragmentKey>,
    mut log: &mut FragmentLog,
) -> Result<FileHit, Many> {
    Ok({
        let (hit, clean_eof) = (huge_search_serial_core(
            path,
            &(*opts),
            &(*e),
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            &(*fd),
            size,
            origin,
            read_step,
            sink_mode,
            &mut (*acc),
        ))?;
        if clean_eof && (*acc).active {
            if let Some(k) = (key) {
                FragmentAccum_commit((*acc), &mut (*log), k);
            };
        };
        hit
    })
}

// apps/bgrep/file/huge.blood:383
pub fn huge_search_serial_core(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut size: usize,
    mut origin: PathOrigin,
    mut read_step: usize,
    mut sink_mode: SinkMode,
    mut acc: &mut FragmentAccum,
) -> Result<(FileHit, bool), Many> {
    Ok({
        if (*opts).multiline {
            return Ok((
                (search_multiline_raw_carry(
                    path,
                    &(*opts),
                    &(*e),
                    &mut (*carry),
                    &mut (*sink),
                    &mut (*ctx),
                    &(*paint),
                    shape,
                    &(*fd),
                    size,
                    origin,
                    sink_mode,
                ))?,
                false,
            ));
        };
        let mut limit: Option<usize> = file_limit(&(*opts));
        let mut start_ns: usize = if ((*opts).json || (*opts).stats) {
            std_perf_now_ns()
        } else {
            0
        };
        let mut init_st: StreamState = StreamState {
            base: 0,
            line_no: 1,
            remaining: limit,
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
        (huge_search_serial_from_core(
            path,
            &(*opts),
            &(*e),
            init_st,
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            &(*fd),
            size,
            origin,
            read_step,
            sink_mode,
            (size == 0),
            &mut (*acc),
        ))?
    })
}

// apps/bgrep/file/huge.blood:399
pub fn search_huge_bom(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut tc: Transcoder,
    mut fd: &std_os_Fd,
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
        if (*opts).multiline {
            return Ok((search_multiline_fd(
                path,
                &(*opts),
                &(*e),
                tc,
                &(*fd),
                origin,
                &mut (*carry),
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
                sink_mode,
            ))?);
        };
        let mut start_ns: usize = if ((*opts).json || (*opts).stats) {
            std_perf_now_ns()
        } else {
            0
        };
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
            binary_offset: None,
            bytes_printed: 0,
            start_ns: start_ns,
        };
        if !(Transcoder_needs_decode(tc)) {
            let mut step: usize = if (size == 0) { READ_BLOCK } else { CHUNK };
            return Ok((huge_search_serial_from(
                path,
                &(*opts),
                &(*e),
                init_st,
                &mut (*carry),
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
                &(*fd),
                size,
                origin,
                step,
                sink_mode,
            ))?);
        };
        let mut step_tc: usize = if ((*opts).text
            || (treat_as_binary(&(*opts), origin) && binary_scans_full(&(*opts))))
        {
            CHUNK
        } else {
            HEAD_MAX
        };
        (huge_search_transcoded_from(
            path,
            &(*opts),
            &(*e),
            init_st,
            tc,
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            &(*fd),
            origin,
            step_tc,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file/huge.blood:416
pub fn huge_search_transcoded_from(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut init_st: StreamState,
    mut init_tc: Transcoder,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut origin: PathOrigin,
    mut read_step: usize,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut st: StreamState = init_st;
        let mut tc: Transcoder = init_tc;
        let mut term: u8 = record_term(&(*opts));
        let mut raw: Bytes = Vec::<u8>::with_capacity(read_step);
        let mut from: usize = 0;
        if let Some(left) = (st.remaining) {
            let mut passthru_on: bool =
                ((*opts).passthru && ((matches!((*opts).mode, Mode::Lines)) || (*opts).json));
            if (left == 0) && (st.stop_line == 0) && (!(passthru_on) || budget_spent((*opts).limit))
            {
                st.done = true;
            };
        };
        if st.done {
            (*carry).clear();
            return Ok((finish_stream_ok(
                path,
                &(*opts),
                &(*e),
                st,
                st.base,
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
                sink_mode,
            ))?);
        };
        if ((*carry).len() > 0) && !((*opts).text) {
            let mut nul_rel0: usize = find_nul_range(&((*carry).as_slice()), 0, (*carry).len());
            if (nul_rel0 < (*carry).len()) {
                let mut nul_abs: usize = (st.base + nul_rel0);
                if treat_as_binary(&(*opts), origin) && binary_scans_full(&(*opts)) {
                    if let None = (st.binary_offset) {
                        st.binary_offset = Some(nul_abs);
                    };
                    replace_nul_with_nl(&mut (*carry), 0);
                } else {
                    st.binary_offset = Some(nul_abs);
                    return Ok((finish_stream_binary(
                        path,
                        &(*opts),
                        &(*e),
                        origin,
                        nul_abs,
                        &mut (tc),
                        &mut (st),
                        &mut (*carry),
                        &mut (*sink),
                        &mut (*ctx),
                        &(*paint),
                        shape,
                        &(*fd),
                        sink_mode,
                    ))?);
                };
            };
        };
        {
            loop {
                if let Some(left) = (st.remaining) {
                    let mut passthru_on: bool = ((*opts).passthru
                        && ((matches!((*opts).mode, Mode::Lines)) || (*opts).json));
                    if (left == 0)
                        && (st.stop_line == 0)
                        && (!(passthru_on) || budget_spent((*opts).limit))
                    {
                        st.done = true;
                    };
                };
                if st.done {
                    break;
                };
                let mut cut: usize = last_term_end(&((*carry).as_slice()), from, term);
                if (cut > 0) {
                    {
                        let mut part: &[u8] = (*carry).as_slice();
                        (stream_part_live(
                            path,
                            &(*opts),
                            &(*e),
                            &mut (st),
                            &mut (*sink),
                            &mut (*ctx),
                            &(*paint),
                            shape,
                            &(&(part)[0..cut]),
                            sink_mode,
                        ))?;
                    };
                    if should_flush(sink_mode, (*sink).len()) {
                        (flush(&mut (*sink)))?;
                    };
                    (*carry).consume(cut);
                };
                from = (*carry).len();
                if st.done {
                    break;
                };
                let mut prev: usize = (*carry).len();
                (raw).clear();
                let mut got: usize = ((raw).read_from_fd((*fd).clone(), read_step))?;
                let mut eof: bool = (got == 0);
                Transcoder_decode_chunk(&mut (tc), &((raw).as_slice()), eof, &mut (*carry));
                if !((*opts).text) && ((*carry).len() > prev) {
                    let mut nul_rel: usize =
                        find_nul_range(&((*carry).as_slice()), prev, (*carry).len());
                    if (nul_rel < (*carry).len()) {
                        let mut nul_abs: usize = (st.base + nul_rel);
                        if treat_as_binary(&(*opts), origin) && binary_scans_full(&(*opts)) {
                            if let None = (st.binary_offset) {
                                st.binary_offset = Some(nul_abs);
                            };
                            replace_nul_with_nl(&mut (*carry), prev);
                        } else {
                            st.binary_offset = Some(nul_abs);
                            return Ok((finish_stream_binary(
                                path,
                                &(*opts),
                                &(*e),
                                origin,
                                nul_abs,
                                &mut (tc),
                                &mut (st),
                                &mut (*carry),
                                &mut (*sink),
                                &mut (*ctx),
                                &(*paint),
                                shape,
                                &(*fd),
                                sink_mode,
                            ))?);
                        };
                    };
                };
                if eof {
                    if ((*carry).len() > 0) {
                        let mut part: &[u8] = (*carry).as_slice();
                        (stream_part_live(
                            path,
                            &(*opts),
                            &(*e),
                            &mut (st),
                            &mut (*sink),
                            &mut (*ctx),
                            &(*paint),
                            shape,
                            &(&(part)[0..part.len()]),
                            sink_mode,
                        ))?;
                        if should_flush(sink_mode, (*sink).len()) {
                            (flush(&mut (*sink)))?;
                        };
                        (*carry).clear();
                    };
                    break;
                };
            }
        };
        (*carry).clear();
        (finish_stream_ok(
            path,
            &(*opts),
            &(*e),
            st,
            st.base,
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file/huge.blood:498
pub fn stream_transcoded_raw_prefix(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut init_st: StreamState,
    mut init_tc: Transcoder,
    mut bskip: usize,
    mut raw_init: Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut origin: PathOrigin,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut st: StreamState = init_st;
        let mut tc: Transcoder = init_tc;
        let mut term: u8 = record_term(&(*opts));
        let mut carry: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
        let mut step_tc: usize = if ((*opts).text
            || (treat_as_binary(&(*opts), origin) && binary_scans_full(&(*opts))))
        {
            CHUNK
        } else {
            HEAD_MAX
        };
        let mut rv: &[u8] = (raw_init).as_slice();
        let mut rpos: usize = 0;
        let mut dfrom: usize = 0;
        while (rpos < rv.len()) {
            if (rpos > 0) {
                if let Some(left) = (st.remaining) {
                    let mut passthru_on: bool = ((*opts).passthru
                        && ((matches!((*opts).mode, Mode::Lines)) || (*opts).json));
                    if (left == 0)
                        && (st.stop_line == 0)
                        && (!(passthru_on) || budget_spent((*opts).limit))
                    {
                        st.done = true;
                    };
                };
                if st.done {
                    break;
                };
                let mut cut0: usize = last_term_end(&((carry).as_slice()), dfrom, term);
                if (cut0 > 0) {
                    {
                        let mut part0: &[u8] = (carry).as_slice();
                        (stream_part_live(
                            path,
                            &(*opts),
                            &(*e),
                            &mut (st),
                            &mut (*sink),
                            &mut (*ctx),
                            &(*paint),
                            shape,
                            &(&(part0)[0..cut0]),
                            sink_mode,
                        ))?;
                    };
                    if should_flush(sink_mode, (*sink).len()) {
                        (flush(&mut (*sink)))?;
                    };
                    (carry).consume(cut0);
                };
                dfrom = (carry).len();
                if st.done {
                    break;
                };
            };
            let mut hi: usize = if ((rpos + step_tc) < rv.len()) {
                (rpos + step_tc)
            } else {
                rv.len()
            };
            let mut lo: usize = if (rpos == 0) && (bskip <= hi) {
                bskip
            } else {
                rpos
            };
            let mut prev_d: usize = (carry).len();
            if (hi > lo) {
                Transcoder_decode_chunk(&mut (tc), &(&(rv)[lo..hi]), false, &mut (carry));
            };
            rpos = hi;
            if !((*opts).text) && ((carry).len() > prev_d) {
                let mut nul_rel0: usize =
                    find_nul_range(&((carry).as_slice()), prev_d, (carry).len());
                if (nul_rel0 < (carry).len()) {
                    let mut nul_abs0: usize = (st.base + nul_rel0);
                    if treat_as_binary(&(*opts), origin) && binary_scans_full(&(*opts)) {
                        if let None = (st.binary_offset) {
                            st.binary_offset = Some(nul_abs0);
                        };
                        replace_nul_with_nl(&mut (carry), prev_d);
                    } else {
                        st.binary_offset = Some(nul_abs0);
                        let mut prefix_only: bool = ((!((*opts).quiet)
                            && (matches!((*opts).mode, Mode::Lines)))
                            && (((*opts).before > 0) || (*opts).passthru));
                        if (rpos < rv.len())
                            && treat_as_binary(&(*opts), origin)
                            && (st.matched_lines == 0)
                            && !(prefix_only)
                        {
                            Transcoder_decode_chunk(
                                &mut (tc),
                                &(&(rv)[rpos..rv.len()]),
                                false,
                                &mut (carry),
                            );
                        };
                        return Ok((finish_stream_binary(
                            path,
                            &(*opts),
                            &(*e),
                            origin,
                            nul_abs0,
                            &mut (tc),
                            &mut (st),
                            &mut (carry),
                            &mut (*sink),
                            &mut (*ctx),
                            &(*paint),
                            shape,
                            &(*fd),
                            sink_mode,
                        ))?);
                    };
                };
            };
        }
        (huge_search_transcoded_from(
            path,
            &(*opts),
            &(*e),
            st,
            tc,
            &mut (carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            &(*fd),
            origin,
            step_tc,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file/huge.blood:556
pub fn huge_search_serial_from(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut init_st: StreamState,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut size: usize,
    mut origin: PathOrigin,
    mut read_step: usize,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut acc: FragmentAccum = FragmentAccum {
            active: false,
            valid: 0u16,
            need_mask: 0u16,
            bits: [0u32; 8],
        };
        let (hit, _) = (huge_search_serial_from_core(
            path,
            &(*opts),
            &(*e),
            init_st,
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            &(*fd),
            size,
            origin,
            read_step,
            sink_mode,
            false,
            &mut (acc),
        ))?;
        hit
    })
}

// apps/bgrep/file/huge.blood:562
pub fn huge_search_serial_from_core(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut init_st: StreamState,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut size: usize,
    mut origin: PathOrigin,
    mut read_step: usize,
    mut sink_mode: SinkMode,
    mut sniff_carry: bool,
    mut acc: &mut FragmentAccum,
) -> Result<(FileHit, bool), Many> {
    Ok({
        let mut st: StreamState = init_st;
        let mut reached_eof: bool = false;
        let mut from: usize = 0;
        let mut term: u8 = record_term(&(*opts));
        let mut check_first_bom: bool = ((!(matches!((*opts).encoding, Encoding::None))
            && (st.base == 0))
            && ((*carry).len() == 0));
        let mut nul_skip: NulSkip = if (read_step > READ_BLOCK) {
            huge_nul_skip(&(*opts), origin, &(*e))
        } else {
            NulSkip::Scan
        };
        let mut skip_nul: bool = ((*opts).text || !(matches!(nul_skip, NulSkip::Scan)));
        let mut late: bool = ((size > 0) && late_nul_named(&(*opts), origin));
        let mut hold: usize = if (size > 0) {
            late_nul_hold(&(*opts), origin, shape)
        } else {
            0
        };
        let mut no_term_before: usize = 0;
        let mut head: usize = 0;
        let mut direct_count: bool = is_count_only(&(*opts));
        let mut direct_human: bool = (!(direct_count)
            && (is_direct_human(&(*opts), (*paint).fmt.color, shape)
                || is_direct_only_match(&(*opts), (*paint).fmt.color, shape, &(*e))));
        let mut direct_path: Bytes = if direct_human {
            display_path(path, (*opts).with_filename)
        } else {
            Vec::<u8>::new()
        };
        let mut want_cap: usize = if (hold > 0) {
            (read_step * 4)
        } else {
            read_step
        };
        if (read_step > READ_BLOCK) && ((*carry).capacity() != want_cap) {
            if ((*carry).len() < want_cap) {
                let mut next_carry: Bytes = Vec::<u8>::with_capacity(want_cap);
                if ((*carry).len() > 0) {
                    (next_carry).extend_from_slice(&((*carry).as_slice()));
                };
                (*carry) = next_carry.clone();
            };
        };
        if let Some(left) = (st.remaining) {
            let mut passthru_on: bool =
                ((*opts).passthru && ((matches!((*opts).mode, Mode::Lines)) || (*opts).json));
            if (left == 0) && (st.stop_line == 0) && (!(passthru_on) || budget_spent((*opts).limit))
            {
                (*carry).clear();
                return Ok((
                    (finish_stream_ok(
                        path,
                        &(*opts),
                        &(*e),
                        st,
                        size,
                        &mut (*sink),
                        &mut (*ctx),
                        &(*paint),
                        shape,
                        sink_mode,
                    ))?,
                    false,
                ));
            };
        };
        if sniff_carry
            && ((*carry).len() > 0)
            && (st.base == 0)
            && !(matches!((*opts).encoding, Encoding::None))
        {
            let (mut tc0, bskip) = Transcoder_sniff((*opts).encoding, &((*carry).as_slice()));
            if Transcoder_needs_decode(tc0) {
                let mut raw_init: Bytes = (*carry).clone();
                (*carry) = Vec::<u8>::new();
                return Ok((
                    (stream_transcoded_raw_prefix(
                        path,
                        &(*opts),
                        &(*e),
                        st,
                        tc0,
                        bskip,
                        raw_init.clone(),
                        &mut (*sink),
                        &mut (*ctx),
                        &(*paint),
                        shape,
                        &(*fd),
                        origin,
                        sink_mode,
                    ))?,
                    false,
                ));
            };
        };
        if ((*carry).len() > 0) && !(skip_nul) {
            let mut init_nul: usize = find_nul_range(&((*carry).as_slice()), 0, (*carry).len());
            if (init_nul < (*carry).len()) {
                let mut nul_abs: usize = (st.base + init_nul);
                if treat_as_binary(&(*opts), origin) && binary_scans_full(&(*opts)) {
                    if let None = (st.binary_offset) {
                        st.binary_offset = Some(nul_abs);
                    };
                } else if ((read_step > READ_BLOCK) || ((*carry).len() > READ_BLOCK)) {
                    return Ok((
                        (finish_huge_nul(
                            path,
                            &(*opts),
                            &(*e),
                            origin,
                            nul_abs,
                            from,
                            &mut (st),
                            &mut (*carry),
                            &mut (*sink),
                            &mut (*ctx),
                            &(*paint),
                            shape,
                            &(*fd),
                            size,
                            sink_mode,
                        ))?,
                        false,
                    ));
                } else {
                    st.binary_offset = Some(nul_abs);
                    let mut raw_tc: Transcoder = Transcoder_passthrough();
                    return Ok((
                        (finish_stream_binary(
                            path,
                            &(*opts),
                            &(*e),
                            origin,
                            nul_abs,
                            &mut (raw_tc),
                            &mut (st),
                            &mut (*carry),
                            &mut (*sink),
                            &mut (*ctx),
                            &(*paint),
                            shape,
                            &(*fd),
                            sink_mode,
                        ))?,
                        false,
                    ));
                };
            };
        };
        {
            loop {
                if let Some(left) = (st.remaining) {
                    let mut passthru_on: bool = ((*opts).passthru
                        && ((matches!((*opts).mode, Mode::Lines)) || (*opts).json));
                    if (left == 0)
                        && (st.stop_line == 0)
                        && (!(passthru_on) || budget_spent((*opts).limit))
                    {
                        st.done = true;
                    };
                };
                if st.done {
                    break;
                };
                let mut avail: usize = ((*carry).len() - head);
                let mut cut: usize = if (hold == 0) {
                    last_term_end(&((*carry).as_slice()), from, term)
                } else if (avail > hold) {
                    let mut limit: usize = (avail - hold);
                    if (limit <= no_term_before) {
                        0
                    } else {
                        let mut c: usize = last_term_end(
                            &(&((*carry).as_slice())[head..(head + limit)]),
                            no_term_before,
                            term,
                        );
                        if (c == 0) {
                            no_term_before = limit;
                        } else {
                            no_term_before = (limit - c);
                        };
                        c
                    }
                } else {
                    0
                };
                if (cut > 0) {
                    if (*acc).active {
                        if let Some(c) = ((*opts).fragments.clone()) {
                            FragmentAccum_feed(
                                &mut (*acc),
                                &(c),
                                &(&((*carry).as_slice())[head..(head + cut)]),
                            );
                        };
                    };
                    if direct_count {
                        let mut n: usize = (count_part(
                            &(&((*carry).as_slice())[head..(head + cut)]),
                            &(*opts),
                            &(*e),
                            st.remaining,
                        ))?;
                        st.matched_lines = (st.matched_lines + n);
                        spend_budget(&mut (st), n, false, 0, 0);
                        st.base = (st.base + cut);
                    } else if direct_human {
                        {
                            let mut seg: &[u8] = (&((*carry).as_slice())[head..(head + cut)]);
                            let mut hh: HumanHit = (scan_human_block_reuse(
                                seg,
                                &mut (direct_path),
                                st.line_no,
                                &(*opts),
                                &(*e),
                                st.remaining,
                                &mut (*sink),
                            ))?;
                            let mut n: usize = hh.matched_lines;
                            st.matched_lines = (st.matched_lines + n);
                            st.matches += hh.matches;
                            {
                                let a_3 = (st.base + hh.last_full_end);
                                spend_budget(&mut (st), n, true, a_3, 0)
                            };
                            st.base = (st.base + cut);
                            if (*opts).line_number && !(st.done) {
                                st.line_no = (hh.number
                                    + count_byte_avx2(&(&(seg)[hh.counted_at..(seg).len()]), NL));
                            };
                        };
                        if should_flush(sink_mode, (*sink).len()) {
                            (flush(&mut (*sink)))?;
                        };
                    } else {
                        {
                            let mut part: &[u8] = (*carry).as_slice();
                            (stream_part_live(
                                path,
                                &(*opts),
                                &(*e),
                                &mut (st),
                                &mut (*sink),
                                &mut (*ctx),
                                &(*paint),
                                shape,
                                &(&(part)[head..(head + cut)]),
                                sink_mode,
                            ))?;
                        };
                        if should_flush(sink_mode, (*sink).len()) {
                            (flush(&mut (*sink)))?;
                        };
                    };
                    if (hold > 0) {
                        head = (head + cut);
                    } else {
                        (*carry).consume(cut);
                    };
                };
                from = if (hold == 0) { (*carry).len() } else { 0 };
                if st.done {
                    break;
                };
                if (head > 0) && (((*carry).capacity() - (*carry).len()) < read_step) {
                    (*carry).consume(head);
                    head = 0;
                };
                let mut prev: usize = (*carry).len();
                let mut avail_pre: usize = (prev - head);
                let mut got: usize = if (read_step > READ_BLOCK) {
                    let mut spare: usize = if ((*carry).capacity() > prev)
                        && (((*carry).capacity() - prev) >= READ_BLOCK)
                    {
                        1
                    } else if (avail_pre >= read_step) {
                        let mut g: usize = if (avail_pre < 4194304) {
                            avail_pre
                        } else {
                            4194304
                        };
                        if (size > (st.base + avail_pre)) {
                            let mut rem_sz: usize = ((size - st.base) - avail_pre);
                            g = if (rem_sz <= 16777216) {
                                rem_sz
                            } else if (g < rem_sz) {
                                g
                            } else {
                                rem_sz
                            };
                        };
                        if (g < read_step) { read_step } else { g }
                    } else {
                        read_step
                    };
                    ((*carry).read_from_fd((*fd).clone(), spare))?
                } else {
                    (read_append(&(*fd), &mut (*carry), read_step, read_step))?
                };
                if (got == 0) {
                    if (head > 0) {
                        (*carry).consume(head);
                        head = 0;
                    };
                    if ((*carry).len() > 0) {
                        if (*acc).active {
                            if let Some(c) = ((*opts).fragments.clone()) {
                                FragmentAccum_feed(&mut (*acc), &(c), &((*carry).as_slice()));
                            };
                        };
                        if direct_count {
                            let mut n: usize = (count_part(
                                &((*carry).as_slice()),
                                &(*opts),
                                &(*e),
                                st.remaining,
                            ))?;
                            st.matched_lines = (st.matched_lines + n);
                            spend_budget(&mut (st), n, false, 0, 0);
                            st.base = (st.base + (*carry).len());
                        } else if direct_human {
                            {
                                let mut seg: &[u8] = (*carry).as_slice();
                                let mut hh: HumanHit = (scan_human_block_reuse(
                                    seg,
                                    &mut (direct_path),
                                    st.line_no,
                                    &(*opts),
                                    &(*e),
                                    st.remaining,
                                    &mut (*sink),
                                ))?;
                                let mut n: usize = hh.matched_lines;
                                st.matched_lines = (st.matched_lines + n);
                                st.matches += hh.matches;
                                {
                                    let a_3 = (st.base + hh.last_full_end);
                                    spend_budget(&mut (st), n, true, a_3, 0)
                                };
                                st.base = (st.base + (seg).len());
                            };
                            if should_flush(sink_mode, (*sink).len()) {
                                (flush(&mut (*sink)))?;
                            };
                        } else {
                            let mut part: &[u8] = (*carry).as_slice();
                            (stream_part_live(
                                path,
                                &(*opts),
                                &(*e),
                                &mut (st),
                                &mut (*sink),
                                &mut (*ctx),
                                &(*paint),
                                shape,
                                &(&(part)[0..part.len()]),
                                sink_mode,
                            ))?;
                            if should_flush(sink_mode, (*sink).len()) {
                                (flush(&mut (*sink)))?;
                            };
                        };
                        (*carry).clear();
                    };
                    reached_eof = true;
                    break;
                };
                if check_first_bom {
                    check_first_bom = false;
                    if (head > 0) {
                        (*carry).consume(head);
                        prev = (prev - head);
                        head = 0;
                    };
                    let (mut tc0, bskip) =
                        Transcoder_sniff((*opts).encoding, &((*carry).as_slice()));
                    let mut tc: Transcoder = tc0;
                    if let BomKind::Utf8 = (tc.bom) {
                        (*carry).consume(bskip);
                    } else if Transcoder_needs_decode(tc) {
                        let mut raw_init: Bytes = (*carry).clone();
                        (*carry) = Vec::<u8>::with_capacity(READ_BLOCK);
                        return Ok((
                            (stream_transcoded_raw_prefix(
                                path,
                                &(*opts),
                                &(*e),
                                st,
                                tc,
                                bskip,
                                raw_init.clone(),
                                &mut (*sink),
                                &mut (*ctx),
                                &(*paint),
                                shape,
                                &(*fd),
                                origin,
                                sink_mode,
                            ))?,
                            false,
                        ));
                    };
                };
                if !(skip_nul) {
                    let mut nul_rel: usize =
                        find_nul_range(&((*carry).as_slice()), prev, (*carry).len());
                    if (nul_rel < (*carry).len()) {
                        if (head > 0) {
                            nul_rel = (nul_rel - head);
                            (*carry).consume(head);
                            head = 0;
                        };
                        let mut nul_abs: usize = (st.base + nul_rel);
                        if late {
                            if let Some(hit) = ((finish_late_nul(
                                path,
                                &(*opts),
                                &(*e),
                                nul_abs,
                                &mut (st),
                                &mut (*carry),
                                &mut (*sink),
                                &mut (*ctx),
                                &(*paint),
                                shape,
                                &(*fd),
                                sink_mode,
                                origin,
                            ))?) {
                                return Ok((hit, false));
                            };
                        };
                        if treat_as_binary(&(*opts), origin) && binary_scans_full(&(*opts)) {
                            if let None = (st.binary_offset) {
                                st.binary_offset = Some(nul_abs);
                            };
                        } else if (read_step > READ_BLOCK) {
                            return Ok((
                                (finish_huge_nul(
                                    path,
                                    &(*opts),
                                    &(*e),
                                    origin,
                                    nul_abs,
                                    from,
                                    &mut (st),
                                    &mut (*carry),
                                    &mut (*sink),
                                    &mut (*ctx),
                                    &(*paint),
                                    shape,
                                    &(*fd),
                                    size,
                                    sink_mode,
                                ))?,
                                false,
                            ));
                        } else {
                            st.binary_offset = Some(nul_abs);
                            let mut raw_tc: Transcoder = Transcoder_passthrough();
                            return Ok((
                                (finish_stream_binary(
                                    path,
                                    &(*opts),
                                    &(*e),
                                    origin,
                                    nul_abs,
                                    &mut (raw_tc),
                                    &mut (st),
                                    &mut (*carry),
                                    &mut (*sink),
                                    &mut (*ctx),
                                    &(*paint),
                                    shape,
                                    &(*fd),
                                    sink_mode,
                                ))?,
                                false,
                            ));
                        };
                    };
                };
            }
        };
        if (head > 0) {
            (*carry).consume(head);
        };
        let mut clean_eof: bool = (reached_eof && (matches!(st.binary_offset, None)));
        (*carry).clear();
        (
            (finish_stream_ok(
                path,
                &(*opts),
                &(*e),
                st,
                size,
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
                sink_mode,
            ))?,
            clean_eof,
        )
    })
}

// apps/bgrep/file/huge.blood:777
pub fn huge_search_par(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut workers: usize,
    mut origin: PathOrigin,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut raw_fd: i32,
    mut size: usize,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        if ((size < PAR_HUGE_MIN) || (workers <= 1)) {
            return Ok((huge_search_serial(
                path,
                &(*opts),
                &(*e),
                &mut (*carry),
                &mut (*sink),
                &mut (*ctx),
                &(*paint),
                shape,
                &(*fd),
                size,
                origin,
                CHUNK,
                sink_mode,
            ))?);
        };
        (par_pread_file(
            path,
            &(*opts),
            &(*e),
            workers,
            origin,
            &mut (*carry),
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
            &(*fd),
            raw_fd,
            size,
            sink_mode,
        ))?
    })
}

// apps/bgrep/file/huge.blood:786
#[inline]
pub fn sat_add(mut a: usize, mut b: usize) -> usize {
    std_u64_saturating_add(a, b)
}

// apps/bgrep/file/huge.blood:792
pub fn window_end(mut found: &Scan, mut limit: Option<usize>, mut after: usize) -> usize {
    let mut n: usize = ((*found).lines).len();
    if (n == 0) {
        return 0;
    };
    match limit {
        Some(lim) => {
            if (lim > 0) && (lim <= n) {
                sat_add((((*found).lines)[(lim - 1)]).number, after)
            } else {
                sat_add((((*found).lines)[(n - 1)]).number, after)
            }
        }
        None => sat_add((((*found).lines)[(n - 1)]).number, after),
    }
}

// apps/bgrep/file/huge.blood:807
pub fn hit_search(mut st: StreamState, mut size: usize) -> usize {
    match st.stopped {
        Some(at) => at,
        None => match st.binary_offset {
            Some(at) => at,
            None => {
                if (size == 0) {
                    st.base
                } else {
                    size
                }
            }
        },
    }
}
