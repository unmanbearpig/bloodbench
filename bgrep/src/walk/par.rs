// Ported from apps/bgrep/walk/par.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/walk/par.blood:8
pub fn take_dig(mut walk_mutex: &std_sync_Mutex<WalkState>, mut dig_id: usize) -> walk_DirIgnore {
    if (dig_id == 0usize) {
        return walk_DirIgnore_root(false);
    };
    (*walk_mutex).with(|st| walk_DigBank_take(&mut ((*st).dig_bank), dig_id))
}

// apps/bgrep/walk/par.blood:14
pub fn bank_publish(
    mut bank: &mut walk_DigBank,
    mut dig: walk_DirIgnore,
    mut init_refs: usize,
) -> usize {
    walk_DigBank_publish(&mut (*bank), dig.clone(), init_refs)
}

// apps/bgrep/walk/par.blood:19
pub fn release_sorted_dig(mut walk_mutex: &std_sync_Mutex<WalkState>, mut dig_id: usize) -> () {
    if (dig_id == 0usize) {
        return ();
    };
    (*walk_mutex).with(|st| walk_DigBank_release(&mut ((*st).dig_bank), dig_id));
}

// apps/bgrep/walk/par.blood:25
pub fn release_heap_digs(mut st: &mut WalkState) -> () {
    let mut n: usize = ((*st).work_heap).len();
    let mut i: usize = 0;
    while (i < n) {
        match (((*st).work_heap).pop().ok_or(NotFound {})) {
            Ok(it) => match it.clone() {
                WorkItem::Dir { value: dt } => {
                    walk_DigBank_release(&mut ((*st).dig_bank), dt.dig_id)
                }
                WorkItem::Files { value: _ } => (),
            },
            Err(NotFound {}) => break,
        };
        i += 1;
    }
}

// apps/bgrep/walk/par.blood:41
#[derive(Clone, Debug, PartialEq)]
pub struct SortedRun {
    pub shown_prefix: Bytes,
    pub glob_prefix: Bytes,
    pub opts: Options,
    pub engine: Engine,
}

// apps/bgrep/walk/par.blood:50
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct SortedRules<'a> {
    pub excludes: &'a [walk_Glob],
    pub root_ig: &'a walk_RootIgnore,
}

// apps/bgrep/walk/par.blood:56
#[derive(Clone, Debug)]
pub struct SortedPool {
    pub mutex: std_sync_Mutex<WalkState>,
    pub wake: std_sync_Channel<()>,
    pub captured: std_sync_Mutex<Bytes>,
    pub cfg: WalkRunCfg,
}

// apps/bgrep/walk/par.blood:64
#[derive(Clone, Debug, PartialEq)]
pub struct SortedWorker {
    pub log: FragmentLog,
    pub list: SortedListBufs,
    pub scratch: Bytes,
    pub ctx: Ctx,
}

// apps/bgrep/walk/par.blood:72
#[derive(Clone, Debug, PartialEq)]
pub struct SortedListBufs {
    pub dent: Bytes,
    pub names: Bytes,
    pub spans: Vec<walk_RawDirItem>,
}

// apps/bgrep/walk/par.blood:79
#[derive(Clone, Debug, PartialEq)]
pub struct SortedDirRef {
    pub rel: Bytes,
    pub cstr: Bytes,
    pub off: u32,
}

// apps/bgrep/walk/par.blood:87
#[derive(Clone, Debug, PartialEq)]
pub struct SortedDir {
    pub dir: std_os_DirFd,
    pub path_cstr: Bytes,
    pub rel_off: u32,
    pub depth: u32,
}

// apps/bgrep/walk/par.blood:95
#[derive(Clone, Debug, PartialEq)]
pub struct SortedBatchJob {
    pub dir_id: u32,
    pub dfs_key: usize,
    pub step_idx: u32,
    pub batch_idx: u32,
    pub start_i: usize,
    pub total_n: usize,
    pub reserved: usize,
    pub names: Bytes,
    pub spans: Vec<walk_RawDirItem>,
    pub out: Bytes,
}

// apps/bgrep/walk/par.blood:109
#[derive(Clone, Debug, PartialEq)]
pub struct SortedHugeJob {
    pub fd: std_os_Fd,
    pub size: usize,
    pub dir_id: u32,
    pub batch_idx: u32,
}

// apps/bgrep/walk/par.blood:118
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct SortedStreamProg {
    pub first_seen: bool,
    pub starts_sep: bool,
}

// apps/bgrep/walk/par.blood:123
pub fn partition_sorted_dir(
    mut sd: SortedDir,
    mut rel: &[u8],
    mut names: &Bytes,
    mut spans: &[walk_RawDirItem],
    mut run: &SortedRun,
    mut rules: SortedRules,
    mut dig: &walk_DirIgnore,
    mut walk_errors: &mut Vec<String>,
) -> (Vec<PendingChildDir>, Vec<FileBatch>, u32) {
    let mut subdirs: Vec<PendingChildDir> = vec![];
    let mut batches: Vec<FileBatch> = vec![];
    let mut cur_names: Bytes = Vec::<u8>::new();
    let mut cur_spans: Vec<walk_RawDirItem> = vec![];
    let mut glob_parent: Bytes = make_glob_parent_bytes(&(((*run).glob_prefix).as_slice()), rel);
    let mut ig_scratch: walk_EntryScratch = walk_EntryScratch_new();
    let mut glob_scratch: walk_EntryScratch = walk_EntryScratch_new();
    let mut descend: bool = can_descend_depth(&((*run).opts), (sd.depth as usize));
    let mut has_dirs: bool = 'done: {
        for sp in (spans).iter().cloned() {
            if let std_sys_FileKind::Dir = (sp.kind) {
                break 'done true;
            };
        }
        { false }
    };
    let mut plain_batch_files: usize =
        if (sd.depth > 0u32) && !(has_dirs) && !((*run).opts.search_zip) {
            256usize
        } else if (sd.depth == 0u32)
            && !(has_dirs)
            && !((*run).opts.search_zip)
            && flat_dir_wants_par(&(sd.dir), &(*names), &(spans), &((*run).opts))
        {
            1usize
        } else {
            SORT_BATCH_FILES
        };
    let mut cur_zip: bool = false;
    let mut order_pos: u32 = 0;
    for sp in (spans).iter().cloned() {
        let mut is_dir: bool = matches!(sp.kind, std_sys_FileKind::Dir);
        let mut is_broken_sym: bool =
            ((*run).opts.follow && (matches!(sp.kind, std_sys_FileKind::Symlink)));
        let mut off: usize = (sp.off as usize);
        let mut len: usize = (sp.len as usize);
        let mut leaf: &[u8] = (&((*names).as_slice())[off..(off + len)]);
        let mut keep: bool = keep_dir_entry(
            &((*run).opts),
            &(rules.excludes),
            &(rules.root_ig),
            &(*dig),
            &((glob_parent).as_slice()),
            rel,
            leaf,
            sp,
            &mut (ig_scratch),
            &mut (glob_scratch),
        );
        if !(keep) {
            continue;
        };
        if is_broken_sym {
            let mut eshown: Bytes =
                format_shown_leaf(&(((*run).shown_prefix).as_slice()), rel, leaf, true);
            (*walk_errors).push(fmt_errno_msg(
                &((eshown).as_slice()),
                broken_symlink_errno(&(sd.dir), &(*names), off, len),
            ));
            continue;
        };
        if is_dir {
            if !(descend) {
                continue;
            };
            if one_fs_crosses(&((*run).opts), &(sd.dir), &(*names), off, len) {
                continue;
            };
            if ((cur_spans).len() > 0) {
                (batches).push(FileBatch {
                    names: cur_names.clone(),
                    spans: cur_spans.clone(),
                    order_pos: order_pos,
                });
                cur_names = Vec::<u8>::new();
                cur_spans = vec![];
                cur_zip = false;
                order_pos += 1;
            };
            let mut lf: &[u8] = (&((*names).as_slice())[off..(off + len)]);
            let (crel, ccstr) = (
                join_rel_bytes(rel, lf),
                walk_join_path_cstr(&(sd.path_cstr), lf),
            );
            (subdirs).push(PendingChildDir {
                rel: crel.clone(),
                path_cstr: ccstr.clone(),
                rel_off: sd.rel_off,
                order_pos: order_pos,
            });
            order_pos += 1;
        } else {
            let mut is_zip: bool = ((*run).opts.search_zip && name_is_compressed(leaf));
            if ((cur_spans).len() > 0) && (*run).opts.search_zip && (is_zip != cur_zip) {
                (batches).push(FileBatch {
                    names: cur_names.clone(),
                    spans: cur_spans.clone(),
                    order_pos: order_pos,
                });
                cur_names = Vec::<u8>::new();
                cur_spans = vec![];
                cur_zip = false;
                order_pos += 1;
            };
            let mut noff: u32 = ((cur_names).len() as u32);
            (cur_names).extend_from_slice(&(&((*names).as_slice())[off..(off + len)]));
            (cur_names).push(0u8);
            (cur_spans).push(walk_RawDirItem {
                off: noff,
                len: sp.len,
                kind: sp.kind,
                hidden: sp.hidden,
                ino: 0usize,
                meta: BulkMeta {
                    present: false,
                    size: 0,
                    disk: 0,
                    mtime_ns: 0,
                    mode: 0,
                },
            });
            if ((cur_spans).len() == 1) {
                cur_zip = is_zip;
            };
            let mut batch_limit: usize = if (*run).opts.search_zip && cur_zip {
                PAR_ZIP_BATCH_FILES
            } else {
                plain_batch_files
            };
            if ((cur_spans).len() >= batch_limit) {
                (batches).push(FileBatch {
                    names: cur_names.clone(),
                    spans: cur_spans.clone(),
                    order_pos: order_pos,
                });
                cur_names = Vec::<u8>::new();
                cur_spans = vec![];
                cur_zip = false;
                order_pos += 1;
            };
        };
    }
    if ((cur_spans).len() > 0) {
        (batches).push(FileBatch {
            names: cur_names.clone(),
            spans: cur_spans.clone(),
            order_pos: order_pos,
        });
        order_pos += 1;
    };
    (subdirs.clone(), batches.clone(), order_pos)
}

