// Ported from apps/bgrep/walk/par_sched.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/walk/par_sched.blood:6
pub fn par_search_dir_with_caps(
    mut root_path: &[u8],
    mut prefix_mode: RootPrefix,
    mut global_ignore: &Option<String>,
    mut excludes: &[walk_Glob],
    mut opts: &Options,
    mut engine: &Engine,
    mut color: bool,
    mut workers: usize,
    mut raw_caps: ReorderCaps,
    mut sink_mode: SinkMode,
    mut totals: &mut Totals,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<ParDirOutcome, Errno> {
    Ok({
        (par_search_dir_inner(
            root_path,
            prefix_mode,
            &(*global_ignore),
            &(excludes),
            &(*opts),
            &(*engine),
            color,
            workers,
            raw_caps,
            sink_mode,
            b"",
            &mut (*totals),
            &mut (*sink),
            &mut (*ctx),
        ))?
    })
}

// apps/bgrep/walk/par_sched.blood:14
pub fn par_search_dir_inner(
    mut root_path: &[u8],
    mut prefix_mode: RootPrefix,
    mut global_ignore: &Option<String>,
    mut excludes: &[walk_Glob],
    mut opts: &Options,
    mut engine: &Engine,
    mut color: bool,
    mut workers: usize,
    mut raw_caps: ReorderCaps,
    mut sink_mode: SinkMode,
    mut frag_bytes: &[u8],
    mut totals: &mut Totals,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<ParDirOutcome, Errno> {
    Ok({
        if let Some(md) = ((*opts).max_depth)
            && (md == 0)
        {
            return Ok(ParDirOutcome {
                matched: false,
                had_error: false,
                peak_buffered_bytes: 0,
            });
        };
        let mut caps: ReorderCaps = sanitize_caps(raw_caps);
        let mut plan: walk_FdPlan = walk_compute_fd_plan(if (workers <= 1) { 1 } else { workers });
        if !(matches!(sink_mode, SinkMode::Buffer)) && ((*sink).len() > 0) {
            (flush(&mut (*sink)))?;
        };
        let mut shown_prefix: Bytes = make_shown_prefix_bytes(root_path, prefix_mode);
        let mut sort_entries: bool =
            (Options_is_sorted(&(*opts)) && !(Options_stop_on_match(&(*opts))));
        if !(Options_is_sorted(&(*opts)))
            && (plan.workers > 1)
            && (*opts).no_ignore
            && (((*opts).ignore_files).len() == 0)
            && !((*opts).follow)
            && (matches!((*opts).max_filesize, None))
            && (excludes.len() == 0)
            && (((*opts).globs).len() == 0)
            && (matches!((*opts).max_depth, None))
            && (matches!((*opts).fragments, None))
            && !((*opts).search_zip)
            && !((*opts).null_data)
            && !((*opts).one_file_system)
            && !((*opts).types.has_inc)
            && !((*opts).types.has_exc)
            && is_direct_human(&(*opts), color, file_shape(&(*opts)))
        {
            let mut cap: usize = if (caps.flush_bytes < OUT_CHUNK) {
                caps.flush_bytes
            } else {
                OUT_CHUNK
            };
            let mut empty_ig: walk_RootIgnore = walk_RootIgnore_empty();
            let mut empty_dig: walk_DirIgnore = walk_DirIgnore_root(false);
            return Ok((par_walk_direct_unsorted(
                root_path,
                &((shown_prefix).as_slice()),
                &(empty_ig),
                empty_dig.clone(),
                &(*opts),
                &(*engine),
                color,
                plan.workers,
                cap,
                sink_mode,
                false,
                &mut (*totals),
                &mut (*sink),
            ))?);
        };
        if !(Options_is_sorted(&(*opts)))
            && (plan.workers > 1)
            && (*opts).no_ignore
            && (((*opts).ignore_files).len() == 0)
            && !((*opts).follow)
            && (matches!((*opts).max_filesize, None))
        {
            let mut flat_w: usize = if (plan.pin_budget == 0u32) && (plan.workers > 4usize) {
                4usize
            } else {
                plan.workers
            };
            if !(matches!(sink_mode, SinkMode::LineFlush))
                && let Some(_) =
                    (flat_stripe_mode(&(*opts), color, file_shape(&(*opts)), flat_w, 2usize))
            {
                let mut f_cstr: Bytes = make_cstr_bytes(root_path);
                if let Some(f_dir) = ((open_dir_cstr(&(f_cstr), true)).ok()) {
                    let mut f_dent: Bytes = Vec::<u8>::new();
                    let mut f_names: Bytes = Vec::<u8>::new();
                    let mut f_spans: Vec<walk_RawDirItem> = vec![];
                    if let Some(_) = ((bgrep_list_dir_raw(
                        &(f_dir),
                        &(*opts),
                        ListCfg {
                            has_excludes: ((excludes).len() > 0usize),
                            sort_entries: false,
                        },
                        &mut (f_dent),
                        &mut (f_names),
                        &mut (f_spans),
                    ))
                    .ok())
                    {
                        let mut f_ig: walk_RootIgnore = walk_RootIgnore_empty();
                        let mut f_dig: walk_DirIgnore = walk_DirIgnore_root(false);
                        let mut f_cfg: FlatStripeCfg = FlatStripeCfg {
                            workers: flat_w,
                            color: color,
                            sink_mode: sink_mode,
                            caps: caps,
                        };
                        let mut f_res: Result<Option<ParDirOutcome>, Errno> =
                            match (|| -> Result<_, Errno> {
                                Ok({
                                    Ok((try_search_flat_striped(
                                        &(f_dir),
                                        &(f_names),
                                        &((f_spans).as_slice()),
                                        &((shown_prefix).as_slice()),
                                        &(excludes),
                                        &(f_ig),
                                        &(f_dig),
                                        &(*opts),
                                        &(*engine),
                                        f_cfg,
                                        &([]),
                                        &mut (*totals),
                                        &mut (*sink),
                                        &mut (*ctx),
                                    ))?)
                                })
                            })() {
                                Ok(value) => value,
                                Err(Errno { code: code }) => Err(Errno { code: code }),
                            };
                        match f_res.clone() {
                            Err(Errno { code: code }) => {
                                std_os_DirFd_close_quiet(f_dir.clone());
                                return Err(Errno { code: code });
                            }
                            Ok(Some(out_f)) => {
                                std_os_DirFd_close_quiet(f_dir.clone());
                                return Ok(out_f);
                            }
                            Ok(None) => {
                                let mut dig_mx: std_sync_Mutex<walk_DigBank> =
                                    std_sync_Mutex_new(walk_DigBank_new());
                                let mut res_l: Result<ParDirOutcome, Errno> =
                                    match (|| -> Result<_, Errno> {
                                        Ok({
                                            Ok((par_walk_unsorted_listed(
                                                &(dig_mx),
                                                UnsortedListedRoot {
                                                    dir: &f_dir,
                                                    cstr: &f_cstr,
                                                    shown_prefix: shown_prefix.clone(),
                                                    ig: walk_RootIgnore_empty(),
                                                    dig: walk_DirIgnore_root(false),
                                                    errors: &[],
                                                    names: f_names.clone(),
                                                    spans: (f_spans).as_slice(),
                                                },
                                                UnsortedWalk {
                                                    excludes: excludes,
                                                    frag_bytes: frag_bytes,
                                                    opts: &(*opts),
                                                    engine: &(*engine),
                                                },
                                                UnsortedPoolCfg {
                                                    workers: plan.workers,
                                                    flush_cap: caps.flush_bytes,
                                                    color: color,
                                                    sink_mode: sink_mode,
                                                },
                                                &mut (*totals),
                                                &mut (*sink),
                                                &mut (*ctx),
                                            ))?)
                                        })
                                    })() {
                                        Ok(value) => value,
                                        Err(Errno { code: code }) => Err(Errno { code: code }),
                                    };
                                let mut _bank: walk_DigBank =
                                    std_sync_Mutex_into_inner(dig_mx.clone());
                                std_os_DirFd_close_quiet(f_dir.clone());
                                return Ok(match res_l.clone() {
                                    Ok(o) => o,
                                    Err(Errno { code: code }) => return Err(Errno { code: code }),
                                });
                            }
                        };
                    };
                    std_os_DirFd_close_quiet(f_dir.clone());
                };
            };
            let mut uw: UnsortedWalk = UnsortedWalk {
                excludes: excludes,
                frag_bytes: frag_bytes,
                opts: &(*opts),
                engine: &(*engine),
            };
            let mut upc: UnsortedPoolCfg = UnsortedPoolCfg {
                workers: plan.workers,
                flush_cap: caps.flush_bytes,
                color: color,
                sink_mode: sink_mode,
            };
            let mut dig_mx: std_sync_Mutex<walk_DigBank> = std_sync_Mutex_new(walk_DigBank_new());
            let mut res_u: Result<ParDirOutcome, Errno> = match (|| -> Result<_, Errno> {
                Ok({
                    Ok((par_walk_unsorted(
                        &(dig_mx),
                        root_path,
                        UnsortedWalkRoot {
                            shown_prefix: shown_prefix.clone(),
                            ig: walk_RootIgnore_empty(),
                            in_repo: false,
                            errors: &[],
                        },
                        uw,
                        upc,
                        &mut (*totals),
                        &mut (*sink),
                        &mut (*ctx),
                    ))?)
                })
            })() {
                Ok(value) => value,
                Err(Errno { code: code }) => Err(Errno { code: code }),
            };
            let mut _bank: walk_DigBank = std_sync_Mutex_into_inner(dig_mx.clone());
            return Ok(match res_u.clone() {
                Ok(o) => o,
                Err(Errno { code: code }) => return Err(Errno { code: code }),
            });
        };
        let mut root_cstr: Bytes = make_cstr_bytes(root_path);
        let mut rdir_res: Result<std_os_DirFd, i32> =
            match (|| -> Result<_, Errno> { Ok({ Ok((open_dir_cstr(&(root_cstr), true))?) }) })() {
                Ok(value) => value,
                Err(Errno { code: code }) => Err(code),
            };
        let mut root_dir: std_os_DirFd = match rdir_res.clone() {
            Err(code) => {
                if !((*opts).no_messages) {
                    std_sys_Stdio_eprintln(fmt_errno_msg(root_path, code));
                };
                return Ok(ParDirOutcome {
                    matched: false,
                    had_error: true,
                    peak_buffered_bytes: 0,
                });
            }
            Ok(d) => d.clone(),
        };
        let mut dent_buf: Bytes = Vec::<u8>::new();
        let mut root_names: Bytes = Vec::<u8>::new();
        let mut root_spans: Vec<walk_RawDirItem> = vec![];
        let mut rdots_res: Result<walk_DirMeta, i32> = match (|| -> Result<_, Errno> {
            Ok({
                Ok((bgrep_list_dir_raw(
                    &(root_dir),
                    &(*opts),
                    ListCfg {
                        has_excludes: (excludes.len() > 0),
                        sort_entries: sort_entries,
                    },
                    &mut (dent_buf),
                    &mut (root_names),
                    &mut (root_spans),
                ))?)
            })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => Err(code),
        };
        let mut dots: walk_DirMeta = match rdots_res.clone() {
            Err(code) => {
                std_os_DirFd_close_quiet(root_dir.clone());
                if !((*opts).no_messages) {
                    std_sys_Stdio_eprintln(fmt_errno_msg(root_path, code));
                };
                return Ok(ParDirOutcome {
                    matched: false,
                    had_error: true,
                    peak_buffered_bytes: 0,
                });
            }
            Ok(d) => d,
        };
        let mut root_errors: Vec<String> = vec![];
        let mut root_ig: walk_RootIgnore = build_root_ignore_scoped(
            root_path,
            &(root_dir),
            dots,
            &(*global_ignore),
            &(*opts),
            &mut (root_errors),
        );
        load_custom_ignore_files(
            &mut (root_ig),
            &(*opts),
            &(glob_prefix_for(&(path_lossy(&((shown_prefix).as_slice()))))),
        );
        let mut in_repo: bool = ignore_in_repo(&(*opts), root_ig.in_repo);
        let mut dig_errors: Vec<String> = vec![];
        let mut root_dig: walk_DirIgnore = root_dir_ignore(
            &(root_dir),
            root_path,
            dots,
            &(*opts),
            in_repo,
            &mut (dig_errors),
        );
        for de in (dig_errors).iter().cloned() {
            (root_errors).push((de).to_owned());
        }
        resolve_walk_errors(&mut (root_errors));
        let mut scfg: SeqCfg = SeqCfg {
            in_repo: in_repo,
            color: color,
            sort_entries: sort_entries,
            sink_mode: sink_mode,
        };
        if (plan.workers <= 1) {
            return Ok((seq_search_dir_fd(
                root_path,
                &((shown_prefix).as_slice()),
                root_dir.clone(),
                &(root_ig),
                walk_DirIgnore_clone_state(&(root_dig)),
                &((root_errors).as_slice()),
                root_names.clone(),
                root_spans.clone(),
                &(excludes),
                &(*opts),
                &(*engine),
                scfg,
                frag_bytes,
                &mut (*totals),
                &mut (*sink),
                &mut (*ctx),
            ))?);
        };
        let mut flat_w2: usize = if (plan.pin_budget == 0u32) && (plan.workers > 4usize) {
            4usize
        } else {
            plan.workers
        };
        let mut flat_res: Result<Option<ParDirOutcome>, Errno> = match (|| -> Result<_, Errno> {
            Ok({
                Ok((try_search_flat_striped(
                    &(root_dir),
                    &(root_names),
                    &((root_spans).as_slice()),
                    &((shown_prefix).as_slice()),
                    &(excludes),
                    &(root_ig),
                    &(root_dig),
                    &(*opts),
                    &(*engine),
                    FlatStripeCfg {
                        workers: flat_w2,
                        color: color,
                        sink_mode: scfg.sink_mode,
                        caps: caps,
                    },
                    &((root_errors).as_slice()),
                    &mut (*totals),
                    &mut (*sink),
                    &mut (*ctx),
                ))?)
            })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => Err(Errno { code: code }),
        };
        match flat_res.clone() {
            Err(Errno { code: code }) => {
                std_os_DirFd_close_quiet(root_dir.clone());
                return Err(Errno { code: code });
            }
            Ok(Some(out_f)) => {
                std_os_DirFd_close_quiet(root_dir.clone());
                return Ok(out_f);
            }
            Ok(None) => (),
        };
        if !(Options_is_sorted(&(*opts))) {
            let mut has_sub: bool = 'done: {
                for sp in (root_spans).iter().cloned() {
                    if let std_sys_FileKind::Dir = (sp.kind) {
                        break 'done true;
                    };
                }
                { false }
            };
            if !(has_sub)
                && ((root_spans).len() <= walk_batch_files(&(*opts), SORT_BATCH_FILES))
                && !(flat_dir_wants_par(
                    &(root_dir),
                    &(root_names),
                    &((root_spans).as_slice()),
                    &(*opts),
                ))
            {
                return Ok((seq_search_dir_fd(
                    root_path,
                    &((shown_prefix).as_slice()),
                    root_dir.clone(),
                    &(root_ig),
                    walk_DirIgnore_clone_state(&(root_dig)),
                    &((root_errors).as_slice()),
                    root_names.clone(),
                    root_spans.clone(),
                    &(excludes),
                    &(*opts),
                    &(*engine),
                    scfg,
                    frag_bytes,
                    &mut (*totals),
                    &mut (*sink),
                    &mut (*ctx),
                ))?);
            };
            if (((*opts).ignore_files).len() == 0)
                && !((*opts).follow)
                && (matches!((*opts).max_filesize, None))
                && (excludes.len() == 0)
                && (((*opts).globs).len() == 0)
                && (matches!((*opts).max_depth, None))
                && (matches!((*opts).fragments, None))
                && !((*opts).search_zip)
                && !((*opts).null_data)
                && !((*opts).one_file_system)
                && !((*opts).types.has_inc)
                && !((*opts).types.has_exc)
                && is_direct_human(&(*opts), color, file_shape(&(*opts)))
            {
                let mut had_err0: bool = ((root_errors).len() > 0);
                for ri in 0..(root_errors).len() {
                    if !((*opts).no_messages) {
                        std_sys_Stdio_eprintln(fmt_walk_err(&((root_errors)[ri])));
                    };
                }
                let mut cap: usize = if (caps.flush_bytes < OUT_CHUNK) {
                    caps.flush_bytes
                } else {
                    OUT_CHUNK
                };
                std_os_DirFd_close_quiet(root_dir.clone());
                let mut lean_res: Result<ParDirOutcome, Errno> = match (|| -> Result<_, Errno> {
                    Ok({
                        Ok((par_walk_direct_unsorted(
                            root_path,
                            &((shown_prefix).as_slice()),
                            &(root_ig),
                            root_dig.clone(),
                            &(*opts),
                            &(*engine),
                            color,
                            plan.workers,
                            cap,
                            sink_mode,
                            had_err0,
                            &mut (*totals),
                            &mut (*sink),
                        ))?)
                    })
                })() {
                    Ok(value) => value,
                    Err(Errno { code: code }) => Err(Errno { code: code }),
                };
                match lean_res.clone() {
                    Ok(o) => return Ok(o),
                    Err(Errno { code: code }) => return Err(Errno { code: code }),
                };
            };
            let mut dig_mx: std_sync_Mutex<walk_DigBank> = std_sync_Mutex_new(walk_DigBank_new());
            let mut res_u: Result<ParDirOutcome, Errno> = match (|| -> Result<_, Errno> {
                Ok({
                    Ok((par_walk_unsorted_listed(
                        &(dig_mx),
                        UnsortedListedRoot {
                            dir: &root_dir,
                            cstr: &root_cstr,
                            shown_prefix: shown_prefix.clone(),
                            ig: root_ig.clone(),
                            dig: root_dig.clone(),
                            errors: (root_errors).as_slice(),
                            names: root_names.clone(),
                            spans: (root_spans).as_slice(),
                        },
                        UnsortedWalk {
                            excludes: excludes,
                            frag_bytes: frag_bytes,
                            opts: &(*opts),
                            engine: &(*engine),
                        },
                        UnsortedPoolCfg {
                            workers: plan.workers,
                            flush_cap: caps.flush_bytes,
                            color: color,
                            sink_mode: scfg.sink_mode,
                        },
                        &mut (*totals),
                        &mut (*sink),
                        &mut (*ctx),
                    ))?)
                })
            })() {
                Ok(value) => value,
                Err(Errno { code: code }) => Err(Errno { code: code }),
            };
            let mut _bank: walk_DigBank = std_sync_Mutex_into_inner(dig_mx.clone());
            let mut out_u: ParDirOutcome = match res_u.clone() {
                Ok(o) => o,
                Err(Errno { code: code }) => {
                    std_os_DirFd_close_quiet(root_dir.clone());
                    return Err(Errno { code: code });
                }
            };
            std_os_DirFd_close_quiet(root_dir.clone());
            return Ok(out_u);
        };
        let mut rlen: usize = root_path.len();
        let mut child_rel_off: u32 = ((rlen
            + (if needs_path_sep_in(std_path_host_flavor(), root_path) {
                1
            } else {
                0
            })) as u32);
        let mut glob_prefix: Bytes = glob_prefix_bytes_for(&((shown_prefix).as_slice()));
        let mut part_errors: Vec<String> = vec![];
        let mut root_run: SortedRun = SortedRun {
            shown_prefix: shown_prefix.clone(),
            glob_prefix: glob_prefix.clone(),
            opts: (*opts).clone(),
            engine: (*engine).clone(),
        };
        let mut root_rules: SortedRules = SortedRules {
            excludes: excludes,
            root_ig: &root_ig,
        };
        let (mut subdirs, batches, total_steps) = partition_sorted_dir(
            SortedDir {
                dir: root_dir.clone(),
                path_cstr: root_cstr.clone(),
                rel_off: child_rel_off,
                depth: 0u32,
            },
            ("").as_bytes(),
            &(root_names),
            &((root_spans).as_slice()),
            &(root_run),
            root_rules,
            &(walk_DirIgnore_clone_state(&(root_dig))),
            &mut (part_errors),
        );
        if ((subdirs).len() == 0) && ((batches).len() <= 1) {
            return Ok((seq_search_dir_fd(
                root_path,
                &((root_run.shown_prefix).as_slice()),
                root_dir.clone(),
                &(root_ig),
                root_dig.clone(),
                &((root_errors).as_slice()),
                root_names.clone(),
                root_spans.clone(),
                &(excludes),
                &(*opts),
                &(*engine),
                scfg,
                frag_bytes,
                &mut (*totals),
                &mut (*sink),
                &mut (*ctx),
            ))?);
        };
        for pe in (part_errors).iter().cloned() {
            (root_errors).push((pe).to_owned());
        }
        let mut root_anc: Vec<DevIno> = if (*opts).follow {
            follow_root_ancestors(&(root_dir), root_path)
        } else {
            vec![]
        };
        defer!(std_os_DirFd_close_quiet(root_dir.clone()));
        let mut cap_pin_w: usize = if (plan.pin_budget == 0u32) && (plan.workers > 5) {
            5
        } else {
            plan.workers
        };
        let mut eff_w: usize = if ((subdirs).len() == 0) && ((batches).len() < cap_pin_w) {
            (batches).len()
        } else {
            cap_pin_w
        };
        let mut half_hard: usize = (caps.hard_cap / 2);
        let mut raw_sub: usize = if (half_hard < SUB_BATCH_MAX) {
            half_hard
        } else {
            SUB_BATCH_MAX
        };
        let mut sub_batch_cap: usize = if (raw_sub < caps.flush_bytes) {
            caps.flush_bytes
        } else {
            raw_sub
        };
        let mut qtr_soft: usize = (caps.soft_cap / 4);
        let mut unit_reserve: usize = if (qtr_soft == 0) {
            256
        } else if (qtr_soft < IN_FLIGHT_RESERVE_MAX) {
            qtr_soft
        } else {
            IN_FLIGHT_RESERVE_MAX
        };
        let mut cfg: WalkRunCfg = WalkRunCfg {
            color: color,
            sink_mode: sink_mode,
            caps: caps,
            sub_batch_cap: sub_batch_cap,
            unit_reserve: unit_reserve,
            max_free_bufs: if (eff_w > 2) { (eff_w / 2) } else { eff_w },
        };
        let mut init_st: WalkState = WalkState {
            dirs: vec![new_dir_slot(0, 0, 0, ROOT_DFS_HI)],
            dig_bank: walk_DigBank_new(),
            work_heap: vec![],
            frontier: vec![FrontierFrame {
                dir_id: 0,
                step_idx: 0,
            }],
            coalesce_out: Vec::<u8>::new(),
            spare_out: Vec::<u8>::new(),
            free_bufs: vec![],
            coalesce_err: vec![],
            printed_any: (*ctx).printed_any,
            buffered_bytes: 0,
            in_flight_reserved: 0,
            active_flush_bytes: 0,
            peak_buffered_bytes: 0,
            pending_units: 0,
            parked_waiters: 0,
            flushing: false,
            totals: Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            },
            matched: false,
            had_error: false,
            epipe: false,
            write_errno: 0,
            flushes_done: 0,
            heap_scan_queue: vec![],
        };
        publish_dir_plan(
            &mut (init_st),
            0,
            0,
            Vec::<u8>::new(),
            root_cstr.clone(),
            (rlen as u32),
            root_dig.clone(),
            root_anc.clone(),
            root_errors.clone(),
            subdirs.clone(),
            batches.clone(),
            total_steps,
            None,
            false,
            &(*opts),
            cfg.max_free_bufs,
        );
        let mut walk_mutex: std_sync_Mutex<WalkState> = std_sync_Mutex_new(init_st.clone());
        let mut wake_ch: std_sync_Channel<()> = std_sync_Channel_unbounded();
        let mut captured_out: std_sync_Mutex<Bytes> = std_sync_Mutex_new(Vec::<u8>::new());
        let mut sorted_pool: SortedPool = SortedPool {
            mutex: walk_mutex.clone(),
            wake: wake_ch.clone(),
            captured: captured_out.clone(),
            cfg: cfg,
        };
        std::thread::scope(|scope| {
            let mut tok: std_tasks_CancelToken = std_tasks_scope_token();
            let mut n_w: usize = if (eff_w > 1usize) { eff_w } else { 1usize };
            std_tasks_parallel_for(n_w, |_wi| {
                run_sorted_worker(
                    &(root_dir),
                    root_path,
                    &(root_run),
                    root_rules,
                    &(sorted_pool),
                    &(tok),
                );
            });
        });
        let SortedPool {
            mutex: walk_mutex,
            wake: wake_ch,
            captured: captured_out,
            cfg: _sort_cfg,
        } = sorted_pool.clone();
        (wake_ch).close();
        let _ = std_sync_Channel_into_vec(wake_ch.clone());
        let mut cap_bytes: Bytes = std_sync_Mutex_into_inner(captured_out.clone());
        let mut final_st: WalkState = std_sync_Mutex_into_inner(walk_mutex.clone());
        if (final_st.write_errno != 0) {
            return Err(Errno {
                code: final_st.write_errno,
            });
        };
        if final_st.epipe {
            return Err(Errno { code: sys::EPIPE });
        };
        if !(Options_stop_on_match(&(*opts)) && final_st.matched) {
            drain_frontier_into_coalesce(&mut (final_st), &(*opts), usize::MAX, cfg.max_free_bufs);
        };
        for msg in (final_st.coalesce_err).iter().cloned() {
            std_sys_Stdio_eprintln(msg.to_owned());
        }
        if let SinkMode::Buffer = (sink_mode) {
            if ((cap_bytes).len() > 0) {
                (*sink).extend_from_slice(&((cap_bytes).as_slice()));
            };
            if ((final_st.coalesce_out).len() > 0) {
                (*sink).extend_from_slice(&((final_st.coalesce_out).as_slice()));
            };
        } else if ((final_st.coalesce_out).len() > 0) {
            (std_os_write_raw_all(1, (final_st.coalesce_out).as_slice()))?;
        };
        Totals_add(&mut (*totals), final_st.totals);
        (*ctx).printed_any = final_st.printed_any;
        ParDirOutcome {
            matched: final_st.matched,
            had_error: final_st.had_error,
            peak_buffered_bytes: final_st.peak_buffered_bytes,
        }
    })
}

// apps/bgrep/walk/par_sched.blood:235
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct LeanWalkCfg<'a> {
    pub opts: &'a Options,
    pub engine: &'a Engine,
    pub color: bool,
    pub shape: Shape,
    pub early_64k: bool,
    pub workers: usize,
    pub flush_cap: usize,
    pub sink_mode: SinkMode,
    pub shown_prefix: &'a [u8],
    pub root_ig: &'a walk_RootIgnore,
}

// apps/bgrep/walk/par_sched.blood:249
#[derive(Clone, Debug, PartialEq)]
pub struct LeanDirJob {
    pub path_cstr: Bytes,
    pub rel_off: u32,
    pub depth: u32,
    pub dig_id: usize,
}

// apps/bgrep/walk/par_sched.blood:257
#[derive(Clone, Debug, PartialEq)]
pub struct LeanFileJob {
    pub path_cstr: Bytes,
    pub rel_off: u32,
    pub depth: u32,
    pub trust_short: bool,
    pub names: Bytes,
    pub spans: Vec<walk_RawDirItem>,
}

// apps/bgrep/walk/par_sched.blood:268
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct LeanDirCtx<'a> {
    pub path_cstr: &'a [u8],
    pub rel: &'a [u8],
    pub rel_off: u32,
    pub depth: u32,
    pub trust_short: bool,
}

