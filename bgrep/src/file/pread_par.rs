// Ported from apps/bgrep/file/pread_par.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/file/pread_par.blood:5
pub const PREAD_PEEK: usize = 4096;

// apps/bgrep/file/pread_par.blood:6
pub const RENDER_SUB_CHUNK: usize = 16_384;

// apps/bgrep/file/pread_par.blood:8
pub const PREAD_MAX_RECYCLE_CAP: usize = 2_097_152;

// apps/bgrep/file/pread_par.blood:10
pub const PREAD_MAX_POOL_BYTES: usize = 16_777_216;

// apps/bgrep/file/pread_par.blood:13
#[derive(Clone, Debug, PartialEq)]
pub struct PreadBufPool {
    pub bufs: Vec<Bytes>,
    pub total_cap: usize,
}

// apps/bgrep/file/pread_par.blood:15
pub fn PreadBufPool_new() -> PreadBufPool {
    PreadBufPool {
        bufs: vec![],
        total_cap: 0usize,
    }
}

// apps/bgrep/file/pread_par.blood:16
pub fn PreadBufPool_len(mut p: &PreadBufPool) -> usize {
    ((*p).bufs).len()
}

// apps/bgrep/file/pread_par.blood:17
pub fn PreadBufPool_clear(mut p: &mut PreadBufPool) -> () {
    (*p).bufs = vec![];
    (*p).total_cap = 0usize;
}

// apps/bgrep/file/pread_par.blood:19
pub fn PreadBufPool_take(mut p: &mut PreadBufPool) -> Bytes {
    match (((*p).bufs).pop().ok_or(NotFound {})) {
        Ok(b) => {
            let mut c: usize = (b).capacity();
            (*p).total_cap = if ((*p).total_cap >= c) {
                ((*p).total_cap - c)
            } else {
                0usize
            };
            b
        }
        Err(_) => Vec::<u8>::new(),
    }
}

// apps/bgrep/file/pread_par.blood:26
pub fn PreadBufPool_give(mut p: &mut PreadBufPool, mut b: Bytes) -> () {
    let mut c: usize = (b).capacity();
    if (((c == 0usize) || (c > PREAD_MAX_RECYCLE_CAP))
        || (c > (PREAD_MAX_POOL_BYTES - (*p).total_cap)))
    {
        return ();
    };
    (b).clear();
    (*p).total_cap += c;
    ((*p).bufs).push(b);
}

// apps/bgrep/file/pread_par.blood:33
#[inline]
pub fn keep_recycled_buf(mut b: Bytes) -> Bytes {
    if ((b).capacity() > PREAD_MAX_RECYCLE_CAP) {
        Vec::<u8>::new()
    } else {
        b
    }
}

// apps/bgrep/file/pread_par.blood:38
#[inline]
pub fn split_out_buf(mut out: Bytes) -> (Bytes, Bytes) {
    if ((out).len() == 0usize) {
        (Vec::<u8>::new(), keep_recycled_buf(out))
    } else {
        (out, Vec::<u8>::new())
    }
}

// apps/bgrep/file/pread_par.blood:42
#[derive(Clone, Debug, PartialEq)]
pub struct WaveBufPools {
    pub ins: PreadBufPool,
    pub outs: PreadBufPool,
}

// apps/bgrep/file/pread_par.blood:45
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct SliceRange {
    pub start: usize,
    pub end: usize,
}

// apps/bgrep/file/pread_par.blood:48
pub fn split_line_slices(mut window: &[u8], mut workers: usize) -> Vec<SliceRange> {
    if (window.len() == 0) {
        return vec![];
    };
    let mut w: usize = if (workers <= 1) {
        1
    } else if (workers > PAR_MAX_WORKERS) {
        PAR_MAX_WORKERS
    } else {
        workers
    };
    if (w == 1) {
        return vec![SliceRange {
            start: 0,
            end: window.len(),
        }];
    };
    let mut out: Vec<SliceRange> = Vec::<SliceRange>::with_capacity(w);
    let mut cur: usize = 0;
    for k in 1..w {
        if (cur >= window.len()) {
            break;
        };
        let mut target: usize = ((window.len() * k) / w);
        let mut seek_from: usize = if (target > cur) { target } else { cur };
        let mut nl: usize = std_bytes_find_byte(&(window), seek_from, window.len(), NL);
        let mut end: usize = if (nl < window.len()) {
            (nl + 1)
        } else {
            window.len()
        };
        if (end > cur) {
            (out).push(SliceRange {
                start: cur,
                end: end,
            });
            cur = end;
        };
    }
    if (cur < window.len()) {
        (out).push(SliceRange {
            start: cur,
            end: window.len(),
        });
    };
    out.clone()
}

// apps/bgrep/file/pread_par.blood:67
pub fn engine_wants_par(mut opts: &Options, mut e: &Engine) -> bool {
    if (*opts).multiline {
        return false;
    };
    if ((*opts).invert || (*opts).json) {
        return true;
    };
    match *e {
        Engine::Literal {
            needle: ref needle,
            fold: fold,
            fold_needle: ref fold_needle,
            ..
        } => {
            ((fold && !(std_bytes_is_ascii(&((needle).as_slice()))))
                && match fold_needle.clone() {
                    Some(fn_) => !(fn_.has_anchor),
                    None => true,
                })
        }
        Engine::Literals {
            plan: ref plan,
            has_empty: has_empty,
            ..
        } => {
            ((has_empty || (plan.fold && !(all_needles_ascii(&(plan.needles)))))
                || ((((!(plan.each) && (matches!(plan.small_pair, None)))
                    && (matches!(plan.teddy, None)))
                    && (matches!(plan.set_range, None)))
                    && (matches!(plan.pair_set, None))))
        }
        Engine::Regex {
            matcher: ref matcher,
            ascii_matcher: ref ascii_matcher,
            hints: ref hints,
            ..
        } => {
            if ((hints).len() != 1) {
                return true;
            };
            let mut hlen: usize = ((hints)[0]).len();
            !((rx_Matcher_has_flat_dfa(&(matcher)) && (hlen >= 3))
                || ((!((*opts).only_matching) && (matches!(ascii_matcher, None))) && (hlen >= 4)))
        }
        Engine::Pcre { .. } => true,
    }
}

// apps/bgrep/file/pread_par.blood:92
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct SliceScanCfg {
    pub need_lines: bool,
    pub keep_scan: bool,
    pub spans: bool,
    pub limit_one: bool,
}

// apps/bgrep/file/pread_par.blood:94
#[derive(Clone, Debug, PartialEq)]
pub struct SliceOut {
    pub errno_code: i32,
    pub matched_lines: usize,
    pub matches: usize,
    pub nl_count: usize,
    pub first_full_end: usize,
    pub nul_at: usize,
    pub scan: Scan,
}

