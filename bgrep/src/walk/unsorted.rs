// Ported from apps/bgrep/walk/unsorted.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/walk/unsorted.blood:8
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct UnsortedWalk<'a> {
    pub excludes: &'a [walk_Glob],
    pub frag_bytes: &'a [u8],
    pub opts: &'a Options,
    pub engine: &'a Engine,
}

// apps/bgrep/walk/unsorted.blood:17
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct UnsortedPoolCfg {
    pub workers: usize,
    pub flush_cap: usize,
    pub color: bool,
    pub sink_mode: SinkMode,
}

// apps/bgrep/walk/unsorted.blood:25
#[derive(Clone, Debug)]
pub struct UnsortedPool {
    pub ch: std_sync_Channel<UnsortedWork>,
    pub live: std_sync_Atomic<usize>,
    pub idle: std_sync_Atomic<u32>,
    pub stop: std_sync_Atomic<u32>,
    pub out: std_sync_Mutex<UnsortedOut>,
}

// apps/bgrep/walk/unsorted.blood:35
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct UnsortedFiles<'a> {
    pub opts: &'a Options,
    pub engine: &'a Engine,
    pub frag_bytes: &'a [u8],
    pub fcfg: WalkFileCfg,
    pub flush_cap: usize,
    pub sink_mode: SinkMode,
}

// apps/bgrep/walk/unsorted.blood:46
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct UnsortedSpan {
    pub off: usize,
    pub len: usize,
}

// apps/bgrep/walk/unsorted.blood:53
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct UnsortedRange {
    pub start: usize,
    pub end: usize,
}

// apps/bgrep/walk/unsorted.blood:60
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct UnsortedSeedRoot<'a> {
    pub id: u32,
    pub dir: &'a std_os_DirFd,
    pub cstr: &'a Bytes,
    pub dig: &'a walk_DirIgnore,
    pub ig: &'a walk_RootIgnore,
}

// apps/bgrep/walk/unsorted.blood:69
#[derive(Clone, Debug, PartialEq)]
pub struct UnsortedWalkRoot<'a> {
    pub shown_prefix: Bytes,
    pub ig: walk_RootIgnore,
    pub in_repo: bool,
    pub errors: &'a [String],
}

// apps/bgrep/walk/unsorted.blood:77
#[derive(Clone, Debug, PartialEq)]
pub struct UnsortedListedRoot<'a> {
    pub dir: &'a std_os_DirFd,
    pub cstr: &'a Bytes,
    pub shown_prefix: Bytes,
    pub ig: walk_RootIgnore,
    pub dig: walk_DirIgnore,
    pub errors: &'a [String],
    pub names: Bytes,
    pub spans: &'a [walk_RawDirItem],
}

// apps/bgrep/walk/unsorted.blood:88
#[derive(Clone, Debug, PartialEq)]
pub struct UnsortedDirJob {
    pub root_id: u32,
    pub depth: u32,
    pub rel_off: u32,
    pub follow_self: bool,
    pub snap_ok: bool,
    pub dig_sig: usize,
    pub path_cstr: Bytes,
    pub dig_id: usize,
    pub ancestors: Vec<DevIno>,
}

// apps/bgrep/walk/unsorted.blood:101
#[derive(Clone, Debug, PartialEq)]
pub struct UnsortedFileBatch {
    pub root_id: u32,
    pub dir_cstr: Bytes,
    pub rel_off: u32,
    pub follow_self: bool,
    pub names: Bytes,
    pub spans: Vec<walk_RawDirItem>,
}

// apps/bgrep/walk/unsorted.blood:110
#[derive(Clone, Debug, PartialEq)]
pub enum UnsortedWork {
    Dir { value: UnsortedDirJob },
    Files { value: UnsortedFileBatch },
}

// apps/bgrep/walk/unsorted.blood:115
#[derive(Clone, Debug, PartialEq)]
pub struct UnsortedRoot {
    pub shown_prefix: Bytes,
    pub glob_prefix: Bytes,
    pub root_ig: walk_RootIgnore,
    pub fast_no_ig: bool,
}

// apps/bgrep/walk/unsorted.blood:122
#[derive(Clone, Debug, PartialEq)]
pub struct UnsortedOut {
    pub captured: Bytes,
    pub printed_any: bool,
    pub epipe: bool,
    pub write_errno: i32,
}

// apps/bgrep/walk/unsorted.blood:129
#[derive(Clone, Debug, PartialEq)]
pub struct UnsortedWorkerRes {
    pub log: FragmentLog,
    pub totals: Totals,
    pub matched: bool,
    pub had_error: bool,
}

// apps/bgrep/walk/unsorted.blood:131
#[derive(Clone, Debug, PartialEq)]
pub struct UnsortedBuf {
    pub log: FragmentLog,
    pub scratch: Bytes,
    pub shown: Bytes,
    pub out: Bytes,
    pub errs: Vec<String>,
    pub ctx: Ctx,
    pub totals: Totals,
    pub matched: bool,
    pub had_error: bool,
    pub starts_sep: bool,
    pub first_seen: bool,
    pub flushes: usize,
}

// apps/bgrep/walk/unsorted.blood:147
#[inline]
pub fn can_use_fast_no_ig(
    mut opts: &Options,
    mut root_ig: &walk_RootIgnore,
    mut excludes: &[walk_Glob],
) -> bool {
    ((((((!((*opts).follow) && (*opts).no_ignore)
        && !(walk_Ignore_has_any_rules(&((*root_ig).custom))))
        && ((*opts).hidden || raw_list_drops_hidden(&(*opts), (excludes.len() > 0))))
        && (excludes.len() == 0))
        && (((*opts).globs).len() == 0))
        && (matches!((*opts).max_filesize, None)))
}

// apps/bgrep/walk/unsorted.blood:158
#[inline]
pub fn shrink_scratch_if_large(mut scratch: &mut Bytes) -> () {
    if ((*scratch).capacity() > WALKED_WHOLE_MAX) {
        (*scratch) = Vec::<u8>::with_capacity(READ_BLOCK);
    };
}

// apps/bgrep/walk/unsorted.blood:165
#[inline]
pub fn shrink_dir_buf_if_large(mut b: &mut Bytes) -> () {
    if ((*b).capacity() > WALKED_WHOLE_MAX) {
        (*b) = Vec::<u8>::new();
    };
}

// apps/bgrep/walk/unsorted.blood:171
pub fn make_child_dir_job(
    mut root_id: u32,
    mut depth: u32,
    mut parent_cstr: &Bytes,
    mut parent_rel_off: u32,
    mut leaf: &[u8],
    mut dig_id: usize,
    mut snap_ok: bool,
    mut dig_sig: usize,
    mut ancestors: Vec<DevIno>,
) -> UnsortedDirJob {
    let mut flavor: std_path_PathFlavor = std_path_host_flavor();
    let mut plen: usize = if ((*parent_cstr).len() > 0) {
        ((*parent_cstr).len() - 1)
    } else {
        0
    };
    let mut need_sep: bool = needs_path_sep_in(flavor, &(&((*parent_cstr).as_slice())[0..plen]));
    let mut cap: usize = (((plen + (if need_sep { 1 } else { 0 })) + leaf.len()) + 1);
    let mut pc: Bytes = Vec::<u8>::with_capacity(cap);
    if (plen > 0) {
        (pc).extend_from_slice(&(&((*parent_cstr).as_slice())[0..plen]));
    };
    if need_sep {
        (pc).push(path_sep_for(flavor));
    };
    let mut child_leaf_off: u32 = ((pc).len() as u32);
    (pc).extend_from_slice(leaf);
    (pc).push(0u8);
    let mut child_rel_off: u32 = if (depth == 0u32) {
        child_leaf_off
    } else {
        parent_rel_off
    };
    UnsortedDirJob {
        root_id: root_id,
        depth: (depth + 1u32),
        rel_off: child_rel_off,
        follow_self: false,
        snap_ok: snap_ok,
        dig_sig: dig_sig,
        path_cstr: pc.clone(),
        dig_id: dig_id,
        ancestors: ancestors.clone(),
    }
}

