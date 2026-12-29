// Ported from apps/bgrep/file/zip.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/file/zip.blood:10
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum ZipBinary {
    Explicit,
    Walked,
    Skip,
}

// apps/bgrep/file/zip.blood:18
pub fn zip_next_step(
    mut s: &mut DecompressStream,
    mut chunk: &mut Vec<u8>,
    mut err: &mut Option<i32>,
) -> Result<Option<usize>, Errno> {
    Ok({
        match (|| -> Result<_, Many> {
            Ok({ (stream_next(&mut (*s), &mut (*chunk), STREAM_CHUNK))? })
        })() {
            Ok(value) => value,
            Err(Many::Errno(Errno { code: code })) => return Err(Errno { code: code }),
            Err(Many::DecompressError(DecompressError::BadMagic)) => {
                (*err) = Some(zip_err_code(DecompressError::BadMagic));
                None
            }
            Err(Many::DecompressError(DecompressError::Corrupt)) => {
                (*err) = Some(zip_err_code(DecompressError::Corrupt));
                None
            }
            Err(Many::DecompressError(DecompressError::Truncated)) => {
                (*err) = Some(zip_err_code(DecompressError::Truncated));
                None
            }
            Err(Many::DecompressError(DecompressError::ChecksumMismatch)) => {
                (*err) = Some(zip_err_code(DecompressError::ChecksumMismatch));
                None
            }
            Err(Many::DecompressError(DecompressError::OutputTooLarge)) => {
                (*err) = Some(zip_err_code(DecompressError::OutputTooLarge));
                None
            }
            Err(Many::DecompressError(DecompressError::ToolMissing)) => {
                (*err) = Some(zip_err_code(DecompressError::ToolMissing));
                None
            }
            Err(Many::DecompressError(DecompressError::ToolFailed)) => {
                (*err) = Some(zip_err_code(DecompressError::ToolFailed));
                None
            }
            Err(Many::DecompressError(DecompressError::ToolRequired)) => {
                (*err) = Some(zip_err_code(DecompressError::ToolRequired));
                None
            }
            Err(e) => unreachable!("{e:?}"),
        }
    })
}

