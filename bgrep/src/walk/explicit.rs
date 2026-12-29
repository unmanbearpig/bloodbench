// Ported from apps/bgrep/walk/explicit.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/walk/explicit.blood:7
pub const EXPLICIT_PAR_MIN_ROOTS: usize = 16usize;

// apps/bgrep/walk/explicit.blood:8
pub const EXPLICIT_PAR_MAX_BYTES: usize = 2_097_152usize;

// apps/bgrep/walk/explicit.blood:9
pub const EXPLICIT_PAR_LINES_MAX_BYTES: usize = 131_072usize;

// apps/bgrep/walk/explicit.blood:10
pub const EXPLICIT_PAR_LINES_MAX_OUT: usize = 1_048_576usize;

// apps/bgrep/walk/explicit.blood:12
#[derive(Clone, Debug, PartialEq)]
pub struct ExplicitErr {
    pub path: Bytes,
    pub code: i32,
}

// apps/bgrep/walk/explicit.blood:17
#[derive(Clone, Debug, PartialEq)]
pub struct ExplicitWorkerOut {
    pub totals: Totals,
    pub matched: bool,
    pub had_error: bool,
    pub buf_out: Bytes,
    pub dir_idxs: Vec<usize>,
    pub serial_idxs: Vec<usize>,
    pub errs: Vec<ExplicitErr>,
}

// apps/bgrep/walk/explicit.blood:27
pub fn can_par_explicit_roots(
    mut opts: &Options,
    mut color: bool,
    mut workers: usize,
    mut sink_mode: SinkMode,
) -> bool {
    (((((((((((!(Options_is_sorted(&(*opts))) && (workers > 1usize))
        && (((*opts).roots).len() >= EXPLICIT_PAR_MIN_ROOTS))
        && !(matches!((*opts).mode, Mode::Files)))
        && !(matches!(sink_mode, SinkMode::LineFlush)))
        && !(Options_stop_on_match(&(*opts))))
        && !((*opts).heading))
        && !((*opts).search_zip))
        && !((*opts).null_data))
        && ((*opts).field_sep.len() <= 8usize))
        && ((*opts).field_context_sep.len() <= 8usize))
        && (is_count_only(&(*opts)) || is_direct_human(&(*opts), color, file_shape(&(*opts)))))
}

// apps/bgrep/walk/explicit.blood:35
pub fn make_explicit_worker_opts(mut opts: &Options) -> Options {
    let mut w_opts: Options = copy_options(&(*opts));
    w_opts.threads = 1usize;
    w_opts.roots = vec![];
    w_opts.clone()
}