// apps/bgrep/walk/par.blood:202
pub fn flush_sorted_stream_out(
    mut run: &SortedRun,
    mut pool: &SortedPool,
    mut tok: &std_tasks_CancelToken,
    mut cfg: WalkRunCfg,
    mut dir_id: u32,
    mut batch_idx: u32,
    mut has_match: bool,
    mut printed_before: bool,
    mut w: &mut SortedWorker,
    mut out: &mut Bytes,
    mut prog: &mut SortedStreamProg,
) -> () {
    if !((*prog).first_seen) && ((*out).len() > 0) {
        (*prog).first_seen = true;
        if !(printed_before) && ((*w).ctx.printed_any || has_match) {
            (*prog).starts_sep = true;
        };
    };
    if ((*out).len() >= cfg.sub_batch_cap) {
        let mut chunk_out: Bytes = (*out).clone();
        (*out) = take_worker_out_buf(&((*pool).mutex), (*run).opts.quiet);
        let mut cb: BatchResult = BatchResult {
            out: chunk_out.clone(),
            errs: vec![],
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
            starts_with_sep: (*prog).starts_sep,
            set_printed_any: true,
        };
        (*prog).starts_sep = false;
        (*w).ctx.printed_any = true;
        post_batch_chunk(
            &((*pool).mutex),
            &((*pool).wake),
            &((*pool).captured),
            &(*tok),
            &((*run).opts),
            cfg,
            dir_id,
            batch_idx,
            cb.clone(),
            false,
            0,
            None,
        );
    };
}

// apps/bgrep/walk/par.blood:220
pub fn stream_huge_preflight(
    mut shown: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut paint: &Paint,
    mut shape: Shape,
    mut st: &mut StreamState,
    mut from: usize,
    mut size: usize,
    mut read_step: usize,
    mut scratch: &mut Bytes,
    mut out: &mut Bytes,
    mut ctx: &mut Ctx,
    mut fd: &std_os_Fd,
    mut sink_mode: SinkMode,
) -> Result<Option<FileHit>, Many> {
    Ok({
        if (*opts).multiline {
            return Ok(Some(
                (search_multiline_raw_carry(
                    shown,
                    &(*opts),
                    &(*engine),
                    &mut (*scratch),
                    &mut (*out),
                    &mut (*ctx),
                    &(*paint),
                    shape,
                    &(*fd),
                    size,
                    PathOrigin::Walked,
                    sink_mode,
                ))?,
            ));
        };
        if let Some(left) = ((*st).remaining) {
            let mut passthru_on: bool =
                ((*opts).passthru && ((matches!((*opts).mode, Mode::Lines)) || (*opts).json));
            if (left == 0)
                && ((*st).stop_line == 0)
                && (!(passthru_on) || budget_spent((*opts).limit))
            {
                (*scratch).clear();
                return Ok(Some(
                    (finish_stream_ok(
                        shown,
                        &(*opts),
                        &(*engine),
                        (*st),
                        size,
                        &mut (*out),
                        &mut (*ctx),
                        &(*paint),
                        shape,
                        sink_mode,
                    ))?,
                ));
            };
        };
        if (size == 0) && ((*scratch).len() > 0) && !(matches!((*opts).encoding, Encoding::None)) {
            let (mut tc0, bskip) = Transcoder_sniff((*opts).encoding, &((*scratch).as_slice()));
            if Transcoder_needs_decode(tc0) {
                let mut raw_init: Bytes = (*scratch).clone();
                (*scratch) = Vec::<u8>::new();
                return Ok(Some(
                    (stream_transcoded_raw_prefix(
                        shown,
                        &(*opts),
                        &(*engine),
                        (*st),
                        tc0,
                        bskip,
                        raw_init.clone(),
                        &mut (*out),
                        &mut (*ctx),
                        &(*paint),
                        shape,
                        &(*fd),
                        PathOrigin::Walked,
                        sink_mode,
                    ))?,
                ));
            };
        };
        if !((*opts).text) && ((*scratch).len() > 0) {
            let mut init_nul: usize = find_nul_range(&((*scratch).as_slice()), 0, (*scratch).len());
            if (init_nul < (*scratch).len()) {
                let mut nul_abs: usize = ((*st).base + init_nul);
                if treat_as_binary(&(*opts), PathOrigin::Walked) && binary_scans_full(&(*opts)) {
                    if let None = ((*st).binary_offset) {
                        (*st).binary_offset = Some(nul_abs);
                    };
                } else if ((read_step > READ_BLOCK) || ((*scratch).len() > READ_BLOCK)) {
                    return Ok(Some(
                        (finish_huge_nul(
                            shown,
                            &(*opts),
                            &(*engine),
                            PathOrigin::Walked,
                            nul_abs,
                            from,
                            &mut (*st),
                            &mut (*scratch),
                            &mut (*out),
                            &mut (*ctx),
                            &(*paint),
                            shape,
                            &(*fd),
                            size,
                            sink_mode,
                        ))?,
                    ));
                } else {
                    (*st).binary_offset = Some(nul_abs);
                    let mut raw_tc: Transcoder = Transcoder_passthrough();
                    return Ok(Some(
                        (finish_stream_binary(
                            shown,
                            &(*opts),
                            &(*engine),
                            PathOrigin::Walked,
                            nul_abs,
                            &mut (raw_tc),
                            &mut (*st),
                            &mut (*scratch),
                            &mut (*out),
                            &mut (*ctx),
                            &(*paint),
                            shape,
                            &(*fd),
                            sink_mode,
                        ))?,
                    ));
                };
            };
        };
        None
    })
}

// apps/bgrep/walk/par.blood:262
pub fn read_stream_step(
    mut fd: &std_os_Fd,
    mut buf: &mut Bytes,
    mut step: usize,
) -> Result<usize, Errno> {
    Ok({
        if (step > READ_BLOCK) {
            ((*buf).read_from_fd((*fd).clone(), step))?
        } else {
            (read_append(&(*fd), &mut (*buf), step, step))?
        }
    })
}

// apps/bgrep/walk/par.blood:270
pub fn finish_stream_hit_nul(
    mut shown: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut nul_abs: usize,
    mut from: usize,
    mut size: usize,
    mut read_step: usize,
    mut st: &mut StreamState,
    mut scratch: &mut Bytes,
    mut out: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
    mut fd: &std_os_Fd,
    mut sink_mode: SinkMode,
) -> Result<FileHit, Many> {
    Ok({
        if (read_step > READ_BLOCK) {
            (finish_huge_nul(
                shown,
                &(*opts),
                &(*engine),
                PathOrigin::Walked,
                nul_abs,
                from,
                &mut (*st),
                &mut (*scratch),
                &mut (*out),
                &mut (*ctx),
                &(*paint),
                shape,
                &(*fd),
                size,
                sink_mode,
            ))?
        } else {
            (*st).binary_offset = Some(nul_abs);
            let mut raw_tc: Transcoder = Transcoder_passthrough();
            (finish_stream_binary(
                shown,
                &(*opts),
                &(*engine),
                PathOrigin::Walked,
                nul_abs,
                &mut (raw_tc),
                &mut (*st),
                &mut (*scratch),
                &mut (*out),
                &mut (*ctx),
                &(*paint),
                shape,
                &(*fd),
                sink_mode,
            ))?
        }
    })
}