// apps/bgrep/walk/unsorted.blood:192
pub fn flush_unsorted(
    mut pool: &UnsortedPool,
    mut opts: &Options,
    mut sink_mode: SinkMode,
    mut ub: &mut UnsortedBuf,
) -> () {
    if (((*ub).out).len() == 0) && (((*ub).errs).len() == 0) {
        return ();
    };
    let mut set_printed: bool =
        ((*ub).ctx.printed_any || ((matches!((*opts).mode, Mode::Files)) && (*ub).matched));
    let mut starts_sep: bool = (*ub).starts_sep;
    let mut werr: i32 = ((*pool).out).with_try(|uo| {
        for msg in ((*ub).errs).iter().cloned() {
            std_sys_Stdio_eprintln(msg.to_owned());
        }
        if ((*uo).epipe || ((*uo).write_errno != 0)) {
            if (*uo).epipe {
                sys::EPIPE
            } else {
                (*uo).write_errno
            }
        } else {
            let mut ec: i32 = 0;
            if !((*opts).quiet) && (((*ub).out).len() > 0) {
                let mut need_sep: bool = (((*uo).printed_any && starts_sep)
                    && (use_heading(&(*opts))
                        || ((matches!(file_shape(&(*opts)), Shape::Context)) && !((*opts).json))));
                if let SinkMode::Buffer = (sink_mode) {
                    if need_sep {
                        let _ = push_group_sep_if_needed(&mut ((*uo).captured), &(*opts));
                    };
                    ((*uo).captured).extend_from_slice(&(((*ub).out).as_slice()));
                } else {
                    ec = match (|| -> Result<_, Errno> {
                        Ok({
                            if need_sep {
                                let mut sep_buf: Bytes = Vec::<u8>::with_capacity(16);
                                let _ = push_group_sep_if_needed(&mut (sep_buf), &(*opts));
                                if ((sep_buf).len() > 0) {
                                    (std_os_write_raw_all(1, (sep_buf).as_slice()))?;
                                };
                            };
                            (std_os_write_raw_all(1, ((*ub).out).as_slice()))?;
                            0
                        })
                    })() {
                        Ok(value) => value,
                        Err(Errno { code: code }) => code,
                    };
                    if (ec != 0) {
                        if (ec == sys::EPIPE) {
                            (*uo).epipe = true;
                        } else {
                            (*uo).write_errno = ec;
                        };
                    };
                };
            };
            if (ec == 0) && set_printed {
                (*uo).printed_any = true;
            };
            ec
        }
    });
    ((*ub).out).clear();
    if (((*ub).out).capacity() > FLUSH_COALESCE_BYTES) {
        (*ub).out = Vec::<u8>::new();
    };
    ((*ub).errs).clear();
    (*ub).starts_sep = false;
    (*ub).first_seen = false;
    (*ub).ctx.printed_any = false;
    (*ub).flushes += 1;
    if (werr != 0) {
        ((*pool).stop).store(1u32, std_sync_Ordering::Release);
        ((*pool).ch).close();
    };
}

// apps/bgrep/walk/unsorted.blood:236
pub fn handle_unsorted_file(
    mut dir: &std_os_DirFd,
    mut buf: &Bytes,
    mut at: UnsortedSpan,
    mut expect_reg: bool,
    mut shown_prefix: &[u8],
    mut parent_rel: &[u8],
    mut need_path: bool,
    mut files: UnsortedFiles,
    mut pool: &UnsortedPool,
    mut ub: &mut UnsortedBuf,
) -> bool {
    if let Mode::Files = (files.opts.mode) {
        if !(files.opts.quiet) {
            push_path(
                &mut ((*ub).out),
                &(((*ub).shown).as_slice()),
                &(files.opts),
                files.fcfg.color,
            );
        };
        (*ub).matched = true;
        if Options_stop_on_match(&(files.opts)) {
            ((*pool).stop).store(1u32, std_sync_Ordering::Release);
            ((*pool).ch).close();
            return true;
        };
    } else {
        let mut lb: usize = ((*ub).out).len();
        let mut pb: bool = (*ub).ctx.printed_any;
        let mut fcfg: WalkFileCfg = WalkFileCfg {
            expect_reg: expect_reg,
            ..files.fcfg
        };
        match search_walked_direct_reuse(
            &(*dir),
            &(*buf),
            at.off,
            at.len,
            &mut ((*ub).shown),
            &(files.opts),
            &(files.engine),
            fcfg,
            &(files.frag_bytes),
            &mut ((*ub).scratch),
            &mut ((*ub).out),
            &mut ((*ub).ctx),
            &mut ((*ub).log),
        ) {
            Err(code) => {
                (*ub).had_error = true;
                if !(files.opts.no_messages) {
                    if need_path {
                        ((*ub).errs).push(fmt_errno_msg(&(((*ub).shown).as_slice()), code));
                    } else {
                        let mut ep: Bytes = format_shown_leaf(
                            shown_prefix,
                            parent_rel,
                            &(&((*buf).as_slice())[at.off..(at.off + at.len)]),
                            true,
                        );
                        ((*ub).errs).push(fmt_errno_msg(&((ep).as_slice()), code));
                    };
                };
            }
            Ok(hit) => {
                if record_hit(&mut ((*ub).totals), hit) {
                    (*ub).matched = true;
                    if Options_stop_on_match(&(files.opts)) {
                        ((*pool).stop).store(1u32, std_sync_Ordering::Release);
                        ((*pool).ch).close();
                        return true;
                    };
                };
                if !((*ub).first_seen) && (((*ub).out).len() > lb) {
                    (*ub).first_seen = true;
                    if !(pb) && (*ub).ctx.printed_any {
                        (*ub).starts_sep = true;
                    };
                };
            }
        };
        shrink_scratch_if_large(&mut ((*ub).scratch));
    };
    let mut thresh: usize = if let SinkMode::LineFlush = (files.sink_mode) {
        1
    } else {
        progressive_flush_threshold((*ub).flushes, files.flush_cap, files.sink_mode)
    };
    if (((*ub).out).len() >= thresh) {
        flush_unsorted(&(*pool), &(files.opts), files.sink_mode, &mut (*ub));
    };
    false
}

// apps/bgrep/walk/unsorted.blood:276
pub fn unsorted_work_dig(mut it: UnsortedWork) -> usize {
    match it.clone() {
        UnsortedWork::Dir { value: j } => j.dig_id,
        UnsortedWork::Files { value: _ } => 0usize,
    }
}

// apps/bgrep/walk/unsorted.blood:285
pub fn send_unsorted_work(
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut work_ch: &std_sync_Channel<UnsortedWork>,
    mut it: UnsortedWork,
) -> bool {
    match (*work_ch).send(it.clone()) {
        Ok(_) => true,
        Err(e) => {
            let mut back: UnsortedWork = match e {
                std_sync_SendError::Closed { item: item } => item,
                std_sync_SendError::Full { item: item } => item,
            };
            walk_release_dig(&(*dig_mx), unsorted_work_dig(back.clone()));
            false
        }
    }
}