// apps/bgrep/walk/explicit.blood:42
pub fn flush_worker_sink(
    mut local_sink: &mut Bytes,
    mut stop_flag: &std_sync_Atomic<usize>,
    mut out_mx: &std_sync_Mutex<i32>,
) -> bool {
    if ((*local_sink).len() == 0usize) {
        return false;
    };
    let mut stop: bool = (*out_mx).with_try(|first_err| {
        if ((*first_err) != 0i32) {
            return true;
        };
        match (|| -> Result<_, Errno> {
            Ok({
                (flush(&mut (*local_sink)))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => {
                (*first_err) = code;
                true
            }
        }
    });
    (*local_sink).clear();
    if stop {
        (*stop_flag).store(1usize, std_sync_Ordering::Release);
    };
    stop
}

// apps/bgrep/walk/explicit.blood:53
pub fn run_explicit_worker(
    mut roots: &[Bytes],
    mut w_opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut sink_mode: SinkMode,
    mut batch: usize,
    mut next_idx: &std_sync_Atomic<usize>,
    mut stop_flag: &std_sync_Atomic<usize>,
    mut out_mx: &std_sync_Mutex<i32>,
) -> ExplicitWorkerOut {
    let mut is_buffered: bool = matches!(sink_mode, SinkMode::Buffer);
    let mut is_count: bool = is_count_only(&(*w_opts));
    let mut scratch: Bytes = Vec::<u8>::new();
    let mut local_sink: Bytes =
        Vec::<u8>::with_capacity(if is_buffered { 4096usize } else { OUT_CHUNK });
    let mut ctx: Ctx = Ctx_new(0usize, 0usize);
    let mut w_totals: Totals = Totals {
        searches: 0,
        matched_files: 0,
        bytes: 0,
        lines: 0,
        matches: 0,
        bytes_printed: 0,
        elapsed_ns: 0,
    };
    let mut matched: bool = false;
    let mut had_error: bool = false;
    let mut dir_idxs: Vec<usize> = vec![];
    let mut serial_idxs: Vec<usize> = vec![];
    let mut errs: Vec<ExplicitErr> = vec![];
    let mut st: std_sys_CStat = std_sys_zero_stat();
    {
        loop {
            if ((*stop_flag).load(std_sync_Ordering::Acquire) != 0usize) {
                break;
            };
            let mut lo: usize = (*next_idx).fetch_add(batch, std_sync_Ordering::AcqRel);
            if (lo >= roots.len()) {
                break;
            };
            let mut hi: usize = if ((roots.len() - lo) < batch) {
                roots.len()
            } else {
                (lo + batch)
            };
            for ri in lo..hi {
                if ((*stop_flag).load(std_sync_Ordering::Acquire) != 0usize) {
                    break;
                };
                let mut rv: &[u8] = ((roots)[ri]).as_slice();
                let mut st_res: Result<i64, i32> = match (|| -> Result<_, Errno> {
                    Ok({
                        let _ = (stat_of(rv, &mut (st)))?;
                        Ok(std_sys_stat_size(st))
                    })
                })() {
                    Ok(value) => value,
                    Err(Errno { code: code }) => Err(code),
                };
                match st_res.clone() {
                    Err(code) => {
                        had_error = true;
                        if !((*w_opts).no_messages) {
                            (errs).push(ExplicitErr {
                                path: ((roots)[ri]).clone(),
                                code: code,
                            });
                        };
                    }
                    Ok(fsize_i) => {
                        let mut kind: u16 = (std_sys_stat_mode(st) & 0xF000u16);
                        let mut fsize: usize = if (fsize_i < 0i64) {
                            (EXPLICIT_PAR_MAX_BYTES + 1usize)
                        } else {
                            (fsize_i as usize)
                        };
                        if (kind == 0x4000u16) {
                            (dir_idxs).push(ri);
                        } else if (((kind != 0x8000u16) || (fsize > EXPLICIT_PAR_MAX_BYTES))
                            || (!(is_count)
                                && (((fsize > EXPLICIT_PAR_LINES_MAX_BYTES)
                                    || (rv.len() > 4096usize))
                                    || ((fsize * (rv.len() + 64usize))
                                        > EXPLICIT_PAR_LINES_MAX_OUT))))
                        {
                            (serial_idxs).push(ri);
                        } else {
                            let mut sres: Result<Option<FileHit>, i32> =
                                match (|| -> Result<_, Many> {
                                    Ok({
                                        Ok(Some(
                                            (search_file(
                                                rv,
                                                &(*w_opts),
                                                &(*e),
                                                color,
                                                PathOrigin::Explicit,
                                                &mut (scratch),
                                                &mut (local_sink),
                                                &mut (ctx),
                                                SinkMode::Buffer,
                                            ))?,
                                        ))
                                    })
                                })() {
                                    Ok(value) => value,
                                    Err(Many::Errno(Errno { code: code })) => Err(code),
                                    Err(Many::NotFound(NotFound { .. })) => Err(sys::EINVAL),
                                    Err(e) => unreachable!("{e:?}"),
                                };
                            match sres.clone() {
                                Ok(Some(hit)) => {
                                    if record_hit(&mut (w_totals), hit) {
                                        matched = true;
                                    }
                                }
                                Ok(None) => (),
                                Err(code) => {
                                    if (code == sys::EPIPE) {
                                        (*stop_flag).store(1usize, std_sync_Ordering::Release);
                                        (*out_mx).with(|first_err| {
                                            if ((*first_err) == 0i32) {
                                                (*first_err) = code
                                            }
                                        });
                                        break;
                                    } else {
                                        had_error = true;
                                        if !((*w_opts).no_messages) {
                                            (errs).push(ExplicitErr {
                                                path: ((roots)[ri]).clone(),
                                                code: code,
                                            });
                                        };
                                    }
                                }
                            };
                            if !(is_buffered)
                                && ((local_sink).len() >= OUT_CHUNK)
                                && flush_worker_sink(&mut (local_sink), &(*stop_flag), &(*out_mx))
                            {
                                break;
                            };
                        };
                    }
                };
            }
        }
    };
    if !(is_buffered) {
        if ((*stop_flag).load(std_sync_Ordering::Acquire) == 0usize) {
            let _ = flush_worker_sink(&mut (local_sink), &(*stop_flag), &(*out_mx));
        } else {
            (local_sink).clear();
        };
    };
    ExplicitWorkerOut {
        totals: w_totals,
        matched: matched,
        had_error: had_error,
        buf_out: local_sink.clone(),
        dir_idxs: dir_idxs.clone(),
        serial_idxs: serial_idxs.clone(),
        errs: errs.clone(),
    }
}

// apps/bgrep/walk/explicit.blood:135
pub fn par_search_explicit_roots(
    mut roots: &[Bytes],
    mut w_opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut workers: usize,
    mut sink_mode: SinkMode,
    mut totals: &mut Totals,
    mut status: &mut RunResult,
    mut sink: &mut Bytes,
) -> Result<(Vec<usize>, Vec<usize>), Errno> {
    Ok({
        if !(matches!(sink_mode, SinkMode::Buffer)) && ((*sink).len() > 0usize) {
            (flush(&mut (*sink)))?;
        };
        let mut plan: walk_FdPlan =
            walk_compute_fd_plan(if (std_os_target_os() == 1u8) && (workers > 8usize) {
                8usize
            } else {
                workers
            });
        let mut w: usize = if (plan.workers > roots.len()) {
            roots.len()
        } else if (plan.workers < 1usize) {
            1usize
        } else {
            plan.workers
        };
        let mut batch: usize = if (roots.len() < (w * 32usize)) {
            let mut b: usize = (((roots.len() + w) - 1usize) / w);
            if (b < 4usize) { 4usize } else { b }
        } else {
            32usize
        };
        let mut next_idx: std_sync_Atomic<usize> = std_sync_Atomic_new(0usize);
        let mut stop_flag: std_sync_Atomic<usize> = std_sync_Atomic_new(0usize);
        let mut out_mx: std_sync_Mutex<i32> = std_sync_Mutex_new(0i32);
        let mut outs: Vec<ExplicitWorkerOut> = std_tasks_run_workers(w, |_wi| {
            run_explicit_worker(
                &(roots),
                &(*w_opts),
                &(*e),
                color,
                sink_mode,
                batch,
                &(next_idx),
                &(stop_flag),
                &(out_mx),
            )
        });
        let _ = std_sync_Atomic_into_inner(next_idx.clone());
        let _ = std_sync_Atomic_into_inner(stop_flag.clone());
        let mut first_err: i32 = std_sync_Mutex_into_inner(out_mx.clone());
        let mut all_dirs: Vec<usize> = vec![];
        let mut all_serial: Vec<usize> = vec![];
        for item in (outs).iter().cloned() {
            let ExplicitWorkerOut {
                totals: wt,
                matched: matched,
                had_error: had_error,
                buf_out: buf_out,
                dir_idxs: dir_idxs,
                serial_idxs: serial_idxs,
                errs: errs,
            } = item.clone();
            Totals_add(&mut (*totals), wt);
            if matched {
                (*status).matched = true;
            };
            if had_error {
                (*status).had_error = true;
            };
            if (matches!(sink_mode, SinkMode::Buffer)) && ((buf_out).len() > 0usize) {
                (*sink).extend_from_slice(&((buf_out).as_slice()));
            };
            for di in (dir_idxs).iter().cloned() {
                (all_dirs).push(di);
            }
            for si in (serial_idxs).iter().cloned() {
                (all_serial).push(si);
            }
            if !((*w_opts).no_messages) {
                for err in (errs).iter().cloned() {
                    std_sys_Stdio_eprintln(fmt_errno_msg(&((err.path).as_slice()), err.code));
                }
            };
        }
        (all_dirs).sort();
        (all_serial).sort();
        if (first_err != 0i32) {
            return Err(Errno { code: first_err });
        };
        (all_dirs.clone(), all_serial.clone())
    })
}

// apps/bgrep/walk/explicit.blood:180
pub fn drain_explicit_deferred(
    mut slice: &[Bytes],
    mut dir_idxs: &[usize],
    mut serial_idxs: &[usize],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut workers: usize,
    mut sink_mode: SinkMode,
    mut totals: &mut Totals,
    mut status: &mut RunResult,
    mut scratch: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<(), Many> {
    Ok({
        let mut pending_dirs: Vec<Bytes> = vec![];
        let mut di: usize = 0usize;
        let mut si: usize = 0usize;
        while ((di < dir_idxs.len()) || (si < serial_idxs.len())) {
            if (di < dir_idxs.len())
                && ((si >= serial_idxs.len()) || ((dir_idxs)[di] < (serial_idxs)[si]))
            {
                (pending_dirs).push(((slice)[(dir_idxs)[di]]).clone());
                di += 1usize;
            } else {
                if ((pending_dirs).len() > 0usize) {
                    let mut dir_out: ParDirOutcome = (par_search_dirs_unsorted(
                        &((pending_dirs).as_slice()),
                        RootPrefix::Keep,
                        &(*opts),
                        &(*e),
                        color,
                        workers,
                        sink_mode,
                        &mut (*totals),
                        &mut (*sink),
                        &mut (*ctx),
                    ))?;
                    (pending_dirs).clear();
                    if dir_out.had_error {
                        (*status).had_error = true;
                    };
                    if dir_out.matched {
                        (*status).matched = true;
                    };
                };
                if (search_one_seq(
                    &(((slice)[(serial_idxs)[si]]).as_slice()),
                    &(*opts),
                    &(*e),
                    color,
                    PathOrigin::Explicit,
                    &mut (*totals),
                    &mut (*status),
                    &mut (*scratch),
                    &mut (*sink),
                    &mut (*ctx),
                    sink_mode,
                ))? {
                    (*status).matched = true;
                };
                if should_flush(sink_mode, (*sink).len()) {
                    (flush(&mut (*sink)))?;
                };
                si += 1usize;
            };
        }
        if ((pending_dirs).len() > 0usize) {
            let mut dir_out: ParDirOutcome = (par_search_dirs_unsorted(
                &((pending_dirs).as_slice()),
                RootPrefix::Keep,
                &(*opts),
                &(*e),
                color,
                workers,
                sink_mode,
                &mut (*totals),
                &mut (*sink),
                &mut (*ctx),
            ))?;
            if dir_out.had_error {
                (*status).had_error = true;
            };
            if dir_out.matched {
                (*status).matched = true;
            };
        };
    })
}