// apps/bgrep/file/pread_par.blood:104
pub fn scan_one_slice(
    mut data: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut cfg: SliceScanCfg,
) -> SliceOut {
    if !((*opts).text) {
        let mut nul: usize = find_nul_range(data, 0, data.len());
        if (nul < data.len()) {
            return SliceOut {
                matched_lines: 0,
                matches: 0,
                nl_count: 0,
                first_full_end: 0,
                nul_at: nul,
                scan: Scan {
                    lines: vec![],
                    binary: true,
                },
                errno_code: 0,
            };
        };
    };
    let mut limit: Option<usize> = if cfg.limit_one { Some(1) } else { None };
    if !(cfg.keep_scan) && !(cfg.spans) && !(cfg.need_lines) && !(cfg.limit_one) {
        return match (|| -> Result<_, Errno> {
            Ok({
                SliceOut {
                    matched_lines: (count_block(data, &(*opts), &(*engine), limit))?,
                    matches: 0,
                    nl_count: 0,
                    first_full_end: 0,
                    nul_at: 0,
                    scan: Scan {
                        lines: vec![],
                        binary: false,
                    },
                    errno_code: 0,
                }
            })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => SliceOut {
                errno_code: code,
                matched_lines: 0,
                matches: 0,
                nl_count: 0,
                first_full_end: 0,
                nul_at: 0,
                scan: Scan {
                    lines: vec![],
                    binary: false,
                },
            },
        };
    };
    let mut found_res: Result<Scan, i32> = match (|| -> Result<_, Errno> {
        Ok({ Ok((scan_block(data, &(*opts), &(*engine), limit, cfg.spans))?) })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => Err(code),
    };
    let mut found: Scan = match found_res.clone() {
        Ok(f) => f.clone(),
        Err(code) => {
            return SliceOut {
                errno_code: code,
                matched_lines: 0,
                matches: 0,
                nl_count: 0,
                first_full_end: 0,
                nul_at: 0,
                scan: Scan {
                    lines: vec![],
                    binary: false,
                },
            };
        }
    };
    let mut ml: usize = (found.lines).len();
    let mut mc: usize = if cfg.spans {
        submatch_total_for(&(found), suppress_zero_span_floor(&(*opts)))
    } else {
        0
    };
    let mut ffe: usize = if (ml > 0) {
        ((found.lines)[0]).full_end
    } else {
        0
    };
    let mut nlc: usize = if cfg.need_lines {
        count_byte_avx2(data, NL)
    } else {
        0
    };
    let mut kept: Scan = if cfg.keep_scan {
        found.clone()
    } else {
        Scan {
            lines: vec![],
            binary: false,
        }
    };
    SliceOut {
        matched_lines: ml,
        matches: mc,
        nl_count: nlc,
        first_full_end: ffe,
        nul_at: 0,
        scan: kept.clone(),
        errno_code: 0,
    }
}

// apps/bgrep/file/pread_par.blood:132
pub fn ensure_file_header(
    mut st: &mut StreamState,
    mut sink: &mut Bytes,
    mut path: &[u8],
    mut opts: &Options,
    mut color: bool,
    mut gap: HeadingGap,
) -> bool {
    if (*st).started {
        return false;
    };
    if (*opts).json {
        let mut jb: usize = (*sink).len();
        let mut jpath_1: Bytes = json_path(path, &(*opts));
        json_begin(&mut (*sink), &((jpath_1).as_slice()));
        (*st).bytes_printed += ((*sink).len() - jb);
        (*st).started = true;
        false
    } else if use_heading(&(*opts)) {
        let mut jb: usize = if (*opts).stats { (*sink).len() } else { 0 };
        let mut shown: Bytes = shown_path_bytes(path, (*opts).path_separator);
        push_heading(
            &mut (*sink),
            &((shown).as_slice()),
            fmt_for(&(*opts), color),
            (*opts).with_filename,
            gap,
        );
        if (*opts).stats {
            (*st).bytes_printed +=
                stats_visible_len(&(&((*sink).as_slice())[jb..(*sink).len()]), color);
        };
        (*st).started = true;
        true
    } else {
        false
    }
}

// apps/bgrep/file/pread_par.blood:153
pub fn emit_buf_to_sink(
    mut sink: &mut Bytes,
    mut data: &[u8],
    mut sink_mode: SinkMode,
) -> Result<(), Errno> {
    Ok({
        if (data.len() == 0) {
            return Ok(());
        };
        if let SinkMode::Flush = (sink_mode) {
            (write_bytes(&mut (*sink), data))?;
        } else {
            (*sink).extend_from_slice(data);
        };
    })
}

// apps/bgrep/file/pread_par.blood:159
pub fn stream_window_par(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut workers: usize,
    mut st: &mut StreamState,
    mut sink: &mut Bytes,
    mut gap: HeadingGap,
    mut color: bool,
    mut shape: Shape,
    mut window: &[u8],
) -> Result<Vec<Bytes>, Errno> {
    Ok({
        let mut ranges: Vec<SliceRange> = split_line_slices(window, workers);
        if ((ranges).len() == 0) {
            return Ok(vec![]);
        };
        let mut limit_one: bool = ((!((*opts).stats) && !((*opts).json))
            && (((*opts).quiet || (matches!((*opts).mode, Mode::List)))
                || (matches!((*opts).mode, Mode::FilesWithoutMatch))));
        let mut render_lines: bool = (!(matches!(shape, Shape::Quiet))
            && ((matches!((*opts).mode, Mode::Lines)) || (*opts).json));
        let mut spans: bool = needs_spans(&(*opts), color);
        let mut need_lines: bool = (render_lines && ((*opts).line_number || (*opts).json));
        let mut cfg: SliceScanCfg = SliceScanCfg {
            need_lines: need_lines,
            keep_scan: render_lines,
            spans: spans,
            limit_one: limit_one,
        };
        let mut r_view: &[SliceRange] = (ranges).as_slice();
        let mut outs: Vec<SliceOut> = std_tasks_run_workers((ranges).len(), |idx| {
            let mut r: SliceRange = (r_view)[idx];
            scan_one_slice(&(&(window)[r.start..r.end]), &(*opts), &(*e), cfg)
        });
        for k in 0..(outs).len() {
            if (((outs)[k]).errno_code != 0) {
                return Err(Errno {
                    code: ((outs)[k]).errno_code,
                });
            };
        }
        let mut bin_k: usize = (outs).len();
        for k in 0..(outs).len() {
            if (((outs)[k]).scan).binary {
                bin_k = k;
                break;
            };
        }
        if (bin_k < (outs).len()) {
            (*st).binary_offset =
                Some((((*st).base + ((ranges)[bin_k]).start) + ((outs)[bin_k]).nul_at));
            (*st).done = true;
            let mut pre_hits: usize = 0;
            for k in 0..bin_k {
                pre_hits += ((outs)[k]).matched_lines;
            }
            if (((*st).matched_lines + pre_hits) > 0) {
                if render_lines && (pre_hits > 0) {
                    let _ =
                        ensure_file_header(&mut (*st), &mut (*sink), path, &(*opts), color, gap);
                };
                let mut cur_line: usize = (*st).line_no;
                for k in 0..bin_k {
                    if render_lines && (((outs)[k]).matched_lines > 0) {
                        let mut r: SliceRange = (ranges)[k];
                        let mut jb: usize = if ((*opts).json || (*opts).stats) {
                            (*sink).len()
                        } else {
                            0
                        };
                        render_scan_block(
                            &mut (*sink),
                            path,
                            &(&(window)[r.start..r.end]),
                            &(((outs)[k]).scan),
                            cur_line,
                            ((*st).base + r.start),
                            &(*opts),
                            &(*e),
                            color,
                        );
                        if ((*opts).json || (*opts).stats) {
                            (*st).bytes_printed += stats_visible_len(
                                &(&((*sink).as_slice())[jb..(*sink).len()]),
                                (color && !((*opts).json)),
                            );
                        };
                    };
                    (*st).matched_lines += ((outs)[k]).matched_lines;
                    (*st).matches += ((outs)[k]).matches;
                    cur_line += ((outs)[k]).nl_count;
                }
                (*st).base += ((ranges)[bin_k]).start;
                (*st).line_no = cur_line;
            };
            return Ok(vec![]);
        };
        if limit_one {
            for k in 0..(outs).len() {
                if (((outs)[k]).matched_lines > 0) {
                    (*st).matched_lines += 1;
                    (*st).matches += ((outs)[k]).matches;
                    (*st).remaining = Some(0);
                    if !(is_count_only(&(*opts))) {
                        (*st).stopped =
                            Some((((*st).base + ((ranges)[k]).start) + ((outs)[k]).first_full_end));
                    };
                    (*st).base += window.len();
                    (*st).done = true;
                    return Ok(vec![]);
                };
            }
            (*st).base += window.len();
            return Ok(vec![]);
        };
        let mut total_hits: usize = 0;
        let mut total_matches: usize = 0;
        let mut first_lines: Vec<usize> = Vec::<usize>::with_capacity((outs).len());
        let mut bases: Vec<usize> = Vec::<usize>::with_capacity((outs).len());
        let mut cur_line: usize = (*st).line_no;
        for k in 0..(outs).len() {
            (first_lines).push(cur_line);
            (bases).push(((*st).base + ((ranges)[k]).start));
            total_hits += ((outs)[k]).matched_lines;
            total_matches += ((outs)[k]).matches;
            cur_line += ((outs)[k]).nl_count;
        }
        let mut parts: Vec<Bytes> = vec![];
        if render_lines && (total_hits > 0) {
            let _ = ensure_file_header(&mut (*st), &mut (*sink), path, &(*opts), color, gap);
            if (total_hits >= PAR_RENDER_MIN_LINES) && ((ranges).len() > 1) {
                let mut o_view: &[SliceOut] = (outs).as_slice();
                let mut fl_view: &[usize] = (first_lines).as_slice();
                let mut b_view: &[usize] = (bases).as_slice();
                parts = std_tasks_run_workers((ranges).len(), |idx| {
                    let mut part: Bytes = Vec::<u8>::new();
                    if (((o_view)[idx]).matched_lines > 0) {
                        let mut r: SliceRange = (r_view)[idx];
                        render_scan_block(
                            &mut (part),
                            path,
                            &(&(window)[r.start..r.end]),
                            &(((o_view)[idx]).scan),
                            (fl_view)[idx],
                            (b_view)[idx],
                            &(*opts),
                            &(*e),
                            color,
                        );
                    };
                    part.clone()
                });
            } else {
                for k in 0..(outs).len() {
                    if (((outs)[k]).matched_lines == 0) {
                        continue;
                    };
                    let mut r: SliceRange = (ranges)[k];
                    let mut jb: usize = if ((*opts).json || (*opts).stats) {
                        (*sink).len()
                    } else {
                        0
                    };
                    render_scan_block(
                        &mut (*sink),
                        path,
                        &(&(window)[r.start..r.end]),
                        &(((outs)[k]).scan),
                        (first_lines)[k],
                        (bases)[k],
                        &(*opts),
                        &(*e),
                        color,
                    );
                    if ((*opts).json || (*opts).stats) {
                        (*st).bytes_printed += stats_visible_len(
                            &(&((*sink).as_slice())[jb..(*sink).len()]),
                            (color && !((*opts).json)),
                        );
                    };
                }
            };
        };
        (*st).matched_lines += total_hits;
        (*st).matches += total_matches;
        (*st).base += window.len();
        (*st).line_no = cur_line;
        parts.clone()
    })
}

// apps/bgrep/file/pread_par.blood:266
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PreadJob {
    pub raw_fd: i32,
    pub file_size: usize,
    pub nom_start: usize,
    pub nom_end: usize,
    pub is_first_in_wave: bool,
    pub skip_nul: bool,
    pub direct_human_no_ln: bool,
    pub render_in_worker: bool,
    pub is_context: bool,
    pub count_only: bool,
    pub need_lines: bool,
    pub keep_scan: bool,
    pub spans: bool,
    pub limit_one: bool,
    pub color: bool,
}

// apps/bgrep/file/pread_par.blood:284
#[derive(Clone, Debug, PartialEq)]
pub struct PreadRes {
    pub errno_code: i32,
    pub saw_nul: bool,
    pub real_start: usize,
    pub real_end: usize,
    pub nl_count: usize,
    pub matched_lines: usize,
    pub matches: usize,
    pub first_full_end: usize,
    pub direct_out: Bytes,
    pub buf: Bytes,
    pub local_start: usize,
    pub local_end: usize,
    pub scan: Scan,
}

// apps/bgrep/file/pread_par.blood:300
pub fn pread_empty(
    mut real_start: usize,
    mut real_end: usize,
    mut errno_code: i32,
    mut saw_nul: bool,
) -> PreadRes {
    PreadRes {
        errno_code: errno_code,
        saw_nul: saw_nul,
        real_start: real_start,
        real_end: real_end,
        direct_out: Vec::<u8>::new(),
        buf: Vec::<u8>::new(),
        scan: Scan {
            lines: vec![],
            binary: saw_nul,
        },
        nl_count: 0,
        matched_lines: 0,
        matches: 0,
        first_full_end: 0,
        local_start: 0,
        local_end: 0,
    }
}

// apps/bgrep/file/pread_par.blood:308
#[derive(Clone, Debug, PartialEq)]
pub struct RenderedPart {
    pub errno_code: i32,
    pub out: Bytes,
    pub matched_lines: usize,
    pub matches: usize,
    pub first_full_end: usize,
}

// apps/bgrep/file/pread_par.blood:311
pub fn render_subchunks(
    mut sl: &[u8],
    mut first_line: usize,
    mut track_lines: bool,
    mut real_start: usize,
    mut path: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut color: bool,
    mut limit: Option<usize>,
    mut spans: bool,
    mut out_in: Bytes,
) -> RenderedPart {
    let mut out: Bytes = out_in;
    (out).clear();
    let mut ml_sum: usize = 0;
    let mut mc_sum: usize = 0;
    let mut ffe: usize = 0;
    let mut cur_ln: usize = first_line;
    let mut pos: usize = 0;
    while (pos < sl.len()) {
        let mut sub_end: usize = if ((sl.len() - pos) <= RENDER_SUB_CHUNK) {
            sl.len()
        } else {
            let mut nl: usize = std_bytes_find_byte(&(sl), (pos + RENDER_SUB_CHUNK), sl.len(), NL);
            if (nl < sl.len()) { (nl + 1) } else { sl.len() }
        };
        let mut sub: &[u8] = (&(sl)[pos..sub_end]);
        let mut found_res: Result<Scan, i32> = match (|| -> Result<_, Errno> {
            Ok({ Ok((scan_block(sub, &(*opts), &(*engine), limit, spans))?) })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => Err(code),
        };
        let mut found: Scan = match found_res.clone() {
            Ok(f) => f.clone(),
            Err(code) => {
                return RenderedPart {
                    errno_code: code,
                    out: Vec::<u8>::new(),
                    matched_lines: 0,
                    matches: 0,
                    first_full_end: 0,
                };
            }
        };
        let mut fl: usize = (found.lines).len();
        if (fl > 0) {
            if (ml_sum == 0) {
                ffe = (pos + ((found.lines)[0]).full_end);
                if (*opts).json && (fl >= 16) {
                    let mut mult: usize = if (sub.len() > 0) {
                        (((sl.len() + sub.len()) - 1) / sub.len())
                    } else {
                        1
                    };
                    let mut est: usize = ((mult * fl) * (path.len() + 200));
                    let mut cap: usize = if (est > 262_144) { 262_144 } else { est };
                    (out).reserve(cap);
                };
            };
            ml_sum += fl;
            if spans {
                mc_sum += submatch_total_for(&(found), suppress_zero_span_floor(&(*opts)));
            };
            render_scan_block(
                &mut (out),
                path,
                sub,
                &(found),
                cur_ln,
                (real_start + pos),
                &(*opts),
                &(*engine),
                color,
            );
        };
        if track_lines && (sub_end < sl.len()) {
            cur_ln += count_byte_avx2(sub, NL);
        };
        pos = sub_end;
    }
    RenderedPart {
        out: out.clone(),
        matched_lines: ml_sum,
        matches: mc_sum,
        first_full_end: ffe,
        errno_code: 0,
    }
}

// apps/bgrep/file/pread_par.blood:357
pub fn run_one_pread_job(
    mut job: PreadJob,
    mut path: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut reuse_buf: Bytes,
    mut reuse_out: Bytes,
) -> (PreadRes, Bytes, Bytes) {
    let mut nom_len: usize = (job.nom_end - job.nom_start);
    let mut rem_total: usize = (job.file_size - job.nom_start);
    let mut ask_first: usize = if (job.nom_end >= job.file_size) {
        nom_len
    } else if (rem_total < (nom_len + PREAD_PEEK)) {
        rem_total
    } else {
        (nom_len + PREAD_PEEK)
    };
    let mut buf: Bytes = reuse_buf;
    let mut rout: Bytes = reuse_out;
    (buf).clear();
    if ((buf).capacity() < ask_first) {
        (buf).reserve(ask_first);
    };
    let mut rerr: i32 = match (|| -> Result<_, Errno> {
        Ok({
            let _ = ((buf).read_at(job.raw_fd, job.nom_start, ask_first))?;
            0
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => code,
    };
    if (rerr != 0) {
        return (
            pread_empty(job.nom_start, job.nom_start, rerr, false),
            keep_recycled_buf(buf),
            rout.clone(),
        );
    };
    let mut local_start: usize = if job.is_first_in_wave {
        0
    } else {
        let mut v0: &[u8] = (buf).as_slice();
        let mut nl0: usize = std_bytes_find_byte(&(v0), 0, v0.len(), NL);
        if (nl0 >= v0.len()) {
            let mut has_nul: bool =
                (!(job.skip_nul) && (find_nul_range(v0, 0, v0.len()) < v0.len()));
            return (
                pread_empty(job.nom_end, job.nom_end, 0, has_nul),
                keep_recycled_buf(buf),
                rout.clone(),
            );
        };
        (nl0 + 1)
    };
    let mut local_end: usize = (buf).len();
    if (job.nom_end < job.file_size) && (nom_len < (buf).len()) {
        let mut nl1: usize = std_bytes_find_byte(&((buf).as_slice()), nom_len, (buf).len(), NL);
        if (nl1 < (buf).len()) {
            local_end = (nl1 + 1);
        } else {
            {
                loop {
                    let mut cur_abs: usize = (job.nom_start + (buf).len());
                    if (cur_abs >= job.file_size) {
                        local_end = (buf).len();
                        break;
                    };
                    let mut step: usize = if ((job.file_size - cur_abs) < READ_BLOCK) {
                        (job.file_size - cur_abs)
                    } else {
                        READ_BLOCK
                    };
                    let mut prev_len: usize = (buf).len();
                    let mut ext: i32 = match (|| -> Result<_, Errno> {
                        Ok({
                            if (((buf).read_at(job.raw_fd, cur_abs, step))? == 0) {
                                -(1)
                            } else {
                                0
                            }
                        })
                    })() {
                        Ok(value) => value,
                        Err(Errno { code: code }) => code,
                    };
                    if (ext > 0) {
                        return (
                            pread_empty(job.nom_start, job.nom_start, ext, false),
                            keep_recycled_buf(buf),
                            rout.clone(),
                        );
                    };
                    if (ext < 0) {
                        local_end = (buf).len();
                        break;
                    };
                    let mut nlx: usize =
                        std_bytes_find_byte(&((buf).as_slice()), prev_len, (buf).len(), NL);
                    if (nlx < (buf).len()) {
                        local_end = (nlx + 1);
                        break;
                    };
                }
            };
        };
    };
    let mut real_start: usize = (job.nom_start + local_start);
    let mut real_end: usize = (job.nom_start + local_end);
    if (local_start >= local_end) {
        return (
            pread_empty(real_start, real_start, 0, false),
            keep_recycled_buf(buf),
            rout.clone(),
        );
    };
    let mut full_view: &[u8] = (buf).as_slice();
    if !(job.skip_nul)
        && (find_nul_range(
            full_view,
            if job.is_first_in_wave { 0 } else { local_start },
            local_end,
        ) < local_end)
    {
        return (
            pread_empty(real_start, real_end, 0, true),
            keep_recycled_buf(buf),
            rout.clone(),
        );
    };
    let mut slice: &[u8] = (&(full_view)[local_start..local_end]);
    let mut limit: Option<usize> = if job.limit_one { Some(1) } else { None };
    if job.count_only && !(job.need_lines) {
        return match (count_block(slice, &(*opts), &(*engine), limit)) {
            Ok(ml) => {
                let mut r: PreadRes = pread_empty(real_start, real_end, 0, false);
                r.matched_lines = ml;
                (r.clone(), keep_recycled_buf(buf), rout.clone())
            }
            Err(Errno { code: code }) => (
                pread_empty(real_start, real_end, code, false),
                keep_recycled_buf(buf),
                rout.clone(),
            ),
        };
    };
    if job.direct_human_no_ln {
        (rout).clear();
        return match (scan_human_block(slice, path, 1, &(*opts), &(*engine), None, rout.clone())) {
            Ok((hh, rendered)) => {
                let (dout, kout) = split_out_buf(rendered.clone());
                (
                    PreadRes {
                        real_start: real_start,
                        real_end: real_end,
                        matched_lines: hh.matched_lines,
                        first_full_end: hh.last_full_end,
                        direct_out: dout.clone(),
                        buf: Vec::<u8>::new(),
                        scan: Scan {
                            lines: vec![],
                            binary: false,
                        },
                        errno_code: 0,
                        saw_nul: false,
                        nl_count: 0,
                        matches: 0,
                        local_start: 0,
                        local_end: 0,
                    },
                    keep_recycled_buf(buf),
                    kout.clone(),
                )
            }
            Err(Errno { code: code }) => (
                pread_empty(real_start, real_end, code, false),
                keep_recycled_buf(buf),
                Vec::<u8>::new(),
            ),
        };
    };
    if job.render_in_worker {
        let mut rp: RenderedPart = render_subchunks(
            slice,
            1,
            false,
            real_start,
            path,
            &(*opts),
            &(*engine),
            job.color,
            limit,
            job.spans,
            rout.clone(),
        );
        if (rp.errno_code != 0) {
            return (
                pread_empty(real_start, real_end, rp.errno_code, false),
                keep_recycled_buf(buf),
                keep_recycled_buf(rp.out.clone()),
            );
        };
        let (dout, kout) = split_out_buf(rp.out.clone());
        return (
            PreadRes {
                real_start: real_start,
                real_end: real_end,
                matched_lines: rp.matched_lines,
                matches: rp.matches,
                first_full_end: rp.first_full_end,
                direct_out: dout.clone(),
                buf: Vec::<u8>::new(),
                scan: Scan {
                    lines: vec![],
                    binary: false,
                },
                errno_code: 0,
                saw_nul: false,
                nl_count: 0,
                local_start: 0,
                local_end: 0,
            },
            keep_recycled_buf(buf),
            kout.clone(),
        );
    };
    if job.keep_scan && !(job.is_context) && !(job.limit_one) {
        let mut nl_count: usize = if job.need_lines {
            count_byte_avx2(slice, NL)
        } else {
            0
        };
        let mut has_one: bool = match (count_block(slice, &(*opts), &(*engine), Some(1))) {
            Ok(c) => (c > 0),
            Err(Errno { code: code }) => {
                return (
                    pread_empty(real_start, real_end, code, false),
                    keep_recycled_buf(buf),
                    rout.clone(),
                );
            }
        };
        if has_one {
            return (
                PreadRes {
                    real_start: real_start,
                    real_end: real_end,
                    nl_count: nl_count,
                    matched_lines: 1,
                    direct_out: Vec::<u8>::new(),
                    buf: buf.clone(),
                    local_start: local_start,
                    local_end: local_end,
                    scan: Scan {
                        lines: vec![],
                        binary: false,
                    },
                    errno_code: 0,
                    saw_nul: false,
                    matches: 0,
                    first_full_end: 0,
                },
                Vec::<u8>::new(),
                rout.clone(),
            );
        };
        let mut r: PreadRes = pread_empty(real_start, real_end, 0, false);
        r.nl_count = nl_count;
        return (r.clone(), keep_recycled_buf(buf), rout.clone());
    };
    let mut found_res: Result<Scan, i32> = match (|| -> Result<_, Errno> {
        Ok({ Ok((scan_block(slice, &(*opts), &(*engine), limit, job.spans))?) })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => Err(code),
    };
    let mut found: Scan = match found_res.clone() {
        Ok(f) => f.clone(),
        Err(code) => {
            return (
                pread_empty(real_start, real_end, code, false),
                keep_recycled_buf(buf),
                rout.clone(),
            );
        }
    };
    let mut matched_lines: usize = (found.lines).len();
    let mut matches: usize = if job.spans {
        submatch_total_for(&(found), suppress_zero_span_floor(&(*opts)))
    } else {
        0
    };
    let mut first_full_end: usize = if (matched_lines > 0) {
        ((found.lines)[0]).full_end
    } else {
        0
    };
    let mut nl_count: usize = if job.need_lines {
        count_byte_avx2(slice, NL)
    } else {
        0
    };
    if job.is_context && (matched_lines == 0) {
        if ((*opts).before == 0) {
            let mut r: PreadRes = pread_empty(real_start, real_end, 0, false);
            r.nl_count = nl_count;
            return (r.clone(), keep_recycled_buf(buf), rout.clone());
        };
        let (fl, tpos) = tail_lines_start(slice, (*opts).before);
        if (fl == (*opts).before)
            && (job.need_lines || (tpos > 0))
            && ((slice.len() - tpos) <= RENDER_SUB_CHUNK)
        {
            let mut tbuf: Bytes = Vec::<u8>::with_capacity((slice.len() - tpos));
            (tbuf).extend_from_slice(&(&(slice)[tpos..slice.len()]));
            return (
                PreadRes {
                    real_start: real_start,
                    real_end: real_end,
                    nl_count: nl_count,
                    first_full_end: tpos,
                    direct_out: tbuf.clone(),
                    buf: Vec::<u8>::new(),
                    scan: Scan {
                        lines: vec![],
                        binary: false,
                    },
                    errno_code: 0,
                    saw_nul: false,
                    matched_lines: 0,
                    matches: 0,
                    local_start: 0,
                    local_end: 0,
                },
                keep_recycled_buf(buf),
                rout.clone(),
            );
        };
        return (
            PreadRes {
                real_start: real_start,
                real_end: real_end,
                nl_count: nl_count,
                direct_out: Vec::<u8>::new(),
                buf: buf.clone(),
                local_start: local_start,
                local_end: local_end,
                scan: Scan {
                    lines: vec![],
                    binary: false,
                },
                errno_code: 0,
                saw_nul: false,
                matched_lines: 0,
                matches: 0,
                first_full_end: 0,
            },
            Vec::<u8>::new(),
            rout.clone(),
        );
    };
    if job.keep_scan && (matched_lines > 0) {
        (
            PreadRes {
                real_start: real_start,
                real_end: real_end,
                nl_count: nl_count,
                matched_lines: matched_lines,
                matches: matches,
                first_full_end: first_full_end,
                direct_out: Vec::<u8>::new(),
                buf: buf.clone(),
                local_start: local_start,
                local_end: local_end,
                scan: found.clone(),
                errno_code: 0,
                saw_nul: false,
            },
            Vec::<u8>::new(),
            rout.clone(),
        )
    } else {
        let mut r: PreadRes = pread_empty(real_start, real_end, 0, false);
        r.nl_count = nl_count;
        r.matched_lines = matched_lines;
        r.matches = matches;
        r.first_full_end = first_full_end;
        (r.clone(), keep_recycled_buf(buf), rout.clone())
    }
}

// apps/bgrep/file/pread_par.blood:480
pub fn take_wave_pair(
    mut pool_m: &std_sync_Mutex<WaveBufPools>,
    mut want_in: bool,
    mut want_out: bool,
) -> (Bytes, Bytes) {
    if !(want_in) && !(want_out) {
        return (Vec::<u8>::new(), Vec::<u8>::new());
    };
    (*pool_m).with(|p| {
        (
            if want_in {
                PreadBufPool_take(&mut p.ins)
            } else {
                Vec::<u8>::new()
            },
            if want_out {
                PreadBufPool_take(&mut p.outs)
            } else {
                Vec::<u8>::new()
            },
        )
    })
}

// apps/bgrep/file/pread_par.blood:487
pub fn run_pread_worker(
    mut jobs: &[PreadJob],
    mut path: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut next_idx: &std_sync_Atomic<usize>,
    mut slots: &std_sync_Mutex<Vec<Option<PreadRes>>>,
    mut pool_m: &std_sync_Mutex<WaveBufPools>,
    mut has_in: bool,
    mut need_out: bool,
    mut need_in_refill: bool,
) -> (Bytes, Bytes) {
    let (mut reuse_in, mut reuse_out) = take_wave_pair(&(*pool_m), has_in, need_out);
    let mut ins_avail: bool = need_in_refill;
    let mut outs_avail: bool = need_out;
    {
        loop {
            let mut idx: usize = (*next_idx).fetch_add(1, std_sync_Ordering::AcqRel);
            if (idx >= jobs.len()) {
                break;
            };
            let mut wi: bool = (ins_avail && ((reuse_in).capacity() == 0usize));
            let mut wo: bool = (outs_avail && ((reuse_out).capacity() == 0usize));
            if (wi || wo) {
                let (ni, no) = take_wave_pair(&(*pool_m), wi, wo);
                if wi {
                    if ((ni).capacity() == 0usize) {
                        ins_avail = false;
                    } else {
                        reuse_in = ni.clone();
                    };
                };
                if wo {
                    if ((no).capacity() == 0usize) {
                        outs_avail = false;
                    } else {
                        reuse_out = no.clone();
                    };
                };
            };
            let (res, rb_in, rb_out) = run_one_pread_job(
                (jobs)[idx],
                path,
                &(*opts),
                &(*engine),
                reuse_in.clone(),
                reuse_out.clone(),
            );
            reuse_in = rb_in.clone();
            reuse_out = rb_out.clone();
            let mut held: Option<PreadRes> = Some(res.clone());
            (*slots).with(|s| (*s)[idx] = std::mem::replace(&mut (held), None));
        }
    };
    (reuse_in.clone(), reuse_out.clone())
}

// apps/bgrep/file/pread_par.blood:512
pub fn run_render_worker(
    mut results: &[PreadRes],
    mut count: usize,
    mut fl_v: &[usize],
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut next_idx: &std_sync_Atomic<usize>,
    mut slots: &std_sync_Mutex<Vec<Option<RenderedPart>>>,
    mut out_m: &std_sync_Mutex<PreadBufPool>,
    mut has_out: bool,
) -> () {
    let mut outs_avail: bool = has_out;
    {
        loop {
            let mut idx: usize = (*next_idx).fetch_add(1, std_sync_Ordering::AcqRel);
            if (idx >= count) {
                break;
            };
            if (((results)[idx]).matched_lines == 0) {
                continue;
            };
            let mut reuse_out: Bytes = if outs_avail {
                let mut b: Bytes = (*out_m).with(|p| PreadBufPool_take(p));
                if ((b).capacity() == 0usize) {
                    outs_avail = false;
                };
                b.clone()
            } else {
                Vec::<u8>::new()
            };
            let mut sl: &[u8] = (&((((results)[idx]).buf).as_slice())
                [((results)[idx]).local_start..((results)[idx]).local_end]);
            let mut held: Option<RenderedPart> = Some(render_one_pread_buf(
                sl,
                (fl_v)[idx],
                ((results)[idx]).real_start,
                path,
                &(*opts),
                &(*e),
                color,
                shape,
                reuse_out.clone(),
            ));
            (*slots).with(|s| (*s)[idx] = std::mem::replace(&mut (held), None));
        }
    };
}

// apps/bgrep/file/pread_par.blood:534
pub fn run_pread_wave(
    mut jobs: &[PreadJob],
    mut workers: usize,
    mut path: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut in_pool: &mut PreadBufPool,
    mut out_pool: &mut PreadBufPool,
) -> Vec<PreadRes> {
    let mut n: usize = jobs.len();
    if (n == 0) {
        return vec![];
    };
    let mut need_out: bool = (((jobs)[0]).direct_human_no_ln || ((jobs)[0]).render_in_worker);
    let mut need_in_refill: bool = ((jobs)[0]).keep_scan;
    let mut w: usize = if ((workers <= 1) || (n == 1)) {
        1
    } else if (workers < n) {
        workers
    } else {
        n
    };
    if (w == 1) {
        let mut out: Vec<PreadRes> = Vec::<PreadRes>::with_capacity(n);
        let mut reuse_in: Bytes = PreadBufPool_take(&mut (*in_pool));
        let mut reuse_out: Bytes = if need_out {
            PreadBufPool_take(&mut (*out_pool))
        } else {
            Vec::<u8>::new()
        };
        for k in 0..n {
            if need_in_refill && ((reuse_in).capacity() == 0usize) {
                reuse_in = PreadBufPool_take(&mut (*in_pool));
            };
            if need_out && ((reuse_out).capacity() == 0usize) {
                reuse_out = PreadBufPool_take(&mut (*out_pool));
            };
            let (r, rb_in, rb_out) = run_one_pread_job(
                (jobs)[k],
                path,
                &(*opts),
                &(*engine),
                reuse_in.clone(),
                reuse_out.clone(),
            );
            (out).push(r.clone());
            reuse_in = rb_in.clone();
            reuse_out = rb_out.clone();
        }
        PreadBufPool_give(&mut (*in_pool), reuse_in.clone());
        PreadBufPool_give(&mut (*out_pool), reuse_out.clone());
        return out.clone();
    };
    let mut has_in: bool = (PreadBufPool_len(&(*in_pool)) > 0usize);
    let mut has_out: bool = (need_out && (PreadBufPool_len(&(*out_pool)) > 0usize));
    let mut pool_m: std_sync_Mutex<WaveBufPools> = std_sync_Mutex_new(WaveBufPools {
        ins: std::mem::replace(&mut (*in_pool), PreadBufPool_new()),
        outs: std::mem::replace(&mut (*out_pool), PreadBufPool_new()),
    });
    if (n <= w) {
        let mut pairs: Vec<(PreadRes, Bytes, Bytes)> = std_tasks_run_workers(n, |idx| {
            let (ri, ro) = take_wave_pair(&(pool_m), has_in, has_out);
            run_one_pread_job(
                (jobs)[idx],
                path,
                &(*opts),
                &(*engine),
                ri.clone(),
                ro.clone(),
            )
        });
        let mut back: WaveBufPools = std_sync_Mutex_into_inner(pool_m.clone());
        (*in_pool) = back.ins.clone();
        (*out_pool) = back.outs.clone();
        let mut out: Vec<PreadRes> = Vec::<PreadRes>::with_capacity(n);
        for pair in (pairs).iter().cloned() {
            let (r, rb_in, rb_out) = pair.clone();
            (out).push(r.clone());
            PreadBufPool_give(&mut (*in_pool), rb_in.clone());
            PreadBufPool_give(&mut (*out_pool), rb_out.clone());
        }
        return out.clone();
    };
    let mut init: Vec<Option<PreadRes>> = Vec::<Option<PreadRes>>::with_capacity(n);
    for _k in 0..n {
        (init).push(None);
    }
    let mut next_idx: std_sync_Atomic<usize> = std_sync_Atomic_new(0);
    let mut slots: std_sync_Mutex<Vec<Option<PreadRes>>> = std_sync_Mutex_new(init.clone());
    let mut leftover: Vec<(Bytes, Bytes)> = std_tasks_run_workers(w, |_wi| {
        run_pread_worker(
            &(jobs),
            path,
            &(*opts),
            &(*engine),
            &(next_idx),
            &(slots),
            &(pool_m),
            has_in,
            has_out,
            (has_in && need_in_refill),
        )
    });
    let _ = std_sync_Atomic_into_inner(next_idx.clone());
    let mut back: WaveBufPools = std_sync_Mutex_into_inner(pool_m.clone());
    (*in_pool) = back.ins.clone();
    (*out_pool) = back.outs.clone();
    for pair in (leftover).iter().cloned() {
        let (rb_in, rb_out) = pair.clone();
        PreadBufPool_give(&mut (*in_pool), rb_in.clone());
        PreadBufPool_give(&mut (*out_pool), rb_out.clone());
    }
    let mut out: Vec<PreadRes> = Vec::<PreadRes>::with_capacity(n);
    for item in (std_sync_Mutex_into_inner(slots.clone())).iter().cloned() {
        if let Some(v) = (item) {
            (out).push(v);
        };
    }
    out.clone()
}

// apps/bgrep/file/pread_par.blood:591
pub fn recycle_pread_results(
    mut results: Vec<PreadRes>,
    mut keep_direct_out: bool,
    mut in_pool: &mut PreadBufPool,
    mut out_pool: &mut PreadBufPool,
) -> () {
    for r in (results).iter().cloned() {
        PreadBufPool_give(&mut (*in_pool), r.buf.clone());
        if keep_direct_out {
            PreadBufPool_give(&mut (*out_pool), r.direct_out.clone());
        };
    }
}

// apps/bgrep/file/pread_par.blood:598
pub fn render_one_pread_buf(
    mut sl: &[u8],
    mut first_line: usize,
    mut real_start: usize,
    mut path: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut reuse_out: Bytes,
) -> RenderedPart {
    let mut ro: Bytes = reuse_out.clone();
    (ro).clear();
    if is_direct_human(&(*opts), color, shape) {
        return match (scan_human_block(
            sl,
            path,
            first_line,
            &(*opts),
            &(*engine),
            None,
            ro.clone(),
        )) {
            Ok((hh, out)) => RenderedPart {
                out: out.clone(),
                matched_lines: hh.matched_lines,
                matches: 0,
                first_full_end: 0,
                errno_code: 0,
            },
            Err(Errno { code: code }) => RenderedPart {
                errno_code: code,
                out: Vec::<u8>::new(),
                matched_lines: 0,
                matches: 0,
                first_full_end: 0,
            },
        };
    };
    render_subchunks(
        sl,
        first_line,
        true,
        real_start,
        path,
        &(*opts),
        &(*engine),
        color,
        None,
        needs_spans(&(*opts), color),
        ro.clone(),
    )
}

// apps/bgrep/file/pread_par.blood:610
pub fn emit_pread_context_prefix(
    mut results: &[PreadRes],
    mut count: usize,
    mut raw_fd: i32,
    mut opts: &Options,
    mut e: &Engine,
    mut paint: &Paint,
    mut st: &mut StreamState,
    mut carry: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
) -> Result<(usize, usize, usize), Many> {
    Ok({
        let mut exact_ln: bool = ((*opts).line_number || (*opts).json);
        let mut hits_sum: usize = 0;
        let mut matches_sum: usize = 0;
        let mut cur_line: usize = (*st).line_no;
        for k in 0..count {
            let mut len: usize = (((results)[k]).real_end - ((results)[k]).real_start);
            if (len == 0) {
                continue;
            };
            hits_sum += ((results)[k]).matched_lines;
            matches_sum += ((results)[k]).matches;
            if (((results)[k]).matched_lines == 0)
                && ((((results)[k]).buf).len() == 0)
                && ctx_is_idle(&(*ctx), cur_line)
            {
                if ((*opts).before == 0) {
                    cur_line = if exact_ln {
                        (cur_line + ((results)[k]).nl_count)
                    } else {
                        sat_add(cur_line, 2)
                    };
                } else {
                    let mut tail: &[u8] = (((results)[k]).direct_out).as_slice();
                    let mut tf: usize = if exact_ln {
                        let mut nlc: usize = ((results)[k]).nl_count;
                        let mut tl: usize = if (tail.len() > 0) && ((tail)[(tail.len() - 1)] == NL)
                        {
                            nlc
                        } else {
                            (nlc + 1)
                        };
                        let mut r: usize = (cur_line + (tl - (*opts).before));
                        cur_line += nlc;
                        r
                    } else {
                        let mut r: usize = sat_add(cur_line, 1);
                        cur_line = sat_add(r, (*opts).before);
                        r
                    };
                    replace_context_tail(
                        &mut (*ctx),
                        tail,
                        tf,
                        (((results)[k]).real_start + ((results)[k]).first_full_end),
                    );
                };
                continue;
            };
            let mut jb: usize = if ((*opts).json || (*opts).stats) {
                (*sink).len()
            } else {
                0
            };
            if ((((results)[k]).buf).len() > 0) {
                let mut sl: &[u8] = (&((((results)[k]).buf).as_slice())
                    [((results)[k]).local_start..((results)[k]).local_end]);
                (feed_lines(
                    &mut (*ctx),
                    &mut (*sink),
                    &(*paint),
                    &(*e),
                    sl,
                    &(((results)[k]).scan),
                    cur_line,
                    ((results)[k]).real_start,
                    0,
                ))?;
                cur_line += if exact_ln {
                    ((results)[k]).nl_count
                } else {
                    count_byte_avx2(sl, NL)
                };
            } else {
                (*carry).clear();
                let _ = ((*carry).read_at(raw_fd, ((results)[k]).real_start, len))?;
                let mut sl: &[u8] = (*carry).as_slice();
                (feed_lines(
                    &mut (*ctx),
                    &mut (*sink),
                    &(*paint),
                    &(*e),
                    sl,
                    &(Scan {
                        lines: vec![],
                        binary: false,
                    }),
                    cur_line,
                    ((results)[k]).real_start,
                    0,
                ))?;
                cur_line += if exact_ln {
                    ((results)[k]).nl_count
                } else {
                    count_byte_avx2(sl, NL)
                };
                (*carry).clear();
            };
            if ((*opts).json || (*opts).stats) {
                (*st).bytes_printed += stats_visible_len(
                    &(&((*sink).as_slice())[jb..(*sink).len()]),
                    ((*paint).fmt.color && !((*opts).json)),
                );
            };
            if should_flush(sink_mode, (*sink).len()) {
                (flush(&mut (*sink)))?;
            };
        }
        (hits_sum, matches_sum, cur_line)
    })
}

// apps/bgrep/file/pread_par.blood:656
pub fn emit_pread_prefix(
    mut results: &[PreadRes],
    mut count: usize,
    mut max_w: usize,
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut render_lines: bool,
    mut pre_rendered: bool,
    mut st: &mut StreamState,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
    mut out_pool: &mut PreadBufPool,
    mut first_lines: &mut Vec<usize>,
) -> Result<(usize, usize, usize), Errno> {
    Ok({
        let mut wave_hits: usize = 0;
        let mut wave_matches: usize = 0;
        let mut hit_wins: usize = 0;
        let mut cur_line: usize = (*st).line_no;
        (*first_lines).clear();
        for k in 0..count {
            (*first_lines).push(cur_line);
            if (((results)[k]).matched_lines > 0) {
                hit_wins += 1;
            };
            wave_hits += ((results)[k]).matched_lines;
            wave_matches += ((results)[k]).matches;
            cur_line += ((results)[k]).nl_count;
        }
        if render_lines && (hit_wins > 0) {
            if ensure_file_header(
                &mut (*st),
                &mut (*sink),
                path,
                &(*opts),
                color,
                heading_gap((*ctx).printed_any),
            ) {
                (*ctx).printed_any = true;
            };
            if pre_rendered {
                for k in 0..count {
                    let mut d: &[u8] = (((results)[k]).direct_out).as_slice();
                    if ((*opts).json || (*opts).stats) {
                        (*st).bytes_printed += stats_visible_len(d, (color && !((*opts).json)));
                    };
                    (emit_buf_to_sink(&mut (*sink), d, sink_mode))?;
                }
            } else if (hit_wins >= 2)
                && (max_w > 1)
                && !(!(matches!(sink_mode, SinkMode::Buffer)) && ((*opts).json || (*opts).vimgrep))
            {
                wave_hits = 0;
                wave_matches = 0;
                let mut rw: usize = if (hit_wins < max_w) { hit_wins } else { max_w };
                let mut fl_v: &[usize] = (*first_lines).as_slice();
                let mut has_out: bool = (PreadBufPool_len(&(*out_pool)) > 0usize);
                let mut out_m: std_sync_Mutex<PreadBufPool> =
                    std_sync_Mutex_new(std::mem::replace(&mut (*out_pool), PreadBufPool_new()));
                let mut parts: Vec<RenderedPart> = if (count <= 14) {
                    std_tasks_run_workers(count, |idx| {
                        if (((results)[idx]).matched_lines == 0) {
                            return RenderedPart {
                                out: Vec::<u8>::new(),
                                matched_lines: 0,
                                matches: 0,
                                first_full_end: 0,
                                errno_code: 0,
                            };
                        };
                        let mut reuse_out: Bytes = if has_out {
                            (out_m).with(|p| PreadBufPool_take(p))
                        } else {
                            Vec::<u8>::new()
                        };
                        let mut sl: &[u8] = (&((((results)[idx]).buf).as_slice())
                            [((results)[idx]).local_start..((results)[idx]).local_end]);
                        render_one_pread_buf(
                            sl,
                            (fl_v)[idx],
                            ((results)[idx]).real_start,
                            path,
                            &(*opts),
                            &(*e),
                            color,
                            shape,
                            reuse_out.clone(),
                        )
                    })
                } else {
                    let mut seq_p: Vec<RenderedPart> = Vec::<RenderedPart>::with_capacity(count);
                    let mut p_init: Vec<Option<RenderedPart>> =
                        Vec::<Option<RenderedPart>>::with_capacity(count);
                    for _i in 0..count {
                        (p_init).push(None);
                    }
                    let mut r_next: std_sync_Atomic<usize> = std_sync_Atomic_new(0);
                    let mut r_slots: std_sync_Mutex<Vec<Option<RenderedPart>>> =
                        std_sync_Mutex_new(p_init.clone());
                    std_tasks_parallel_for(rw, |_wi| {
                        run_render_worker(
                            &(results),
                            count,
                            &(fl_v),
                            path,
                            &(*opts),
                            &(*e),
                            color,
                            shape,
                            &(r_next),
                            &(r_slots),
                            &(out_m),
                            has_out,
                        );
                    });
                    let _ = std_sync_Atomic_into_inner(r_next.clone());
                    for item in (std_sync_Mutex_into_inner(r_slots.clone())).iter().cloned() {
                        if let Some(v) = (item) {
                            (seq_p).push(v);
                        };
                    }
                    seq_p.clone()
                };
                (*out_pool) = std_sync_Mutex_into_inner(out_m.clone());
                for rp in (parts).iter().cloned() {
                    if (rp.errno_code != 0) {
                        return Err(Errno {
                            code: rp.errno_code,
                        });
                    };
                    wave_hits += rp.matched_lines;
                    wave_matches += rp.matches;
                    if ((*opts).json || (*opts).stats) {
                        (*st).bytes_printed +=
                            stats_visible_len(&((rp.out).as_slice()), (color && !((*opts).json)));
                    };
                    (emit_buf_to_sink(&mut (*sink), &((rp.out).as_slice()), sink_mode))?;
                    PreadBufPool_give(&mut (*out_pool), rp.out.clone());
                }
            } else {
                wave_hits = 0;
                wave_matches = 0;
                let mut spans: bool = needs_spans(&(*opts), color);
                let mut reuse_out: Bytes = PreadBufPool_take(&mut (*out_pool));
                for k in 0..count {
                    if (((results)[k]).matched_lines == 0) {
                        continue;
                    };
                    let mut sl: &[u8] = (&((((results)[k]).buf).as_slice())
                        [((results)[k]).local_start..((results)[k]).local_end]);
                    if !(matches!(sink_mode, SinkMode::Buffer)) && ((*opts).json || (*opts).vimgrep)
                    {
                        let mut found: Scan = (scan_block(sl, &(*opts), &(*e), None, spans))?;
                        let mut fl: usize = (found.lines).len();
                        if (fl > 0) {
                            wave_hits += fl;
                            if spans {
                                wave_matches += submatch_total_for(
                                    &(found),
                                    suppress_zero_span_floor(&(*opts)),
                                );
                            };
                            let mut emitted: usize = (render_scan_block_live(
                                &mut (*sink),
                                path,
                                sl,
                                &(found),
                                (*first_lines)[k],
                                ((results)[k]).real_start,
                                &(*opts),
                                &(*e),
                                color,
                                sink_mode,
                            ))?;
                            if ((*opts).json || (*opts).stats) {
                                (*st).bytes_printed += emitted;
                            };
                        };
                        continue;
                    };
                    let mut rp: RenderedPart = render_one_pread_buf(
                        sl,
                        (*first_lines)[k],
                        ((results)[k]).real_start,
                        path,
                        &(*opts),
                        &(*e),
                        color,
                        shape,
                        reuse_out.clone(),
                    );
                    if (rp.errno_code != 0) {
                        return Err(Errno {
                            code: rp.errno_code,
                        });
                    };
                    wave_hits += rp.matched_lines;
                    wave_matches += rp.matches;
                    if ((*opts).json || (*opts).stats) {
                        (*st).bytes_printed +=
                            stats_visible_len(&((rp.out).as_slice()), (color && !((*opts).json)));
                    };
                    (emit_buf_to_sink(&mut (*sink), &((rp.out).as_slice()), sink_mode))?;
                    reuse_out = keep_recycled_buf(rp.out.clone());
                }
                PreadBufPool_give(&mut (*out_pool), reuse_out.clone());
            };
        };
        (wave_hits, wave_matches, cur_line)
    })
}

// apps/bgrep/file/pread_par.blood:747
pub fn check_limit_one_hit(
    mut results: &[PreadRes],
    mut count: usize,
    mut count_only: bool,
    mut end_off: usize,
    mut st: &mut StreamState,
) -> bool {
    for k in 0..count {
        if (((results)[k]).matched_lines > 0) {
            (*st).matched_lines += 1;
            (*st).matches += ((results)[k]).matches;
            (*st).remaining = Some(0);
            if !(count_only) {
                (*st).stopped = Some((((results)[k]).real_start + ((results)[k]).first_full_end));
            };
            (*st).base = end_off;
            (*st).done = true;
            return true;
        };
    }
    false
}

// apps/bgrep/file/pread_par.blood:760
pub fn has_nul_at(
    mut raw_fd: i32,
    mut off: usize,
    mut len: usize,
    mut size: usize,
    mut buf: &mut Bytes,
) -> Result<bool, Errno> {
    Ok({
        if (off >= size) {
            return Ok(false);
        };
        let mut n: usize = if ((size - off) < len) {
            (size - off)
        } else {
            len
        };
        (*buf).clear();
        if ((*buf).capacity() < n) {
            (*buf).reserve(n);
        };
        let mut _got: usize = ((*buf).read_at(raw_fd, off, n))?;
        let mut hit: bool = (find_nul_range(&((*buf).as_slice()), 0, (*buf).len()) < (*buf).len());
        (*buf).clear();
        hit
    })
}

// apps/bgrep/file/pread_par.blood:771
pub const COUNT_RANGE_FALLBACK: i32 = -(1i32);

// apps/bgrep/file/pread_par.blood:773
pub fn run_count_range(
    mut raw_fd: i32,
    mut start: usize,
    mut end: usize,
    mut opts: &Options,
    mut engine: &Engine,
) -> (usize, i32) {
    if (start >= end) {
        return (0usize, 0i32);
    };
    let mut cap: usize = if ((end - start) < PAR_WINDOW) {
        (end - start)
    } else {
        PAR_WINDOW
    };
    let mut buf: Bytes = Vec::<u8>::with_capacity(cap);
    let mut pos: usize = start;
    let mut total: usize = 0usize;
    while (pos < end) {
        let mut want: usize = if ((end - pos) < cap) {
            (end - pos)
        } else {
            cap
        };
        (buf).clear();
        let mut got: usize =
            match (|| -> Result<_, Errno> { Ok({ ((buf).read_at(raw_fd, pos, want))? }) })() {
                Ok(value) => value,
                Err(Errno { code: code }) => return (0usize, code),
            };
        if (got == 0usize) {
            return (0usize, COUNT_RANGE_FALLBACK);
        };
        let mut v: &[u8] = (buf).as_slice();
        let mut use_len: usize = if ((pos + got) < end) {
            last_line_end(v, 0usize)
        } else {
            got
        };
        if (use_len == 0usize) {
            return (0usize, COUNT_RANGE_FALLBACK);
        };
        let mut n_res: Result<usize, i32> = match (|| -> Result<_, Errno> {
            Ok({ Ok((count_block(&(&(v)[0usize..use_len]), &(*opts), &(*engine), None))?) })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => Err(code),
        };
        match n_res.clone() {
            Ok(c) => total += c,
            Err(code) => return (0usize, code),
        };
        pos += use_len;
    }
    (total, 0i32)
}

// apps/bgrep/file/pread_par.blood:799
pub fn merge_count_err(mut cur: i32, mut next: i32) -> i32 {
    if (next == 0i32) {
        return cur;
    };
    if ((cur == 0i32) || (cur == COUNT_RANGE_FALLBACK)) {
        return next;
    };
    cur
}

// apps/bgrep/file/pread_par.blood:809
pub fn try_par_pread_count_fast(
    mut raw_fd: i32,
    mut size: usize,
    mut workers: usize,
    mut opts: &Options,
    mut engine: &Engine,
) -> Result<Option<usize>, Errno> {
    Ok({
        if ((workers <= 1usize) || (size < PAR_HUGE_MIN)) {
            return Ok(None);
        };
        let mut w: usize = if (workers > PAR_MAX_WORKERS) {
            PAR_MAX_WORKERS
        } else {
            workers
        };
        let mut ranges: Vec<SliceRange> = Vec::<SliceRange>::with_capacity(w);
        let mut peek: Bytes = Vec::<u8>::with_capacity(PREAD_PEEK);
        let mut cur: usize = 0usize;
        let mut step: usize = (size / w);
        for k in 1usize..w {
            let mut target: usize = (k * step);
            if ((target <= cur) || (target >= size)) {
                continue;
            };
            let mut ask: usize = if ((size - target) < PREAD_PEEK) {
                (size - target)
            } else {
                PREAD_PEEK
            };
            (peek).clear();
            let mut got: usize =
                match (|| -> Result<_, Errno> { Ok({ ((peek).read_at(raw_fd, target, ask))? }) })()
                {
                    Ok(value) => value,
                    Err(Errno { .. }) => return Ok(None),
                };
            let mut nl: usize = std_bytes_find_byte(&((peek).as_slice()), 0usize, got, NL);
            if (nl >= got) {
                return Ok(None);
            };
            let mut cut: usize = ((target + nl) + 1usize);
            (ranges).push(SliceRange {
                start: cur,
                end: cut,
            });
            cur = cut;
        }
        if (cur < size) {
            (ranges).push(SliceRange {
                start: cur,
                end: size,
            });
        };
        if ((ranges).len() == 0usize) {
            return Ok(Some(0usize));
        };
        let mut r_view: &[SliceRange] = (ranges).as_slice();
        let mut pairs: Vec<(usize, i32)> = std_tasks_run_workers((ranges).len(), |wi| {
            let mut r: SliceRange = (r_view)[wi];
            run_count_range(raw_fd, r.start, r.end, &(*opts), &(*engine))
        });
        let mut total: usize = 0usize;
        let mut err: i32 = 0i32;
        for pair in (pairs).iter().cloned() {
            total += pair.0;
            err = merge_count_err(err, pair.1);
        }
        if (err == COUNT_RANGE_FALLBACK) {
            return Ok(None);
        };
        if (err != 0i32) {
            return Err(Errno { code: err });
        };
        Some(total)
    })
}

// apps/bgrep/file/pread_par.blood:848
pub fn par_pread_file(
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
        (*carry).clear();
        let mut color: bool = (*paint).fmt.color;
        let mut limit_one: bool = ((!((*opts).stats) && !((*opts).json))
            && (((*opts).quiet || (matches!((*opts).mode, Mode::List)))
                || (matches!((*opts).mode, Mode::FilesWithoutMatch))));
        let mut count_only: bool = is_count_only(&(*opts));
        let mut is_context: bool = matches!(shape, Shape::Context);
        let mut render_lines: bool = (!(matches!(shape, Shape::Quiet))
            && ((matches!((*opts).mode, Mode::Lines)) || (*opts).json));
        let mut direct_human_no_ln: bool = (((!(is_context) && render_lines)
            && is_direct_human(&(*opts), color, shape))
            && !((*opts).line_number));
        let mut spans: bool = needs_spans(&(*opts), color);
        let mut live_stream: bool =
            (!(matches!(sink_mode, SinkMode::Buffer)) && ((*opts).json || (*opts).vimgrep));
        let mut need_lines: bool = (render_lines && ((*opts).line_number || (*opts).json));
        let mut render_in_worker: bool =
            ((((!(is_context) && render_lines) && !(direct_human_no_ln)) && !(need_lines))
                && !(live_stream));
        let mut pre_rendered: bool = (direct_human_no_ln || render_in_worker);
        let mut keep_scan: bool = (is_context || (render_lines && !(pre_rendered)));
        let mut adaptive_non_linux: bool = ((!(std_os_linux()) && ((*opts).threads == 0))
            && !(single_file_is_heavy(&(*opts), &(*e))));
        let mut hold: usize = late_nul_hold(&(*opts), origin, shape);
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
            start_ns: if ((*opts).json || (*opts).stats) {
                std_perf_now_ns()
            } else {
                0
            },
        };
        let mut cur_w: usize = if (workers > PAR_MAX_WORKERS) {
            PAR_MAX_WORKERS
        } else {
            workers
        };
        let mut win_size: usize = if is_context {
            PAR_WINDOW
        } else if (*opts).json {
            32_768
        } else if render_lines && spans {
            65_536
        } else if render_lines && !(pre_rendered) {
            131_072
        } else {
            PAR_WINDOW
        };
        let mut wins_per_w: usize = if is_context {
            4
        } else if render_lines {
            1
        } else {
            32
        };
        let mut wave_off: usize = 0;
        let mut skip_nul: bool =
            ((*opts).text || !(matches!(huge_nul_skip(&(*opts), origin, &(*e)), NulSkip::Scan)));
        if count_only
            && !(need_lines)
            && !(is_context)
            && !(limit_one)
            && skip_nul
            && !((*opts).invert)
            && !((*opts).json)
            && !((*opts).stats)
            && (hold == 0usize)
        {
            if let Some(ml) = ((try_par_pread_count_fast(raw_fd, size, cur_w, &(*opts), &(*e)))?) {
                st.matched_lines = ml;
                st.base = size;
                return Ok((finish_stream_ok(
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
                ))?);
            };
        };
        let mut in_pool: PreadBufPool = PreadBufPool_new();
        let mut out_pool: PreadBufPool = PreadBufPool_new();
        let mut jobs: Vec<PreadJob> = vec![];
        let mut first_lines: Vec<usize> = vec![];
        while (wave_off < size) && !(st.done) {
            let mut wave_cap: usize = ((cur_w * wins_per_w) * win_size);
            let mut rem: usize = (size - wave_off);
            let mut wave_span: usize = if (rem < wave_cap) { rem } else { wave_cap };
            let mut n_by_win: usize = (((wave_span + win_size) - 1) / win_size);
            let mut n_jobs: usize = if (n_by_win < cur_w) {
                let mut ms: usize = if (win_size < PAR_WINDOW) {
                    win_size
                } else {
                    PAR_WINDOW
                };
                let mut bm: usize = (((wave_span + ms) - 1) / ms);
                if (bm == 0) {
                    1
                } else if (bm < cur_w) {
                    bm
                } else {
                    cur_w
                }
            } else {
                n_by_win
            };
            (jobs).clear();
            for k in 0..n_jobs {
                let mut ns: usize = (wave_off + ((wave_span * k) / n_jobs));
                let mut ne: usize = if ((k + 1) == n_jobs) {
                    (wave_off + wave_span)
                } else {
                    (wave_off + ((wave_span * (k + 1)) / n_jobs))
                };
                (jobs).push(PreadJob {
                    raw_fd: raw_fd,
                    file_size: size,
                    nom_start: ns,
                    nom_end: ne,
                    is_first_in_wave: (k == 0),
                    skip_nul: skip_nul,
                    direct_human_no_ln: direct_human_no_ln,
                    render_in_worker: render_in_worker,
                    is_context: is_context,
                    count_only: count_only,
                    need_lines: need_lines,
                    keep_scan: keep_scan,
                    spans: spans,
                    limit_one: limit_one,
                    color: color,
                });
            }
            let mut wt0: usize = if adaptive_non_linux && (cur_w > 1) {
                std_perf_now_ns()
            } else {
                0
            };
            let mut results: Vec<PreadRes> = run_pread_wave(
                &((jobs).as_slice()),
                cur_w,
                path,
                &(*opts),
                &(*e),
                &mut (in_pool),
                &mut (out_pool),
            );
            let mut first_nul_k: usize = (results).len();
            for k in 0..(results).len() {
                if (((results)[k]).errno_code != 0) {
                    return Err(Errno {
                        code: ((results)[k]).errno_code,
                    }
                    .into());
                };
                if ((results)[k]).saw_nul {
                    first_nul_k = k;
                    break;
                };
            }
            let mut next_off: usize = (wave_off + wave_span);
            for k in 0..(results).len() {
                if (((results)[k]).real_end > next_off) {
                    next_off = ((results)[k]).real_end;
                };
            }
            let mut nul_ahead: bool = (((hold > 0) && (first_nul_k == (results).len()))
                && (has_nul_at(raw_fd, next_off, hold, size, &mut (*carry)))?);
            if ((first_nul_k < (results).len()) || nul_ahead) {
                let mut commit_n: usize = 0;
                if (first_nul_k >= 2) && (hold == 0) {
                    let mut floor_64k: usize =
                        ((((results)[(first_nul_k - 1)]).real_end / READ_BLOCK) * READ_BLOCK);
                    let mut m: usize = (first_nul_k - 1);
                    while (m > 0) {
                        if (((results)[(m - 1)]).real_end <= floor_64k) {
                            commit_n = m;
                            break;
                        };
                        m -= 1;
                    }
                };
                let mut resume_off: usize = wave_off;
                if (commit_n > 0) {
                    if limit_one
                        && check_limit_one_hit(
                            &((results).as_slice()),
                            commit_n,
                            count_only,
                            ((results)[(commit_n - 1)]).real_end,
                            &mut (st),
                        )
                    {
                        return Ok((finish_stream_ok(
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
                        ))?);
                    };
                    if !(limit_one) {
                        let (ch, cm, cl) = if is_context {
                            (emit_pread_context_prefix(
                                &((results).as_slice()),
                                commit_n,
                                raw_fd,
                                &(*opts),
                                &(*e),
                                &(*paint),
                                &mut (st),
                                &mut (*carry),
                                &mut (*sink),
                                &mut (*ctx),
                                sink_mode,
                            ))?
                        } else {
                            (emit_pread_prefix(
                                &((results).as_slice()),
                                commit_n,
                                cur_w,
                                path,
                                &(*opts),
                                &(*e),
                                color,
                                shape,
                                render_lines,
                                pre_rendered,
                                &mut (st),
                                &mut (*sink),
                                &mut (*ctx),
                                sink_mode,
                                &mut (out_pool),
                                &mut (first_lines),
                            ))?
                        };
                        st.matched_lines += ch;
                        st.matches += cm;
                        st.line_no = cl;
                    };
                    resume_off = ((results)[(commit_n - 1)]).real_end;
                };
                let _ = ((*fd).lseek((resume_off as i64), sys::SEEK_SET))?;
                st.base = resume_off;
                (*carry).clear();
                let mut rem_blk: usize = (resume_off % READ_BLOCK);
                if (rem_blk != 0) {
                    let mut align_len: usize = (READ_BLOCK - rem_blk);
                    let mut got_a: usize =
                        (read_append(&(*fd), &mut (*carry), align_len, align_len))?;
                    if !((*opts).text) && (find_nul_range(&((*carry).as_slice()), 0, got_a) < got_a)
                    {
                        (*carry).clear();
                        let _ = ((*fd).lseek((resume_off as i64), sys::SEEK_SET))?;
                    };
                };
                PreadBufPool_clear(&mut (in_pool));
                PreadBufPool_clear(&mut (out_pool));
                return Ok((huge_search_serial_from(
                    path,
                    &(*opts),
                    &(*e),
                    st,
                    &mut (*carry),
                    &mut (*sink),
                    &mut (*ctx),
                    &(*paint),
                    shape,
                    &(*fd),
                    size,
                    origin,
                    READ_BLOCK,
                    sink_mode,
                ))?);
            };
            if limit_one {
                let _ = check_limit_one_hit(
                    &((results).as_slice()),
                    (results).len(),
                    count_only,
                    next_off,
                    &mut (st),
                );
                recycle_pread_results(
                    results.clone(),
                    pre_rendered,
                    &mut (in_pool),
                    &mut (out_pool),
                );
                wave_off = next_off;
                st.base = wave_off;
                continue;
            };
            let (wave_hits, wave_matches, cur_line) = if is_context {
                (emit_pread_context_prefix(
                    &((results).as_slice()),
                    (results).len(),
                    raw_fd,
                    &(*opts),
                    &(*e),
                    &(*paint),
                    &mut (st),
                    &mut (*carry),
                    &mut (*sink),
                    &mut (*ctx),
                    sink_mode,
                ))?
            } else {
                (emit_pread_prefix(
                    &((results).as_slice()),
                    (results).len(),
                    cur_w,
                    path,
                    &(*opts),
                    &(*e),
                    color,
                    shape,
                    render_lines,
                    pre_rendered,
                    &mut (st),
                    &mut (*sink),
                    &mut (*ctx),
                    sink_mode,
                    &mut (out_pool),
                    &mut (first_lines),
                ))?
            };
            recycle_pread_results(
                results.clone(),
                pre_rendered,
                &mut (in_pool),
                &mut (out_pool),
            );
            st.matched_lines += wave_hits;
            st.matches += wave_matches;
            st.line_no = cur_line;
            wave_off = next_off;
            st.base = wave_off;
            if (wt0 != 0) && (wave_hits < 128) && (wave_span >= 524_288) {
                let mut dt_ns: usize = (std_perf_now_ns() - wt0);
                if (dt_ns > ((wave_span / 1024) * 12_000)) {
                    cur_w = 1;
                };
            };
            if render_lines {
                if (wave_hits < 128) {
                    if (win_size < PAR_WINDOW) {
                        win_size = if ((win_size * 2) > PAR_WINDOW) {
                            PAR_WINDOW
                        } else {
                            (win_size * 2)
                        };
                    } else if (wins_per_w < 4) {
                        wins_per_w *= 2;
                    };
                } else if (wave_hits >= 512) {
                    wins_per_w = 1;
                    win_size = if (*opts).json {
                        32_768
                    } else if spans && (wave_matches >= 4096) {
                        65_536
                    } else {
                        131_072
                    };
                };
            };
        }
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
        ))?
    })
}