// apps/bgrep/walk/unsorted.blood:302
pub fn release_unsorted_stack(
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut local_stack: &mut Vec<UnsortedWork>,
) -> () {
    while ((*local_stack).len() > 0) {
        let mut it: UnsortedWork = match (|| -> Result<_, NotFound> {
            Ok({ ((*local_stack).pop().ok_or(NotFound {}))? })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => break,
        };
        walk_release_dig(&(*dig_mx), unsorted_work_dig(it.clone()));
    }
}

// apps/bgrep/walk/unsorted.blood:309
pub fn publish_unsorted_children(
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut pool: &UnsortedPool,
    mut workers: usize,
    mut local_stack: &mut Vec<UnsortedWork>,
    mut items: &mut Vec<UnsortedWork>,
    mut force_global: bool,
) -> () {
    let mut k: usize = (*items).len();
    if (k == 0) {
        return ();
    };
    let _ = ((*pool).live).fetch_add(k, std_sync_Ordering::AcqRel);
    let mut send_global: bool = ((workers > 1)
        && ((force_global || (((*pool).idle).load(std_sync_Ordering::Acquire) > 0u32))
            || (((*pool).live).load(std_sync_Ordering::Relaxed) <= (workers * 4))));
    if send_global {
        while ((*items).len() > 0) {
            let mut it: UnsortedWork = match (|| -> Result<_, NotFound> {
                Ok({ ((*items).pop().ok_or(NotFound {}))? })
            })() {
                Ok(value) => value,
                Err(NotFound {}) => break,
            };
            if !(send_unsorted_work(&(*dig_mx), &((*pool).ch), it.clone())) {
                let _ = ((*pool).live).fetch_sub(1, std_sync_Ordering::AcqRel);
            };
        }
    } else {
        while ((*items).len() > 0) {
            let mut it: UnsortedWork = match (|| -> Result<_, NotFound> {
                Ok({ ((*items).pop().ok_or(NotFound {}))? })
            })() {
                Ok(value) => value,
                Err(NotFound {}) => break,
            };
            (*local_stack).push(it.clone());
        }
    };
}

// apps/bgrep/walk/unsorted.blood:332
pub fn donate_unsorted_half(
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut pool: &UnsortedPool,
    mut workers: usize,
    mut local_stack: &mut Vec<UnsortedWork>,
) -> () {
    let mut n: usize = (*local_stack).len();
    if (((workers <= 1) || (n == 0)) || (((*pool).idle).load(std_sync_Ordering::Acquire) == 0u32)) {
        return ();
    };
    let mut give: usize = ((n + 1) / 2);
    for _i in 0..give {
        let mut it: UnsortedWork = match (|| -> Result<_, NotFound> {
            Ok({ ((*local_stack).pop().ok_or(NotFound {}))? })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => break,
        };
        if !(send_unsorted_work(&(*dig_mx), &((*pool).ch), it.clone())) {
            let _ = ((*pool).live).fetch_sub(1, std_sync_Ordering::AcqRel);
        };
    }
}

// apps/bgrep/walk/unsorted.blood:346
pub fn finish_unsorted_item(mut pool: &UnsortedPool) -> () {
    if (((*pool).live).fetch_sub(1, std_sync_Ordering::AcqRel) == 1) {
        ((*pool).ch).close();
    };
}

// apps/bgrep/walk/unsorted.blood:352
pub fn run_unsorted_file_spans(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut spans: &[walk_RawDirItem],
    mut rng: UnsortedRange,
    mut shown_prefix: &[u8],
    mut parent_rel: &[u8],
    mut need_path: bool,
    mut files: UnsortedFiles,
    mut pool: &UnsortedPool,
    mut ub: &mut UnsortedBuf,
) -> () {
    let mut base_len: usize = 0;
    if need_path {
        format_shown_dir_into(&mut ((*ub).shown), shown_prefix, parent_rel);
        base_len = ((*ub).shown).len();
    } else {
        ((*ub).shown).clear();
    };
    let mut has_max_sz: bool = matches!(files.opts.max_filesize, Some(_));
    for i in rng.start..rng.end {
        if (((*pool).stop).load(std_sync_Ordering::Relaxed) != 0u32) {
            break;
        };
        let mut sp: walk_RawDirItem = (spans)[i];
        let mut at: UnsortedSpan = UnsortedSpan {
            off: (sp.off as usize),
            len: (sp.len as usize),
        };
        if has_max_sz && file_exceeds_max_size(&(*dir), &(*names), at.off, at.len, &(files.opts)) {
            continue;
        };
        if need_path {
            ((*ub).shown).truncate(base_len);
            ((*ub).shown).extend_from_slice(&(&((*names).as_slice())[at.off..(at.off + at.len)]));
        };
        let mut expect_reg: bool = matches!(sp.kind, std_sys_FileKind::File);
        if handle_unsorted_file(
            &(*dir),
            &(*names),
            at,
            expect_reg,
            shown_prefix,
            parent_rel,
            need_path,
            files,
            &(*pool),
            &mut (*ub),
        ) {
            break;
        };
    }
}

// apps/bgrep/walk/unsorted.blood:378
pub fn split_unsorted_batches(
    mut root_id: u32,
    mut dir_cstr: &Bytes,
    mut rel_off: u32,
    mut follow_self: bool,
    mut names: &Bytes,
    mut files: &[walk_RawDirItem],
    mut start_i: usize,
    mut batch_files: usize,
    mut out_items: &mut Vec<UnsortedWork>,
) -> () {
    let mut dc_view: &[u8] = (*dir_cstr).as_slice();
    let mut i: usize = start_i;
    while (i < files.len()) {
        let mut end_i: usize = (i + batch_files);
        if (end_i > files.len()) {
            end_i = files.len();
        };
        let mut count: usize = (end_i - i);
        let mut b_names: Bytes = Vec::<u8>::with_capacity((count * 24));
        let mut b_spans: Vec<walk_RawDirItem> = Vec::<walk_RawDirItem>::with_capacity(count);
        for k in i..end_i {
            let mut sp: walk_RawDirItem = (files)[k];
            let mut off: usize = (sp.off as usize);
            let mut len: usize = (sp.len as usize);
            let mut noff: u32 = ((b_names).len() as u32);
            (b_names).extend_from_slice(&(&((*names).as_slice())[off..(off + len)]));
            (b_names).push(0u8);
            (b_spans).push(walk_RawDirItem {
                off: noff,
                len: sp.len,
                kind: sp.kind,
                hidden: sp.hidden,
                ino: sp.ino,
                meta: BulkMeta {
                    present: false,
                    size: 0,
                    disk: 0,
                    mtime_ns: 0,
                    mode: 0,
                },
            });
        }
        let mut dc_copy: Bytes = Vec::<u8>::with_capacity(dc_view.len());
        (dc_copy).extend_from_slice(dc_view);
        (*out_items).push(UnsortedWork::Files {
            value: UnsortedFileBatch {
                root_id: root_id,
                dir_cstr: dc_copy.clone(),
                rel_off: rel_off,
                follow_self: follow_self,
                names: b_names.clone(),
                spans: b_spans.clone(),
            },
        });
        i = end_i;
    }
}

// apps/bgrep/walk/unsorted.blood:409
pub fn broken_symlink_err_msg(
    mut opts: &Options,
    mut dir: &std_os_DirFd,
    mut shown_prefix: &[u8],
    mut rel_bytes: &[u8],
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
    mut had_error: &mut bool,
) -> Option<String> {
    let mut leaf: &[u8] = (&((*names).as_slice())[off..(off + len)]);
    (*had_error) = true;
    if (*opts).no_messages {
        return None;
    };
    let mut ep: Bytes = format_shown_leaf(shown_prefix, rel_bytes, leaf, true);
    Some(fmt_errno_msg(
        &((ep).as_slice()),
        broken_symlink_errno(&(*dir), &(*names), off, len),
    ))
}

// apps/bgrep/walk/unsorted.blood:420
pub fn run_unsorted_worker(
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut roots: &[UnsortedRoot],
    mut wcfg: UnsortedWalk,
    mut pc: UnsortedPoolCfg,
    mut pool: &UnsortedPool,
) -> UnsortedWorkerRes {
    let mut shape: Shape = file_shape(&(wcfg.opts));
    let mut fcfg: WalkFileCfg = WalkFileCfg {
        color: pc.color,
        shape: shape,
        early_64k: is_early_stream(&(wcfg.opts), shape),
        sink_mode: SinkMode::Buffer,
        allow_mmap: wcfg.opts.walk_mmap,
        expect_reg: false,
        trust_short: false,
    };
    let mut files: UnsortedFiles = UnsortedFiles {
        opts: &wcfg.opts,
        engine: &wcfg.engine,
        frag_bytes: wcfg.frag_bytes,
        fcfg: fcfg,
        flush_cap: pc.flush_cap,
        sink_mode: pc.sink_mode,
    };
    let mut lcfg: ListCfg = ListCfg {
        has_excludes: (wcfg.excludes.len() > 0),
        sort_entries: false,
    };
    let mut need_path: bool =
        (!(wcfg.opts.quiet && !(wcfg.opts.json)) || (matches!(wcfg.opts.mode, Mode::Files)));
    let mut dent_buf: Bytes = Vec::<u8>::new();
    let mut names: Bytes = Vec::<u8>::new();
    let mut spans: Vec<walk_RawDirItem> = vec![];
    let mut kept_files: Vec<walk_RawDirItem> = vec![];
    let mut subs: Vec<walk_RawDirItem> = vec![];
    let mut child_work: Vec<UnsortedWork> = vec![];
    let mut local_stack: Vec<UnsortedWork> = vec![];
    let mut ig_scratch: walk_EntryScratch = walk_EntryScratch_new();
    let mut glob_scratch: walk_EntryScratch = walk_EntryScratch_new();
    let mut ub: UnsortedBuf = UnsortedBuf {
        scratch: Vec::<u8>::with_capacity(READ_BLOCK),
        shown: Vec::<u8>::with_capacity(256),
        out: Vec::<u8>::new(),
        errs: vec![],
        ctx: Ctx_new(wcfg.opts.before, wcfg.opts.after),
        totals: Totals {
            searches: 0,
            matched_files: 0,
            bytes: 0,
            lines: 0,
            matches: 0,
            bytes_printed: 0,
            elapsed_ns: 0,
        },
        log: FragmentLog {
            rows: Vec::<u8>::new(),
            dir_rows: Vec::<u8>::new(),
            dirty: false,
        },
        matched: false,
        had_error: false,
        starts_sep: false,
        first_seen: false,
        flushes: 0,
    };
    {
        loop {
            if (((*pool).stop).load(std_sync_Ordering::Relaxed) != 0u32) {
                release_unsorted_stack(&(*dig_mx), &mut (local_stack));
                ((*pool).ch).close();
                break;
            };
            donate_unsorted_half(&(*dig_mx), &(*pool), pc.workers, &mut (local_stack));
            let mut item: UnsortedWork = if ((local_stack).len() > 0) {
                match (|| -> Result<_, NotFound> {
                    Ok({ ((local_stack).pop().ok_or(NotFound {}))? })
                })() {
                    Ok(value) => value,
                    Err(NotFound {}) => break,
                }
            } else {
                if (pc.workers > 1) {
                    let _ = ((*pool).idle).fetch_add(1u32, std_sync_Ordering::AcqRel);
                };
                let mut recv_opt: Option<UnsortedWork> = match (|| -> Result<_, ChannelClosed> {
                    Ok({ Some((((*pool).ch).recv())?) })
                })() {
                    Ok(value) => value,
                    Err(ChannelClosed {}) => None,
                };
                if (pc.workers > 1) {
                    let _ = ((*pool).idle).fetch_sub(1u32, std_sync_Ordering::AcqRel);
                };
                if let None = (recv_opt.clone()) {
                    release_unsorted_stack(&(*dig_mx), &mut (local_stack));
                };
                match recv_opt.clone() {
                    Some(it) => it.clone(),
                    None => break,
                }
            };
            if (((*pool).stop).load(std_sync_Ordering::Relaxed) != 0u32) {
                walk_release_dig(&(*dig_mx), unsorted_work_dig(item.clone()));
                release_unsorted_stack(&(*dig_mx), &mut (local_stack));
                finish_unsorted_item(&(*pool));
                ((*pool).ch).close();
                break;
            };
            match item.clone() {
                UnsortedWork::Files { value: fb } => {
                    let mut rmeta: UnsortedRoot = (roots)[(fb.root_id as usize)].clone();
                    let mut flen: usize = if ((fb.dir_cstr).len() > 0) {
                        ((fb.dir_cstr).len() - 1)
                    } else {
                        0
                    };
                    let mut ro: usize = (fb.rel_off as usize);
                    let mut parent_rel: Bytes = if (flen > ro) {
                        path_bytes(&(&((fb.dir_cstr).as_slice())[ro..flen]))
                    } else {
                        Vec::<u8>::new()
                    };
                    let mut opened: Result<std_os_DirFd, i32> = match (|| -> Result<_, Errno> {
                        Ok({
                            Ok((open_dir_cstr(
                                &(fb.dir_cstr),
                                (fb.follow_self || wcfg.opts.follow),
                            ))?)
                        })
                    })() {
                        Ok(value) => value,
                        Err(Errno { code: code }) => Err(code),
                    };
                    match opened.clone() {
                        Err(code) => {
                            ub.had_error = true;
                            if !(wcfg.opts.no_messages) && ((fb.spans).len() > 0) {
                                let mut sp0: walk_RawDirItem = (fb.spans)[0];
                                let mut sh0: Bytes = format_shown_leaf(
                                    &((rmeta.shown_prefix).as_slice()),
                                    &((parent_rel).as_slice()),
                                    &(&((fb.names).as_slice())
                                        [(sp0.off as usize)..((sp0.off + sp0.len) as usize)]),
                                    true,
                                );
                                (ub.errs).push(fmt_errno_msg(&((sh0).as_slice()), code));
                            };
                        }
                        Ok(dir) => {
                            defer!(std_os_DirFd_close_quiet(dir.clone()));
                            files.fcfg.trust_short = ((((fb.spans).len() > 0)
                                && !(matches!(wcfg.opts.mode, Mode::Files)))
                                && lean_trusts_short_eof(&(dir), wcfg.opts.follow));
                            run_unsorted_file_spans(
                                &(dir),
                                &(fb.names),
                                &((fb.spans).as_slice()),
                                UnsortedRange {
                                    start: 0,
                                    end: (fb.spans).len(),
                                },
                                &((rmeta.shown_prefix).as_slice()),
                                &((parent_rel).as_slice()),
                                need_path,
                                files,
                                &(*pool),
                                &mut (ub),
                            );
                        }
                    };
                    finish_unsorted_item(&(*pool));
                }
                UnsortedWork::Dir { value: job } => {
                    let mut rmeta: UnsortedRoot = (roots)[(job.root_id as usize)].clone();
                    let mut flen: usize = if ((job.path_cstr).len() > 0) {
                        ((job.path_cstr).len() - 1)
                    } else {
                        0
                    };
                    let mut open_res: Result<std_os_DirFd, i32> = match (|| -> Result<_, Errno> {
                        Ok({
                            Ok((open_dir_cstr(
                                &(job.path_cstr),
                                (job.follow_self || wcfg.opts.follow),
                            ))?)
                        })
                    })() {
                        Ok(value) => value,
                        Err(Errno { code: code }) => Err(code),
                    };
                    let mut dir: std_os_DirFd = match open_res.clone() {
                        Err(code) => {
                            ub.had_error = true;
                            if !(wcfg.opts.no_messages) {
                                (ub.errs).push(fmt_errno_msg(
                                    (String::from_utf8_lossy(
                                        &(&((job.path_cstr).as_slice())[0..flen]),
                                    )
                                    .into_owned())
                                    .as_bytes(),
                                    code,
                                ));
                            };
                            walk_release_dig(&(*dig_mx), job.dig_id);
                            finish_unsorted_item(&(*pool));
                            continue;
                        }
                        Ok(d) => d.clone(),
                    };
                    defer!(std_os_DirFd_close_quiet(dir.clone()));
                    let mut cur_anc: Vec<DevIno> = job.ancestors.clone();
                    if wcfg.opts.follow {
                        if let Some(cid) = (dir_dev_ino(&(dir))) {
                            if (job.depth > 0u32) && ancestors_contain(&((cur_anc).as_slice()), cid)
                            {
                                ub.had_error = true;
                                if !(wcfg.opts.no_messages) {
                                    (ub.errs).push(fmt_loop_msg(
                                        (String::from_utf8_lossy(
                                            &(&((job.path_cstr).as_slice())[0..flen]),
                                        )
                                        .into_owned())
                                        .as_bytes(),
                                    ));
                                };
                                walk_release_dig(&(*dig_mx), job.dig_id);
                                finish_unsorted_item(&(*pool));
                                continue;
                            };
                            (cur_anc).push(cid);
                        };
                    };
                    let mut ro: usize = (job.rel_off as usize);
                    (kept_files).clear();
                    (subs).clear();
                    (child_work).clear();
                    let mut snap_hit: bool = false;
                    if job.snap_ok && (job.depth > 0u32) {
                        if let Some(c) = (wcfg.opts.fragments.clone()) {
                            snap_hit = probe_dir_snap(
                                &(c),
                                &(wcfg.frag_bytes),
                                &(dir),
                                job.dig_sig,
                                &mut (names),
                                &mut (subs),
                                &mut (kept_files),
                            );
                        };
                    };
                    let mut child_snap_ok: bool = job.snap_ok;
                    let mut child_dig_sig: usize = job.dig_sig;
                    let mut sub_dig: usize = 0usize;
                    if snap_hit {
                        if ((subs).len() == 0) {
                            walk_release_dig(&(*dig_mx), job.dig_id);
                        } else if ((subs).len() == 1) {
                            sub_dig = job.dig_id;
                        } else {
                            walk_retain_dig(&(*dig_mx), job.dig_id, ((subs).len() - 1));
                            sub_dig = job.dig_id;
                        };
                    } else {
                        let mut dots_res: Result<walk_DirMeta, i32> =
                            match (|| -> Result<_, Errno> {
                                Ok({
                                    Ok((bgrep_list_dir_raw(
                                        &(dir),
                                        &(wcfg.opts),
                                        lcfg,
                                        &mut (dent_buf),
                                        &mut (names),
                                        &mut (spans),
                                    ))?)
                                })
                            })() {
                                Ok(value) => value,
                                Err(Errno { code: code }) => Err(code),
                            };
                        let mut dots: walk_DirMeta = match dots_res.clone() {
                            Err(code) => {
                                ub.had_error = true;
                                if !(wcfg.opts.no_messages) {
                                    (ub.errs).push(fmt_errno_msg(
                                        (String::from_utf8_lossy(
                                            &(&((job.path_cstr).as_slice())[0..flen]),
                                        )
                                        .into_owned())
                                        .as_bytes(),
                                        code,
                                    ));
                                };
                                walk_release_dig(&(*dig_mx), job.dig_id);
                                finish_unsorted_item(&(*pool));
                                continue;
                            }
                            Ok(d) => d,
                        };
                        let mut dig: walk_DirIgnore = walk_resolve_dig(&(*dig_mx), job.dig_id);
                        let mut dir_is_clean: bool = ((((!(matches!(dots.local_git, Some(_)))
                            && !(dots.has_gitignore))
                            && !(dots.has_ignore))
                            && !(dots.has_rgignore))
                            && !(dots.has_fdignore));
                        if !(wcfg.opts.no_ignore) && (job.depth > 0u32) {
                            let mut werrs: Vec<String> = vec![];
                            let _ = walk_DirIgnore_extend_in_dir_options(
                                &mut (dig),
                                &(dir),
                                &(&((job.path_cstr).as_slice())[0..flen]),
                                &(&((job.path_cstr).as_slice())[ro..flen]),
                                dots,
                                gitignore_policy(&(wcfg.opts)),
                                ignore_opts(&(wcfg.opts)),
                                &mut (werrs),
                            );
                            resolve_walk_errors(&mut (werrs));
                            for bad in (werrs).iter().cloned() {
                                ub.had_error = true;
                                if !(wcfg.opts.no_messages) {
                                    (ub.errs).push(fmt_walk_err(&(bad)));
                                };
                            }
                        };
                        let mut descend: bool =
                            can_descend_depth(&(wcfg.opts), (job.depth as usize));
                        let mut rel_bytes: &[u8] = if (flen > ro) {
                            (&((job.path_cstr).as_slice())[ro..flen])
                        } else {
                            (&((job.path_cstr).as_slice())[0..0])
                        };
                        if rmeta.fast_no_ig {
                            for sp in (spans).iter().cloned() {
                                if let std_sys_FileKind::Dir = (sp.kind) {
                                    if descend
                                        && !(one_fs_crosses(
                                            &(wcfg.opts),
                                            &(dir),
                                            &(names),
                                            (sp.off as usize),
                                            (sp.len as usize),
                                        ))
                                    {
                                        (subs).push(sp);
                                    };
                                } else if let std_sys_FileKind::File = (sp.kind) {
                                    (kept_files).push(sp);
                                };
                            }
                        } else {
                            let mut glob_parent: Bytes = make_glob_parent_bytes(
                                &((rmeta.glob_prefix).as_slice()),
                                rel_bytes,
                            );
                            for sp in (spans).iter().cloned() {
                                let mut off: usize = (sp.off as usize);
                                let mut len: usize = (sp.len as usize);
                                let mut is_dir: bool = matches!(sp.kind, std_sys_FileKind::Dir);
                                let mut is_broken_sym: bool = (wcfg.opts.follow
                                    && (matches!(sp.kind, std_sys_FileKind::Symlink)));
                                let mut keep: bool = keep_dir_entry(
                                    &(wcfg.opts),
                                    &(wcfg.excludes),
                                    &(rmeta.root_ig),
                                    &(dig),
                                    &((glob_parent).as_slice()),
                                    rel_bytes,
                                    &(&((names).as_slice())[off..(off + len)]),
                                    sp,
                                    &mut (ig_scratch),
                                    &mut (glob_scratch),
                                );
                                if !(keep) {
                                    continue;
                                };
                                if is_broken_sym {
                                    if let Some(msg) = (broken_symlink_err_msg(
                                        &(wcfg.opts),
                                        &(dir),
                                        &((rmeta.shown_prefix).as_slice()),
                                        rel_bytes,
                                        &(names),
                                        off,
                                        len,
                                        &mut (ub.had_error),
                                    )) {
                                        (ub.errs).push(msg.to_owned());
                                    };
                                    continue;
                                };
                                if is_dir {
                                    if descend
                                        && !(one_fs_crosses(
                                            &(wcfg.opts),
                                            &(dir),
                                            &(names),
                                            off,
                                            len,
                                        ))
                                    {
                                        (subs).push(sp);
                                    };
                                } else {
                                    (kept_files).push(sp);
                                };
                            }
                        };
                        if ((kept_files).len() > 1) && (((kept_files)[0]).ino != 0usize) {
                            (kept_files).sort_by(|a, b| {
                                if (a.ino < b.ino) {
                                    std_Ordering::Less
                                } else if (a.ino > b.ino) {
                                    std_Ordering::Greater
                                } else {
                                    std_Ordering::Equal
                                }
                            });
                        };
                        if job.snap_ok && (job.depth > 0u32) {
                            if dir_is_clean {
                                if let Some(c) = (wcfg.opts.fragments.clone()) {
                                    record_dir_snap(
                                        &(c),
                                        &mut (ub.log),
                                        &(dir),
                                        job.dig_sig,
                                        &(names),
                                        &((subs).as_slice()),
                                        &((kept_files).as_slice()),
                                    );
                                };
                            } else if let Some(c) = (wcfg.opts.fragments.clone()) {
                                let (ok_sub, next_sig) = mix_dir_local_ignores_sig(
                                    &(c),
                                    job.dig_sig,
                                    &(&((job.path_cstr).as_slice())[0..flen]),
                                    dots,
                                );
                                child_snap_ok = ok_sub;
                                child_dig_sig = next_sig;
                            } else {
                                child_snap_ok = false;
                            };
                        };
                        if ((subs).len() > 0) {
                            sub_dig = walk_publish_dig(&(*dig_mx), dig.clone(), (subs).len());
                        } else {
                            let _ = dig.clone();
                        };
                    };
                    for si in 0..(subs).len() {
                        let mut sp: walk_RawDirItem = (subs)[si];
                        let mut off: usize = (sp.off as usize);
                        let mut len: usize = (sp.len as usize);
                        let mut canc: Vec<DevIno> = clone_dev_inos(&((cur_anc).as_slice()));
                        (child_work).push(UnsortedWork::Dir {
                            value: make_child_dir_job(
                                job.root_id,
                                job.depth,
                                &(job.path_cstr),
                                job.rel_off,
                                &(&((names).as_slice())[off..(off + len)]),
                                sub_dig,
                                child_snap_ok,
                                child_dig_sig,
                                canc.clone(),
                            ),
                        });
                    }
                    let mut batch_files: usize = walk_batch_files(&(wcfg.opts), PAR_BATCH_FILES);
                    let mut flat_big: bool = ((((((job.depth == 0u32)
                        && ((subs).len() == 0usize))
                        && (pc.workers > 1usize))
                        && ((kept_files).len() > 1usize))
                        && ((kept_files).len() <= batch_files))
                        && flat_dir_wants_par(
                            &(dir),
                            &(names),
                            &((kept_files).as_slice()),
                            &(wcfg.opts),
                        ));
                    let mut do_split: bool = (flat_big
                        || (((kept_files).len() > batch_files)
                            && (((kept_files).len() >= (batch_files * 2))
                                || (((*pool).idle).load(std_sync_Ordering::Relaxed) > 0u32))));
                    let mut inline_end: usize = if flat_big {
                        1usize
                    } else if do_split {
                        batch_files
                    } else {
                        (kept_files).len()
                    };
                    if flat_big {
                        kept_files = sort_spans_desc_by_size(
                            &(dir),
                            &(names),
                            &((kept_files).as_slice()),
                            &(wcfg.opts),
                        );
                        let mut batch_rel_off: u32 = (flen as u32);
                        let mut ki: usize = (kept_files).len();
                        while (ki > 1usize) {
                            ki -= 1usize;
                            split_unsorted_batches(
                                job.root_id,
                                &(job.path_cstr),
                                batch_rel_off,
                                true,
                                &(names),
                                &(&((kept_files).as_slice())[ki..(ki + 1usize)]),
                                0usize,
                                1usize,
                                &mut (child_work),
                            );
                        }
                    } else if do_split {
                        let mut batch_rel_off: u32 = if (job.depth == 0u32) {
                            (flen as u32)
                        } else {
                            job.rel_off
                        };
                        split_unsorted_batches(
                            job.root_id,
                            &(job.path_cstr),
                            batch_rel_off,
                            (job.depth == 0u32),
                            &(names),
                            &((kept_files).as_slice()),
                            inline_end,
                            batch_files,
                            &mut (child_work),
                        );
                    };
                    let mut force_global: bool = ((job.depth <= 1u32) || do_split);
                    publish_unsorted_children(
                        &(*dig_mx),
                        &(*pool),
                        pc.workers,
                        &mut (local_stack),
                        &mut (child_work),
                        force_global,
                    );
                    if (inline_end > 0) && (((*pool).stop).load(std_sync_Ordering::Relaxed) == 0u32)
                    {
                        let mut pr_view: &[u8] = if (flen > ro) {
                            (&((job.path_cstr).as_slice())[ro..flen])
                        } else {
                            (&((job.path_cstr).as_slice())[0..0])
                        };
                        files.fcfg.trust_short = (!(matches!(wcfg.opts.mode, Mode::Files))
                            && lean_trusts_short_eof(&(dir), wcfg.opts.follow));
                        run_unsorted_file_spans(
                            &(dir),
                            &(names),
                            &((kept_files).as_slice()),
                            UnsortedRange {
                                start: 0,
                                end: inline_end,
                            },
                            &((rmeta.shown_prefix).as_slice()),
                            pr_view,
                            need_path,
                            files,
                            &(*pool),
                            &mut (ub),
                        );
                    };
                    shrink_dir_buf_if_large(&mut (dent_buf));
                    shrink_dir_buf_if_large(&mut (names));
                    finish_unsorted_item(&(*pool));
                }
            };
        }
    };
    flush_unsorted(&(*pool), &(wcfg.opts), pc.sink_mode, &mut (ub));
    UnsortedWorkerRes {
        log: ub.log.clone(),
        totals: ub.totals,
        matched: ub.matched,
        had_error: ub.had_error,
    }
}

// apps/bgrep/walk/unsorted.blood:674
pub fn seed_listed_root(
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut sroot: UnsortedSeedRoot,
    mut root: &UnsortedRoot,
    mut names: &Bytes,
    mut spans: &[walk_RawDirItem],
    mut wcfg: UnsortedWalk,
    mut workers: usize,
    mut seeds: &mut Vec<UnsortedWork>,
    mut had_error: &mut bool,
) -> () {
    let mut flen: usize = if ((sroot.cstr).len() > 0) {
        ((sroot.cstr).len() - 1)
    } else {
        0
    };
    let mut root_anc: Vec<DevIno> = if wcfg.opts.follow {
        follow_root_ancestors(&(sroot.dir), &(&((sroot.cstr).as_slice())[0..flen]))
    } else {
        vec![]
    };
    let mut dig: walk_DirIgnore = walk_DirIgnore_clone_state(&(sroot.dig));
    let mut descend: bool = can_descend_depth(&(wcfg.opts), 0);
    let mut ig_scratch: walk_EntryScratch = walk_EntryScratch_new();
    let mut glob_scratch: walk_EntryScratch = walk_EntryScratch_new();
    let mut kept_files: Vec<walk_RawDirItem> = vec![];
    let mut subs: Vec<walk_RawDirItem> = vec![];
    let mut glob_parent: Bytes = make_glob_parent_bytes(&(((*root).glob_prefix).as_slice()), b"");
    let mut empty_rel: &[u8] = (&((sroot.cstr).as_slice())[0..0]);
    for sp in (spans).iter().cloned() {
        let mut off: usize = (sp.off as usize);
        let mut len: usize = (sp.len as usize);
        let mut is_dir: bool = matches!(sp.kind, std_sys_FileKind::Dir);
        let mut is_broken_sym: bool =
            (wcfg.opts.follow && (matches!(sp.kind, std_sys_FileKind::Symlink)));
        let mut keep: bool = keep_dir_entry(
            &(wcfg.opts),
            &(wcfg.excludes),
            &(sroot.ig),
            &(dig),
            &((glob_parent).as_slice()),
            empty_rel,
            &(&((*names).as_slice())[off..(off + len)]),
            sp,
            &mut (ig_scratch),
            &mut (glob_scratch),
        );
        if !(keep) {
            continue;
        };
        if is_broken_sym {
            if let Some(msg) = (broken_symlink_err_msg(
                &(wcfg.opts),
                &(sroot.dir),
                &(((*root).shown_prefix).as_slice()),
                b"",
                &(*names),
                off,
                len,
                &mut (*had_error),
            )) {
                std_sys_Stdio_eprintln(msg.to_owned());
            };
            continue;
        };
        if is_dir {
            if descend && !(one_fs_crosses(&(wcfg.opts), &(sroot.dir), &(*names), off, len)) {
                (subs).push(sp);
            };
        } else {
            (kept_files).push(sp);
        };
    }
    let mut seed_dig: usize = if ((subs).len() > 0) {
        walk_publish_dig(
            &(*dig_mx),
            walk_DirIgnore_clone_state(&(sroot.dig)),
            (subs).len(),
        )
    } else {
        0usize
    };
    for sp in (subs).iter().cloned() {
        let mut off: usize = (sp.off as usize);
        let mut len: usize = (sp.len as usize);
        let mut root_sig: usize = match wcfg.opts.fragments.clone() {
            Some(c) => c.dir_filter_sig,
            None => 0usize,
        };
        (*seeds).push(UnsortedWork::Dir {
            value: make_child_dir_job(
                sroot.id,
                0u32,
                &(sroot.cstr),
                (flen as u32),
                &(&((*names).as_slice())[off..(off + len)]),
                seed_dig,
                true,
                root_sig,
                clone_dev_inos(&((root_anc).as_slice())),
            ),
        });
    }
    if ((kept_files).len() > 0) {
        let mut batch_files: usize = walk_batch_files(&(wcfg.opts), PAR_BATCH_FILES);
        if ((subs).len() == 0usize)
            && (workers > 1usize)
            && ((kept_files).len() > 1usize)
            && ((kept_files).len() <= batch_files)
            && flat_dir_wants_par(
                &(sroot.dir),
                &(*names),
                &((kept_files).as_slice()),
                &(wcfg.opts),
            )
        {
            let mut ordered: Vec<walk_RawDirItem> = sort_spans_desc_by_size(
                &(sroot.dir),
                &(*names),
                &((kept_files).as_slice()),
                &(wcfg.opts),
            );
            let mut ki: usize = (ordered).len();
            while (ki > 0usize) {
                ki -= 1usize;
                split_unsorted_batches(
                    sroot.id,
                    &(sroot.cstr),
                    (flen as u32),
                    true,
                    &(*names),
                    &(&((ordered).as_slice())[ki..(ki + 1usize)]),
                    0usize,
                    1usize,
                    &mut (*seeds),
                );
            }
        } else {
            split_unsorted_batches(
                sroot.id,
                &(sroot.cstr),
                (flen as u32),
                true,
                &(*names),
                &((kept_files).as_slice()),
                0,
                batch_files,
                &mut (*seeds),
            );
        };
    };
}

// apps/bgrep/walk/unsorted.blood:737
pub fn run_unsorted_pool(
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut roots: &[UnsortedRoot],
    mut seeds: &mut Vec<UnsortedWork>,
    mut init_had_error: bool,
    mut wcfg: UnsortedWalk,
    mut pc: UnsortedPoolCfg,
    mut totals: &mut Totals,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<ParDirOutcome, Errno> {
    Ok({
        if ((*seeds).len() == 0) {
            return Ok(ParDirOutcome {
                matched: false,
                had_error: init_had_error,
                peak_buffered_bytes: 0,
            });
        };
        let mut has_dir_seed: bool = 'done: {
            for s in (*seeds).iter().cloned() {
                if let UnsortedWork::Dir { value: _ } = (s.clone()) {
                    break 'done true;
                };
            }
            { false }
        };
        let mut eff_w: usize = if (pc.workers <= 1) {
            1
        } else if !(has_dir_seed) && ((*seeds).len() < pc.workers) {
            (*seeds).len()
        } else {
            pc.workers
        };
        let mut work_ch: std_sync_Channel<UnsortedWork> = std_sync_Channel_unbounded();
        let mut seed_n: usize = (*seeds).len();
        while ((*seeds).len() > 0) {
            let mut it: UnsortedWork = match (|| -> Result<_, NotFound> {
                Ok({ ((*seeds).pop().ok_or(NotFound {}))? })
            })() {
                Ok(value) => value,
                Err(NotFound {}) => break,
            };
            let _ = (work_ch).send(it.clone());
        }
        let mut live: std_sync_Atomic<usize> = std_sync_Atomic_new(seed_n);
        let mut idle: std_sync_Atomic<u32> = std_sync_Atomic_new(0u32);
        let mut stop: std_sync_Atomic<u32> = std_sync_Atomic_new(0u32);
        let mut out_mx: std_sync_Mutex<UnsortedOut> = std_sync_Mutex_new(UnsortedOut {
            captured: Vec::<u8>::new(),
            printed_any: (*ctx).printed_any,
            epipe: false,
            write_errno: 0,
        });
        let mut cap: usize = if (pc.flush_cap < OUT_CHUNK) {
            pc.flush_cap
        } else {
            OUT_CHUNK
        };
        let mut wpc: UnsortedPoolCfg = UnsortedPoolCfg {
            workers: eff_w,
            flush_cap: cap,
            color: pc.color,
            sink_mode: pc.sink_mode,
        };
        let mut pool: UnsortedPool = UnsortedPool {
            ch: work_ch.clone(),
            live: live.clone(),
            idle: idle.clone(),
            stop: stop.clone(),
            out: out_mx.clone(),
        };
        let mut w_outs: Vec<UnsortedWorkerRes> = std_tasks_run_workers(eff_w, |_wi| {
            run_unsorted_worker(&(*dig_mx), &(roots), wcfg, wpc, &(pool))
        });
        let UnsortedPool {
            ch: work_ch,
            live: live,
            idle: idle,
            stop: stop,
            out: out_mx,
        } = pool.clone();
        let mut rest: Vec<UnsortedWork> = std_sync_Channel_into_vec(work_ch.clone());
        while ((rest).len() > 0) {
            let mut it: UnsortedWork = match (|| -> Result<_, NotFound> {
                Ok({ ((rest).pop().ok_or(NotFound {}))? })
            })() {
                Ok(value) => value,
                Err(NotFound {}) => break,
            };
            walk_release_dig(&(*dig_mx), unsorted_work_dig(it.clone()));
        }
        let _ = std_sync_Atomic_into_inner(live.clone());
        let _ = std_sync_Atomic_into_inner(idle.clone());
        let _ = std_sync_Atomic_into_inner(stop.clone());
        let mut uo: UnsortedOut = std_sync_Mutex_into_inner(out_mx.clone());
        if (uo.write_errno != 0) {
            return Err(Errno {
                code: uo.write_errno,
            });
        };
        if uo.epipe {
            return Err(Errno { code: sys::EPIPE });
        };
        if (matches!(pc.sink_mode, SinkMode::Buffer)) && ((uo.captured).len() > 0) {
            (*sink).extend_from_slice(&((uo.captured).as_slice()));
        };
        (*ctx).printed_any = uo.printed_any;
        let mut matched: bool = false;
        let mut had_error: bool = init_had_error;
        if let Some(c) = (wcfg.opts.fragments.clone()) {
            let mut dirty = 'done: {
                for r in (w_outs).iter().cloned() {
                    if r.log.dirty {
                        break 'done true;
                    };
                }
                { false }
            };
            if dirty {
                let mut log = FragmentLog {
                    dirty: true,
                    rows: Vec::<u8>::new(),
                    dir_rows: Vec::<u8>::new(),
                };
                for r in (w_outs).iter().cloned() {
                    (log.rows).extend_from_slice(&((r.log.rows).as_slice()));
                    (log.dir_rows).extend_from_slice(&((r.log.dir_rows).as_slice()));
                }
                save_fragments(&(c), &(wcfg.frag_bytes), &(log));
            };
        };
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

// apps/bgrep/walk/unsorted.blood:796
pub fn par_walk_unsorted_listed(
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut lr: UnsortedListedRoot,
    mut wcfg: UnsortedWalk,
    mut pc: UnsortedPoolCfg,
    mut totals: &mut Totals,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<ParDirOutcome, Errno> {
    Ok({
        let UnsortedListedRoot {
            dir: dir,
            cstr: cstr,
            shown_prefix: shown_prefix,
            ig: ig,
            dig: dig,
            errors: errors,
            names: names,
            spans: spans,
        } = lr.clone();
        let mut had_error: bool = false;
        for bad in (errors).iter().cloned() {
            had_error = true;
            if !(wcfg.opts.no_messages) {
                std_sys_Stdio_eprintln(fmt_walk_err(&(bad)));
            };
        }
        let mut glob_prefix: Bytes = glob_prefix_bytes_for(&((shown_prefix).as_slice()));
        let mut fast_no_ig: bool = can_use_fast_no_ig(&(wcfg.opts), &(ig), &(wcfg.excludes));
        let mut seeds: Vec<UnsortedWork> = vec![];
        let mut root: UnsortedRoot = UnsortedRoot {
            shown_prefix: shown_prefix.clone(),
            glob_prefix: glob_prefix.clone(),
            root_ig: ig.clone(),
            fast_no_ig: fast_no_ig,
        };
        seed_listed_root(
            &(*dig_mx),
            UnsortedSeedRoot {
                id: 0u32,
                dir: &dir,
                cstr: &cstr,
                dig: &dig,
                ig: &root.root_ig,
            },
            &(root),
            &(names),
            &(spans),
            wcfg,
            pc.workers,
            &mut (seeds),
            &mut (had_error),
        );
        let mut roots: Vec<UnsortedRoot> = vec![root.clone()];
        (run_unsorted_pool(
            &(*dig_mx),
            &((roots).as_slice()),
            &mut (seeds),
            had_error,
            wcfg,
            pc,
            &mut (*totals),
            &mut (*sink),
            &mut (*ctx),
        ))?
    })
}

// apps/bgrep/walk/unsorted.blood:812
pub fn par_walk_unsorted(
    mut dig_mx: &std_sync_Mutex<walk_DigBank>,
    mut root_path: &[u8],
    mut wr: UnsortedWalkRoot,
    mut wcfg: UnsortedWalk,
    mut pc: UnsortedPoolCfg,
    mut totals: &mut Totals,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<ParDirOutcome, Errno> {
    Ok({
        let UnsortedWalkRoot {
            shown_prefix: shown_prefix,
            ig: ig,
            in_repo: in_repo,
            errors: errors,
        } = wr.clone();
        let mut had_error: bool = false;
        for bad in (errors).iter().cloned() {
            had_error = true;
            if !(wcfg.opts.no_messages) {
                std_sys_Stdio_eprintln(fmt_walk_err(&(bad)));
            };
        }
        let mut glob_prefix: Bytes = glob_prefix_bytes_for(&((shown_prefix).as_slice()));
        let mut fast_no_ig: bool = can_use_fast_no_ig(&(wcfg.opts), &(ig), &(wcfg.excludes));
        let mut root_cstr: Bytes = make_cstr_bytes(root_path);
        let mut flen: usize = root_path.len();
        let mut root_dig_id: usize =
            walk_publish_dig(&(*dig_mx), walk_DirIgnore_root(in_repo), 1usize);
        let mut root_anc: Vec<DevIno> = if wcfg.opts.follow {
            follow_ancestor_ids(root_path)
        } else {
            vec![]
        };
        let mut root_sig: usize = match wcfg.opts.fragments.clone() {
            Some(c) => c.dir_filter_sig,
            None => 0usize,
        };
        let mut seeds: Vec<UnsortedWork> = vec![UnsortedWork::Dir {
            value: UnsortedDirJob {
                root_id: 0u32,
                depth: 0u32,
                rel_off: (flen as u32),
                follow_self: true,
                snap_ok: true,
                dig_sig: root_sig,
                path_cstr: root_cstr.clone(),
                dig_id: root_dig_id,
                ancestors: root_anc.clone(),
            },
        }];
        let mut roots: Vec<UnsortedRoot> = vec![UnsortedRoot {
            shown_prefix: shown_prefix.clone(),
            glob_prefix: glob_prefix.clone(),
            root_ig: ig.clone(),
            fast_no_ig: fast_no_ig,
        }];
        (run_unsorted_pool(
            &(*dig_mx),
            &((roots).as_slice()),
            &mut (seeds),
            had_error,
            wcfg,
            pc,
            &mut (*totals),
            &mut (*sink),
            &mut (*ctx),
        ))?
    })
}

// apps/bgrep/walk/unsorted.blood:837
pub fn par_search_dirs_unsorted(
    mut root_paths: &[Bytes],
    mut prefix_mode: RootPrefix,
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
        if let Some(md) = ((*opts).max_depth)
            && (md == 0)
        {
            return Ok(ParDirOutcome {
                matched: false,
                had_error: false,
                peak_buffered_bytes: 0,
            });
        };
        let mut plan: walk_FdPlan = walk_compute_fd_plan(if (workers <= 1) { 1 } else { workers });
        if !(matches!(sink_mode, SinkMode::Buffer)) && ((*sink).len() > 0) {
            (flush(&mut (*sink)))?;
        };
        let mut dig_mx: std_sync_Mutex<walk_DigBank> = std_sync_Mutex_new(walk_DigBank_new());
        let mut r_list: Vec<String> = Vec::<String>::with_capacity(root_paths.len());
        for rp in (root_paths).iter().cloned() {
            (r_list).push(path_lossy(&((rp).as_slice())));
        }
        let mut wo: walk_Options = walk_opts(&(r_list), &(*opts), gitignore_policy(&(*opts)));
        let mut excludes: &[walk_Glob] = (wo.excludes).as_slice();
        let mut walk_cfg: UnsortedWalk = UnsortedWalk {
            excludes: excludes,
            frag_bytes: b"",
            opts: &(*opts),
            engine: &(*engine),
        };
        let mut pc: UnsortedPoolCfg = UnsortedPoolCfg {
            workers: plan.workers,
            flush_cap: OUT_CHUNK,
            color: color,
            sink_mode: sink_mode,
        };
        let mut lcfg: ListCfg = ListCfg {
            has_excludes: (excludes.len() > 0),
            sort_entries: false,
        };
        let mut roots: Vec<UnsortedRoot> = Vec::<UnsortedRoot>::with_capacity(root_paths.len());
        let mut seeds: Vec<UnsortedWork> = vec![];
        let mut had_error: bool = false;
        let mut dent_buf: Bytes = Vec::<u8>::new();
        let mut names: Bytes = Vec::<u8>::new();
        let mut spans: Vec<walk_RawDirItem> = vec![];
        let mut cwd: String = (current_cwd()).unwrap_or_else(|| "".to_owned());
        for ri in 0..root_paths.len() {
            let mut root_path: Bytes = ((root_paths)[ri]).clone();
            let mut shown_prefix: Bytes =
                make_shown_prefix_bytes(&((root_path).as_slice()), prefix_mode);
            let mut glob_prefix: Bytes = glob_prefix_bytes_with_cwd(
                &((shown_prefix).as_slice()),
                &((cwd).as_bytes().to_vec()),
            );
            let mut root_cstr: Bytes = make_cstr_bytes(&((root_path).as_slice()));
            let mut rdir_res: Result<std_os_DirFd, i32> = match (|| -> Result<_, Errno> {
                Ok({ Ok((open_dir_cstr(&(root_cstr), true))?) })
            })() {
                Ok(value) => value,
                Err(Errno { code: code }) => Err(code),
            };
            let mut root_dir: std_os_DirFd = match rdir_res.clone() {
                Err(code) => {
                    had_error = true;
                    if !((*opts).no_messages) {
                        std_sys_Stdio_eprintln(fmt_errno_msg(&((root_path).as_slice()), code));
                    };
                    continue;
                }
                Ok(d) => d.clone(),
            };
            defer!(std_os_DirFd_close_quiet(root_dir.clone()));
            let mut rdots_res: Result<walk_DirMeta, i32> = match (|| -> Result<_, Errno> {
                Ok({
                    Ok((bgrep_list_dir_raw(
                        &(root_dir),
                        &(*opts),
                        lcfg,
                        &mut (dent_buf),
                        &mut (names),
                        &mut (spans),
                    ))?)
                })
            })() {
                Ok(value) => value,
                Err(Errno { code: code }) => Err(code),
            };
            let mut dots: walk_DirMeta = match rdots_res.clone() {
                Err(code) => {
                    had_error = true;
                    if !((*opts).no_messages) {
                        std_sys_Stdio_eprintln(fmt_errno_msg(&((root_path).as_slice()), code));
                    };
                    continue;
                }
                Ok(d) => d,
            };
            let mut root_errors: Vec<String> = vec![];
            let mut root_ig: walk_RootIgnore = build_root_ignore_scoped(
                &((root_path).as_slice()),
                &(root_dir),
                dots,
                &(wo.global_ignore),
                &(*opts),
                &mut (root_errors),
            );
            load_custom_ignore_files(
                &mut (root_ig),
                &(*opts),
                &(glob_prefix_with_cwd(&(path_lossy(&((shown_prefix).as_slice()))), &(cwd))),
            );
            let mut in_repo: bool = ignore_in_repo(&(*opts), root_ig.in_repo);
            let mut dig_errors: Vec<String> = vec![];
            let mut root_dig: walk_DirIgnore = root_dir_ignore(
                &(root_dir),
                &((root_path).as_slice()),
                dots,
                &(*opts),
                in_repo,
                &mut (dig_errors),
            );
            for de in (dig_errors).iter().cloned() {
                (root_errors).push((de).to_owned());
            }
            resolve_walk_errors(&mut (root_errors));
            for bad in (root_errors).iter().cloned() {
                had_error = true;
                if !((*opts).no_messages) {
                    std_sys_Stdio_eprintln(fmt_walk_err(&(bad)));
                };
            }
            let mut fast_no_ig: bool = can_use_fast_no_ig(&(*opts), &(root_ig), &(excludes));
            let mut rid: u32 = ((roots).len() as u32);
            let mut rroot: UnsortedRoot = UnsortedRoot {
                shown_prefix: shown_prefix.clone(),
                glob_prefix: glob_prefix.clone(),
                root_ig: root_ig.clone(),
                fast_no_ig: fast_no_ig,
            };
            seed_listed_root(
                &(dig_mx),
                UnsortedSeedRoot {
                    id: rid,
                    dir: &root_dir,
                    cstr: &root_cstr,
                    dig: &root_dig,
                    ig: &rroot.root_ig,
                },
                &(rroot),
                &(names),
                &((spans).as_slice()),
                walk_cfg,
                pc.workers,
                &mut (seeds),
                &mut (had_error),
            );
            (roots).push(rroot.clone());
        }
        let mut res_u: Result<ParDirOutcome, Errno> = match (|| -> Result<_, Errno> {
            Ok({
                Ok((run_unsorted_pool(
                    &(dig_mx),
                    &((roots).as_slice()),
                    &mut (seeds),
                    had_error,
                    walk_cfg,
                    pc,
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
        match res_u.clone() {
            Ok(o) => o,
            Err(Errno { code: code }) => return Err(Errno { code: code }),
        }
    })
}