// apps/bgrep/file/zip.blood:37
pub fn zip_stream_search(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut bin_mode: ZipBinary,
    mut s: &mut DecompressStream,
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
        let mut full_scan: bool = binary_scans_full(&(*opts));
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
        let mut carry: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
        let mut chunk: Vec<u8> = Vec::<u8>::with_capacity(STREAM_CHUNK);
        let mut tc: Transcoder = Transcoder_passthrough();
        let mut sniffed: bool = false;
        let mut walked_truncated: bool = false;
        let mut binary_at: Option<usize> = None;
        let mut decode_err: Option<i32> = None;
        let mut from: usize = 0;
        let mut decoded: usize = 0;
        let mut suppress: bool = false;
        let mut drop_sink: Bytes = Vec::<u8>::new();
        let mut drop_ctx: Ctx = Ctx_new((*opts).before, (*opts).after);
        loop {
            if let Some(left) = (st.remaining) {
                let mut passthru_on: bool =
                    ((*opts).passthru && ((matches!((*opts).mode, Mode::Lines)) || (*opts).json));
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
            let mut cut: usize = last_line_end(&((carry).as_slice()), from);
            if (cut > 0) {
                if suppress {
                    {
                        let mut part: &[u8] = (carry).as_slice();
                        (stream_part(
                            path,
                            &(*opts),
                            &(*e),
                            &mut (st),
                            &mut (drop_sink),
                            &mut (drop_ctx),
                            &(paint),
                            shape,
                            &(&(part)[0..cut]),
                        ))?;
                    };
                    (drop_sink).clear();
                } else {
                    {
                        let mut part: &[u8] = (carry).as_slice();
                        (stream_part(
                            path,
                            &(*opts),
                            &(*e),
                            &mut (st),
                            &mut (*sink),
                            &mut (*ctx),
                            &(paint),
                            shape,
                            &(&(part)[0..cut]),
                        ))?;
                    };
                    if should_flush(sink_mode, (*sink).len()) {
                        (flush(&mut (*sink)))?;
                    };
                };
                (carry).consume(cut);
            };
            from = (carry).len();
            if st.done {
                break;
            };
            (chunk).clear();
            let mut step: Option<usize> =
                (zip_next_step(&mut (*s), &mut (chunk), &mut (decode_err)))?;
            let mut got: usize = (chunk).len();
            if (got > 0) {
                decoded = (decoded + got);
                let mut prev: usize = (carry).len();
                if !(sniffed) {
                    sniffed = true;
                    let mut sniff: (Transcoder, usize) =
                        Transcoder_sniff((*opts).encoding, &(&((chunk).as_slice())[0..got]));
                    tc = sniff.0;
                    let mut skip: usize = sniff.1;
                    if (skip < got) {
                        Transcoder_decode_chunk(
                            &mut (tc),
                            &(&((chunk).as_slice())[skip..got]),
                            false,
                            &mut (carry),
                        );
                    };
                } else {
                    Transcoder_decode_chunk(
                        &mut (tc),
                        &(&((chunk).as_slice())[0..got]),
                        false,
                        &mut (carry),
                    );
                };
                if !((*opts).text) {
                    if let None = (binary_at) {
                        let mut nul: usize =
                            find_nul_range(&((carry).as_slice()), prev, (carry).len());
                        if (nul < (carry).len()) {
                            let mut at: usize = (st.base + nul);
                            binary_at = Some(at);
                            st.binary_offset = Some(at);
                            if let ZipBinary::Skip = (bin_mode) {
                                (carry).clear();
                                return Ok(skipped_binary_hit(&(*opts)));
                            };
                            if let ZipBinary::Walked = (bin_mode) {
                                (carry).truncate(nul);
                                walked_truncated = true;
                                break;
                            };
                            if !(full_scan) {
                                suppress = true;
                                replace_nul_with_nl(&mut (carry), prev);
                            };
                        };
                    } else if !(full_scan) {
                        replace_nul_with_nl(&mut (carry), prev);
                    };
                };
            };
            if let Some(_) = (decode_err) {
                break;
            };
            if let None = (step) {
                break;
            };
        }
        if st.done
            && (matches!((*opts).mode, Mode::List))
            && let None = (decode_err)
        {
            {
                loop {
                    (chunk).clear();
                    let mut step: Option<usize> =
                        (zip_next_step(&mut (*s), &mut (chunk), &mut (decode_err)))?;
                    if let Some(_) = (decode_err) {
                        break;
                    };
                    if let None = (step) {
                        break;
                    };
                }
            };
        };
        if sniffed && !(walked_truncated) {
            Transcoder_decode_chunk(
                &mut (tc),
                &(&((chunk).as_slice())[0..0]),
                true,
                &mut (carry),
            );
        };
        if ((carry).len() > 0) {
            if suppress {
                {
                    let mut part: &[u8] = (carry).as_slice();
                    (stream_part(
                        path,
                        &(*opts),
                        &(*e),
                        &mut (st),
                        &mut (drop_sink),
                        &mut (drop_ctx),
                        &(paint),
                        shape,
                        &(&(part)[0..part.len()]),
                    ))?;
                };
                (drop_sink).clear();
            } else {
                {
                    let mut part: &[u8] = (carry).as_slice();
                    (stream_part(
                        path,
                        &(*opts),
                        &(*e),
                        &mut (st),
                        &mut (*sink),
                        &mut (*ctx),
                        &(paint),
                        shape,
                        &(&(part)[0..part.len()]),
                    ))?;
                };
                if should_flush(sink_mode, (*sink).len()) {
                    (flush(&mut (*sink)))?;
                };
            };
            (carry).clear();
        };
        if full_scan
            && let Some(_) = (binary_at)
            && let None = (st.stopped)
        {
            st.stopped = Some(decoded);
        };
        let mut size: usize = if full_scan && let Some(_) = (binary_at) {
            decoded
        } else {
            st.base
        };
        let mut hit: FileHit = (finish_stream_ok(
            path,
            &(*opts),
            &(*e),
            st,
            size,
            &mut (*sink),
            &mut (*ctx),
            &(paint),
            shape,
            sink_mode,
        ))?;
        if let Some(at) = (binary_at) {
            if (hit.matched_lines > 0)
                && !((*opts).json)
                && !((*opts).quiet)
                && (matches!((*opts).mode, Mode::Lines))
            {
                let mut nb0: usize = if (*opts).stats { (*sink).len() } else { 0 };
                let mut fmt: Format = fmt_for(&(*opts), color);
                fmt.show_path = (*opts).with_filename;
                let mut notice: BinaryNotice = if let ZipBinary::Walked = (bin_mode) {
                    BinaryNotice::StoppedAfterMatch
                } else {
                    BinaryNotice::Matches
                };
                let mut notice_path: Bytes = shown_path_bytes(path, (*opts).path_separator);
                push_binary_notice(&mut (*sink), &((notice_path).as_slice()), fmt, notice, at);
                if (*opts).stats {
                    hit.bytes_printed +=
                        stats_visible_len(&(&((*sink).as_slice())[nb0..(*sink).len()]), color);
                };
                if should_flush(sink_mode, (*sink).len()) {
                    (flush(&mut (*sink)))?;
                };
            };
        };
        match decode_err {
            Some(code) => return Err(Errno { code: code }.into()),
            None => hit,
        }
    })
}