// apps/bgrep/walk/par.blood:284
pub fn stream_walked_huge_sorted(
    mut shown: &[u8],
    mut job: SortedHugeJob,
    mut run: &SortedRun,
    mut pool: &SortedPool,
    mut tok: &std_tasks_CancelToken,
    mut w: &mut SortedWorker,
    mut out: &mut Bytes,
    mut prog: &mut SortedStreamProg,
    mut printed_before: bool,
) -> Result<FileHit, Many> {
    Ok({
        let SortedHugeJob {
            fd: fd,
            size: size,
            dir_id: dir_id,
            batch_idx: batch_idx,
        } = job.clone();
        let mut cfg: WalkRunCfg = (*pool).cfg;
        defer!(std_os_close_quiet(fd.clone()));
        if (*tok).is_cancelled() {
            return Ok(no_hit());
        };
        let mut shape: Shape = file_shape(&((*run).opts));
        let mut paint: Paint = make_paint(shown, &((*run).opts), cfg.color, shape);
        let mut st: StreamState = StreamState {
            base: 0,
            line_no: 1,
            remaining: file_limit(&((*run).opts)),
            matched_lines: 0,
            matches: 0,
            started: false,
            stopped: None,
            stop_line: 0,
            done: false,
            binary_offset: None,
            bytes_printed: 0,
            start_ns: if ((*run).opts.json || (*run).opts.stats) {
                std_perf_now_ns()
            } else {
                0
            },
        };
        let mut from: usize = 0;
        let mut read_step: usize = if (size == 0) { READ_BLOCK } else { CHUNK };
        if (((*w).scratch).capacity() < read_step) {
            ((*w).scratch).reserve((read_step - ((*w).scratch).len()));
        };
        let mut pre: Option<FileHit> = (stream_huge_preflight(
            shown,
            &((*run).opts),
            &((*run).engine),
            &(paint),
            shape,
            &mut (st),
            from,
            size,
            read_step,
            &mut ((*w).scratch),
            &mut (*out),
            &mut ((*w).ctx),
            &(fd),
            SinkMode::Buffer,
        ))?;
        match pre {
            Some(hit) => return Ok(hit),
            None => (),
        };
        let mut hit_nul: Option<usize> = None;
        {
            loop {
                if (*tok).is_cancelled() {
                    return Ok(no_hit());
                };
                if let Some(left) = (st.remaining) {
                    let mut passthru_on: bool = ((*run).opts.passthru
                        && ((matches!((*run).opts.mode, Mode::Lines)) || (*run).opts.json));
                    if (left == 0)
                        && (st.stop_line == 0)
                        && (!(passthru_on) || budget_spent((*run).opts.limit))
                    {
                        st.done = true;
                    };
                };
                if st.done {
                    break;
                };
                let mut cut: usize = last_line_end(&(((*w).scratch).as_slice()), from);
                if (cut > 0) {
                    (stream_part(
                        shown,
                        &((*run).opts),
                        &((*run).engine),
                        &mut (st),
                        &mut (*out),
                        &mut ((*w).ctx),
                        &(paint),
                        shape,
                        &(&(((*w).scratch).as_slice())[0..cut]),
                    ))?;
                    ((*w).scratch).consume(cut);
                    flush_sorted_stream_out(
                        &(*run),
                        &(*pool),
                        &(*tok),
                        cfg,
                        dir_id,
                        batch_idx,
                        (st.matched_lines > 0),
                        printed_before,
                        &mut (*w),
                        &mut (*out),
                        &mut (*prog),
                    );
                };
                from = ((*w).scratch).len();
                if st.done {
                    break;
                };
                if (*tok).is_cancelled() {
                    return Ok(no_hit());
                };
                let mut prev: usize = ((*w).scratch).len();
                let mut got: usize = (read_stream_step(&(fd), &mut ((*w).scratch), read_step))?;
                if (got == 0) {
                    if (((*w).scratch).len() > 0) {
                        (stream_part(
                            shown,
                            &((*run).opts),
                            &((*run).engine),
                            &mut (st),
                            &mut (*out),
                            &mut ((*w).ctx),
                            &(paint),
                            shape,
                            &(((*w).scratch).as_slice()),
                        ))?;
                        ((*w).scratch).clear();
                    };
                    break;
                };
                if !((*run).opts.text) {
                    let mut nul_rel: usize =
                        find_nul_range(&(((*w).scratch).as_slice()), prev, ((*w).scratch).len());
                    if (nul_rel < ((*w).scratch).len()) {
                        let mut nul_abs: usize = (st.base + nul_rel);
                        if (size > 0) && late_nul_named(&((*run).opts), PathOrigin::Walked) {
                            match open_late_nul_map(
                                &((*run).opts),
                                PathOrigin::Walked,
                                shape,
                                nul_abs,
                                st.base,
                                &(fd),
                            ) {
                                Some(map) => {
                                    defer!({
                                        let _ = std_ReadMap_close(map.clone());
                                        ();
                                    });
                                    let mut raw: &[u8] = std_ReadMap_view_of(&map);
                                    ((*w).scratch).clear();
                                    let mut text: Options = copy_options(&((*run).opts));
                                    text.text = true;
                                    text.binary = false;
                                    st.binary_offset = None;
                                    while (st.base < raw.len())
                                        && !(st.done)
                                        && !((*tok).is_cancelled())
                                    {
                                        if let Some(hit) = ((step_mapped_chunk(
                                            shown,
                                            &((*run).opts),
                                            &(text),
                                            &((*run).engine),
                                            raw,
                                            &mut (st),
                                            &mut ((*w).scratch),
                                            &mut (*out),
                                            &mut ((*w).ctx),
                                            &(paint),
                                            shape,
                                            &(fd),
                                            SinkMode::Buffer,
                                            PathOrigin::Walked,
                                        ))?) {
                                            return Ok(hit);
                                        };
                                        flush_sorted_stream_out(
                                            &(*run),
                                            &(*pool),
                                            &(*tok),
                                            cfg,
                                            dir_id,
                                            batch_idx,
                                            (st.matched_lines > 0),
                                            printed_before,
                                            &mut (*w),
                                            &mut (*out),
                                            &mut (*prog),
                                        );
                                    }
                                    if (*tok).is_cancelled() {
                                        return Ok(no_hit());
                                    };
                                    return Ok((finish_stream_ok(
                                        shown,
                                        &(text),
                                        &((*run).engine),
                                        st,
                                        raw.len(),
                                        &mut (*out),
                                        &mut ((*w).ctx),
                                        &(paint),
                                        shape,
                                        SinkMode::Buffer,
                                    ))?);
                                }
                                None => (),
                            };
                        };
                        if treat_as_binary(&((*run).opts), PathOrigin::Walked)
                            && binary_scans_full(&((*run).opts))
                        {
                            if let None = (st.binary_offset) {
                                st.binary_offset = Some(nul_abs);
                            };
                        } else {
                            hit_nul = Some(nul_abs);
                            break;
                        };
                    };
                };
            }
        };
        match hit_nul {
            Some(nul_abs) => {
                (finish_stream_hit_nul(
                    shown,
                    &((*run).opts),
                    &((*run).engine),
                    nul_abs,
                    from,
                    size,
                    read_step,
                    &mut (st),
                    &mut ((*w).scratch),
                    &mut (*out),
                    &mut ((*w).ctx),
                    &(paint),
                    shape,
                    &(fd),
                    SinkMode::Buffer,
                ))?
            }
            None => {
                (finish_stream_ok(
                    shown,
                    &((*run).opts),
                    &((*run).engine),
                    st,
                    size,
                    &mut (*out),
                    &mut ((*w).ctx),
                    &(paint),
                    shape,
                    SinkMode::Buffer,
                ))?
            }
        }
    })
}

// apps/bgrep/walk/par.blood:374
pub fn lean_trusts_short_eof(mut dir: &std_os_DirFd, mut follow: bool) -> bool {
    if (follow || !(std_os_linux())) {
        return false;
    };
    let mut magic: usize = match (|| -> Result<_, Errno> { Ok({ ((*dir).linux_fs_magic())? }) })() {
        Ok(value) => value,
        Err(Errno { .. }) => return false,
    };
    ((((((magic == 0xEF53usize) || (magic == 0x5846_5342usize)) || (magic == 0x9123_683Eusize))
        || (magic == 0x0102_1994usize))
        || (magic == 0x794C_7630usize))
        || (magic == 0x2FC1_2FC1usize))
}

