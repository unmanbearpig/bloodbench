// Ported from apps/bgrep/walk/seq.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/walk/seq.blood:7
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct WalkFileCfg {
    pub color: bool,
    pub shape: Shape,
    pub early_64k: bool,
    pub sink_mode: SinkMode,
    pub expect_reg: bool,
    pub trust_short: bool,
    pub allow_mmap: bool,
}

// apps/bgrep/walk/seq.blood:11
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct SeqCfg {
    pub in_repo: bool,
    pub color: bool,
    pub sort_entries: bool,
    pub sink_mode: SinkMode,
}

// apps/bgrep/walk/seq.blood:14
#[derive(Clone, Debug, PartialEq)]
pub enum WalkFileStep {
    Done {
        res: Result<FileHit, i32>,
    },
    Huge {
        fd: std_os_Fd,
        size: usize,
        key: Option<FragmentKey>,
        existing_pos: usize,
    },
}

// apps/bgrep/walk/seq.blood:19
pub fn stream_64k_in_dir(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
    mut shown: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut fcfg: WalkFileCfg,
    mut scratch: &mut Bytes,
    mut out: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<FileHit, i32> {
    match (|| -> Result<_, Many> {
        Ok({
            let mut fd: std_os_Fd = ((*dir).open_file_at_in((*names).clone(), off, len))?;
            defer!(std_os_close_quiet(fd.clone()));
            if ((*scratch).capacity() > READ_BLOCK) {
                (*scratch) = Vec::<u8>::with_capacity(READ_BLOCK);
            } else {
                (*scratch).clear();
            };
            let mut paint: Paint = make_paint(shown, &(*opts), fcfg.color, fcfg.shape);
            let mut known_sz: usize = 0usize;
            if fcfg.allow_mmap
                && fcfg.expect_reg
                && std_os_linux()
                && (*opts).walk_mmap
                && !((*opts).binary)
                && !((*opts).null_data)
                && !((*opts).multiline)
                && (matches!((*opts).fragments, None))
                && is_count_only(&(*opts))
                && ((matches!((*opts).encoding, Encoding::Auto))
                    || (matches!((*opts).encoding, Encoding::None)))
                && (match (|| -> Result<_, Errno> {
                    Ok({
                        let _ = ((fd).lseek(0i64, sys::SEEK_CUR))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(Errno { .. }) => false,
                })
            {
                if ((*scratch).capacity() < READ_BLOCK) {
                    (*scratch) = Vec::<u8>::with_capacity(READ_BLOCK);
                };
                let mut got: usize = ((*scratch).read_from_fd(fd.clone(), READ_BLOCK))?;
                let mut has_bom: bool = ((matches!((*opts).encoding, Encoding::Auto))
                    && !(matches!(detect_bom(&((*scratch).as_slice())), BomKind::None)));
                let mut has_nul: bool = ((!((*opts).text) && (got > 0usize))
                    && (find_nul_range(&((*scratch).as_slice()), 0usize, got) < got));
                if (has_bom || has_nul) {
                    (*scratch).clear();
                    let _ = ((fd).lseek(0i64, sys::SEEK_SET))?;
                } else if (got == READ_BLOCK) {
                    let mut cut: usize = last_line_end(&((*scratch).as_slice()), 0usize);
                    let mut early_hit: bool = ((cut > 0usize)
                        && ((count_part(
                            &(&((*scratch).as_slice())[0usize..cut]),
                            &(*opts),
                            &(*engine),
                            file_limit(&(*opts)),
                        ))? > 0usize));
                    if !(early_hit) {
                        known_sz = std_os_regular_file_size(fd.clone());
                        if (known_sz >= HUGE) && (known_sz <= WALK_MMAP_MAX) {
                            if let Some(hit) = ((try_search_walked_huge_mapped(
                                shown,
                                &(*opts),
                                &(*engine),
                                &(fd),
                                known_sz,
                                &mut (*scratch),
                                &mut (*out),
                                &mut (*ctx),
                                &(paint),
                                fcfg.shape,
                                fcfg.sink_mode,
                            ))?) {
                                return Ok(Ok(hit));
                            };
                        };
                    };
                };
            };
            let mut late_size: usize = if late_nul_named(&(*opts), PathOrigin::Walked) {
                std_os_regular_file_size(fd.clone())
            } else {
                0usize
            };
            Ok((huge_search_serial(
                shown,
                &(*opts),
                &(*engine),
                &mut (*scratch),
                &mut (*out),
                &mut (*ctx),
                &(paint),
                fcfg.shape,
                &(fd),
                late_size,
                PathOrigin::Walked,
                READ_BLOCK,
                fcfg.sink_mode,
            ))?)
        })
    })() {
        Ok(value) => value,
        Err(Many::Errno(Errno { code: code })) => Err(code),
        Err(Many::NotFound(NotFound {})) => Err(sys::EINVAL),
        Err(e) => unreachable!("{e:?}"),
    }
}

// apps/bgrep/walk/seq.blood:61
#[derive(Clone, Debug, PartialEq)]
pub enum WalkLoaded {
    Whole,
    Step { step: WalkFileStep },
}

// apps/bgrep/walk/seq.blood:66
pub fn load_walked_in_dir(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
    mut shown: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut fcfg: WalkFileCfg,
    mut frag_bytes: &[u8],
    mut scratch: &mut Bytes,
    mut out: &mut Bytes,
    mut ctx: &mut Ctx,
    mut log: &mut FragmentLog,
) -> WalkLoaded {
    let mut learn: bool = false;
    let mut existing_pos: usize = 0;
    if let Some(c) = ((*opts).fragments.clone()) {
        match probe_fragments(&(c), frag_bytes, &(*dir), &(*names), off, len) {
            FragmentProbe::Skip => {
                return WalkLoaded::Step {
                    step: WalkFileStep::Done { res: Ok(no_hit()) },
                };
            }
            FragmentProbe::Search => (),
            FragmentProbe::Learn { existing_pos: ep } => {
                learn = true;
                existing_pos = ep;
            }
        };
    };
    let mut key: Option<FragmentKey> = None;
    let mut loaded: Load = if learn {
        let mut fd = match (|| -> Result<_, Errno> {
            Ok({ ((*dir).open_file_at_in((*names).clone(), off, len))? })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => {
                return WalkLoaded::Step {
                    step: WalkFileStep::Done { res: Err(code) },
                };
            }
        };
        let mut policy = read_policy(&(*opts));
        policy.expect_reg = fcfg.expect_reg;
        if let Some(c) = ((*opts).fragments.clone()) {
            if let Ok(st) = ((fd).fstat()) {
                key = fragment_key(&(c), st);
            };
            if let Some(k) = (key) {
                policy.known_size = Some((k.size as usize));
            };
        };
        read_lean_fd64(fd, &mut (*scratch), policy, WALKED_WHOLE_MAX)
    } else {
        let mut policy = read_policy(&(*opts));
        policy.expect_reg = fcfg.expect_reg;
        lean_read_in_dir(
            &(*dir),
            &(*names),
            off,
            len,
            &mut (*scratch),
            policy,
            (fcfg.trust_short && fcfg.expect_reg),
        )
    };
    match loaded.clone() {
        Load::Failed { code: code } => WalkLoaded::Step {
            step: WalkFileStep::Done { res: Err(code) },
        },
        Load::Binary {
            at: at,
            stream: stream,
        } => {
            if !(stream)
                && !((*opts).binary)
                && !(matches!((*opts).mode, Mode::FilesWithoutMatch))
                && (at < HEAD_MAX)
                && (line_begin(&((*scratch).as_slice()), at) == 0)
            {
                if let Some(k) = (key) {
                    if let Some(c) = ((*opts).fragments.clone()) {
                        learn_fragment_row(
                            &(c),
                            frag_bytes,
                            &mut (*log),
                            k,
                            existing_pos,
                            &((*scratch).as_slice()),
                            true,
                        );
                    };
                };
                return WalkLoaded::Step {
                    step: WalkFileStep::Done { res: Ok(no_hit()) },
                };
            };
            let mut can_stream: bool = (stream || (at >= READ_BLOCK));
            let mut late_nul: bool =
                ((at >= READ_BLOCK) && late_nul_named(&(*opts), PathOrigin::Walked));
            let mut r: Result<FileHit, i32> = if late_nul {
                stream_64k_in_dir(
                    &(*dir),
                    &(*names),
                    off,
                    len,
                    shown,
                    &(*opts),
                    &(*engine),
                    fcfg,
                    &mut (*scratch),
                    &mut (*out),
                    &mut (*ctx),
                )
            } else if (*opts).binary {
                if can_stream && !(binary_scans_full(&(*opts))) {
                    stream_64k_in_dir(
                        &(*dir),
                        &(*names),
                        off,
                        len,
                        shown,
                        &(*opts),
                        &(*engine),
                        fcfg,
                        &mut (*scratch),
                        &mut (*out),
                        &mut (*ctx),
                    )
                } else {
                    match (|| -> Result<_, Many> {
                        Ok({
                            let mut fd2: std_os_Fd =
                                ((*dir).open_file_at_in((*names).clone(), off, len))?;
                            defer!(std_os_close_quiet(fd2.clone()));
                            Ok((search_binary_fd(
                                shown,
                                &(*opts),
                                &(*engine),
                                fcfg.color,
                                fcfg.shape,
                                at,
                                &(fd2),
                                &mut (*scratch),
                                &mut (*out),
                                &mut (*ctx),
                                fcfg.sink_mode,
                            ))?)
                        })
                    })() {
                        Ok(value) => value,
                        Err(Many::Errno(Errno { code: code })) => Err(code),
                        Err(Many::NotFound(NotFound {})) => Err(sys::EINVAL),
                        Err(e) => unreachable!("{e:?}"),
                    }
                }
            } else if (matches!((*opts).mode, Mode::List)) && (*opts).invert {
                Ok(no_hit())
            } else if let Mode::FilesWithoutMatch = ((*opts).mode) {
                Ok(skipped_binary_hit(&(*opts)))
            } else if can_stream {
                stream_64k_in_dir(
                    &(*dir),
                    &(*names),
                    off,
                    len,
                    shown,
                    &(*opts),
                    &(*engine),
                    fcfg,
                    &mut (*scratch),
                    &mut (*out),
                    &mut (*ctx),
                )
            } else if reports_walked_binary_prefix(&(*opts), at) {
                match (|| -> Result<_, Many> {
                    Ok({
                        let mut fd2: std_os_Fd =
                            ((*dir).open_file_at_in((*names).clone(), off, len))?;
                        defer!(std_os_close_quiet(fd2.clone()));
                        Ok((search_walked_binary_prefix_fd(
                            shown,
                            &(*opts),
                            &(*engine),
                            fcfg.color,
                            fcfg.shape,
                            at,
                            &(fd2),
                            &mut (*scratch),
                            &mut (*out),
                            &mut (*ctx),
                            fcfg.sink_mode,
                        ))?)
                    })
                })() {
                    Ok(value) => value,
                    Err(Many::Errno(Errno { code: code })) => Err(code),
                    Err(Many::NotFound(NotFound {})) => Err(sys::EINVAL),
                    Err(e) => unreachable!("{e:?}"),
                }
            } else {
                Ok(no_hit())
            };
            WalkLoaded::Step {
                step: WalkFileStep::Done { res: r.clone() },
            }
        }
        Load::Whole => {
            if let Some(k) = (key) {
                if let Some(c) = ((*opts).fragments.clone()) {
                    learn_fragment_row(
                        &(c),
                        frag_bytes,
                        &mut (*log),
                        k,
                        existing_pos,
                        &((*scratch).as_slice()),
                        false,
                    );
                };
            };
            WalkLoaded::Whole
        }
        Load::Huge {
            fd: hfd,
            size: size,
        } => WalkLoaded::Step {
            step: WalkFileStep::Huge {
                fd: hfd.clone(),
                size: size,
                key: key,
                existing_pos: existing_pos,
            },
        },
        Load::HugeBom {
            fd: bfd,
            size: size,
            tc: tc,
        } => {
            defer!(std_os_close_quiet(bfd.clone()));
            let mut paint: Paint = make_paint(shown, &(*opts), fcfg.color, fcfg.shape);
            let mut r: Result<FileHit, i32> = match (|| -> Result<_, Many> {
                Ok({
                    Ok((search_huge_bom(
                        shown,
                        &(*opts),
                        &(*engine),
                        tc,
                        &(bfd),
                        size,
                        PathOrigin::Walked,
                        &mut (*scratch),
                        &mut (*out),
                        &mut (*ctx),
                        &(paint),
                        fcfg.shape,
                        fcfg.sink_mode,
                    ))?)
                })
            })() {
                Ok(value) => value,
                Err(Many::Errno(Errno { code: code })) => Err(code),
                Err(Many::NotFound(NotFound {})) => Err(sys::EINVAL),
                Err(e) => unreachable!("{e:?}"),
            };
            WalkLoaded::Step {
                step: WalkFileStep::Done { res: r.clone() },
            }
        }
    }
}

// apps/bgrep/walk/seq.blood:156
pub fn finish_walked_huge(
    mut shown: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut fcfg: WalkFileCfg,
    mut frag_bytes: &[u8],
    mut hfd: std_os_Fd,
    mut size: usize,
    mut key: Option<FragmentKey>,
    mut existing_pos: usize,
    mut scratch: &mut Bytes,
    mut out: &mut Bytes,
    mut ctx: &mut Ctx,
    mut log: &mut FragmentLog,
) -> Result<FileHit, i32> {
    defer!(std_os_close_quiet(hfd.clone()));
    let mut paint: Paint = make_paint(shown, &(*opts), fcfg.color, fcfg.shape);
    let mut acc: FragmentAccum = if let Some(_) = (key) {
        if let Some(c) = ((*opts).fragments.clone()) {
            FragmentAccum_begin(&(c), frag_bytes, existing_pos)
        } else {
            FragmentAccum {
                active: false,
                valid: 0u16,
                need_mask: 0u16,
                bits: [0u32; 8],
            }
        }
    } else {
        FragmentAccum {
            active: false,
            valid: 0u16,
            need_mask: 0u16,
            bits: [0u32; 8],
        }
    };
    match (|| -> Result<_, Many> {
        Ok({
            let mut mapped: Option<FileHit> = if fcfg.allow_mmap && (matches!(key, None)) {
                (try_search_walked_huge_mapped(
                    shown,
                    &(*opts),
                    &(*engine),
                    &(hfd),
                    size,
                    &mut (*scratch),
                    &mut (*out),
                    &mut (*ctx),
                    &(paint),
                    fcfg.shape,
                    fcfg.sink_mode,
                ))?
            } else {
                None
            };
            match mapped {
                Some(hit) => Ok(hit),
                None => Ok((huge_search_serial_learn(
                    shown,
                    &(*opts),
                    &(*engine),
                    &mut (*scratch),
                    &mut (*out),
                    &mut (*ctx),
                    &(paint),
                    fcfg.shape,
                    &(hfd),
                    size,
                    PathOrigin::Walked,
                    CHUNK,
                    fcfg.sink_mode,
                    &mut (acc),
                    key,
                    &mut (*log),
                ))?),
            }
        })
    })() {
        Ok(value) => value,
        Err(Many::Errno(Errno { code: code })) => Err(code),
        Err(Many::NotFound(NotFound {})) => Err(sys::EINVAL),
        Err(e) => unreachable!("{e:?}"),
    }
}

// apps/bgrep/walk/seq.blood:177
pub fn search_walked_in_dir(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
    mut shown: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut fcfg: WalkFileCfg,
    mut frag_bytes: &[u8],
    mut scratch: &mut Bytes,
    mut out: &mut Bytes,
    mut ctx: &mut Ctx,
    mut log: &mut FragmentLog,
) -> WalkFileStep {
    if let Shape::Context = (fcfg.shape) {
        Ctx_begin_file(&mut (*ctx));
    };
    if (*opts).search_zip {
        let mut entry_name: &[u8] = (&((*names).as_slice())[off..(off + len)]);
        if zip_dir_file_is_compressed(&(*dir), &(*names), off, len, entry_name) {
            let mut r: Result<FileHit, i32> = match (|| -> Result<_, Many> {
                Ok({
                    let mut fd: std_os_Fd = ((*dir).open_file_at_in((*names).clone(), off, len))?;
                    defer!(std_os_close_quiet(fd.clone()));
                    {
                        let _layers = layer("std.sys.ProcSys");
                        {
                            Ok((search_compressed_in_dir(
                                shown,
                                entry_name,
                                &(*opts),
                                &(*engine),
                                fcfg.color,
                                fcfg.shape,
                                &(fd),
                                &mut (*out),
                                &mut (*ctx),
                                fcfg.sink_mode,
                            ))?)
                        }
                    }
                })
            })() {
                Ok(value) => value,
                Err(Many::Errno(Errno { code: code })) => Err(code),
                Err(Many::NotFound(NotFound {})) => Err(sys::EINVAL),
                Err(e) => unreachable!("{e:?}"),
            };
            return WalkFileStep::Done { res: r.clone() };
        };
    };
    if (*opts).null_data {
        let mut r: Result<FileHit, i32> = match (|| -> Result<_, Many> {
            Ok({
                let mut fd: std_os_Fd = ((*dir).open_file_at_in((*names).clone(), off, len))?;
                defer!(std_os_close_quiet(fd.clone()));
                let mut o: Options = copy_options(&(*opts));
                o.crlf = false;
                o.text = true;
                (*scratch).clear();
                let mut paint: Paint = make_paint(shown, &(o), fcfg.color, fcfg.shape);
                Ok((huge_search_serial(
                    shown,
                    &(o),
                    &(*engine),
                    &mut (*scratch),
                    &mut (*out),
                    &mut (*ctx),
                    &(paint),
                    fcfg.shape,
                    &(fd),
                    std_os_regular_file_size(fd.clone()),
                    PathOrigin::Walked,
                    CHUNK,
                    fcfg.sink_mode,
                ))?)
            })
        })() {
            Ok(value) => value,
            Err(Many::Errno(Errno { code: code })) => Err(code),
            Err(Many::NotFound(NotFound {})) => Err(sys::EINVAL),
            Err(e) => unreachable!("{e:?}"),
        };
        return WalkFileStep::Done { res: r.clone() };
    };
    if fcfg.early_64k {
        return WalkFileStep::Done {
            res: stream_64k_in_dir(
                &(*dir),
                &(*names),
                off,
                len,
                shown,
                &(*opts),
                &(*engine),
                fcfg,
                &mut (*scratch),
                &mut (*out),
                &mut (*ctx),
            ),
        };
    };
    match load_walked_in_dir(
        &(*dir),
        &(*names),
        off,
        len,
        shown,
        &(*opts),
        &(*engine),
        fcfg,
        frag_bytes,
        &mut (*scratch),
        &mut (*out),
        &mut (*ctx),
        &mut (*log),
    ) {
        WalkLoaded::Step { step: step } => step.clone(),
        WalkLoaded::Whole => {
            let mut r: Result<FileHit, i32> = match (|| -> Result<_, Many> {
                Ok({
                    if is_direct_human(&(*opts), fcfg.color, fcfg.shape) {
                        let mut data: &[u8] = (*scratch).as_slice();
                        let mut limit: Option<usize> = file_limit(&(*opts));
                        let mut taken: Bytes = (*out).clone();
                        (*out) = Vec::<u8>::new();
                        let (hh, returned) = (scan_human_block(
                            data,
                            shown,
                            1,
                            &(*opts),
                            &(*engine),
                            limit,
                            taken.clone(),
                        ))?;
                        (*out) = returned.clone();
                        let mut searched: usize =
                            if (hh.matched_lines > 0) && reached_limit(hh.matched_lines, limit) {
                                hh.last_full_end
                            } else {
                                data.len()
                            };
                        Ok(FileHit {
                            matched: (hh.matched_lines > 0),
                            matched_lines: hh.matched_lines,
                            matches: 0,
                            searched: searched,
                            bytes_printed: 0,
                            elapsed_ns: 0,
                        })
                    } else {
                        let mut paint: Paint = make_paint(shown, &(*opts), fcfg.color, fcfg.shape);
                        Ok((search_slice_live(
                            shown,
                            &(*opts),
                            &(*engine),
                            fcfg.color,
                            &((*scratch).as_slice()),
                            BinaryCheck::Checked,
                            &mut (*out),
                            &mut (*ctx),
                            &(paint),
                            fcfg.shape,
                            fcfg.sink_mode,
                        ))?)
                    }
                })
            })() {
                Ok(value) => value,
                Err(Many::Errno(Errno { code: code })) => Err(code),
                Err(Many::NotFound(NotFound {})) => Err(sys::EINVAL),
                Err(e) => unreachable!("{e:?}"),
            };
            WalkFileStep::Done { res: r.clone() }
        }
    }
}

// apps/bgrep/walk/seq.blood:245
pub fn search_walked_direct_reuse(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
    mut shown_buf: &mut Bytes,
    mut opts: &Options,
    mut engine: &Engine,
    mut fcfg: WalkFileCfg,
    mut frag_bytes: &[u8],
    mut scratch: &mut Bytes,
    mut out: &mut Bytes,
    mut ctx: &mut Ctx,
    mut log: &mut FragmentLog,
) -> Result<FileHit, i32> {
    let mut step: WalkFileStep = if !((*opts).search_zip)
        && !((*opts).null_data)
        && !(fcfg.early_64k)
        && is_direct_human(&(*opts), fcfg.color, fcfg.shape)
    {
        match load_walked_in_dir(
            &(*dir),
            &(*names),
            off,
            len,
            &((*shown_buf).as_slice()),
            &(*opts),
            &(*engine),
            fcfg,
            frag_bytes,
            &mut (*scratch),
            &mut (*out),
            &mut (*ctx),
            &mut (*log),
        ) {
            WalkLoaded::Whole => {
                let mut data: &[u8] = (*scratch).as_slice();
                let mut limit: Option<usize> = file_limit(&(*opts));
                let mut res: Result<FileHit, i32> = match (|| -> Result<_, Errno> {
                    Ok({
                        let mut hh: HumanHit = (scan_human_block_reuse(
                            data,
                            &mut (*shown_buf),
                            1,
                            &(*opts),
                            &(*engine),
                            limit,
                            &mut (*out),
                        ))?;
                        let mut searched: usize =
                            if (hh.matched_lines > 0) && reached_limit(hh.matched_lines, limit) {
                                hh.last_full_end
                            } else {
                                data.len()
                            };
                        Ok(FileHit {
                            matched: (hh.matched_lines > 0),
                            matched_lines: hh.matched_lines,
                            matches: 0,
                            searched: searched,
                            bytes_printed: 0,
                            elapsed_ns: 0,
                        })
                    })
                })() {
                    Ok(value) => value,
                    Err(Errno { code: code }) => Err(code),
                };
                WalkFileStep::Done { res: res.clone() }
            }
            WalkLoaded::Step { step: step } => step.clone(),
        }
    } else {
        search_walked_in_dir(
            &(*dir),
            &(*names),
            off,
            len,
            &((*shown_buf).as_slice()),
            &(*opts),
            &(*engine),
            fcfg,
            frag_bytes,
            &mut (*scratch),
            &mut (*out),
            &mut (*ctx),
            &mut (*log),
        )
    };
    match step.clone() {
        WalkFileStep::Done { res: res } => res.clone(),
        WalkFileStep::Huge {
            fd: hfd,
            size: size,
            key: key,
            existing_pos: existing_pos,
        } => finish_walked_huge(
            &((*shown_buf).as_slice()),
            &(*opts),
            &(*engine),
            fcfg,
            frag_bytes,
            hfd.clone(),
            size,
            key,
            existing_pos,
            &mut (*scratch),
            &mut (*out),
            &mut (*ctx),
            &mut (*log),
        ),
    }
}

// apps/bgrep/walk/seq.blood:280
pub fn open_dir_cstr(mut path_cstr: &Bytes, mut follow_final: bool) -> Result<std_os_DirFd, Errno> {
    Ok({
        let mut flen: usize = if ((*path_cstr).len() > 0) {
            ((*path_cstr).len() - 1)
        } else {
            0
        };
        (std_os_DirFd_open_path_bytes(&(&((*path_cstr).as_slice())[0..flen]), follow_final))?
    })
}

// apps/bgrep/walk/seq.blood:293
pub fn follow_ancestor_ids(mut root_path: &[u8]) -> Vec<DevIno> {
    let mut out: Vec<DevIno> = vec![];
    let mut flavor: std_path_PathFlavor = std_path_host_flavor();
    let mut cur: Bytes = path_bytes(root_path);
    if (root_path).is_valid_utf8() {
        let mut text: String = path_lossy(root_path);
        let mut canon: String =
            match (|| -> Result<_, IoError> { Ok({ (std_sys_Fs_resolve(&(text)))? }) })() {
                Ok(value) => value,
                Err(IoError { .. }) => std_path_normalize_in(flavor, text.to_owned()),
            };
        cur = path_bytes((canon).as_bytes());
    };
    let mut chained_cwd: bool = false;
    let mut go: bool = true;
    while go {
        if let Some(id) = (path_dev_ino_bytes(&((cur).as_slice()))) {
            if !(ancestors_contain(&((out).as_slice()), id)) {
                (out).push(id);
            };
        };
        let mut up: Option<Bytes> = parent_path_bytes(&((cur).as_slice()));
        match up.clone() {
            Some(p) => {
                if (((p).len() == 0) || std_bytes_eq(&((p).as_slice()), &((cur).as_slice()))) {
                    go = false;
                } else {
                    cur = p.clone();
                };
            }
            None => {
                let mut under: Option<Bytes> =
                    if (chained_cwd || path_is_abs_bytes(&((cur).as_slice()))) {
                        None
                    } else {
                        chained_cwd = true;
                        cwd_path_bytes()
                    };
                match under.clone() {
                    Some(c) => {
                        if std_bytes_eq(&((c).as_slice()), &((cur).as_slice())) {
                            go = false;
                        } else {
                            cur = c.clone();
                        };
                    }
                    None => go = false,
                };
            }
        };
    }
    out.clone()
}

// apps/bgrep/walk/seq.blood:337
pub fn follow_root_ancestors(mut root_dir: &std_os_DirFd, mut root_path: &[u8]) -> Vec<DevIno> {
    let mut out: Vec<DevIno> = if let Some(id) = (dir_dev_ino(&(*root_dir))) {
        vec![id]
    } else {
        vec![]
    };
    for id in (follow_ancestor_ids(root_path)).iter().cloned() {
        if !(ancestors_contain(&((out).as_slice()), id)) {
            (out).push(id);
        };
    }
    out.clone()
}

// apps/bgrep/walk/seq.blood:345
pub const SEQ_MAX_KEPT_DIRS: usize = 16usize;

// apps/bgrep/walk/seq.blood:347
#[derive(Clone, Debug, PartialEq)]
pub struct SeqFrame {
    pub depth: usize,
    pub rel: Bytes,
    pub path_cstr: Bytes,
    pub names: Bytes,
    pub spans: Vec<walk_RawDirItem>,
    pub next_i: usize,
    pub ig: walk_DirIgnore,
    pub ancestors: Vec<DevIno>,
    pub trust_short: Option<bool>,
    pub kept_fd: i32,
}

// apps/bgrep/walk/seq.blood:360
pub fn close_kept_seq_dirs(mut stack: &mut Vec<SeqFrame>, mut open_dirs: &mut usize) -> () {
    for item in (*stack).iter_mut() {
        let mut raw: i32 = (*item).kept_fd;
        if (raw >= 0i32) {
            (*item).kept_fd = -(1i32);
            std_os_DirFd_close_quiet(std_os_DirFd(Some(std_os_from_raw(raw))));
        };
    }
    (*open_dirs) = 0usize;
}

// apps/bgrep/walk/seq.blood:371
pub fn open_seq_child_dir(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
    mut follow: bool,
) -> Result<std_os_DirFd, i32> {
    match (|| -> Result<_, Errno> {
        Ok({
            if follow {
                Ok(((*dir).open_dir_at_in(&(*names), off, len))?)
            } else {
                Ok(((*dir).open_dir_at_nofollow_in(&(*names), off, len))?)
            }
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => Err(code),
    }
}

// apps/bgrep/walk/seq.blood:378
pub fn open_seq_frame_dir(mut path_cstr: &Bytes, mut follow: bool) -> Result<std_os_DirFd, i32> {
    match (|| -> Result<_, Errno> { Ok({ Ok((open_dir_cstr(&(*path_cstr), follow))?) }) })() {
        Ok(value) => value,
        Err(Errno { code: code }) => Err(code),
    }
}

// apps/bgrep/walk/seq.blood:382
pub fn seq_search_dir_fd(
    mut root_path: &[u8],
    mut shown_prefix: &[u8],
    mut root_dir: std_os_DirFd,
    mut root_ig: &walk_RootIgnore,
    mut root_dig: walk_DirIgnore,
    mut root_errors: &[String],
    mut root_names: Bytes,
    mut root_spans: Vec<walk_RawDirItem>,
    mut excludes: &[walk_Glob],
    mut opts: &Options,
    mut engine: &Engine,
    mut scfg: SeqCfg,
    mut frag_bytes: &[u8],
    mut totals: &mut Totals,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<ParDirOutcome, Errno> {
    Ok({
        let mut matched: bool = false;
        let mut had_error: bool = false;
        for bad in (root_errors).iter().cloned() {
            had_error = true;
            if !((*opts).no_messages) {
                std_sys_Stdio_eprintln(fmt_walk_err(&(bad)));
            };
        }
        let mut shape: Shape = file_shape(&(*opts));
        let mut fcfg: WalkFileCfg = WalkFileCfg {
            color: scfg.color,
            shape: shape,
            early_64k: is_early_stream(&(*opts), shape),
            sink_mode: scfg.sink_mode,
            allow_mmap: (*opts).walk_mmap,
            expect_reg: false,
            trust_short: false,
        };
        let mut lcfg: ListCfg = ListCfg {
            has_excludes: (excludes.len() > 0),
            sort_entries: scfg.sort_entries,
        };
        let mut has_glob_or_exc: bool = ((((*opts).globs).len() > 0) || ((excludes).len() > 0));
        let mut has_pos_glob: bool =
            ((((*opts).globs).len() > 0) && walk_has_positive_glob(&(((*opts).globs).as_slice())));
        let mut no_entry_filters: bool = ((((!(has_glob_or_exc) && !((*opts).types.has_inc))
            && !((*opts).types.has_exc))
            && (*opts).no_ignore)
            && !(walk_Ignore_has_any_rules(&((*root_ig).custom))));
        let mut glob_prefix: Bytes = if has_glob_or_exc {
            glob_prefix_bytes_for(shown_prefix)
        } else {
            Vec::<u8>::new()
        };
        let mut need_path: bool = !((*opts).quiet && !((*opts).json));
        let mut is_files_mode: bool = matches!((*opts).mode, Mode::Files);
        let mut plain_files: bool =
            ((is_files_mode && !(scfg.color)) && (matches!((*opts).path_separator, None)));
        let mut files_term: u8 = if (*opts).null_sep { 0u8 } else { NL };
        let mut shown_buf: Bytes = Vec::<u8>::new();
        let mut dent_buf: Bytes = Vec::<u8>::new();
        let mut ig_scratch: walk_EntryScratch = walk_EntryScratch_new();
        let mut glob_scratch: walk_EntryScratch = walk_EntryScratch_new();
        let mut log = FragmentLog {
            rows: Vec::<u8>::new(),
            dir_rows: Vec::<u8>::new(),
            dirty: false,
        };
        let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
        let mut root_anc: Vec<DevIno> = if (*opts).follow {
            follow_root_ancestors(&(root_dir), root_path)
        } else {
            vec![]
        };
        let mut stack: Vec<SeqFrame> = vec![SeqFrame {
            depth: 0,
            rel: Vec::<u8>::new(),
            path_cstr: make_cstr_bytes(root_path),
            names: root_names.clone(),
            spans: root_spans.clone(),
            next_i: 0,
            ig: root_dig.clone(),
            ancestors: root_anc.clone(),
            trust_short: None,
            kept_fd: -(1i32),
        }];
        // Blood defers closing retained parent descriptors on every exit.
        let mut stack = scopeguard::guard(stack, |mut frames| {
            let mut remaining = 0;
            close_kept_seq_dirs(&mut frames, &mut remaining);
        });
        let mut open_dirs: usize = 0usize;

        let mut rem_dir: Option<std_os_DirFd> = {
            let mut cur_pre: Option<std_os_DirFd> = Some(root_dir.clone());
            loop {
                let mut fr: SeqFrame = match (|| -> Result<_, NotFound> {
                    Ok({ ((stack).pop().ok_or(NotFound {}))? })
                })() {
                    Ok(value) => value,
                    Err(NotFound {}) => break cur_pre.clone(),
                };
                let mut kept_raw: i32 = fr.kept_fd;
                fr.kept_fd = -(1i32);
                if (kept_raw >= 0i32) {
                    open_dirs -= 1usize;
                };
                let mut dir_res: Result<std_os_DirFd, i32> = match cur_pre.clone() {
                    Some(d) => {
                        if (kept_raw >= 0i32) {
                            std_os_DirFd_close_quiet(std_os_DirFd(Some(std_os_from_raw(kept_raw))));
                        };
                        Ok(d.clone())
                    }
                    None => {
                        if (kept_raw >= 0i32) {
                            Ok(std_os_DirFd(Some(std_os_from_raw(kept_raw))))
                        } else {
                            match open_seq_frame_dir(
                                &(fr.path_cstr),
                                (((fr.rel).len() == 0) || (*opts).follow),
                            ) {
                                Err(code) => {
                                    if (code == sys::EMFILE) && (open_dirs > 0usize) {
                                        close_kept_seq_dirs(&mut (stack), &mut (open_dirs));
                                        open_seq_frame_dir(
                                            &(fr.path_cstr),
                                            (((fr.rel).len() == 0) || (*opts).follow),
                                        )
                                    } else {
                                        Err(code)
                                    }
                                }
                                Ok(d) => Ok(d.clone()),
                            }
                        }
                    }
                };
                let mut dir: std_os_DirFd = match dir_res.clone() {
                    Ok(d) => d.clone(),
                    Err(code) => {
                        had_error = true;
                        if !((*opts).no_messages) {
                            std_sys_Stdio_eprintln(fmt_errno_msg(
                                (join_root_rel(root_path, &((fr.rel).as_slice()))).as_bytes(),
                                code,
                            ));
                        };
                        {
                            (cur_pre) = (None);
                            continue;
                        }
                    }
                };
                let mut glob_parent: Bytes = if has_glob_or_exc {
                    make_glob_parent_bytes(&((glob_prefix).as_slice()), &((fr.rel).as_slice()))
                } else {
                    Vec::<u8>::new()
                };
                if (need_path || (is_files_mode && !((*opts).quiet))) {
                    format_shown_dir_into(&mut (shown_buf), shown_prefix, &((fr.rel).as_slice()));
                } else {
                    (shown_buf).clear();
                };
                let mut dir_shown_len: usize = (shown_buf).len();
                let mut saved_parent_fd: i32 = -(1i32);
                let mut next_pre: Option<std_os_DirFd> = {
                    {
                        loop {
                            if (fr.next_i >= (fr.spans).len()) {
                                break None;
                            };
                            let mut sp: walk_RawDirItem = (fr.spans)[fr.next_i];
                            fr.next_i += 1;
                            let mut off: usize = (sp.off as usize);
                            let mut len: usize = (sp.len as usize);
                            let mut is_dir: bool = matches!(sp.kind, std_sys_FileKind::Dir);
                            let mut is_broken_sym: bool =
                                ((*opts).follow && (matches!(sp.kind, std_sys_FileKind::Symlink)));
                            let mut keep: bool = if no_entry_filters {
                                ((*opts).hidden
                                    || !(sp.hidden
                                        || ((len > 0) && (((fr.names).as_slice())[off] == b'.'))))
                            } else {
                                keep_dir_entry_with(
                                    &(*opts),
                                    &(excludes),
                                    &(*root_ig),
                                    &(fr.ig),
                                    &((glob_parent).as_slice()),
                                    &((fr.rel).as_slice()),
                                    &(&((fr.names).as_slice())[off..(off + len)]),
                                    sp,
                                    has_pos_glob,
                                    &mut (ig_scratch),
                                    &mut (glob_scratch),
                                )
                            };
                            if !(keep) {
                                continue;
                            };
                            if is_broken_sym {
                                had_error = true;
                                if !((*opts).no_messages) {
                                    let mut eshown: Bytes = format_shown_leaf(
                                        shown_prefix,
                                        &((fr.rel).as_slice()),
                                        &(&((fr.names).as_slice())[off..(off + len)]),
                                        true,
                                    );
                                    let mut code: i32 =
                                        broken_symlink_errno(&(dir), &(fr.names), off, len);
                                    std_sys_Stdio_eprintln(fmt_errno_msg(
                                        &((eshown).as_slice()),
                                        code,
                                    ));
                                };
                                continue;
                            };
                            if is_dir {
                                if !(can_descend_depth(&(*opts), fr.depth)) {
                                    continue;
                                };
                                if one_fs_crosses(&(*opts), &(dir), &(fr.names), off, len) {
                                    continue;
                                };
                                let mut lf: &[u8] = (&((fr.names).as_slice())[off..(off + len)]);
                                let (crel, ccstr) = (
                                    join_rel_bytes(&((fr.rel).as_slice()), lf),
                                    walk_join_path_cstr(&(fr.path_cstr), lf),
                                );
                                let mut opened_c: Result<std_os_DirFd, i32> =
                                    match open_seq_child_dir(
                                        &(dir),
                                        &(fr.names),
                                        off,
                                        len,
                                        (*opts).follow,
                                    ) {
                                        Err(code) => {
                                            if (code == sys::EMFILE) && (open_dirs > 0usize) {
                                                close_kept_seq_dirs(&mut (stack), &mut (open_dirs));
                                                open_seq_child_dir(
                                                    &(dir),
                                                    &(fr.names),
                                                    off,
                                                    len,
                                                    (*opts).follow,
                                                )
                                            } else {
                                                Err(code)
                                            }
                                        }
                                        Ok(d) => Ok(d.clone()),
                                    };
                                match opened_c.clone() {
                                    Err(code) => {
                                        had_error = true;
                                        if !((*opts).no_messages) {
                                            std_sys_Stdio_eprintln(fmt_errno_msg(
                                                (join_root_rel(root_path, &((crel).as_slice())))
                                                    .as_bytes(),
                                                code,
                                            ));
                                        };
                                    }
                                    Ok(cdir) => {
                                        let mut canc: Vec<DevIno> = vec![];
                                        if (*opts).follow {
                                            if let Some(cid) = (dir_dev_ino(&(cdir))) {
                                                if ancestors_contain(
                                                    &((fr.ancestors).as_slice()),
                                                    cid,
                                                ) {
                                                    std_os_DirFd_close_quiet(cdir.clone());
                                                    had_error = true;
                                                    if !((*opts).no_messages) {
                                                        std_sys_Stdio_eprintln(fmt_loop_msg(
                                                            (join_root_rel(
                                                                root_path,
                                                                &((crel).as_slice()),
                                                            ))
                                                            .as_bytes(),
                                                        ));
                                                    };
                                                    continue;
                                                };
                                                canc = (fr.ancestors).clone();
                                                (canc).push(cid);
                                            } else {
                                                canc = (fr.ancestors).clone();
                                            };
                                        };
                                        let mut cnames: Bytes = Vec::<u8>::new();
                                        let mut cspans: Vec<walk_RawDirItem> = vec![];
                                        let mut dots_res: Result<walk_DirMeta, i32> =
                                            match (|| -> Result<_, Errno> {
                                                Ok({
                                                    Ok((bgrep_list_dir_raw(
                                                        &(cdir),
                                                        &(*opts),
                                                        lcfg,
                                                        &mut (dent_buf),
                                                        &mut (cnames),
                                                        &mut (cspans),
                                                    ))?)
                                                })
                                            })() {
                                                Ok(value) => value,
                                                Err(Errno { code: code }) => Err(code),
                                            };
                                        match dots_res.clone() {
                                            Err(code) => {
                                                std_os_DirFd_close_quiet(cdir.clone());
                                                had_error = true;
                                                if !((*opts).no_messages) {
                                                    std_sys_Stdio_eprintln(fmt_errno_msg(
                                                        (join_root_rel(
                                                            root_path,
                                                            &((crel).as_slice()),
                                                        ))
                                                        .as_bytes(),
                                                        code,
                                                    ));
                                                };
                                            }
                                            Ok(cdots) => {
                                                let mut cig: walk_DirIgnore =
                                                    walk_DirIgnore_clone_state(&(fr.ig));
                                                if !((*opts).no_ignore) {
                                                    let mut may_open_ig: bool =
                                                        ((((matches!(cdots.local_git, Some(_)))
                                                            || cdots.has_gitignore)
                                                            || cdots.has_ignore)
                                                            || cdots.has_rgignore);
                                                    if may_open_ig && (open_dirs > 0usize) {
                                                        close_kept_seq_dirs(
                                                            &mut (stack),
                                                            &mut (open_dirs),
                                                        );
                                                    };
                                                    let mut werrs: Vec<String> = vec![];
                                                    let mut cdisp: Bytes = join_root_rel_bytes(
                                                        root_path,
                                                        &((crel).as_slice()),
                                                    );
                                                    let _ = walk_DirIgnore_extend_in_dir_options(
                                                        &mut (cig),
                                                        &(cdir),
                                                        &((cdisp).as_slice()),
                                                        &((crel).as_slice()),
                                                        cdots,
                                                        gitignore_policy(&(*opts)),
                                                        ignore_opts(&(*opts)),
                                                        &mut (werrs),
                                                    );
                                                    resolve_walk_errors(&mut (werrs));
                                                    for bad in (werrs).iter().cloned() {
                                                        had_error = true;
                                                        if !((*opts).no_messages) {
                                                            std_sys_Stdio_eprintln(fmt_walk_err(
                                                                &(bad),
                                                            ));
                                                        };
                                                    }
                                                };
                                                let mut cdepth: usize = (fr.depth + 1);
                                                if (fr.next_i < (fr.spans).len()) {
                                                    if !((*opts).search_zip)
                                                        && (open_dirs < SEQ_MAX_KEPT_DIRS)
                                                    {
                                                        saved_parent_fd =
                                                            std_os_into_raw(dir.borrow());
                                                        fr.kept_fd = saved_parent_fd;
                                                        open_dirs += 1usize;
                                                    };
                                                    (stack).push(fr.clone());
                                                };
                                                (stack).push(SeqFrame {
                                                    depth: cdepth,
                                                    rel: crel.clone(),
                                                    path_cstr: ccstr.clone(),
                                                    names: cnames.clone(),
                                                    spans: cspans.clone(),
                                                    next_i: 0,
                                                    ig: cig.clone(),
                                                    ancestors: canc.clone(),
                                                    trust_short: None,
                                                    kept_fd: -(1i32),
                                                });
                                                break Some(cdir.clone());
                                            }
                                        };
                                    }
                                };
                            } else if file_exceeds_max_size(&(dir), &(fr.names), off, len, &(*opts))
                            {
                                continue;
                            } else if is_files_mode {
                                if !((*opts).quiet) {
                                    (shown_buf).truncate(dir_shown_len);
                                    (shown_buf).extend_from_slice(
                                        &(&((fr.names).as_slice())[off..(off + len)]),
                                    );
                                    if plain_files {
                                        (shown_buf).push(files_term);
                                        (*sink).extend_from_slice(&((shown_buf).as_slice()));
                                    } else {
                                        push_path(
                                            &mut (*sink),
                                            &((shown_buf).as_slice()),
                                            &(*opts),
                                            scfg.color,
                                        );
                                    };
                                };
                                matched = true;
                                if Options_stop_on_match(&(*opts)) {
                                    close_kept_seq_dirs(&mut (stack), &mut (open_dirs));
                                    (stack).clear();
                                    break None;
                                };
                                if should_flush(scfg.sink_mode, (*sink).len()) {
                                    (flush(&mut (*sink)))?;
                                };
                            } else {
                                (shown_buf).truncate(dir_shown_len);
                                if need_path {
                                    (shown_buf).extend_from_slice(
                                        &(&((fr.names).as_slice())[off..(off + len)]),
                                    );
                                };
                                let mut cur_ts: Option<bool> = fr.trust_short;
                                let mut trust_short: bool = match cur_ts {
                                    Some(v) => v,
                                    None => {
                                        let mut v: bool =
                                            lean_trusts_short_eof(&(dir), (*opts).follow);
                                        fr.trust_short = Some(v);
                                        v
                                    }
                                };
                                let mut fcfg_file: WalkFileCfg = WalkFileCfg {
                                    expect_reg: matches!(sp.kind, std_sys_FileKind::File),
                                    trust_short: trust_short,
                                    ..fcfg
                                };
                                let mut file_res: Result<FileHit, i32> =
                                    match search_walked_direct_reuse(
                                        &(dir),
                                        &(fr.names),
                                        off,
                                        len,
                                        &mut (shown_buf),
                                        &(*opts),
                                        &(*engine),
                                        fcfg_file,
                                        frag_bytes,
                                        &mut (scratch),
                                        &mut (*sink),
                                        &mut (*ctx),
                                        &mut (log),
                                    ) {
                                        Err(code) => {
                                            if (code == sys::EMFILE) && (open_dirs > 0usize) {
                                                close_kept_seq_dirs(&mut (stack), &mut (open_dirs));
                                                (shown_buf).truncate(dir_shown_len);
                                                if need_path {
                                                    (shown_buf).extend_from_slice(
                                                        &(&((fr.names).as_slice())
                                                            [off..(off + len)]),
                                                    );
                                                };
                                                search_walked_direct_reuse(
                                                    &(dir),
                                                    &(fr.names),
                                                    off,
                                                    len,
                                                    &mut (shown_buf),
                                                    &(*opts),
                                                    &(*engine),
                                                    fcfg_file,
                                                    frag_bytes,
                                                    &mut (scratch),
                                                    &mut (*sink),
                                                    &mut (*ctx),
                                                    &mut (log),
                                                )
                                            } else {
                                                Err(code)
                                            }
                                        }
                                        Ok(hit) => Ok(hit),
                                    };
                                match file_res.clone() {
                                    Err(code) => {
                                        if (code == sys::EPIPE) {
                                            return Err(Errno { code: code });
                                        };
                                        had_error = true;
                                        if !((*opts).no_messages) {
                                            if need_path && ((shown_buf).len() > 0) {
                                                std_sys_Stdio_eprintln(fmt_errno_msg(
                                                    &((shown_buf).as_slice()),
                                                    code,
                                                ));
                                            } else {
                                                let mut eshown: Bytes = format_shown_leaf(
                                                    shown_prefix,
                                                    &((fr.rel).as_slice()),
                                                    &(&((fr.names).as_slice())[off..(off + len)]),
                                                    true,
                                                );
                                                std_sys_Stdio_eprintln(fmt_errno_msg(
                                                    &((eshown).as_slice()),
                                                    code,
                                                ));
                                            };
                                        };
                                    }
                                    Ok(hit) => {
                                        if record_hit(&mut (*totals), hit) {
                                            matched = true;
                                            if Options_stop_on_match(&(*opts)) {
                                                close_kept_seq_dirs(&mut (stack), &mut (open_dirs));
                                                (stack).clear();
                                                break None;
                                            };
                                        };
                                    }
                                };
                                shrink_scratch_if_large(&mut (scratch));
                                if should_flush(scfg.sink_mode, (*sink).len()) {
                                    (flush(&mut (*sink)))?;
                                };
                            };
                        }
                    }
                };
                {
                    (cur_pre) = (next_pre.clone());
                    continue;
                };
            }
        };
        match rem_dir.clone() {
            Some(d) => std_os_DirFd_close_quiet(d.clone()),
            None => (),
        };
        if !(matches!(scfg.sink_mode, SinkMode::Buffer)) && ((*sink).len() > 0) {
            (flush(&mut (*sink)))?;
        };
        if let Some(c) = ((*opts).fragments.clone()) {
            save_fragments(&(c), frag_bytes, &(log));
        };
        ParDirOutcome {
            matched: matched,
            had_error: had_error,
            peak_buffered_bytes: 0,
        }
    })
}