// apps/bgrep/walk/par_sched.blood:277
#[derive(Clone, Debug, PartialEq)]
pub enum LeanWork {
    Dir { value: LeanDirJob },
    Files { value: LeanFileJob },
}

// apps/bgrep/walk/par_sched.blood:283
#[derive(Clone, Debug, PartialEq)]
pub struct LeanOut {
    pub captured: Bytes,
    pub errs: Vec<String>,
    pub epipe: bool,
    pub write_errno: i32,
}

// apps/bgrep/walk/par_sched.blood:291
#[derive(Clone, Debug)]
pub struct LeanPool {
    pub ch: std_sync_Channel<LeanWork>,
    pub live: std_sync_Atomic<usize>,
    pub idle: std_sync_Atomic<u32>,
    pub stop: std_sync_Atomic<u32>,
    pub out: std_sync_Mutex<LeanOut>,
}

// apps/bgrep/walk/par_sched.blood:301
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct LeanWorkerRes {
    pub totals: Totals,
    pub matched: bool,
    pub had_error: bool,
}

// apps/bgrep/walk/par_sched.blood:307
pub fn lean_finish(mut pool: &LeanPool) -> () {
    if (((*pool).live).fetch_sub(1usize, std_sync_Ordering::AcqRel) == 1usize) {
        ((*pool).ch).close();
    };
}