// apps/bgrep/walk/par.blood:389
pub fn lean_read_in_dir(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
    mut scratch: &mut Bytes,
    mut policy: ReadPolicy,
    mut trust_short: bool,
) -> Load {
    if ((!(trust_short) || !(matches!(policy.known_size, None)))
        || !(matches!(policy.encoding, Encoding::Auto)
            || matches!(policy.encoding, Encoding::None)))
    {
        return read_lean_in_dir(&(*dir), &(*names), off, len, &mut (*scratch), policy);
    };
    if (((*scratch).capacity() < READ_BLOCK) || ((*scratch).capacity() > WALKED_WHOLE_MAX)) {
        (*scratch) = Vec::<u8>::with_capacity(READ_BLOCK);
    } else {
        (*scratch).clear();
    };
    let mut cap_now: usize = (*scratch).capacity();
    let mut opened: Result<std_os_Fd, i32> = match (|| -> Result<_, Errno> {
        Ok({ Ok(((*dir).open_file_at_in((*names).clone(), off, len))?) })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => Err(code),
    };
    match opened.clone() {
        Err(code) => Load::Failed { code: code },
        Ok(fd) => {
            let mut got_res: Result<usize, i32> = match (|| -> Result<_, Errno> {
                Ok({ Ok(((*scratch).read_from_fd(fd.clone(), READ_BLOCK))?) })
            })() {
                Ok(value) => value,
                Err(Errno { code: code }) => Err(code),
            };
            let mut got: usize = match got_res.clone() {
                Err(code) => {
                    std_os_close_quiet(fd.clone());
                    return Load::Failed { code: code };
                }
                Ok(n) => n,
            };
            let mut short_read: bool = (got < cap_now);
            let mut needs_bom: bool = (((matches!(policy.encoding, Encoding::Auto)) && (got > 0))
                && ((*scratch).as_bytes()[0] >= 0xEFu8));
            if short_read && !(needs_bom) {
                std_os_close_quiet(fd.clone());
                if let BinaryScan::Check = (policy.binary) {
                    let mut nul: usize = find_nul_range(&((*scratch).as_slice()), 0, got);
                    if (nul < got) {
                        return Load::Binary {
                            at: nul,
                            stream: (nul >= READ_BLOCK),
                        };
                    };
                };
                return Load::Whole;
            };
            read_lean_fd_from_head(
                fd.clone(),
                &mut (*scratch),
                cap_now,
                got,
                (got == 0),
                WALKED_WHOLE_MAX,
                policy,
            )
        }
    }
}

// apps/bgrep/walk/par.blood:427
pub fn is_par_direct_step(mut opts: &Options, mut fcfg: WalkFileCfg) -> bool {
    ((((!((*opts).search_zip) && !((*opts).null_data)) && !(fcfg.early_64k))
        && (matches!((*opts).fragments, None)))
        && is_direct_human(&(*opts), fcfg.color, fcfg.shape))
}

// apps/bgrep/walk/par.blood:436
pub fn par_walked_step(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
    mut shown_buf: &mut Bytes,
    mut opts: &Options,
    mut engine: &Engine,
    mut fcfg: WalkFileCfg,
    mut trust_short_eof: bool,
    mut frag_bytes: &[u8],
    mut scratch: &mut Bytes,
    mut out: &mut Bytes,
    mut ctx: &mut Ctx,
    mut log: &mut FragmentLog,
) -> WalkFileStep {
    let mut nr: bool = false;
    par_walked_step_in(
        &(*dir),
        &(*names),
        off,
        len,
        &mut (*shown_buf),
        &(*opts),
        &(*engine),
        fcfg,
        trust_short_eof,
        frag_bytes,
        &mut (*scratch),
        &mut (*out),
        &mut (*ctx),
        &mut (*log),
        &mut (nr),
    )
}

// apps/bgrep/walk/par.blood:445
pub fn par_walked_step_in(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
    mut shown_buf: &mut Bytes,
    mut opts: &Options,
    mut engine: &Engine,
    mut fcfg: WalkFileCfg,
    mut trust_short_eof: bool,
    mut frag_bytes: &[u8],
    mut scratch: &mut Bytes,
    mut out: &mut Bytes,
    mut ctx: &mut Ctx,
    mut log: &mut FragmentLog,
    mut non_replayable: &mut bool,
) -> WalkFileStep {
    if is_par_direct_step(&(*opts), fcfg) {
        let mut policy = read_policy(&(*opts));
        policy.expect_reg = fcfg.expect_reg;
        let mut loaded: Load = lean_read_in_dir(
            &(*dir),
            &(*names),
            off,
            len,
            &mut (*scratch),
            policy,
            trust_short_eof,
        );
        match loaded.clone() {
            Load::Whole => {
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
                return WalkFileStep::Done { res: res.clone() };
            }
            Load::Huge {
                fd: hfd,
                size: size,
            } => {
                if (size == 0) {
                    (*non_replayable) = true;
                };
                return WalkFileStep::Huge {
                    fd: hfd.clone(),
                    size: size,
                    key: None,
                    existing_pos: 0,
                };
            }
            Load::Failed { code: code } => return WalkFileStep::Done { res: Err(code) },
            Load::Binary {
                at: at,
                stream: stream,
            } => {
                let mut can_stream: bool = (stream || (at >= READ_BLOCK));
                if !((*opts).binary) && !(can_stream) {
                    if (!(reports_walked_binary_prefix(&(*opts), at))
                        || (line_begin(&((*scratch).as_slice()), at) == 0))
                    {
                        return WalkFileStep::Done { res: Ok(no_hit()) };
                    };
                    let mut shown: &[u8] = (*shown_buf).as_slice();
                    let mut res: Result<FileHit, i32> = match (|| -> Result<_, Many> {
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
                    };
                    return WalkFileStep::Done { res: res.clone() };
                };
                if (*opts).binary
                    && (!(can_stream)
                        || (binary_scans_full(&(*opts))
                            && !((at >= READ_BLOCK)
                                && late_nul_named(&(*opts), PathOrigin::Walked))))
                {
                    let mut shown: &[u8] = (*shown_buf).as_slice();
                    let mut res: Result<FileHit, i32> = match (|| -> Result<_, Many> {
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
                    };
                    return WalkFileStep::Done { res: res.clone() };
                };
                let mut shown: &[u8] = (*shown_buf).as_slice();
                let mut sfcfg: WalkFileCfg = fcfg;
                sfcfg.early_64k = true;
                (*non_replayable) = true;
                return search_walked_in_dir(
                    &(*dir),
                    &(*names),
                    off,
                    len,
                    shown,
                    &(*opts),
                    &(*engine),
                    sfcfg,
                    frag_bytes,
                    &mut (*scratch),
                    &mut (*out),
                    &mut (*ctx),
                    &mut (*log),
                );
            }
            Load::HugeBom {
                fd: bfd,
                size: size,
                tc: tc,
            } => {
                if (size == 0) {
                    (*non_replayable) = true;
                };
                defer!(std_os_close_quiet(bfd.clone()));
                let mut shown: &[u8] = (*shown_buf).as_slice();
                let mut paint: Paint = make_paint(shown, &(*opts), fcfg.color, fcfg.shape);
                let mut res: Result<FileHit, i32> = match (|| -> Result<_, Many> {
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
                return WalkFileStep::Done { res: res.clone() };
            }
        };
    };
    let mut shown: &[u8] = (*shown_buf).as_slice();
    (*non_replayable) = true;
    search_walked_in_dir(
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
    )
}

// apps/bgrep/walk/par.blood:521
pub fn inline_huge_fd_search(
    mut shown: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut fcfg: WalkFileCfg,
    mut hfd: &std_os_Fd,
    mut size: usize,
    mut tok: &std_tasks_CancelToken,
    mut scratch: &mut Bytes,
    mut out: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<FileHit, Many> {
    Ok({
        let mut shape: Shape = fcfg.shape;
        let mut paint: Paint = make_paint(shown, &(*opts), fcfg.color, shape);
        let mut step: usize = if (size == 0) { READ_BLOCK } else { CHUNK };
        if ((*scratch).capacity() < step) {
            (*scratch).reserve((step - (*scratch).len()));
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
            start_ns: if ((*opts).json || (*opts).stats) {
                std_perf_now_ns()
            } else {
                0
            },
        };
        let mut from: usize = 0;
        let mut pre: Option<FileHit> = (stream_huge_preflight(
            shown,
            &(*opts),
            &(*engine),
            &(paint),
            shape,
            &mut (st),
            from,
            size,
            step,
            &mut (*scratch),
            &mut (*out),
            &mut (*ctx),
            &(*hfd),
            fcfg.sink_mode,
        ))?;
        match pre {
            Some(hit) => return Ok(hit),
            None => (),
        };
        let mut hit_nul: Option<usize> = None;
        {
            loop {
                if (*tok).is_cancelled() {
                    return Ok(no_hit());
                };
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
                let mut cut: usize = last_line_end(&((*scratch).as_slice()), from);
                if (cut > 0) {
                    (stream_part(
                        shown,
                        &(*opts),
                        &(*engine),
                        &mut (st),
                        &mut (*out),
                        &mut (*ctx),
                        &(paint),
                        shape,
                        &(&((*scratch).as_slice())[0..cut]),
                    ))?;
                    (*scratch).consume(cut);
                };
                from = (*scratch).len();
                if st.done {
                    break;
                };
                if (*tok).is_cancelled() {
                    return Ok(no_hit());
                };
                let mut prev: usize = (*scratch).len();
                let mut got: usize = (read_stream_step(&(*hfd), &mut (*scratch), step))?;
                if (got == 0) {
                    if ((*scratch).len() > 0) {
                        (stream_part(
                            shown,
                            &(*opts),
                            &(*engine),
                            &mut (st),
                            &mut (*out),
                            &mut (*ctx),
                            &(paint),
                            shape,
                            &((*scratch).as_slice()),
                        ))?;
                        (*scratch).clear();
                    };
                    break;
                };
                if !((*opts).text) {
                    let mut nul_rel: usize =
                        find_nul_range(&((*scratch).as_slice()), prev, (*scratch).len());
                    if (nul_rel < (*scratch).len()) {
                        let mut nul_abs: usize = (st.base + nul_rel);
                        if (size > 0) && late_nul_named(&(*opts), PathOrigin::Walked) {
                            if let Some(hit) = ((finish_late_nul(
                                shown,
                                &(*opts),
                                &(*engine),
                                nul_abs,
                                &mut (st),
                                &mut (*scratch),
                                &mut (*out),
                                &mut (*ctx),
                                &(paint),
                                shape,
                                &(*hfd),
                                fcfg.sink_mode,
                                PathOrigin::Walked,
                            ))?) {
                                return Ok(hit);
                            };
                        };
                        if treat_as_binary(&(*opts), PathOrigin::Walked)
                            && binary_scans_full(&(*opts))
                        {
                            if let None = (st.binary_offset) {
                                st.binary_offset = Some(nul_abs);
                            };
                        } else {
                            hit_nul = Some(nul_abs);
                            break;
                        };
                    };
                };
            }
        };
        match hit_nul {
            Some(nul_abs) => {
                (finish_stream_hit_nul(
                    shown,
                    &(*opts),
                    &(*engine),
                    nul_abs,
                    from,
                    size,
                    step,
                    &mut (st),
                    &mut (*scratch),
                    &mut (*out),
                    &mut (*ctx),
                    &(paint),
                    shape,
                    &(*hfd),
                    fcfg.sink_mode,
                ))?
            }
            None => {
                (finish_stream_ok(
                    shown,
                    &(*opts),
                    &(*engine),
                    st,
                    size,
                    &mut (*out),
                    &mut (*ctx),
                    &(paint),
                    shape,
                    fcfg.sink_mode,
                ))?
            }
        }
    })
}

// apps/bgrep/walk/par.blood:583
pub fn run_inline_huge_fd(
    mut shown: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut fcfg: WalkFileCfg,
    mut hfd: std_os_Fd,
    mut size: usize,
    mut tok: &std_tasks_CancelToken,
    mut scratch: &mut Bytes,
    mut out: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<FileHit, i32> {
    defer!(std_os_close_quiet(hfd.clone()));
    if (*tok).is_cancelled() {
        return Ok(no_hit());
    };
    match (|| -> Result<_, Many> {
        Ok({
            Ok((inline_huge_fd_search(
                shown,
                &(*opts),
                &(*engine),
                fcfg,
                &(hfd),
                size,
                &(*tok),
                &mut (*scratch),
                &mut (*out),
                &mut (*ctx),
            ))?)
        })
    })() {
        Ok(value) => value,
        Err(Many::Errno(Errno { code: code })) => Err(code),
        Err(Many::NotFound(NotFound {})) => Err(sys::EINVAL),
        Err(e) => unreachable!("{e:?}"),
    }
}

// apps/bgrep/walk/par.blood:594
#[derive(Clone, Debug, PartialEq)]
pub enum InlineBatch {
    Bail,
    Done { res: BatchResult },
    Partial { res: BatchResult, next_idx: usize },
}

// apps/bgrep/walk/par.blood:600
pub fn try_inline_batch(
    mut dir: &std_os_DirFd,
    mut dir_rel: &[u8],
    mut fb: &FileBatch,
    mut init_out: Bytes,
    mut run: &SortedRun,
    mut pool: &SortedPool,
    mut tok: &std_tasks_CancelToken,
    mut w: &mut SortedWorker,
) -> InlineBatch {
    if let Mode::Files = ((*run).opts.mode) {
        return InlineBatch::Bail;
    };
    let mut cfg: WalkRunCfg = (*pool).cfg;
    let mut shape: Shape = file_shape(&((*run).opts));
    let mut fcfg: WalkFileCfg = WalkFileCfg {
        color: cfg.color,
        shape: shape,
        early_64k: is_early_stream(&((*run).opts), shape),
        sink_mode: SinkMode::Buffer,
        expect_reg: false,
        trust_short: false,
        allow_mmap: false,
    };
    if !(is_par_direct_step(&((*run).opts), fcfg)) {
        return InlineBatch::Bail;
    };
    let mut trust_short: bool = lean_trusts_short_eof(&(*dir), (*run).opts.follow);
    let mut need_path: bool = !((*run).opts.quiet && !((*run).opts.json));
    let mut out: Bytes = init_out.clone();
    (out).clear();
    let mut errs: Vec<String> = vec![];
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
    let mut starts_sep: bool = false;
    let mut first_seen: bool = false;
    let mut consumed_stream: bool = false;
    let mut shown_buf: Bytes = Vec::<u8>::with_capacity(if need_path { 128 } else { 0 });
    let mut shown_prefix_len: usize = 0;
    if need_path {
        format_shown_dir_into(
            &mut (shown_buf),
            &(((*run).shown_prefix).as_slice()),
            dir_rel,
        );
        shown_prefix_len = (shown_buf).len();
    };
    (*w).ctx.printed_any = false;
    for i in 0..((*fb).spans).len() {
        if (*tok).is_cancelled() {
            break;
        };
        let mut sp: walk_RawDirItem = ((*fb).spans)[i];
        let mut off: usize = (sp.off as usize);
        let mut len: usize = (sp.len as usize);
        if file_exceeds_max_size(&(*dir), &((*fb).names), off, len, &((*run).opts)) {
            continue;
        };
        if need_path {
            (shown_buf).truncate(shown_prefix_len);
            (shown_buf).extend_from_slice(&(&(((*fb).names).as_slice())[off..(off + len)]));
        };
        let mut lb: usize = (out).len();
        let mut pb: bool = (*w).ctx.printed_any;
        let mut step_nr: bool = !(matches!(sp.kind, std_sys_FileKind::File));
        let mut res: Result<FileHit, i32> = match par_walked_step_in(
            &(*dir),
            &((*fb).names),
            off,
            len,
            &mut (shown_buf),
            &((*run).opts),
            &((*run).engine),
            fcfg,
            (trust_short && (matches!(sp.kind, std_sys_FileKind::File))),
            b"",
            &mut ((*w).scratch),
            &mut (out),
            &mut ((*w).ctx),
            &mut ((*w).log),
            &mut (step_nr),
        ) {
            WalkFileStep::Huge {
                fd: hfd,
                size: size,
                ..
            } => {
                if (size == 0) {
                    consumed_stream = true;
                    run_inline_huge_fd(
                        &((shown_buf).as_slice()),
                        &((*run).opts),
                        &((*run).engine),
                        fcfg,
                        hfd.clone(),
                        size,
                        &(*tok),
                        &mut ((*w).scratch),
                        &mut (out),
                        &mut ((*w).ctx),
                    )
                } else {
                    std_os_close_quiet(hfd.clone());
                    shrink_scratch_if_large(&mut ((*w).scratch));
                    if consumed_stream && (i > 0) {
                        return InlineBatch::Partial {
                            res: BatchResult {
                                out: out.clone(),
                                errs: errs.clone(),
                                totals: totals,
                                matched: matched,
                                had_error: had_error,
                                starts_with_sep: starts_sep,
                                set_printed_any: (*w).ctx.printed_any,
                            },
                            next_idx: i,
                        };
                    };
                    return InlineBatch::Bail;
                }
            }
            WalkFileStep::Done { res: r } => {
                if step_nr {
                    consumed_stream = true;
                };
                r.clone()
            }
        };
        match res.clone() {
            Err(code) => {
                had_error = true;
                if !((*run).opts.no_messages) {
                    let mut ep: Bytes = format_shown_leaf(
                        &(((*run).shown_prefix).as_slice()),
                        dir_rel,
                        &(&(((*fb).names).as_slice())[off..(off + len)]),
                        true,
                    );
                    (errs).push(fmt_errno_msg(&((ep).as_slice()), code));
                };
            }
            Ok(hit) => {
                if record_hit(&mut (totals), hit) {
                    matched = true;
                    if Options_stop_on_match(&((*run).opts)) {
                        (*tok).cancel();
                        break;
                    };
                };
                if !(first_seen) && ((out).len() > lb) {
                    first_seen = true;
                    if !(pb) && (*w).ctx.printed_any {
                        starts_sep = true;
                    };
                };
            }
        };
        shrink_scratch_if_large(&mut ((*w).scratch));
        if ((i + 1) < ((*fb).spans).len()) && ((out).len() >= cfg.sub_batch_cap) {
            if consumed_stream {
                return InlineBatch::Partial {
                    res: BatchResult {
                        out: out.clone(),
                        errs: errs.clone(),
                        totals: totals,
                        matched: matched,
                        had_error: had_error,
                        starts_with_sep: starts_sep,
                        set_printed_any: (*w).ctx.printed_any,
                    },
                    next_idx: (i + 1),
                };
            };
            return InlineBatch::Bail;
        };
    }
    InlineBatch::Done {
        res: BatchResult {
            out: out.clone(),
            errs: errs.clone(),
            totals: totals,
            matched: matched,
            had_error: had_error,
            starts_with_sep: starts_sep,
            set_printed_any: (*w).ctx.printed_any,
        },
    }
}

// apps/bgrep/walk/par.blood:691
pub fn split_inline_batch_head(
    mut subdirs: &mut Vec<PendingChildDir>,
    mut batches: Vec<FileBatch>,
    mut total_steps: u32,
    mut split_idx: usize,
) -> (Vec<FileBatch>, u32) {
    let mut b_in: Vec<FileBatch> = batches.clone();
    let mut rev: Vec<FileBatch> = Vec::<FileBatch>::with_capacity((b_in).len());
    while let Ok(item) = ((b_in).pop().ok_or(NotFound {})) {
        (rev).push(item.clone());
    }
    let mut b0: FileBatch =
        match (|| -> Result<_, NotFound> { Ok({ ((rev).pop().ok_or(NotFound {}))? }) })() {
            Ok(value) => value,
            Err(NotFound {}) => return (vec![], total_steps),
        };
    let mut p0: u32 = b0.order_pos;
    let mut tail_spans: Vec<walk_RawDirItem> =
        Vec::<walk_RawDirItem>::with_capacity(((b0.spans).len() - split_idx));
    let mut ti: usize = split_idx;
    while (ti < (b0.spans).len()) {
        (tail_spans).push((b0.spans)[ti]);
        ti += 1usize;
    }
    let mut out_batches: Vec<FileBatch> = Vec::<FileBatch>::with_capacity(((rev).len() + 2usize));
    (out_batches).push(FileBatch {
        names: Vec::<u8>::new(),
        spans: vec![],
        order_pos: p0,
    });
    (out_batches).push(FileBatch {
        names: b0.names.clone(),
        spans: tail_spans.clone(),
        order_pos: (p0 + 1u32),
    });
    while let Ok(rest) = ((rev).pop().ok_or(NotFound {})) {
        let mut rp: u32 = (rest.order_pos + 1u32);
        (out_batches).push(FileBatch {
            names: rest.names.clone(),
            spans: rest.spans.clone(),
            order_pos: rp,
        });
    }
    for si in 0..(*subdirs).len() {
        if (((*subdirs)[si]).order_pos > p0) {
            ((*subdirs)[si]).order_pos += 1u32;
        };
    }
    (out_batches.clone(), (total_steps + 1u32))
}

// apps/bgrep/walk/par.blood:718
pub fn publish_failed_dir(
    mut walk_mutex: &std_sync_Mutex<WalkState>,
    mut wake_ch: &std_sync_Channel<()>,
    mut captured_out: &std_sync_Mutex<Bytes>,
    mut tok: &std_tasks_CancelToken,
    mut opts: &Options,
    mut cfg: WalkRunCfg,
    mut dir_id: u32,
    mut disp_dir: &str,
) -> () {
    let mut we_h: Vec<Vec<String>> = vec![vec![(disp_dir).to_owned()]];
    let mut lease: FlushLease = (*walk_mutex).with(|st| {
        let mut we: Vec<String> =
            match (|| -> Result<_, NotFound> { Ok({ ((we_h).pop().ok_or(NotFound {}))? }) })() {
                Ok(value) => value,
                Err(NotFound {}) => {
                    vec![]
                }
            };
        publish_dir_plan(
            &mut (*st),
            dir_id,
            0,
            Vec::<u8>::new(),
            Vec::<u8>::new(),
            0,
            walk_DirIgnore_root(false),
            vec![],
            we.clone(),
            vec![],
            vec![],
            0,
            None,
            true,
            &(*opts),
            cfg.max_free_bufs,
        );
        claim_flush_and_wakes(&mut (*st), &(*opts), cfg)
    });
    run_flush_lease(
        lease.clone(),
        &(*walk_mutex),
        &(*wake_ch),
        &(*captured_out),
        &(*tok),
        &(*opts),
        cfg,
    );
}

// apps/bgrep/walk/par.blood:732
#[derive(Clone, Debug, PartialEq)]
pub struct DirPlanBox {
    pub depth: u32,
    pub rel: Bytes,
    pub path_cstr: Bytes,
    pub ig: walk_DirIgnore,
    pub ancestors: Vec<DevIno>,
    pub walk_errors: Vec<String>,
    pub subdirs: Vec<PendingChildDir>,
    pub batches: Vec<FileBatch>,
    pub inline_b0: Option<BatchResult>,
}

// apps/bgrep/walk/par.blood:737
pub fn process_sorted_dir(
    mut dt: DirTask,
    mut init_out: Bytes,
    mut root_dir: &std_os_DirFd,
    mut root_path: &[u8],
    mut run: &SortedRun,
    mut rules: SortedRules,
    mut pool: &SortedPool,
    mut tok: &std_tasks_CancelToken,
    mut w: &mut SortedWorker,
) -> () {
    let DirTask {
        dir_id: dir_id,
        depth: dt_depth,
        rel: rel,
        path_cstr: path_cstr,
        rel_off: rel_off,
        dig_id: dt_dig,
        ancestors: dt_anc_in,
        inline_ok: inline_ok,
        ..
    } = dt.clone();
    let mut cfg: WalkRunCfg = (*pool).cfg;
    let mut dt_anc: Vec<DevIno> = dt_anc_in.clone();
    if (*tok).is_cancelled() {
        release_sorted_dig(&((*pool).mutex), dt_dig);
        let mut lease: FlushLease = ((*pool).mutex).with(|st| {
            if ((*st).pending_units > 0) {
                (*st).pending_units -= 1;
            };
            claim_flush_and_wakes(&mut (*st), &((*run).opts), cfg)
        });
        run_flush_lease(
            lease.clone(),
            &((*pool).mutex),
            &((*pool).wake),
            &((*pool).captured),
            &(*tok),
            &((*run).opts),
            cfg,
        );
        return ();
    };
    let mut disp_dir: String = join_root_rel(root_path, &((rel).as_slice()));
    let mut ig: walk_DirIgnore = take_dig(&((*pool).mutex), dt_dig);
    let mut opened: Result<std_os_DirFd, i32> = match (|| -> Result<_, Errno> {
        Ok({
            Ok((walk_open_dir_under_opt(&(*root_dir), &(path_cstr), rel_off, (*run).opts.follow))?)
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => Err(code),
    };
    let mut sub_dir: std_os_DirFd = match opened.clone() {
        Err(code) => {
            publish_failed_dir(
                &((*pool).mutex),
                &((*pool).wake),
                &((*pool).captured),
                &(*tok),
                &((*run).opts),
                cfg,
                dir_id,
                &(fmt_errno_msg((disp_dir).as_bytes(), code)),
            );
            return ();
        }
        Ok(d) => d.clone(),
    };
    defer!(std_os_DirFd_close_quiet(sub_dir.clone()));
    if (*run).opts.follow {
        if let Some(cid) = (dir_dev_ino(&(sub_dir))) {
            if ancestors_contain(&((dt_anc).as_slice()), cid) {
                publish_failed_dir(
                    &((*pool).mutex),
                    &((*pool).wake),
                    &((*pool).captured),
                    &(*tok),
                    &((*run).opts),
                    cfg,
                    dir_id,
                    &(fmt_loop_msg((disp_dir).as_bytes())),
                );
                return ();
            };
            (dt_anc).push(cid);
        };
    };
    let mut dots_res: Result<walk_DirMeta, i32> = match (|| -> Result<_, Errno> {
        Ok({
            Ok((bgrep_list_dir_raw(
                &(sub_dir),
                &((*run).opts),
                ListCfg {
                    has_excludes: (rules.excludes.len() > 0),
                    sort_entries: !(Options_stop_on_match(&((*run).opts))),
                },
                &mut ((*w).list.dent),
                &mut ((*w).list.names),
                &mut ((*w).list.spans),
            ))?)
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => Err(code),
    };
    let mut dots: walk_DirMeta = match dots_res.clone() {
        Err(code) => {
            publish_failed_dir(
                &((*pool).mutex),
                &((*pool).wake),
                &((*pool).captured),
                &(*tok),
                &((*run).opts),
                cfg,
                dir_id,
                &(fmt_errno_msg((disp_dir).as_bytes(), code)),
            );
            return ();
        }
        Ok(d) => d,
    };
    let mut walk_errors: Vec<String> = vec![];
    if !((*run).opts.no_ignore) {
        let _ = walk_DirIgnore_extend_in_dir_options(
            &mut (ig),
            &(sub_dir),
            (disp_dir).as_bytes(),
            &((rel).as_slice()),
            dots,
            gitignore_policy(&((*run).opts)),
            ignore_opts(&((*run).opts)),
            &mut (walk_errors),
        );
        resolve_walk_errors(&mut (walk_errors));
    };
    let mut split: SortedDir = SortedDir {
        dir: sub_dir.clone(),
        path_cstr: path_cstr.clone(),
        rel_off: rel_off,
        depth: dt_depth,
    };
    let (mut subdirs, batches, total_steps) = partition_sorted_dir(
        split,
        &((rel).as_slice()),
        &((*w).list.names),
        &(((*w).list.spans).as_slice()),
        &(*run),
        rules,
        &(ig),
        &mut (walk_errors),
    );
    shrink_dir_buf_if_large(&mut ((*w).list.dent));
    shrink_dir_buf_if_large(&mut ((*w).list.names));
    let mut do_inline: bool = ((((inline_ok && ((batches).len() > 0))
        && ((((subdirs).len() == 0) && ((batches).len() == 1))
            || ((((batches)[0]).spans).len() <= 8)))
        && !((*tok).is_cancelled()))
        && (total_steps < u32::MAX));
    let (inline_b0, batches, total_steps, spare_buf): (
        Option<BatchResult>,
        Vec<FileBatch>,
        u32,
        Bytes,
    ) = if do_inline {
        let mut ib: InlineBatch = try_inline_batch(
            &(sub_dir),
            &((rel).as_slice()),
            &((batches)[0]),
            init_out.clone(),
            &(*run),
            &(*pool),
            &(*tok),
            &mut (*w),
        );
        match ib.clone() {
            InlineBatch::Bail => (None, batches.clone(), total_steps, Vec::<u8>::new()),
            InlineBatch::Done { res: res } => (
                Some(res.clone()),
                batches.clone(),
                total_steps,
                Vec::<u8>::new(),
            ),
            InlineBatch::Partial {
                res: res,
                next_idx: next_idx,
            } => {
                let (nb, ns): (Vec<FileBatch>, u32) =
                    split_inline_batch_head(&mut (subdirs), batches.clone(), total_steps, next_idx);
                (Some(res.clone()), nb.clone(), ns, Vec::<u8>::new())
            }
        }
    } else {
        (None, batches.clone(), total_steps, init_out.clone())
    };
    let mut plan_h: Vec<DirPlanBox> = vec![DirPlanBox {
        depth: dt_depth,
        rel: rel.clone(),
        path_cstr: path_cstr.clone(),
        ig: ig.clone(),
        ancestors: dt_anc.clone(),
        walk_errors: walk_errors.clone(),
        subdirs: subdirs.clone(),
        batches: batches.clone(),
        inline_b0: inline_b0.clone(),
    }];
    let mut rec_h: Vec<Bytes> = if ((spare_buf).capacity() > 0) {
        vec![spare_buf.clone()]
    } else {
        vec![]
    };
    let mut lease: FlushLease = ((*pool).mutex).with(|st| {
        if (((*st).free_bufs).len() < cfg.max_free_bufs) {
            if let Ok(b) = ((rec_h).pop().ok_or(NotFound {})) {
                ((*st).free_bufs).push(b.clone());
            };
        };
        if let Ok(p) = ((plan_h).pop().ok_or(NotFound {})) {
            publish_dir_plan(
                &mut (*st),
                dir_id,
                p.depth,
                p.rel.clone(),
                p.path_cstr.clone(),
                rel_off,
                p.ig.clone(),
                p.ancestors.clone(),
                p.walk_errors.clone(),
                p.subdirs.clone(),
                p.batches.clone(),
                total_steps,
                p.inline_b0.clone(),
                true,
                &((*run).opts),
                cfg.max_free_bufs,
            );
        };
        claim_flush_and_wakes(&mut (*st), &((*run).opts), cfg)
    });
    run_flush_lease(
        lease.clone(),
        &((*pool).mutex),
        &((*pool).wake),
        &((*pool).captured),
        &(*tok),
        &((*run).opts),
        cfg,
    );
}

// apps/bgrep/walk/par.blood:812
pub fn post_dir_reopen_error(
    mut code: i32,
    mut job: SortedBatchJob,
    mut dir_rel: &[u8],
    mut run: &SortedRun,
    mut pool: &SortedPool,
    mut tok: &std_tasks_CancelToken,
) -> () {
    let SortedBatchJob {
        dir_id: dir_id,
        batch_idx: batch_idx,
        start_i: start_i,
        total_n: total_n,
        reserved: reserved,
        names: names,
        spans: spans,
        out: out,
        ..
    } = job.clone();
    let mut errs: Vec<String> = vec![];
    if !((*run).opts.no_messages) && (start_i < total_n) {
        let mut sp0: walk_RawDirItem = (spans)[start_i];
        let mut sh0: Bytes = format_shown_leaf(
            &(((*run).shown_prefix).as_slice()),
            dir_rel,
            &(&((names).as_slice())[(sp0.off as usize)..((sp0.off + sp0.len) as usize)]),
            true,
        );
        (errs).push(fmt_errno_msg(&((sh0).as_slice()), code));
    };
    let mut eb: BatchResult = BatchResult {
        out: out.clone(),
        errs: errs.clone(),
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
        had_error: true,
        starts_with_sep: false,
        set_printed_any: false,
    };
    post_batch_chunk(
        &((*pool).mutex),
        &((*pool).wake),
        &((*pool).captured),
        &(*tok),
        &((*run).opts),
        (*pool).cfg,
        dir_id,
        batch_idx,
        eb.clone(),
        true,
        reserved,
        None,
    );
}

// apps/bgrep/walk/par.blood:827
pub fn process_sorted_files(
    mut ft: FileTask,
    mut init_out: Bytes,
    mut dref: &SortedDirRef,
    mut root_dir: &std_os_DirFd,
    mut run: &SortedRun,
    mut pool: &SortedPool,
    mut tok: &std_tasks_CancelToken,
    mut w: &mut SortedWorker,
) -> () {
    let FileTask {
        dir_id: dir_id,
        dfs_key: dfs_key,
        step_idx: step_idx,
        batch_idx: batch_idx,
        at: at,
        names: names,
        spans: spans,
        reserved: reserved,
        ..
    } = ft.clone();
    let mut out: Bytes = init_out.clone();
    (out).clear();
    (*w).ctx.printed_any = false;
    let mut start_i: usize = (at as usize);
    let mut total_n: usize = (spans).len();
    if let Mode::Files = ((*run).opts.mode) {
        if (matches!((*run).opts.max_filesize, Some(_))) && (((*dref).rel).len() > 0) {
            let mut fdir_res: Result<std_os_DirFd, i32> = match (|| -> Result<_, Errno> {
                Ok({
                    Ok((walk_open_dir_under_opt(
                        &(*root_dir),
                        &((*dref).cstr),
                        (*dref).off,
                        (*run).opts.follow,
                    ))?)
                })
            })() {
                Ok(value) => value,
                Err(Errno { code: code }) => Err(code),
            };
            match fdir_res.clone() {
                Ok(fdir) => {
                    defer!(std_os_DirFd_close_quiet(fdir.clone()));
                    emit_files_batch(
                        &(fdir),
                        true,
                        SortedBatchJob {
                            dir_id: dir_id,
                            dfs_key: dfs_key,
                            step_idx: step_idx,
                            batch_idx: batch_idx,
                            start_i: start_i,
                            total_n: total_n,
                            reserved: reserved,
                            names: names.clone(),
                            spans: spans.clone(),
                            out: out.clone(),
                        },
                        &(((*dref).rel).as_slice()),
                        &(*run),
                        &(*pool),
                        &(*tok),
                    );
                }
                Err(code) => post_dir_reopen_error(
                    code,
                    SortedBatchJob {
                        dir_id: dir_id,
                        dfs_key: dfs_key,
                        step_idx: step_idx,
                        batch_idx: batch_idx,
                        start_i: start_i,
                        total_n: total_n,
                        reserved: reserved,
                        names: names.clone(),
                        spans: spans.clone(),
                        out: out.clone(),
                    },
                    &(((*dref).rel).as_slice()),
                    &(*run),
                    &(*pool),
                    &(*tok),
                ),
            };
        } else {
            emit_files_batch(
                &(*root_dir),
                (((*dref).rel).len() == 0),
                SortedBatchJob {
                    dir_id: dir_id,
                    dfs_key: dfs_key,
                    step_idx: step_idx,
                    batch_idx: batch_idx,
                    start_i: start_i,
                    total_n: total_n,
                    reserved: reserved,
                    names: names.clone(),
                    spans: spans.clone(),
                    out: out.clone(),
                },
                &(((*dref).rel).as_slice()),
                &(*run),
                &(*pool),
                &(*tok),
            );
        };
        return ();
    };
    if (((*dref).rel).len() == 0) {
        search_sorted_batch(
            &(*root_dir),
            SortedBatchJob {
                dir_id: dir_id,
                dfs_key: dfs_key,
                step_idx: step_idx,
                batch_idx: batch_idx,
                start_i: start_i,
                total_n: total_n,
                reserved: reserved,
                names: names.clone(),
                spans: spans.clone(),
                out: out.clone(),
            },
            &(((*dref).rel).as_slice()),
            &(*run),
            &(*pool),
            &(*tok),
            &mut (*w),
        );
        return ();
    };
    let mut bdir_res: Result<std_os_DirFd, i32> = match (|| -> Result<_, Errno> {
        Ok({
            Ok((walk_open_dir_under_opt(
                &(*root_dir),
                &((*dref).cstr),
                (*dref).off,
                (*run).opts.follow,
            ))?)
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => Err(code),
    };
    let mut bdir: std_os_DirFd = match bdir_res.clone() {
        Ok(d) => d.clone(),
        Err(code) => {
            post_dir_reopen_error(
                code,
                SortedBatchJob {
                    dir_id: dir_id,
                    dfs_key: dfs_key,
                    step_idx: step_idx,
                    batch_idx: batch_idx,
                    start_i: start_i,
                    total_n: total_n,
                    reserved: reserved,
                    names: names.clone(),
                    spans: spans.clone(),
                    out: out.clone(),
                },
                &(((*dref).rel).as_slice()),
                &(*run),
                &(*pool),
                &(*tok),
            );
            return ();
        }
    };
    defer!(std_os_DirFd_close_quiet(bdir.clone()));
    search_sorted_batch(
        &(bdir),
        SortedBatchJob {
            dir_id: dir_id,
            dfs_key: dfs_key,
            step_idx: step_idx,
            batch_idx: batch_idx,
            start_i: start_i,
            total_n: total_n,
            reserved: reserved,
            names: names.clone(),
            spans: spans.clone(),
            out: out.clone(),
        },
        &(((*dref).rel).as_slice()),
        &(*run),
        &(*pool),
        &(*tok),
        &mut (*w),
    );
}

// apps/bgrep/walk/par.blood:870
pub fn emit_files_batch(
    mut fdir: &std_os_DirFd,
    mut can_stat: bool,
    mut job: SortedBatchJob,
    mut dir_rel: &[u8],
    mut run: &SortedRun,
    mut pool: &SortedPool,
    mut tok: &std_tasks_CancelToken,
) -> () {
    let SortedBatchJob {
        dir_id: dir_id,
        dfs_key: dfs_key,
        step_idx: step_idx,
        batch_idx: batch_idx,
        start_i: start_i,
        total_n: total_n,
        reserved: reserved,
        names: names,
        spans: spans,
        out: out_in,
    } = job.clone();
    let mut cfg: WalkRunCfg = (*pool).cfg;
    let mut out: Bytes = out_in.clone();
    let mut errs: Vec<String> = vec![];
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
    let mut shown_buf: Bytes = Vec::<u8>::with_capacity(if !((*run).opts.quiet) { 128 } else { 0 });
    let mut shown_prefix_len: usize = 0;
    if !((*run).opts.quiet) {
        format_shown_dir_into(
            &mut (shown_buf),
            &(((*run).shown_prefix).as_slice()),
            dir_rel,
        );
        shown_prefix_len = (shown_buf).len();
    };
    for i in start_i..total_n {
        if (*tok).is_cancelled() {
            break;
        };
        let mut sp: walk_RawDirItem = (spans)[i];
        if can_stat
            && file_exceeds_max_size(
                &(*fdir),
                &(names),
                (sp.off as usize),
                (sp.len as usize),
                &((*run).opts),
            )
        {
            continue;
        };
        if !((*run).opts.quiet) {
            (shown_buf).truncate(shown_prefix_len);
            (shown_buf).extend_from_slice(
                &(&((names).as_slice())[(sp.off as usize)..((sp.off + sp.len) as usize)]),
            );
            push_path(
                &mut (out),
                &((shown_buf).as_slice()),
                &((*run).opts),
                cfg.color,
            );
        };
        matched = true;
        if Options_stop_on_match(&((*run).opts)) {
            (*tok).cancel();
            break;
        };
        if ((i + 1) < total_n) && ((out).len() >= cfg.sub_batch_cap) {
            let mut pb: BatchResult = BatchResult {
                out: out.clone(),
                errs: errs.clone(),
                totals: totals,
                matched: matched,
                had_error: false,
                starts_with_sep: false,
                set_printed_any: true,
            };
            let mut cont: FileTask = FileTask {
                dir_id: dir_id,
                dfs_key: dfs_key,
                step_idx: step_idx,
                batch_idx: batch_idx,
                at: ((i + 1) as u32),
                names: names.clone(),
                spans: spans.clone(),
                reserved: 0,
                deferred_huge: false,
            };
            post_batch_chunk(
                &((*pool).mutex),
                &((*pool).wake),
                &((*pool).captured),
                &(*tok),
                &((*run).opts),
                cfg,
                dir_id,
                batch_idx,
                pb.clone(),
                false,
                reserved,
                Some(cont.clone()),
            );
            return ();
        };
    }
    let mut db: BatchResult = BatchResult {
        out: out.clone(),
        errs: errs.clone(),
        totals: totals,
        matched: matched,
        had_error: false,
        starts_with_sep: false,
        set_printed_any: (matched && !((*run).opts.quiet)),
    };
    post_batch_chunk(
        &((*pool).mutex),
        &((*pool).wake),
        &((*pool).captured),
        &(*tok),
        &((*run).opts),
        cfg,
        dir_id,
        batch_idx,
        db.clone(),
        true,
        reserved,
        None,
    );
}

// apps/bgrep/walk/par.blood:907
pub fn search_sorted_batch(
    mut bdir: &std_os_DirFd,
    mut job: SortedBatchJob,
    mut dir_rel: &[u8],
    mut run: &SortedRun,
    mut pool: &SortedPool,
    mut tok: &std_tasks_CancelToken,
    mut w: &mut SortedWorker,
) -> () {
    let SortedBatchJob {
        dir_id: dir_id,
        dfs_key: dfs_key,
        step_idx: step_idx,
        batch_idx: batch_idx,
        start_i: start_i,
        total_n: total_n,
        reserved: reserved,
        names: names,
        spans: spans,
        out: init_out,
    } = job.clone();
    let mut cfg: WalkRunCfg = (*pool).cfg;
    let mut out: Bytes = init_out.clone();
    let mut errs: Vec<String> = vec![];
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
    let mut prog: SortedStreamProg = SortedStreamProg {
        first_seen: false,
        starts_sep: false,
    };
    let mut need_path: bool = !((*run).opts.quiet && !((*run).opts.json));
    let mut shape: Shape = file_shape(&((*run).opts));
    let mut fcfg: WalkFileCfg = WalkFileCfg {
        color: cfg.color,
        shape: shape,
        early_64k: is_early_stream(&((*run).opts), shape),
        sink_mode: SinkMode::Buffer,
        expect_reg: false,
        trust_short: false,
        allow_mmap: false,
    };
    let mut trust_short: bool = lean_trusts_short_eof(&(*bdir), (*run).opts.follow);
    let mut shown_buf: Bytes = Vec::<u8>::with_capacity(if need_path { 128 } else { 0 });
    let mut shown_prefix_len: usize = 0;
    if need_path {
        format_shown_dir_into(
            &mut (shown_buf),
            &(((*run).shown_prefix).as_slice()),
            dir_rel,
        );
        shown_prefix_len = (shown_buf).len();
    };
    for i in start_i..total_n {
        if (*tok).is_cancelled() {
            break;
        };
        let mut sp: walk_RawDirItem = (spans)[i];
        let mut off: usize = (sp.off as usize);
        let mut len: usize = (sp.len as usize);
        if file_exceeds_max_size(&(*bdir), &(names), off, len, &((*run).opts)) {
            continue;
        };
        if need_path {
            (shown_buf).truncate(shown_prefix_len);
            (shown_buf).extend_from_slice(&(&((names).as_slice())[off..(off + len)]));
        };
        let mut lb: usize = (out).len();
        let mut pb: bool = (*w).ctx.printed_any;
        let mut defer_huge: bool = false;
        let mut res: Result<FileHit, i32> = match par_walked_step(
            &(*bdir),
            &(names),
            off,
            len,
            &mut (shown_buf),
            &((*run).opts),
            &((*run).engine),
            fcfg,
            (trust_short && (matches!(sp.kind, std_sys_FileKind::File))),
            b"",
            &mut ((*w).scratch),
            &mut (out),
            &mut ((*w).ctx),
            &mut ((*w).log),
        ) {
            WalkFileStep::Done { res: r } => r.clone(),
            WalkFileStep::Huge {
                fd: hfd,
                size: size,
                key: _,
                existing_pos: _,
            } => {
                let mut can_now: bool = ((size == 0)
                    || ((i == start_i)
                        && ((*pool).mutex).with(|st| {
                            (is_exact_frontier_step(&(*st), dir_id, step_idx)
                                || (live_reorder_bytes(&(*st)) < cfg.caps.soft_cap))
                        })));
                if !(can_now) {
                    std_os_close_quiet(hfd.clone());
                    defer_huge = true;
                    Ok(no_hit())
                } else {
                    match (|| -> Result<_, Many> {
                        Ok({
                            Ok((stream_walked_huge_sorted(
                                &((shown_buf).as_slice()),
                                SortedHugeJob {
                                    fd: hfd.clone(),
                                    size: size,
                                    dir_id: dir_id,
                                    batch_idx: batch_idx,
                                },
                                &(*run),
                                &(*pool),
                                &(*tok),
                                &mut (*w),
                                &mut (out),
                                &mut (prog),
                                pb,
                            ))?)
                        })
                    })() {
                        Ok(value) => value,
                        Err(Many::Errno(Errno { code: code })) => Err(code),
                        Err(Many::NotFound(NotFound {})) => Err(sys::EINVAL),
                        Err(e) => unreachable!("{e:?}"),
                    }
                }
            }
        };
        if defer_huge {
            let mut partial: BatchResult = BatchResult {
                out: out.clone(),
                errs: errs.clone(),
                totals: totals,
                matched: matched,
                had_error: had_error,
                starts_with_sep: prog.starts_sep,
                set_printed_any: (*w).ctx.printed_any,
            };
            let mut cont: FileTask = FileTask {
                dir_id: dir_id,
                dfs_key: dfs_key,
                step_idx: step_idx,
                batch_idx: batch_idx,
                at: (i as u32),
                names: names.clone(),
                spans: spans.clone(),
                reserved: 0,
                deferred_huge: (i == start_i),
            };
            post_batch_chunk(
                &((*pool).mutex),
                &((*pool).wake),
                &((*pool).captured),
                &(*tok),
                &((*run).opts),
                cfg,
                dir_id,
                batch_idx,
                partial.clone(),
                false,
                reserved,
                Some(cont.clone()),
            );
            return ();
        };
        match res.clone() {
            Err(code) => {
                if (code == sys::EPIPE) {
                    ((*pool).mutex).with(|st| {
                        (*st).epipe = true;
                        release_heap_digs(&mut (*st));
                        ((*st).work_heap).clear();
                        (*st).pending_units = 0
                    });
                    (*tok).cancel();
                    ((*pool).wake).close();
                    break;
                };
                had_error = true;
                if !((*run).opts.no_messages) {
                    let mut ep: Bytes = format_shown_leaf(
                        &(((*run).shown_prefix).as_slice()),
                        dir_rel,
                        &(&((names).as_slice())[off..(off + len)]),
                        true,
                    );
                    (errs).push(fmt_errno_msg(&((ep).as_slice()), code));
                };
            }
            Ok(hit) => {
                if record_hit(&mut (totals), hit) {
                    matched = true;
                    if Options_stop_on_match(&((*run).opts)) {
                        (*tok).cancel();
                        break;
                    };
                };
                if !(prog.first_seen) && ((out).len() > lb) {
                    prog.first_seen = true;
                    if !(pb) && (*w).ctx.printed_any {
                        prog.starts_sep = true;
                    };
                };
            }
        };
        shrink_scratch_if_large(&mut ((*w).scratch));
        if ((i + 1) < total_n) && ((out).len() >= cfg.sub_batch_cap) && !((*tok).is_cancelled()) {
            let mut partial: BatchResult = BatchResult {
                out: out.clone(),
                errs: errs.clone(),
                totals: totals,
                matched: matched,
                had_error: had_error,
                starts_with_sep: prog.starts_sep,
                set_printed_any: (*w).ctx.printed_any,
            };
            let mut cont: FileTask = FileTask {
                dir_id: dir_id,
                dfs_key: dfs_key,
                step_idx: step_idx,
                batch_idx: batch_idx,
                at: ((i + 1) as u32),
                names: names.clone(),
                spans: spans.clone(),
                reserved: 0,
                deferred_huge: false,
            };
            post_batch_chunk(
                &((*pool).mutex),
                &((*pool).wake),
                &((*pool).captured),
                &(*tok),
                &((*run).opts),
                cfg,
                dir_id,
                batch_idx,
                partial.clone(),
                false,
                reserved,
                Some(cont.clone()),
            );
            return ();
        };
    }
    let mut fb: BatchResult = BatchResult {
        out: out.clone(),
        errs: errs.clone(),
        totals: totals,
        matched: matched,
        had_error: had_error,
        starts_with_sep: prog.starts_sep,
        set_printed_any: (*w).ctx.printed_any,
    };
    post_batch_chunk(
        &((*pool).mutex),
        &((*pool).wake),
        &((*pool).captured),
        &(*tok),
        &((*run).opts),
        cfg,
        dir_id,
        batch_idx,
        fb.clone(),
        true,
        reserved,
        None,
    );
}

// apps/bgrep/walk/par.blood:990
pub fn run_sorted_worker(
    mut root_dir: &std_os_DirFd,
    mut root_path: &[u8],
    mut run: &SortedRun,
    mut rules: SortedRules,
    mut pool: &SortedPool,
    mut tok: &std_tasks_CancelToken,
) -> () {
    let mut cfg: WalkRunCfg = (*pool).cfg;
    let mut w: SortedWorker = SortedWorker {
        list: SortedListBufs {
            dent: Vec::<u8>::new(),
            names: Vec::<u8>::new(),
            spans: vec![],
        },
        scratch: Vec::<u8>::new(),
        ctx: Ctx_new((*run).opts.before, (*run).opts.after),
        log: FragmentLog {
            rows: Vec::<u8>::new(),
            dir_rows: Vec::<u8>::new(),
            dirty: false,
        },
    };
    {
        loop {
            let mut cancelled_now: bool = (*tok).is_cancelled();
            let mut pop: PopOutcome = ((*pool).mutex).with(|st| {
                pop_work_item(
                    &mut (*st),
                    cfg,
                    PopCfg {
                        cancelled: cancelled_now,
                        quiet: (*run).opts.quiet,
                    },
                )
            });
            match pop.clone() {
                PopOutcome::Done => {
                    ((*pool).wake).close();
                    break;
                }
                PopOutcome::Wait => {
                    if let Err(_) = (((*pool).wake).recv()) {
                        let mut cancelled_wait: bool = (*tok).is_cancelled();
                        let mut done_now: bool = ((*pool).mutex).with(|st| {
                            if ((*st).parked_waiters > 0) {
                                (*st).parked_waiters -= 1;
                            };
                            (((((*st).pending_units == 0) || cancelled_wait) || (*st).epipe)
                                || ((*st).write_errno != 0))
                        });
                        if done_now {
                            break;
                        };
                    };
                }
                PopOutcome::Work {
                    item: item,
                    out_buf: out_buf,
                    dir_rel: dir_rel,
                    dir_cstr: dir_cstr,
                    rel_off: rel_off,
                } => match item.clone() {
                    WorkItem::Dir { value: dt } => process_sorted_dir(
                        dt.clone(),
                        out_buf.clone(),
                        &(*root_dir),
                        root_path,
                        &(*run),
                        rules,
                        &(*pool),
                        &(*tok),
                        &mut (w),
                    ),
                    WorkItem::Files { value: ft } => process_sorted_files(
                        ft.clone(),
                        out_buf.clone(),
                        &(SortedDirRef {
                            rel: dir_rel.clone(),
                            cstr: dir_cstr.clone(),
                            off: rel_off,
                        }),
                        &(*root_dir),
                        &(*run),
                        &(*pool),
                        &(*tok),
                        &mut (w),
                    ),
                },
            };
        }
    };
}