// apps/bgrep/file/zip.blood:196
pub const ZIP_WHOLE_MAX_BYTES: usize = 134_217_728usize;

// apps/bgrep/file/zip.blood:201
pub fn zip_whole_search(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut origin: PathOrigin,
    mut s: &mut DecompressStream,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
    mut start_ns: usize,
) -> Result<FileHit, Many> {
    Ok({
        let mut raw: Vec<u8> = Vec::<u8>::with_capacity(READ_BLOCK);
        let mut chunk: Vec<u8> = Vec::<u8>::with_capacity(STREAM_CHUNK);
        let mut decode_err: Option<i32> = None;
        let mut too_large_code: i32 = zip_err_code(DecompressError::OutputTooLarge);
        loop {
            (chunk).clear();
            let mut step: Option<usize> =
                (zip_next_step(&mut (*s), &mut (chunk), &mut (decode_err)))?;
            if ((chunk).len() > 0) {
                if (((chunk).len() > ZIP_WHOLE_MAX_BYTES)
                    || ((raw).len() > (ZIP_WHOLE_MAX_BYTES - (chunk).len())))
                {
                    return Err(Errno {
                        code: too_large_code,
                    }
                    .into());
                };
                (raw).extend_from_slice(&((chunk).as_slice()));
            };
            if let Some(code) = (decode_err) {
                if (code == too_large_code) {
                    return Err(Errno { code: code }.into());
                };
                break;
            };
            if let None = (step) {
                break;
            };
        }
        let mut data: Vec<u8> = zip_transcode_all(&(*opts), raw.clone());
        let mut hit: FileHit = (finish_zip_search(
            path,
            &(*opts),
            &(*e),
            color,
            shape,
            &((data).as_slice()),
            origin,
            &mut (*sink),
            &mut (*ctx),
            sink_mode,
            start_ns,
        ))?;
        match decode_err {
            Some(code) => return Err(Errno { code: code }.into()),
            None => hit,
        }
    })
}

// apps/bgrep/file/zip.blood:233
pub fn zip_transcode_all(mut opts: &Options, mut raw: Vec<u8>) -> Vec<u8> {
    let mut total: usize = (raw).len();
    let mut out: Bytes = Vec::<u8>::with_capacity(total);
    let mut sniff: (Transcoder, usize) = Transcoder_sniff((*opts).encoding, &((raw).as_slice()));
    let mut tc: Transcoder = sniff.0;
    let mut skip: usize = sniff.1;
    if (skip < total) {
        Transcoder_decode_chunk(
            &mut (tc),
            &(&((raw).as_slice())[skip..total]),
            false,
            &mut (out),
        );
    };
    Transcoder_decode_chunk(&mut (tc), &(&((raw).as_slice())[0..0]), true, &mut (out));
    (out).into_vec()
}