// apps/bgrep/walk/par_sched.blood:311
pub fn lean_release_job(mut dig_mx: &std_sync_Mutex<walk_DigBank>, mut job: LeanDirJob) -> () {
    if (job.dig_id != 0usize) {
        walk_release_dig(&(*dig_mx), job.dig_id);
    };
    let LeanDirJob {
        path_cstr: _,
        rel_off: _,
        depth: _,
        dig_id: _,
    } = job.clone();
}

// apps/bgrep/walk/par_sched.blood:316
pub fn lean_release_work(mut dig_mx: &std_sync_Mutex<walk_DigBank>, mut work: LeanWork) -> () {
    match work.clone() {
        LeanWork::Dir { value: job } => lean_release_job(&(*dig_mx), job.clone()),
        LeanWork::Files { value: job } => {
            let LeanFileJob {
                path_cstr: _,
                rel_off: _,
                depth: _,
                trust_short: _,
                names: _,
                spans: _,
            } = job.clone();
        }
    };
}

// apps/bgrep/walk/par_sched.blood:323
pub fn lean_release_stack(
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut local_stack: &mut Vec<LeanWork>,
) -> () {
    while ((*local_stack).len() > 0) {
        let mut it: LeanWork = match (|| -> Result<_, NotFound> {
            Ok({ ((*local_stack).pop().ok_or(NotFound {}))? })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => break,
        };
        lean_release_work(&(*dig_mx), it.clone());
    }
}

// apps/bgrep/walk/par_sched.blood:330
pub fn lean_send_counted(
    mut pool: &LeanPool,
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut work: LeanWork,
) -> bool {
    match ((*pool).ch).send(work.clone()) {
        Ok(_) => true,
        Err(e) => {
            let mut back: LeanWork = match e {
                std_sync_SendError::Closed { item: item } => item,
                std_sync_SendError::Full { item: item } => item,
            };
            lean_release_work(&(*dig_mx), back.clone());
            let _ = ((*pool).live).fetch_sub(1usize, std_sync_Ordering::AcqRel);
            false
        }
    }
}

// apps/bgrep/walk/par_sched.blood:345
pub fn lean_send_work(
    mut pool: &LeanPool,
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut work: LeanWork,
) -> bool {
    let _ = ((*pool).live).fetch_add(1usize, std_sync_Ordering::AcqRel);
    lean_send_counted(&(*pool), &(*dig_mx), work.clone())
}

// apps/bgrep/walk/par_sched.blood:350
pub fn lean_donate_half(
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut pool: &LeanPool,
    mut workers: usize,
    mut force: bool,
    mut local_stack: &mut Vec<LeanWork>,
) -> usize {
    let mut n: usize = (*local_stack).len();
    if ((workers <= 1usize) || (n == 0usize)) {
        return 0usize;
    };
    if !(force) && (((*pool).idle).load(std_sync_Ordering::Acquire) == 0u32) {
        return 0usize;
    };
    let mut give: usize = ((n + 1usize) / 2usize);
    let mut sent: usize = 0usize;
    for _i in 0..give {
        let mut it: LeanWork = match (|| -> Result<_, NotFound> {
            Ok({ ((*local_stack).pop().ok_or(NotFound {}))? })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => break,
        };
        if lean_send_counted(&(*pool), &(*dig_mx), it.clone()) {
            sent += 1usize;
        };
    }
    sent
}

// apps/bgrep/walk/par_sched.blood:363
pub fn lean_publish_children(
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut pool: &LeanPool,
    mut workers: usize,
    mut local_stack: &mut Vec<LeanWork>,
    mut items: &mut Vec<LeanWork>,
    mut force_global: bool,
) -> () {
    let mut k: usize = (*items).len();
    if (k == 0usize) {
        return ();
    };
    if (((*pool).stop).load(std_sync_Ordering::Relaxed) != 0u32) {
        lean_release_stack(&(*dig_mx), &mut (*items));
        return ();
    };
    let _ = ((*pool).live).fetch_add(k, std_sync_Ordering::AcqRel);
    let mut send_global: bool = ((workers > 1usize)
        && ((force_global || (((*pool).idle).load(std_sync_Ordering::Acquire) > 0u32))
            || (((*pool).live).load(std_sync_Ordering::Relaxed) <= (workers * 4usize))));
    if send_global {
        while ((*items).len() > 0usize) {
            let mut it: LeanWork = match (|| -> Result<_, NotFound> {
                Ok({ ((*items).pop().ok_or(NotFound {}))? })
            })() {
                Ok(value) => value,
                Err(NotFound {}) => break,
            };
            let _ = lean_send_counted(&(*pool), &(*dig_mx), it.clone());
        }
    } else {
        while ((*items).len() > 0usize) {
            let mut it: LeanWork = match (|| -> Result<_, NotFound> {
                Ok({ ((*items).pop().ok_or(NotFound {}))? })
            })() {
                Ok(value) => value,
                Err(NotFound {}) => break,
            };
            (*local_stack).push(it.clone());
        }
    };
}

// apps/bgrep/walk/par_sched.blood:388
pub fn lean_send_file_chunk(
    mut pool: &LeanPool,
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut dctx: LeanDirCtx,
    mut names: &[u8],
    mut spans: &[walk_RawDirItem],
    mut start_i: usize,
    mut end_i: usize,
) -> () {
    let mut count: usize = (end_i - start_i);
    let mut cnames: Bytes = Vec::<u8>::with_capacity((count * 24usize));
    let mut cspans: Vec<walk_RawDirItem> = Vec::<walk_RawDirItem>::with_capacity(count);
    for ci in start_i..end_i {
        let mut sp: walk_RawDirItem = (spans)[ci];
        let mut off: usize = (sp.off as usize);
        let mut len: usize = (sp.len as usize);
        let mut noff: u32 = ((cnames).len() as u32);
        (cnames).extend_from_slice(&(&(names)[off..(off + len)]));
        (cnames).push(0u8);
        (cspans).push(walk_RawDirItem {
            off: noff,
            len: sp.len,
            kind: sp.kind,
            hidden: sp.hidden,
            ino: sp.ino,
            meta: sp.meta,
        });
    }
    let mut fj: LeanFileJob = LeanFileJob {
        path_cstr: lean_copy_bytes(&(dctx.path_cstr)),
        rel_off: dctx.rel_off,
        depth: dctx.depth,
        trust_short: dctx.trust_short,
        names: cnames.clone(),
        spans: cspans.clone(),
    };
    let _ = lean_send_work(&(*pool), &(*dig_mx), LeanWork::Files { value: fj.clone() });
}

// apps/bgrep/walk/par_sched.blood:414
pub fn lean_maybe_donate_files(
    mut cfg: LeanWalkCfg,
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut pool: &LeanPool,
    mut dctx: LeanDirCtx,
    mut names: &[u8],
    mut spans: &[walk_RawDirItem],
    mut next_fi: usize,
    mut end: &mut usize,
    mut for_huge: bool,
    mut force_huge: bool,
    mut local_stack: &mut Vec<LeanWork>,
) -> () {
    if ((cfg.workers <= 1usize) || (((*pool).stop).load(std_sync_Ordering::Relaxed) != 0u32)) {
        return ();
    };
    let mut idle_n: usize = (((*pool).idle).load(std_sync_Ordering::Relaxed) as usize);
    if (idle_n == 0usize) && !(force_huge) {
        return ();
    };
    let mut donated_dirs: usize = lean_donate_half(
        &(*dig_mx),
        &(*pool),
        cfg.workers,
        force_huge,
        &mut (*local_stack),
    );
    if ((*end) <= next_fi) {
        return ();
    };
    let mut rem: usize = ((*end) - next_fi);
    if !(for_huge) {
        if ((idle_n <= donated_dirs) || (rem < 2usize)) {
            return ();
        };
        let mut rem_idle: usize = (idle_n - donated_dirs);
        let mut parts: usize = if (rem < (rem_idle + 1usize)) {
            rem
        } else {
            (rem_idle + 1usize)
        };
        let mut keep: usize = (rem / parts);
        let mut keep_end: usize = (next_fi + (if (keep == 0usize) { 1usize } else { keep }));
        let mut tail: usize = ((*end) - keep_end);
        let mut chunks: usize = if (tail < rem_idle) { tail } else { rem_idle };
        let mut cur: usize = keep_end;
        for ci in 0..chunks {
            let mut left_chunks: usize = (chunks - ci);
            let mut take: usize = (((((*end) - cur) + left_chunks) - 1usize) / left_chunks);
            lean_send_file_chunk(
                &(*pool),
                &(*dig_mx),
                dctx,
                names,
                &(spans),
                cur,
                (cur + take),
            );
            cur += take;
        }
        (*end) = keep_end;
        return ();
    };
    let mut want: usize = if (idle_n > donated_dirs) {
        (idle_n - donated_dirs)
    } else if force_huge {
        1usize
    } else {
        0usize
    };
    if (want == 0usize) {
        return ();
    };
    let mut chunks: usize = if (rem < want) { rem } else { want };
    let mut cur: usize = next_fi;
    for ci in 0..chunks {
        let mut left_chunks: usize = (chunks - ci);
        let mut take: usize = (((((*end) - cur) + left_chunks) - 1usize) / left_chunks);
        lean_send_file_chunk(
            &(*pool),
            &(*dig_mx),
            dctx,
            names,
            &(spans),
            cur,
            (cur + take),
        );
        cur += take;
    }
    (*end) = next_fi;
}

// apps/bgrep/walk/par_sched.blood:456
pub fn lean_note_err(mut pool: &LeanPool, mut msg: String) -> () {
    let _ = ((*pool).out).with_try(|lo| {
        ((*lo).errs).push(msg.to_owned());
        0
    });
}

// apps/bgrep/walk/par_sched.blood:463
pub fn lean_flush(mut pool: &LeanPool, mut cfg: LeanWalkCfg, mut out: &mut Bytes) -> () {
    if ((*out).len() == 0) {
        return ();
    };
    let mut werr: i32 = ((*pool).out).with_try(|lo| {
        if ((*lo).epipe || ((*lo).write_errno != 0)) {
            if (*lo).epipe {
                sys::EPIPE
            } else {
                (*lo).write_errno
            }
        } else if let SinkMode::Buffer = (cfg.sink_mode) {
            ((*lo).captured).extend_from_slice(&((*out).as_slice()));
            0
        } else {
            let mut ec: i32 = match (|| -> Result<_, Errno> {
                Ok({
                    (std_os_write_raw_all(1, (*out).as_slice()))?;
                    0
                })
            })() {
                Ok(value) => value,
                Err(Errno { code: code }) => code,
            };
            if (ec != 0) {
                if (ec == sys::EPIPE) {
                    (*lo).epipe = true;
                } else {
                    (*lo).write_errno = ec;
                };
            };
            ec
        }
    });
    (*out).clear();
    if ((*out).capacity() > FLUSH_COALESCE_BYTES) {
        (*out) = Vec::<u8>::new();
    };
    if (werr != 0) {
        ((*pool).stop).store(1u32, std_sync_Ordering::Release);
        ((*pool).ch).close();
    };
}

// apps/bgrep/walk/par_sched.blood:487
pub fn lean_make_child_dir(
    mut parent: &Bytes,
    mut parent_rel_off: u32,
    mut parent_depth: u32,
    mut leaf: &[u8],
    mut dig_id: usize,
) -> LeanDirJob {
    let mut plen: usize = if ((*parent).len() > 0) {
        ((*parent).len() - 1)
    } else {
        0
    };
    let mut pv: &[u8] = (&((*parent).as_slice())[0..plen]);
    let mut flavor: std_path_PathFlavor = std_path_host_flavor();
    let mut need_sep: bool = needs_path_sep_in(flavor, pv);
    let mut out: Bytes =
        Vec::<u8>::with_capacity((((plen + (if need_sep { 1 } else { 0 })) + leaf.len()) + 1));
    (out).extend_from_slice(pv);
    if need_sep {
        (out).push(path_sep_for(flavor));
    };
    let mut leaf_off: u32 = ((out).len() as u32);
    (out).extend_from_slice(leaf);
    (out).push(0u8);
    let mut child_rel_off: u32 = if (parent_depth == 0u32) {
        leaf_off
    } else {
        parent_rel_off
    };
    LeanDirJob {
        path_cstr: out.clone(),
        rel_off: child_rel_off,
        depth: (parent_depth + 1u32),
        dig_id: dig_id,
    }
}

// apps/bgrep/walk/par_sched.blood:502
pub fn lean_copy_bytes(mut src: &[u8]) -> Bytes {
    let mut out: Bytes = Vec::<u8>::with_capacity(src.len());
    (out).extend_from_slice(src);
    out.clone()
}

// apps/bgrep/walk/par_sched.blood:508
pub fn lean_process_files(
    mut cfg: LeanWalkCfg,
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut dir: &std_os_DirFd,
    mut dctx: LeanDirCtx,
    mut names: &Bytes,
    mut spans: &[walk_RawDirItem],
    mut pool: &LeanPool,
    mut thresh: usize,
    mut local_stack: &mut Vec<LeanWork>,
    mut shown_buf: &mut Bytes,
    mut scratch: &mut Bytes,
    mut out: &mut Bytes,
    mut ctx: &mut Ctx,
    mut log: &mut FragmentLog,
    mut totals: &mut Totals,
    mut matched: &mut bool,
    mut had_error: &mut bool,
) -> () {
    let mut shape: Shape = cfg.shape;
    let mut fcfg: WalkFileCfg = WalkFileCfg {
        color: cfg.color,
        shape: shape,
        early_64k: cfg.early_64k,
        sink_mode: SinkMode::Buffer,
        expect_reg: false,
        trust_short: false,
        allow_mmap: false,
    };
    format_shown_dir_into(&mut (*shown_buf), &(cfg.shown_prefix), &(dctx.rel));
    let mut prefix_len: usize = (*shown_buf).len();
    let mut fi: usize = 0usize;
    let mut end: usize = (spans).len();
    while (fi < end) {
        if (((*pool).stop).load(std_sync_Ordering::Relaxed) != 0u32) {
            break;
        };
        if (cfg.workers > 1usize) && (((*pool).idle).load(std_sync_Ordering::Relaxed) > 0u32) {
            lean_maybe_donate_files(
                cfg,
                &(*dig_mx),
                &(*pool),
                dctx,
                &((*names).as_slice()),
                &(spans),
                fi,
                &mut (end),
                false,
                false,
                &mut (*local_stack),
            );
        };
        let mut sp: walk_RawDirItem = (spans)[fi];
        let mut off: usize = (sp.off as usize);
        let mut len: usize = (sp.len as usize);
        (*shown_buf).truncate(prefix_len);
        (*shown_buf).extend_from_slice(&(&((*names).as_slice())[off..(off + len)]));
        let mut step: WalkFileStep = par_walked_step(
            &(*dir),
            &(*names),
            off,
            len,
            &mut (*shown_buf),
            &(cfg.opts),
            &(cfg.engine),
            fcfg,
            (dctx.trust_short && (matches!(sp.kind, std_sys_FileKind::File))),
            b"",
            &mut (*scratch),
            &mut (*out),
            &mut (*ctx),
            &mut (*log),
        );
        let mut res: Result<FileHit, i32> = match step.clone() {
            WalkFileStep::Done { res: r } => r.clone(),
            WalkFileStep::Huge {
                fd: hfd,
                size: size,
                ..
            } => {
                if (cfg.workers > 1usize) {
                    let mut force_huge: bool = (size >= PAR_HUGE_MIN);
                    if (force_huge || (((*pool).idle).load(std_sync_Ordering::Relaxed) > 0u32)) {
                        lean_maybe_donate_files(
                            cfg,
                            &(*dig_mx),
                            &(*pool),
                            dctx,
                            &((*names).as_slice()),
                            &(spans),
                            (fi + 1usize),
                            &mut (end),
                            true,
                            force_huge,
                            &mut (*local_stack),
                        );
                    };
                };
                let mut r: Result<FileHit, i32> = match (|| -> Result<_, Many> {
                    Ok({
                        defer!(std_os_close_quiet(hfd.clone()));
                        let mut shown_v: &[u8] = (*shown_buf).as_slice();
                        let mut paint: Paint = make_paint(shown_v, &(cfg.opts), cfg.color, shape);
                        let mut mapped: Option<FileHit> = if cfg.opts.walk_mmap {
                            (try_search_walked_huge_mapped(
                                shown_v,
                                &(cfg.opts),
                                &(cfg.engine),
                                &(hfd),
                                size,
                                &mut (*scratch),
                                &mut (*out),
                                &mut (*ctx),
                                &(paint),
                                shape,
                                SinkMode::Buffer,
                            ))?
                        } else {
                            None
                        };
                        match mapped {
                            Some(hit) => Ok(hit),
                            None => Ok((huge_search_serial(
                                shown_v,
                                &(cfg.opts),
                                &(cfg.engine),
                                &mut (*scratch),
                                &mut (*out),
                                &mut (*ctx),
                                &(paint),
                                shape,
                                &(hfd),
                                size,
                                PathOrigin::Walked,
                                CHUNK,
                                SinkMode::Buffer,
                            ))?),
                        }
                    })
                })() {
                    Ok(value) => value,
                    Err(Many::Errno(Errno { code: code })) => Err(code),
                    Err(Many::NotFound(NotFound {})) => Err(sys::EINVAL),
                    Err(e) => unreachable!("{e:?}"),
                };
                shrink_scratch_if_large(&mut (*scratch));
                r.clone()
            }
        };
        match res.clone() {
            Err(code) => {
                if (code == sys::EPIPE) {
                    ((*pool).stop).store(1u32, std_sync_Ordering::Release);
                    ((*pool).ch).close();
                    break;
                };
                (*had_error) = true;
                if !(cfg.opts.no_messages) {
                    lean_note_err(&(*pool), fmt_errno_msg(&((*shown_buf).as_slice()), code));
                };
            }
            Ok(hit) => {
                if record_hit(&mut (*totals), hit) {
                    (*matched) = true;
                };
            }
        };
        if ((*out).len() >= thresh) {
            lean_flush(&(*pool), cfg, &mut (*out));
        };
        fi += 1usize;
    }
}

// apps/bgrep/walk/par_sched.blood:577
pub fn run_lean_worker(
    mut cfg: LeanWalkCfg,
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut pool: &LeanPool,
) -> LeanWorkerRes {
    let mut dent_buf: Bytes = Vec::<u8>::new();
    let mut names: Bytes = Vec::<u8>::new();
    let mut spans: Vec<walk_RawDirItem> = vec![];
    let mut kept_dirs: Vec<walk_RawDirItem> = vec![];
    let mut kept_files: Vec<walk_RawDirItem> = vec![];
    let mut children: Vec<LeanWork> = vec![];
    let mut local_stack: Vec<LeanWork> = vec![];
    let mut ig_scratch: walk_EntryScratch = walk_EntryScratch_new();
    let mut glob_scratch: walk_EntryScratch = walk_EntryScratch_new();
    let mut shown_buf: Bytes = Vec::<u8>::with_capacity(256);
    let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
    let mut out: Bytes = Vec::<u8>::new();
    let mut ctx: Ctx = Ctx_new(cfg.opts.before, cfg.opts.after);
    let mut log = FragmentLog {
        rows: Vec::<u8>::new(),
        dir_rows: Vec::<u8>::new(),
        dirty: false,
    };
    let mut totals: Totals = Totals {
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
    let mut thresh: usize = if let SinkMode::LineFlush = (cfg.sink_mode) {
        1usize
    } else {
        cfg.flush_cap
    };
    {
        loop {
            if (((*pool).stop).load(std_sync_Ordering::Relaxed) != 0u32) {
                lean_release_stack(&(*dig_mx), &mut (local_stack));
                ((*pool).ch).close();
                break;
            };
            let _ = lean_donate_half(&(*dig_mx), &(*pool), cfg.workers, false, &mut (local_stack));
            let mut work: LeanWork = if ((local_stack).len() > 0usize) {
                match (|| -> Result<_, NotFound> {
                    Ok({ ((local_stack).pop().ok_or(NotFound {}))? })
                })() {
                    Ok(value) => value,
                    Err(NotFound {}) => break,
                }
            } else {
                if (cfg.workers > 1usize) {
                    let _ = ((*pool).idle).fetch_add(1u32, std_sync_Ordering::AcqRel);
                };
                let mut recv_opt: Option<LeanWork> = match (|| -> Result<_, ChannelClosed> {
                    Ok({ Some((((*pool).ch).recv())?) })
                })() {
                    Ok(value) => value,
                    Err(ChannelClosed {}) => None,
                };
                if (cfg.workers > 1usize) {
                    let _ = ((*pool).idle).fetch_sub(1u32, std_sync_Ordering::AcqRel);
                };
                match recv_opt.clone() {
                    Some(j) => j.clone(),
                    None => break,
                }
            };
            if (((*pool).stop).load(std_sync_Ordering::Relaxed) != 0u32) {
                lean_release_work(&(*dig_mx), work.clone());
                lean_release_stack(&(*dig_mx), &mut (local_stack));
                ((*pool).ch).close();
                break;
            };
            match work.clone() {
                LeanWork::Dir { value: job } => {
                    let mut path_len: usize = if ((job.path_cstr).len() > 0) {
                        ((job.path_cstr).len() - 1)
                    } else {
                        0
                    };
                    let mut ro: usize = (job.rel_off as usize);
                    let mut opened: Result<std_os_DirFd, i32> = match (|| -> Result<_, Errno> {
                        Ok({ Ok((open_dir_cstr(&(job.path_cstr), (job.depth == 0u32)))?) })
                    })() {
                        Ok(value) => value,
                        Err(Errno { code: code }) => Err(code),
                    };
                    match opened.clone() {
                        Err(code) => {
                            had_error = true;
                            if (job.dig_id != 0usize) {
                                walk_release_dig(&(*dig_mx), job.dig_id);
                            };
                            if !(cfg.opts.no_messages) {
                                lean_note_err(
                                    &(*pool),
                                    fmt_errno_msg(
                                        (String::from_utf8_lossy(
                                            &(&((job.path_cstr).as_slice())[0..path_len]),
                                        )
                                        .into_owned())
                                        .as_bytes(),
                                        code,
                                    ),
                                );
                            };
                            if (((*pool).stop).load(std_sync_Ordering::Relaxed) == 0u32) {
                                lean_finish(&(*pool));
                            } else {
                                lean_release_stack(&(*dig_mx), &mut (local_stack));
                                break;
                            };
                            continue;
                        }
                        Ok(dir) => {
                            defer!(std_os_DirFd_close_quiet(dir.clone()));
                            let mut dots_res: Result<walk_DirMeta, i32> =
                                match (|| -> Result<_, Errno> {
                                    Ok({
                                        Ok((bgrep_list_dir_raw(
                                            &(dir),
                                            &(cfg.opts),
                                            ListCfg {
                                                has_excludes: false,
                                                sort_entries: false,
                                            },
                                            &mut (dent_buf),
                                            &mut (names),
                                            &mut (spans),
                                        ))?)
                                    })
                                })() {
                                    Ok(value) => value,
                                    Err(Errno { code: code }) => Err(code),
                                };
                            let mut dots_opt: Option<walk_DirMeta> = match dots_res.clone() {
                                Err(code) => {
                                    had_error = true;
                                    if (job.dig_id != 0usize) {
                                        walk_release_dig(&(*dig_mx), job.dig_id);
                                    };
                                    if !(cfg.opts.no_messages) {
                                        lean_note_err(
                                            &(*pool),
                                            fmt_errno_msg(
                                                (String::from_utf8_lossy(
                                                    &(&((job.path_cstr).as_slice())[0..path_len]),
                                                )
                                                .into_owned())
                                                .as_bytes(),
                                                code,
                                            ),
                                        );
                                    };
                                    None
                                }
                                Ok(d) => Some(d),
                            };
                            match dots_opt {
                                Some(dots) => {
                                    (kept_dirs).clear();
                                    (kept_files).clear();
                                    (children).clear();
                                    let mut rel_v: &[u8] = if (path_len > ro) {
                                        (&((job.path_cstr).as_slice())[ro..path_len])
                                    } else {
                                        (&((job.path_cstr).as_slice())[0..0])
                                    };
                                    let mut sub_dig: usize = 0usize;
                                    if cfg.opts.no_ignore {
                                        for si in 0..(spans).len() {
                                            let mut sp: walk_RawDirItem = (spans)[si];
                                            if let std_sys_FileKind::Dir = (sp.kind) {
                                                (kept_dirs).push(sp);
                                            } else if let std_sys_FileKind::File = (sp.kind) {
                                                (kept_files).push(sp);
                                            };
                                        }
                                    } else {
                                        let mut dig: walk_DirIgnore =
                                            walk_resolve_dig(&(*dig_mx), job.dig_id);
                                        let mut dir_is_clean: bool =
                                            ((((!(matches!(dots.local_git, Some(_)))
                                                && !(dots.has_gitignore))
                                                && !(dots.has_ignore))
                                                && !(dots.has_rgignore))
                                                && !(dots.has_fdignore));
                                        if (job.depth > 0u32) && !(dir_is_clean) {
                                            let mut werrs: Vec<String> = vec![];
                                            let _ = walk_DirIgnore_extend_in_dir_options(
                                                &mut (dig),
                                                &(dir),
                                                &(&((job.path_cstr).as_slice())[0..path_len]),
                                                rel_v,
                                                dots,
                                                gitignore_policy(&(cfg.opts)),
                                                ignore_opts(&(cfg.opts)),
                                                &mut (werrs),
                                            );
                                            resolve_walk_errors(&mut (werrs));
                                            if ((werrs).len() > 0) {
                                                had_error = true;
                                                if !(cfg.opts.no_messages) {
                                                    for bad in (werrs).iter().cloned() {
                                                        lean_note_err(
                                                            &(*pool),
                                                            fmt_walk_err(&(bad)),
                                                        );
                                                    }
                                                };
                                            };
                                        };
                                        for si in 0..(spans).len() {
                                            let mut sp: walk_RawDirItem = (spans)[si];
                                            let mut off: usize = (sp.off as usize);
                                            let mut len: usize = (sp.len as usize);
                                            let mut leaf: &[u8] =
                                                (&((names).as_slice())[off..(off + len)]);
                                            let mut keep: bool = keep_dir_entry(
                                                &(cfg.opts),
                                                &([]),
                                                &(cfg.root_ig),
                                                &(dig),
                                                rel_v,
                                                rel_v,
                                                leaf,
                                                sp,
                                                &mut (ig_scratch),
                                                &mut (glob_scratch),
                                            );
                                            if keep {
                                                if let std_sys_FileKind::Dir = (sp.kind) {
                                                    (kept_dirs).push(sp);
                                                } else {
                                                    (kept_files).push(sp);
                                                };
                                            };
                                        }
                                        if ((kept_dirs).len() > 0usize)
                                            && !(((job.depth > 0u32) && (job.dig_id == 0usize))
                                                && dir_is_clean)
                                        {
                                            sub_dig = walk_publish_dig(
                                                &(*dig_mx),
                                                dig.clone(),
                                                (kept_dirs).len(),
                                            );
                                        } else {
                                            let _ = dig.clone();
                                        };
                                    };
                                    for di in 0..(kept_dirs).len() {
                                        let mut sp: walk_RawDirItem = (kept_dirs)[di];
                                        let mut off: usize = (sp.off as usize);
                                        let mut len: usize = (sp.len as usize);
                                        let mut leaf: &[u8] =
                                            (&((names).as_slice())[off..(off + len)]);
                                        (children).push(LeanWork::Dir {
                                            value: lean_make_child_dir(
                                                &(job.path_cstr),
                                                job.rel_off,
                                                job.depth,
                                                leaf,
                                                sub_dig,
                                            ),
                                        });
                                    }
                                    lean_publish_children(
                                        &(*dig_mx),
                                        &(*pool),
                                        cfg.workers,
                                        &mut (local_stack),
                                        &mut (children),
                                        (job.depth <= 1u32),
                                    );
                                    if ((kept_files).len() > 0usize)
                                        && (((*pool).stop).load(std_sync_Ordering::Relaxed) == 0u32)
                                    {
                                        let mut trust_short: bool =
                                            lean_trusts_short_eof(&(dir), cfg.opts.follow);
                                        let mut dctx: LeanDirCtx = LeanDirCtx {
                                            path_cstr: (job.path_cstr).as_slice(),
                                            rel: rel_v,
                                            rel_off: if (job.depth == 0u32) {
                                                (path_len as u32)
                                            } else {
                                                job.rel_off
                                            },
                                            depth: job.depth,
                                            trust_short: trust_short,
                                        };
                                        if (job.depth == 0u32)
                                            && ((kept_dirs).len() == 0usize)
                                            && (cfg.workers > 1usize)
                                            && ((kept_files).len() > 1usize)
                                            && ((kept_files).len() <= PAR_BATCH_FILES)
                                            && flat_dir_wants_par(
                                                &(dir),
                                                &(names),
                                                &((kept_files).as_slice()),
                                                &(cfg.opts),
                                            )
                                        {
                                            let mut ordered: Vec<walk_RawDirItem> =
                                                sort_spans_desc_by_size(
                                                    &(dir),
                                                    &(names),
                                                    &((kept_files).as_slice()),
                                                    &(cfg.opts),
                                                );
                                            for ki in 1..(ordered).len() {
                                                lean_send_file_chunk(
                                                    &(*pool),
                                                    &(*dig_mx),
                                                    dctx,
                                                    &((names).as_slice()),
                                                    &((ordered).as_slice()),
                                                    ki,
                                                    (ki + 1usize),
                                                );
                                            }
                                            lean_process_files(
                                                cfg,
                                                &(*dig_mx),
                                                &(dir),
                                                dctx,
                                                &(names),
                                                &(&((ordered).as_slice())[0usize..1usize]),
                                                &(*pool),
                                                thresh,
                                                &mut (local_stack),
                                                &mut (shown_buf),
                                                &mut (scratch),
                                                &mut (out),
                                                &mut (ctx),
                                                &mut (log),
                                                &mut (totals),
                                                &mut (matched),
                                                &mut (had_error),
                                            );
                                        } else {
                                            lean_process_files(
                                                cfg,
                                                &(*dig_mx),
                                                &(dir),
                                                dctx,
                                                &(names),
                                                &((kept_files).as_slice()),
                                                &(*pool),
                                                thresh,
                                                &mut (local_stack),
                                                &mut (shown_buf),
                                                &mut (scratch),
                                                &mut (out),
                                                &mut (ctx),
                                                &mut (log),
                                                &mut (totals),
                                                &mut (matched),
                                                &mut (had_error),
                                            );
                                        };
                                    };
                                }
                                None => (),
                            };
                            if (((*pool).stop).load(std_sync_Ordering::Relaxed) == 0u32) {
                                lean_finish(&(*pool));
                            } else {
                                lean_release_stack(&(*dig_mx), &mut (local_stack));
                                break;
                            };
                        }
                    };
                }
                LeanWork::Files { value: job } => {
                    let mut path_len: usize = if ((job.path_cstr).len() > 0) {
                        ((job.path_cstr).len() - 1)
                    } else {
                        0
                    };
                    let mut ro: usize = (job.rel_off as usize);
                    let mut opened: Result<std_os_DirFd, i32> = match (|| -> Result<_, Errno> {
                        Ok({ Ok((open_dir_cstr(&(job.path_cstr), (job.depth == 0u32)))?) })
                    })() {
                        Ok(value) => value,
                        Err(Errno { code: code }) => Err(code),
                    };
                    match opened.clone() {
                        Err(code) => {
                            had_error = true;
                            if !(cfg.opts.no_messages) {
                                lean_note_err(
                                    &(*pool),
                                    fmt_errno_msg(
                                        (String::from_utf8_lossy(
                                            &(&((job.path_cstr).as_slice())[0..path_len]),
                                        )
                                        .into_owned())
                                        .as_bytes(),
                                        code,
                                    ),
                                );
                            };
                            if (((*pool).stop).load(std_sync_Ordering::Relaxed) == 0u32) {
                                lean_finish(&(*pool));
                            } else {
                                lean_release_stack(&(*dig_mx), &mut (local_stack));
                                break;
                            };
                        }
                        Ok(dir) => {
                            defer!(std_os_DirFd_close_quiet(dir.clone()));
                            let mut rel_v: &[u8] = if (path_len > ro) {
                                (&((job.path_cstr).as_slice())[ro..path_len])
                            } else {
                                (&((job.path_cstr).as_slice())[0..0])
                            };
                            let mut dctx: LeanDirCtx = LeanDirCtx {
                                path_cstr: (job.path_cstr).as_slice(),
                                rel: rel_v,
                                rel_off: job.rel_off,
                                depth: job.depth,
                                trust_short: job.trust_short,
                            };
                            lean_process_files(
                                cfg,
                                &(*dig_mx),
                                &(dir),
                                dctx,
                                &(job.names),
                                &((job.spans).as_slice()),
                                &(*pool),
                                thresh,
                                &mut (local_stack),
                                &mut (shown_buf),
                                &mut (scratch),
                                &mut (out),
                                &mut (ctx),
                                &mut (log),
                                &mut (totals),
                                &mut (matched),
                                &mut (had_error),
                            );
                            if (((*pool).stop).load(std_sync_Ordering::Relaxed) == 0u32) {
                                lean_finish(&(*pool));
                            } else {
                                lean_release_stack(&(*dig_mx), &mut (local_stack));
                                break;
                            };
                        }
                    };
                }
            };
        }
    };
    lean_release_stack(&(*dig_mx), &mut (local_stack));
    lean_flush(&(*pool), cfg, &mut (out));
    LeanWorkerRes {
        totals: totals,
        matched: matched,
        had_error: had_error,
    }
}

// apps/bgrep/walk/par_sched.blood:751
pub fn par_walk_direct_unsorted(
    mut root_path: &[u8],
    mut shown_prefix: &[u8],
    mut root_ig: &walk_RootIgnore,
    mut root_dig: walk_DirIgnore,
    mut opts: &Options,
    mut engine: &Engine,
    mut color: bool,
    mut workers: usize,
    mut flush_cap: usize,
    mut sink_mode: SinkMode,
    mut init_had_error: bool,
    mut totals: &mut Totals,
    mut sink: &mut Bytes,
) -> Result<ParDirOutcome, Errno> {
    Ok({
        let mut shape: Shape = file_shape(&(*opts));
        let mut cfg: LeanWalkCfg = LeanWalkCfg {
            opts: &(*opts),
            engine: &(*engine),
            color: color,
            shape: shape,
            early_64k: is_early_stream(&(*opts), shape),
            workers: workers,
            flush_cap: flush_cap,
            sink_mode: sink_mode,
            shown_prefix: shown_prefix,
            root_ig: &(*root_ig),
        };
        let mut dig_mx: std_sync_Mutex<walk_DigBank> = std_sync_Mutex_new(walk_DigBank_new());
        let mut root_dig_id: usize = if (*opts).no_ignore {
            let _ = root_dig.clone();
            0usize
        } else {
            walk_publish_dig(&(dig_mx), root_dig.clone(), 1usize)
        };
        let mut work_ch: std_sync_Channel<LeanWork> = std_sync_Channel_unbounded();
        let mut seed_cstr: Bytes = make_cstr_bytes(root_path);
        let mut seed_len: usize = if ((seed_cstr).len() > 0) {
            ((seed_cstr).len() - 1)
        } else {
            0
        };
        let mut seed: LeanDirJob = LeanDirJob {
            path_cstr: seed_cstr.clone(),
            rel_off: (seed_len as u32),
            depth: 0u32,
            dig_id: root_dig_id,
        };
        let _ = (work_ch).send(LeanWork::Dir {
            value: seed.clone(),
        });
        let mut live: std_sync_Atomic<usize> = std_sync_Atomic_new(1usize);
        let mut idle: std_sync_Atomic<u32> = std_sync_Atomic_new(0u32);
        let mut stop: std_sync_Atomic<u32> = std_sync_Atomic_new(0u32);
        let mut out_mx: std_sync_Mutex<LeanOut> = std_sync_Mutex_new(LeanOut {
            captured: Vec::<u8>::new(),
            errs: vec![],
            epipe: false,
            write_errno: 0,
        });
        let mut pool: LeanPool = LeanPool {
            ch: work_ch.clone(),
            live: live.clone(),
            idle: idle.clone(),
            stop: stop.clone(),
            out: out_mx.clone(),
        };
        let mut n_w: usize = if (workers > 1usize) { workers } else { 1usize };
        let mut w_outs: Vec<LeanWorkerRes> =
            std_tasks_run_workers(n_w, |_wi| run_lean_worker(cfg, &(dig_mx), &(pool)));
        let LeanPool {
            ch: work_ch,
            live: live,
            idle: idle,
            stop: stop,
            out: out_mx,
        } = pool.clone();
        let mut rest: Vec<LeanWork> = std_sync_Channel_into_vec(work_ch.clone());
        while ((rest).len() > 0) {
            let mut gone: LeanWork = match (|| -> Result<_, NotFound> {
                Ok({ ((rest).pop().ok_or(NotFound {}))? })
            })() {
                Ok(value) => value,
                Err(NotFound {}) => break,
            };
            lean_release_work(&(dig_mx), gone.clone());
        }
        let mut _bank: walk_DigBank = std_sync_Mutex_into_inner(dig_mx.clone());
        let _ = std_sync_Atomic_into_inner(live.clone());
        let _ = std_sync_Atomic_into_inner(idle.clone());
        let _ = std_sync_Atomic_into_inner(stop.clone());
        let mut lo: LeanOut = std_sync_Mutex_into_inner(out_mx.clone());
        if (lo.write_errno != 0) {
            return Err(Errno {
                code: lo.write_errno,
            });
        };
        if lo.epipe {
            return Err(Errno { code: sys::EPIPE });
        };
        for msg in (lo.errs).iter().cloned() {
            std_sys_Stdio_eprintln(msg.to_owned());
        }
        if (matches!(sink_mode, SinkMode::Buffer)) && ((lo.captured).len() > 0) {
            (*sink).extend_from_slice(&((lo.captured).as_slice()));
        };
        let mut matched: bool = false;
        let mut had_error: bool = init_had_error;
        for r in (w_outs).iter().cloned() {
            Totals_add(&mut (*totals), r.totals);
            if r.matched {
                matched = true;
            };
            if r.had_error {
                had_error = true;
            };
        }
        ParDirOutcome {
            matched: matched,
            had_error: had_error,
            peak_buffered_bytes: 0,
        }
    })
}

// apps/bgrep/walk/par_sched.blood:806
pub fn par_search_dir_cached(
    mut root_path: &[u8],
    mut prefix_mode: RootPrefix,
    mut global_ignore: &Option<String>,
    mut excludes: &[walk_Glob],
    mut opts: &Options,
    mut engine: &Engine,
    mut color: bool,
    mut workers: usize,
    mut sink_mode: SinkMode,
    mut frag_bytes: &[u8],
    mut totals: &mut Totals,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<ParDirOutcome, Errno> {
    Ok({
        (par_search_dir_inner(
            root_path,
            prefix_mode,
            &(*global_ignore),
            &(excludes),
            &(*opts),
            &(*engine),
            color,
            workers,
            default_reorder_caps(),
            sink_mode,
            frag_bytes,
            &mut (*totals),
            &mut (*sink),
            &mut (*ctx),
        ))?
    })
}

// apps/bgrep/walk/par_sched.blood:815
pub fn par_search_dir(
    mut root_path: &[u8],
    mut prefix_mode: RootPrefix,
    mut global_ignore: &Option<String>,
    mut excludes: &[walk_Glob],
    mut opts: &Options,
    mut engine: &Engine,
    mut color: bool,
    mut workers: usize,
    mut sink_mode: SinkMode,
    mut totals: &mut Totals,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<ParDirOutcome, Errno> {
    Ok({
        (par_search_dir_with_caps(
            root_path,
            prefix_mode,
            &(*global_ignore),
            &(excludes),
            &(*opts),
            &(*engine),
            color,
            workers,
            default_reorder_caps(),
            sink_mode,
            &mut (*totals),
            &mut (*sink),
            &mut (*ctx),
        ))?
    })
}