// apps/bgrep/file/zip.blood:246
pub fn search_compressed_path(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        if budget_spent((*opts).limit) {
            return Ok(no_hit());
        };
        let mut start_ns: usize = if ((*opts).json || (*opts).stats) {
            std_perf_now_ns()
        } else {
            0
        };
        let mut fd: std_os_Fd = (open_bytes(path, (sys::O_RDONLY | sys::O_NONBLOCK)))?;
        defer!(std_os_close_quiet(fd.clone()));
        let mut st: std_sys_CStat = ((fd).fstat())?;
        if ((std_sys_stat_mode(st) & 0xF000u16) != 0x8000u16) {
            return Err(Errno {
                code: ZIP_ERR_NOT_REGULAR,
            }
            .into());
        };
        let mut head: Bytes = Vec::<u8>::with_capacity(16);
        let mut _got: usize = (read_append(&(fd), &mut (head), 16, 16))?;
        let _ = ((fd).lseek(0, sys::SEEK_SET)).ok();
        let mut whole: bool = ((*opts).null_data || (*opts).multiline);
        let mut max_out: usize = if whole { ZIP_WHOLE_MAX_BYTES } else { 0usize };
        let mut s: DecompressStream = (open_zip_stream_fd(
            (fd).borrow(),
            &((head).as_slice()),
            &(path_lossy(path)),
            max_out,
        ))?;
        let mut s = scopeguard::guard(s, |mut value| zip_stream_close(&mut value));
        if whole {
            return Ok((zip_whole_search(
                path,
                &(*opts),
                &(*e),
                color,
                shape,
                PathOrigin::Explicit,
                &mut (s),
                &mut (*sink),
                &mut (*ctx),
                sink_mode,
                start_ns,
            ))?);
        };
        (zip_stream_search(
            path,
            &(*opts),
            &(*e),
            color,
            shape,
            ZipBinary::Explicit,
            &mut (s),
            &mut (*sink),
            &mut (*ctx),
            sink_mode,
            start_ns,
        ))?
    })
}

// apps/bgrep/file/zip.blood:274
pub fn search_compressed_in_dir(
    mut path: &[u8],
    mut name: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        if budget_spent((*opts).limit) {
            return Ok(no_hit());
        };
        let mut start_ns: usize = if ((*opts).json || (*opts).stats) {
            std_perf_now_ns()
        } else {
            0
        };
        let mut head: Bytes = Vec::<u8>::with_capacity(16);
        let mut _got: usize = (read_append(&(*fd), &mut (head), 16, 16))?;
        let _ = ((*fd).lseek(0, sys::SEEK_SET)).ok();
        let mut whole: bool = ((*opts).null_data || (*opts).multiline);
        let mut max_out: usize = if whole { ZIP_WHOLE_MAX_BYTES } else { 0usize };
        let mut s: DecompressStream = (open_zip_stream_fd_worker(
            (*fd).borrow(),
            &((head).as_slice()),
            &(path_lossy(name)),
            max_out,
        ))?;
        let mut s = scopeguard::guard(s, |mut value| zip_stream_close(&mut value));
        if whole {
            return Ok((zip_whole_search(
                path,
                &(*opts),
                &(*e),
                color,
                shape,
                PathOrigin::Walked,
                &mut (s),
                &mut (*sink),
                &mut (*ctx),
                sink_mode,
                start_ns,
            ))?);
        };
        (zip_stream_search(
            path,
            &(*opts),
            &(*e),
            color,
            shape,
            ZipBinary::Walked,
            &mut (s),
            &mut (*sink),
            &mut (*ctx),
            sink_mode,
            start_ns,
        ))?
    })
}

// apps/bgrep/file/zip.blood:296
pub fn search_compressed_stdin(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut shape: Shape,
    mut bytes: Bytes,
    mut head: &[u8],
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        let mut start_ns: usize = if ((*opts).json || (*opts).stats) {
            std_perf_now_ns()
        } else {
            0
        };
        let mut whole: bool = ((*opts).null_data || (*opts).multiline);
        let mut max_out: usize = if whole { ZIP_WHOLE_MAX_BYTES } else { 0usize };
        let mut s: DecompressStream =
            (open_zip_stream_bytes(bytes.clone(), head, &(path_lossy(path)), max_out))?;
        let mut s = scopeguard::guard(s, |mut value| zip_stream_close(&mut value));
        if whole {
            return Ok((zip_whole_search(
                path,
                &(*opts),
                &(*e),
                color,
                shape,
                PathOrigin::Walked,
                &mut (s),
                &mut (*sink),
                &mut (*ctx),
                sink_mode,
                start_ns,
            ))?);
        };
        (zip_stream_search(
            path,
            &(*opts),
            &(*e),
            color,
            shape,
            ZipBinary::Skip,
            &mut (s),
            &mut (*sink),
            &mut (*ctx),
            sink_mode,
            start_ns,
        ))?
    })
}
