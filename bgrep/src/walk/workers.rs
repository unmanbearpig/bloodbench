// Ported from apps/bgrep/walk/workers.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/walk/workers.blood:5
pub const PAR_MAX_WORKERS: usize = 32;

// apps/bgrep/walk/workers.blood:7
pub const PAR_AUTO_MAX_WORKERS: usize = 16;

// apps/bgrep/walk/workers.blood:9
pub const PAR_SINGLE_AUTO_MAX: usize = 4;

// apps/bgrep/walk/workers.blood:11
pub const PAR_SINGLE_AUTO_MIN_HEAVY: usize = 4_194_304;

// apps/bgrep/walk/workers.blood:13
pub const PAR_SINGLE_AUTO_MIN_FAST: usize = 8_388_608;

// apps/bgrep/walk/workers.blood:18
pub const PAR_BATCH_FILES: usize = 64;

// apps/bgrep/walk/workers.blood:22
pub const SORT_BATCH_FILES: usize = 16;

// apps/bgrep/walk/workers.blood:29
pub const PAR_ZIP_BATCH_FILES: usize = 2;

// apps/bgrep/walk/workers.blood:31
pub const PAR_HUGE_MIN: usize = 2_097_152;

// apps/bgrep/walk/workers.blood:33
pub const PAR_WINDOW: usize = 262_144;

// apps/bgrep/walk/workers.blood:35
pub const REORDER_SOFT_CAP: usize = 196_608;

// apps/bgrep/walk/workers.blood:37
pub const REORDER_HARD_CAP: usize = 393_216;

// apps/bgrep/walk/workers.blood:39
pub const FLUSH_COALESCE_BYTES: usize = 32_768;

// apps/bgrep/walk/workers.blood:41
pub const SUB_BATCH_MAX: usize = 32_768;

// apps/bgrep/walk/workers.blood:43
pub const IN_FLIGHT_RESERVE_MAX: usize = 16_384;

// apps/bgrep/walk/workers.blood:45
pub const PAR_RENDER_MIN_LINES: usize = 1024;

// apps/bgrep/walk/workers.blood:48
pub const FLAT_PAR_MIN_TOTAL: usize = 1_048_576usize;

// apps/bgrep/walk/workers.blood:51
pub const FLAT_PAR_MIN_REST: usize = 262_144usize;

// apps/bgrep/walk/workers.blood:53
pub const FLAT_PAR_MAX_FILES: usize = 64usize;

// apps/bgrep/walk/workers.blood:55
pub const FLAT_STRIPE_MIN: usize = 16_777_216usize;

// apps/bgrep/walk/workers.blood:57
pub const FLAT_STRIPE_BYTES: usize = 8_388_608usize;

// apps/bgrep/walk/workers.blood:59
pub const FLAT_STRIPE_PEEK_MAX: usize = 4_194_304usize;

// apps/bgrep/walk/workers.blood:61
pub const FLAT_STRIPE_LINE_MAX: usize = 4_194_304usize;

// apps/bgrep/walk/workers.blood:63
pub const FLAT_MAX_STRIPES: usize = 512usize;

// apps/bgrep/walk/workers.blood:65
pub const FLAT_STRIPE_OUT_CAP: usize = 1_048_576usize;

// apps/bgrep/walk/workers.blood:67
pub const FLAT_MMAP_TOTAL_MAX: usize = 268_435_456usize;

// apps/bgrep/walk/workers.blood:70
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum FlatStripeMode {
    Count,
    Human,
}

// apps/bgrep/walk/workers.blood:73
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FlatStripe {
    pub file_idx: usize,
    pub start: usize,
    pub end: usize,
}

// apps/bgrep/walk/workers.blood:79
#[derive(Clone, Debug, PartialEq)]
pub struct FlatStripeOut {
    pub count: usize,
    pub err: i32,
    pub out: Bytes,
}

// apps/bgrep/walk/workers.blood:85
#[derive(Clone, Debug, PartialEq)]
pub struct FlatStripeDone {
    pub idx: usize,
    pub res: FlatStripeOut,
}

// apps/bgrep/walk/workers.blood:91
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FlatStripeCfg {
    pub workers: usize,
    pub color: bool,
    pub sink_mode: SinkMode,
    pub caps: ReorderCaps,
}

// apps/bgrep/walk/workers.blood:99
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct SizedSpan {
    pub size: usize,
    pub idx: usize,
}

// apps/bgrep/walk/workers.blood:107
pub fn walk_batch_files(mut opts: &Options, mut plain: usize) -> usize {
    if (*opts).search_zip {
        PAR_ZIP_BATCH_FILES
    } else {
        plain
    }
}

// apps/bgrep/walk/workers.blood:111
pub fn flat_entry_size(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut sp: walk_RawDirItem,
    mut flags: i32,
) -> usize {
    if sp.meta.present {
        return if ((sp.meta.mode & 0xF000u16) == 0x8000u16) {
            sp.meta.size
        } else {
            0usize
        };
    };
    if let std_sys_FileKind::Dir = (sp.kind) {
        return 0usize;
    };
    if (flags != 0i32) && (matches!(sp.kind, std_sys_FileKind::Symlink)) {
        return 0usize;
    };
    let mut st: std_sys_CStat = std_sys_zero_stat();
    let mut ok: bool = match (|| -> Result<_, Errno> {
        Ok({
            ((*dir).fstatat_in(
                &(*names),
                (sp.off as usize),
                (sp.len as usize),
                &mut (st),
                flags,
            ))?;
            true
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => false,
    };
    if (!(ok) || ((std_sys_stat_mode(st) & 0xF000u16) != 0x8000u16)) {
        return 0usize;
    };
    let mut sz: i64 = std_sys_stat_size(st);
    if (sz > 0i64) { (sz as usize) } else { 0usize }
}

// apps/bgrep/walk/workers.blood:126
pub fn flat_dir_wants_par(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut spans: &[walk_RawDirItem],
    mut opts: &Options,
) -> bool {
    let mut n: usize = (spans).len();
    if (((n <= 1usize) || (n > FLAT_PAR_MAX_FILES)) || (matches!((*opts).mode, Mode::Files))) {
        return false;
    };
    let mut flags: i32 = if (*opts).follow {
        0i32
    } else {
        sys::AT_SYMLINK_NOFOLLOW
    };
    let mut total: usize = 0usize;
    let mut max_sz: usize = 0usize;
    for i in 0..n {
        let mut sz: usize = flat_entry_size(&(*dir), &(*names), (spans)[i], flags);
        if let Some(lim) = ((*opts).max_filesize)
            && (sz > lim)
        {
            continue;
        };
        let mut capped: usize = if (sz > FLAT_PAR_MIN_TOTAL) {
            FLAT_PAR_MIN_TOTAL
        } else {
            sz
        };
        if (capped > max_sz) {
            max_sz = capped;
        };
        total += capped;
        if (total >= FLAT_PAR_MIN_TOTAL) && ((total - max_sz) >= FLAT_PAR_MIN_REST) {
            return true;
        };
    }
    false
}

// apps/bgrep/walk/workers.blood:146
pub fn sort_spans_desc_by_size(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut spans: &[walk_RawDirItem],
    mut opts: &Options,
) -> Vec<walk_RawDirItem> {
    let mut n: usize = (spans).len();
    let mut flags: i32 = if (*opts).follow {
        0i32
    } else {
        sys::AT_SYMLINK_NOFOLLOW
    };
    let mut tagged: Vec<SizedSpan> = Vec::<SizedSpan>::with_capacity(n);
    for i in 0..n {
        let mut sp: walk_RawDirItem = (spans)[i];
        (tagged).push(SizedSpan {
            size: flat_entry_size(&(*dir), &(*names), sp, flags),
            idx: i,
        });
    }
    (tagged).sort_by(|a, b| {
        if (a.size > b.size) {
            std_Ordering::Less
        } else if (a.size < b.size) {
            std_Ordering::Greater
        } else {
            std_Ordering::Equal
        }
    });
    let mut out: Vec<walk_RawDirItem> = Vec::<walk_RawDirItem>::with_capacity(n);
    for i in 0..n {
        (out).push((spans)[((tagged)[i]).idx]);
    }
    out.clone()
}

// apps/bgrep/walk/workers.blood:164
pub fn linux_load_and_running() -> (usize, usize) {
    if !(std_os_linux()) {
        return (0, 0);
    };
    let mut fd: std_os_Fd = match (|| -> Result<_, Errno> {
        Ok({ (std_os_open("/proc/loadavg".to_owned(), sys::O_RDONLY, 0))? })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => return (0, 0),
    };
    defer!(std_os_close_quiet(fd.clone()));
    let mut buf: Bytes = Vec::<u8>::with_capacity(96);
    let mut got: usize =
        match (|| -> Result<_, Errno> { Ok({ ((buf).read_from_fd(fd.clone(), 96))? }) })() {
            Ok(value) => value,
            Err(Errno { .. }) => 0,
        };
    if (got == 0) {
        return (0, 0);
    };
    let mut v: &[u8] = (buf).as_slice();
    let mut i: usize = 0;
    let mut load1: usize = 0;
    while (i < v.len()) && ((v)[i] >= b'0') && ((v)[i] <= b'9') {
        load1 = ((load1 * 10) + (((v)[i] - b'0') as usize));
        i += 1;
    }
    let mut spaces: usize = 0;
    while (i < v.len()) && (spaces < 3) {
        if ((v)[i] == b' ') {
            spaces += 1;
            while (i < v.len()) && ((v)[i] == b' ') {
                i += 1;
            }
        } else {
            i += 1;
        };
    }
    if (spaces < 3) {
        return (load1, 0);
    };
    let mut running: usize = 0;
    while (i < v.len()) && ((v)[i] >= b'0') && ((v)[i] <= b'9') {
        running = ((running * 10) + (((v)[i] - b'0') as usize));
        i += 1;
    }
    (load1, running)
}

// apps/bgrep/walk/workers.blood:187
pub fn host_is_overloaded(mut cpus: usize) -> bool {
    if (!(std_os_linux()) || (cpus == 0)) {
        return false;
    };
    let (load1, running) = linux_load_and_running();
    if (running > 0) {
        return (running > cpus);
    };
    (load1 >= cpus)
}

// apps/bgrep/walk/workers.blood:195
pub fn single_file_is_heavy(mut opts: &Options, mut e: &Engine) -> bool {
    if (((*opts).json || (*opts).only_matching) || (matches!((*opts).replace, Some(_)))) {
        return true;
    };
    match (*e).clone() {
        Engine::Regex {
            lit_anchor: lit_anchor,
            ..
        } => {
            matches!(lit_anchor, None)
        }
        Engine::Pcre { .. } => !((*opts).multiline),
        _ => engine_wants_par(&(*opts), &(*e)),
    }
}

// apps/bgrep/walk/workers.blood:205
pub fn single_file_workers(
    mut opts: &Options,
    mut workers: usize,
    mut size: usize,
    mut e: &Engine,
) -> usize {
    if ((workers <= 1) || (size < PAR_HUGE_MIN)) {
        return 1;
    };
    let mut heavy: bool = single_file_is_heavy(&(*opts), &(*e));
    let mut mac_count: bool = ((((std_os_target_os() == 1u8)
        && (matches!((*opts).mode, Mode::Count)))
        && !((*opts).only_matching))
        && !((*opts).invert));
    let mut auto_cap: usize = if mac_count && (size >= 8_388_608) {
        8
    } else {
        PAR_SINGLE_AUTO_MAX
    };
    if ((*opts).threads == 0) {
        let mut min_sz: usize = if mac_count {
            PAR_HUGE_MIN
        } else if heavy {
            PAR_SINGLE_AUTO_MIN_HEAVY
        } else {
            PAR_SINGLE_AUTO_MIN_FAST
        };
        if (size < min_sz) {
            return 1;
        };
        if host_is_overloaded(std_os_cpu_count()) {
            return if heavy && (size >= 16_777_216) { 2 } else { 1 };
        };
        return if (workers > auto_cap) {
            auto_cap
        } else {
            workers
        };
    };
    let mut cap: usize = if ((heavy || (mac_count && (size >= 8_388_608)))
        || (std_os_linux() && (size >= 16_777_216usize)))
    {
        8
    } else {
        PAR_SINGLE_AUTO_MAX
    };
    if (workers > cap) { cap } else { workers }
}

// apps/bgrep/walk/workers.blood:222
pub fn flat_stripe_mode(
    mut opts: &Options,
    mut color: bool,
    mut shape: Shape,
    mut workers: usize,
    mut n_files: usize,
) -> Option<FlatStripeMode> {
    if (((workers < 2usize) || (n_files < 2usize)) || (n_files > FLAT_PAR_MAX_FILES)) {
        return None;
    };
    if (((((((((((((*opts).search_zip || (*opts).multiline) || (*opts).null_data)
        || (*opts).passthru)
        || (*opts).json)
        || (*opts).stats)
        || (*opts).follow)
        || (*opts).one_file_system)
        || (*opts).invert)
        || (*opts).only_matching)
        || (*opts).quiet)
        || !(matches!((*opts).limit, None)))
        || !(matches!((*opts).fragments, None)))
    {
        return None;
    };
    if !((matches!((*opts).encoding, Encoding::Auto))
        || (matches!((*opts).encoding, Encoding::None)))
    {
        return None;
    };
    if !((matches!((*opts).sort_mode, SortMode::None))
        || (matches!((*opts).sort_mode, SortMode::Path)))
    {
        return None;
    };
    if (matches!((*opts).mode, Mode::Count)) && (matches!(shape, Shape::Plain)) {
        return Some(FlatStripeMode::Count);
    };
    if is_direct_human(&(*opts), color, shape) && !((*opts).line_number) {
        return Some(FlatStripeMode::Human);
    };
    None
}

// apps/bgrep/walk/workers.blood:243
pub fn flat_stripe_fail(
    mut used_bytes: &std_sync_Atomic<usize>,
    mut reserved: usize,
    mut err: i32,
) -> FlatStripeOut {
    if (reserved > 0usize) {
        let _ = (*used_bytes).fetch_sub(reserved, std_sync_Ordering::Release);
    };
    FlatStripeOut {
        count: 0usize,
        err: err,
        out: Vec::<u8>::new(),
    }
}

// apps/bgrep/walk/workers.blood:251
pub fn flat_stripe_reserve(
    mut used_bytes: &std_sync_Atomic<usize>,
    mut peak_bytes: &std_sync_Atomic<usize>,
    mut agg_cap: usize,
    mut delta: usize,
) -> bool {
    if (delta == 0usize) {
        return true;
    };
    let mut next_val: usize = 0usize;
    let mut cur: usize = (*used_bytes).load(std_sync_Ordering::Acquire);
    {
        loop {
            if ((delta > agg_cap) || (cur > (agg_cap - delta))) {
                return false;
            };
            let mut want: usize = (cur + delta);
            let (prev, ok) = (*used_bytes).compare_exchange(
                cur,
                want,
                std_sync_Ordering::AcqRel,
                std_sync_Ordering::Acquire,
            );
            if ok {
                next_val = want;
                break;
            };
            cur = prev;
        }
    };
    let mut pk: usize = (*peak_bytes).load(std_sync_Ordering::Relaxed);
    while (next_val > pk) {
        let (prev_pk, ok_pk) = (*peak_bytes).compare_exchange(
            pk,
            next_val,
            std_sync_Ordering::AcqRel,
            std_sync_Ordering::Relaxed,
        );
        if ok_pk {
            break;
        };
        pk = prev_pk;
    }
    true
}

// apps/bgrep/walk/workers.blood:277
pub fn flat_stripe_human_rem(
    mut out_len: usize,
    mut stripe_cap: usize,
    mut agg_cap: usize,
    mut used_bytes: &std_sync_Atomic<usize>,
) -> usize {
    if (out_len >= stripe_cap) {
        return 0usize;
    };
    let mut cur_used: usize = (*used_bytes).load(std_sync_Ordering::Acquire);
    if (cur_used >= agg_cap) {
        return 0usize;
    };
    let mut s_rem: usize = (stripe_cap - out_len);
    let mut a_rem: usize = (agg_cap - cur_used);
    if (s_rem < a_rem) { s_rem } else { a_rem }
}

// apps/bgrep/walk/workers.blood:288
pub fn emit_flat_stripe_sub(
    mut sub: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut stripe_cap: usize,
    mut agg_cap: usize,
    mut used_bytes: &std_sync_Atomic<usize>,
    mut peak_bytes: &std_sync_Atomic<usize>,
    mut path_buf: &mut Bytes,
    mut out_buf: &mut Bytes,
    mut reserved: &mut usize,
) -> Result<usize, i32> {
    let mut before: usize = (*out_buf).len();
    let mut hr: Result<HumanHit, i32> = match (|| -> Result<_, Errno> {
        Ok({
            Ok((scan_human_block_reuse(
                sub,
                &mut (*path_buf),
                1usize,
                &(*opts),
                &(*engine),
                None,
                &mut (*out_buf),
            ))?)
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => Err(COUNT_RANGE_FALLBACK),
    };
    let mut hh: HumanHit = match hr.clone() {
        Ok(h) => h,
        Err(c) => return Err(c),
    };
    let mut after: usize = (*out_buf).len();
    let mut delta: usize = if (after > before) {
        (after - before)
    } else {
        0usize
    };
    if (((after > stripe_cap) || (delta > (usize::MAX - (*reserved))))
        || !(flat_stripe_reserve(&(*used_bytes), &(*peak_bytes), agg_cap, delta)))
    {
        return Err(COUNT_RANGE_FALLBACK);
    };
    (*reserved) += delta;
    Ok(hh.matched_lines)
}

// apps/bgrep/walk/workers.blood:314
pub fn scan_flat_stripe_human(
    mut seg: &[u8],
    mut opts: &Options,
    mut engine: &Engine,
    mut stripe_cap: usize,
    mut agg_cap: usize,
    mut line_prefix: usize,
    mut used_bytes: &std_sync_Atomic<usize>,
    mut peak_bytes: &std_sync_Atomic<usize>,
    mut path_buf: &mut Bytes,
    mut out_buf: &mut Bytes,
    mut reserved: &mut usize,
) -> Result<usize, i32> {
    let mut n: usize = (seg).len();
    if (n == 0usize) {
        return Ok(0usize);
    };
    if ((((*opts).invert || (*opts).crlf) || !(matches!((*opts).limit, None)))
        || (*opts).line_number)
    {
        return Err(COUNT_RANGE_FALLBACK);
    };
    if (((stripe_cap == 0usize) || (agg_cap == 0usize)) || (line_prefix >= stripe_cap)) {
        return Err(COUNT_RANGE_FALLBACK);
    };
    let mut per_line: usize = (line_prefix + 1usize);
    let mut rem_cap: usize =
        flat_stripe_human_rem((*out_buf).len(), stripe_cap, agg_cap, &(*used_bytes));
    if (rem_cap == 0usize) {
        return Err(COUNT_RANGE_FALLBACK);
    };
    if (n <= ((rem_cap - 1usize) / per_line)) {
        return emit_flat_stripe_sub(
            seg,
            &(*opts),
            &(*engine),
            stripe_cap,
            agg_cap,
            &(*used_bytes),
            &(*peak_bytes),
            &mut (*path_buf),
            &mut (*out_buf),
            &mut (*reserved),
        );
    };
    let mut cr: Result<usize, i32> = match (|| -> Result<_, Errno> {
        Ok({ Ok((count_block(seg, &(*opts), &(*engine), None))?) })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => Err(COUNT_RANGE_FALLBACK),
    };
    let mut mc: usize = match cr.clone() {
        Ok(c) => c,
        Err(c) => return Err(c),
    };
    if (mc == 0usize) {
        return Ok(0usize);
    };
    if (mc > (rem_cap / per_line)) {
        return Err(COUNT_RANGE_FALLBACK);
    };
    let mut prefix_total: usize = (mc * line_prefix);
    if (n < (rem_cap - prefix_total)) {
        return emit_flat_stripe_sub(
            seg,
            &(*opts),
            &(*engine),
            stripe_cap,
            agg_cap,
            &(*used_bytes),
            &(*peak_bytes),
            &mut (*path_buf),
            &mut (*out_buf),
            &mut (*reserved),
        );
    };
    let mut sub_pos: usize = 0usize;
    let mut rem_mc: usize = mc;
    let mut hits: usize = 0usize;
    while (sub_pos < n) && (rem_mc > 0usize) {
        let mut rem_sub: usize =
            flat_stripe_human_rem((*out_buf).len(), stripe_cap, agg_cap, &(*used_bytes));
        if ((rem_sub < per_line) || (rem_mc > (rem_sub / per_line))) {
            return Err(COUNT_RANGE_FALLBACK);
        };
        let mut rem_prefix: usize = (rem_mc * line_prefix);
        let mut slack: usize = (rem_sub - rem_prefix);
        let mut sub_step: usize = if (slack > 1usize) {
            (slack - 1usize)
        } else {
            0usize
        };
        let mut nl_pos: usize = std_bytes_find_byte(&(seg), sub_pos, n, NL);
        let mut first_end: usize = if (nl_pos < n) { (nl_pos + 1usize) } else { n };
        let mut first_len: usize = (first_end - sub_pos);
        let mut sub_end: usize = first_end;
        if (first_len > sub_step) {
            let mut need_nl: usize = if (nl_pos == n) { 1usize } else { 0usize };
            let mut line_room: usize = (rem_sub - line_prefix);
            if ((first_len > line_room) || (need_nl > (line_room - first_len))) {
                let mut lr: Result<usize, i32> = match (|| -> Result<_, Errno> {
                    Ok({
                        Ok((count_block(
                            &(&(seg)[sub_pos..first_end]),
                            &(*opts),
                            &(*engine),
                            Some(1usize),
                        ))?)
                    })
                })() {
                    Ok(value) => value,
                    Err(Errno { .. }) => Err(COUNT_RANGE_FALLBACK),
                };
                match lr.clone() {
                    Ok(0usize) => {
                        sub_pos = first_end;
                        continue;
                    }
                    Ok(_) => return Err(COUNT_RANGE_FALLBACK),
                    Err(c) => return Err(c),
                };
            };
        } else if ((n - sub_pos) <= sub_step) {
            sub_end = n;
        } else {
            let mut cut: usize = last_line_end(&(&(seg)[0usize..(sub_pos + sub_step)]), sub_pos);
            if (cut > sub_pos) {
                sub_end = cut;
            };
        };
        match emit_flat_stripe_sub(
            &(&(seg)[sub_pos..sub_end]),
            &(*opts),
            &(*engine),
            stripe_cap,
            agg_cap,
            &(*used_bytes),
            &(*peak_bytes),
            &mut (*path_buf),
            &mut (*out_buf),
            &mut (*reserved),
        ) {
            Err(c) => return Err(c),
            Ok(got_h) => {
                if (got_h > rem_mc) {
                    return Err(COUNT_RANGE_FALLBACK);
                };
                hits += got_h;
                rem_mc -= got_h;
            }
        };
        sub_pos = sub_end;
    }
    Ok(hits)
}

// apps/bgrep/walk/workers.blood:395
pub fn init_flat_stripe_human(
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
    mut shown_prefix: &[u8],
    mut used_bytes: &std_sync_Atomic<usize>,
    mut agg_cap: usize,
    mut opts: &Options,
    mut path_buf: &mut Bytes,
) -> Option<(usize, usize)> {
    let mut stripe_cap: usize = if (agg_cap < FLAT_STRIPE_OUT_CAP) {
        agg_cap
    } else {
        FLAT_STRIPE_OUT_CAP
    };
    if ((((((stripe_cap == 0usize)
        || ((*used_bytes).load(std_sync_Ordering::Relaxed) >= agg_cap))
        || (*opts).invert)
        || (*opts).crlf)
        || !(matches!((*opts).limit, None)))
        || (*opts).line_number)
    {
        return None;
    };
    let mut line_prefix: usize = 0usize;
    (*path_buf).clear();
    if (*opts).with_filename {
        format_shown_dir_into(&mut (*path_buf), shown_prefix, b"");
        (*path_buf).extend_from_slice(&(&((*names).as_slice())[off..(off + len)]));
        if ((((*opts).field_sep).len() >= stripe_cap)
            || ((*path_buf).len() >= (stripe_cap - ((*opts).field_sep).len())))
        {
            return None;
        };
        line_prefix = ((*path_buf).len() + ((*opts).field_sep).len());
    };
    Some((stripe_cap, line_prefix))
}

// apps/bgrep/walk/workers.blood:414
pub fn scan_flat_stripe_seg(
    mut seg: &[u8],
    mut check_nul: bool,
    mut is_human: bool,
    mut opts: &Options,
    mut engine: &Engine,
    mut stripe_cap: usize,
    mut agg_cap: usize,
    mut line_prefix: usize,
    mut used_bytes: &std_sync_Atomic<usize>,
    mut peak_bytes: &std_sync_Atomic<usize>,
    mut path_buf: &mut Bytes,
    mut out_buf: &mut Bytes,
    mut reserved: &mut usize,
) -> Result<usize, i32> {
    if check_nul && (find_nul_range(seg, 0usize, (seg).len()) < (seg).len()) {
        return Err(COUNT_RANGE_FALLBACK);
    };
    if is_human {
        return scan_flat_stripe_human(
            seg,
            &(*opts),
            &(*engine),
            stripe_cap,
            agg_cap,
            line_prefix,
            &(*used_bytes),
            &(*peak_bytes),
            &mut (*path_buf),
            &mut (*out_buf),
            &mut (*reserved),
        );
    };
    match (|| -> Result<_, Errno> { Ok({ Ok((count_block(seg, &(*opts), &(*engine), None))?) }) })()
    {
        Ok(value) => value,
        Err(Errno { .. }) => Err(COUNT_RANGE_FALLBACK),
    }
}

// apps/bgrep/walk/workers.blood:429
pub fn run_flat_stripe_one(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut sp: walk_RawDirItem,
    mut st: FlatStripe,
    mut used_bytes: &std_sync_Atomic<usize>,
    mut peak_bytes: &std_sync_Atomic<usize>,
    mut agg_cap: usize,
    mut shown_prefix: &[u8],
    mut mode: FlatStripeMode,
    mut opts: &Options,
    mut engine: &Engine,
    mut buf: &mut Bytes,
    mut path_buf: &mut Bytes,
) -> FlatStripeOut {
    let mut off: usize = (sp.off as usize);
    let mut len: usize = (sp.len as usize);
    if (((off > (*names).len()) || (len > ((*names).len() - off))) || (st.start > st.end)) {
        return flat_stripe_fail(&(*used_bytes), 0usize, COUNT_RANGE_FALLBACK);
    };
    if (st.start == st.end) {
        return flat_stripe_fail(&(*used_bytes), 0usize, 0i32);
    };
    let mut is_human: bool = matches!(mode, FlatStripeMode::Human);
    let mut stripe_cap: usize = 0usize;
    let mut line_prefix: usize = 0usize;
    if is_human {
        let Some((sc, lp)) = (init_flat_stripe_human(
            &(*names),
            off,
            len,
            shown_prefix,
            &(*used_bytes),
            agg_cap,
            &(*opts),
            &mut (*path_buf),
        )) else {
            return flat_stripe_fail(&(*used_bytes), 0usize, COUNT_RANGE_FALLBACK);
        };
        stripe_cap = sc;
        line_prefix = lp;
    };
    let mut fd_res: Result<std_os_Fd, i32> = match (|| -> Result<_, Errno> {
        Ok({ Ok(((*dir).open_file_at_in((*names).clone(), off, len))?) })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => Err(code),
    };
    let mut fd: std_os_Fd = match fd_res.clone() {
        Ok(f) => f.clone(),
        Err(_) => {
            return FlatStripeOut {
                count: 0usize,
                err: COUNT_RANGE_FALLBACK,
                out: Vec::<u8>::new(),
            };
        }
    };
    defer!(std_os_close_quiet(fd.clone()));
    let mut raw_fd: i32 = ((fd).borrow()).raw_fd();
    let mut check_bom: bool =
        ((st.start == 0usize) && !(matches!((*opts).encoding, Encoding::None)));
    let mut check_nul: bool = !((*opts).text);
    let mut pos: usize = st.start;
    let mut total: usize = 0usize;
    let mut reserved: usize = 0usize;
    let mut out_buf: Bytes = Vec::<u8>::new();
    while (pos < st.end) {
        if is_human
            && (((out_buf).len() >= stripe_cap)
                || ((*used_bytes).load(std_sync_Ordering::Relaxed) >= agg_cap))
        {
            return flat_stripe_fail(&(*used_bytes), reserved, COUNT_RANGE_FALLBACK);
        };
        let mut rem: usize = (st.end - pos);
        let mut want: usize = if (rem < CHUNK) { rem } else { CHUNK };
        (*buf).clear();
        let mut got: usize =
            match (|| -> Result<_, Errno> { Ok({ ((*buf).read_at(raw_fd, pos, want))? }) })() {
                Ok(value) => value,
                Err(Errno { .. }) => {
                    return flat_stripe_fail(&(*used_bytes), reserved, COUNT_RANGE_FALLBACK);
                }
            };
        if (got == 0usize) {
            return flat_stripe_fail(&(*used_bytes), reserved, COUNT_RANGE_FALLBACK);
        };
        if check_bom {
            check_bom = false;
            if !(matches!(detect_bom(&((*buf).as_slice())), BomKind::None)) {
                return flat_stripe_fail(&(*used_bytes), reserved, COUNT_RANGE_FALLBACK);
            };
        };
        let mut use_len: usize = if ((pos + got) < st.end) {
            last_line_end(&((*buf).as_slice()), 0usize)
        } else {
            got
        };
        while (use_len == 0usize) && ((pos + (*buf).len()) < st.end) {
            let mut have: usize = (*buf).len();
            if (have >= FLAT_STRIPE_LINE_MAX) {
                break;
            };
            let mut left_r: usize = (rem - have);
            let mut left_c: usize = (FLAT_STRIPE_LINE_MAX - have);
            let mut step: usize = if (left_r < left_c) { left_r } else { left_c };
            if (step > CHUNK) {
                step = CHUNK;
            };
            let mut ext: usize = match (|| -> Result<_, Errno> {
                Ok({ ((*buf).read_at(raw_fd, (pos + have), step))? })
            })() {
                Ok(value) => value,
                Err(Errno { .. }) => {
                    return flat_stripe_fail(&(*used_bytes), reserved, COUNT_RANGE_FALLBACK);
                }
            };
            if (ext == 0usize) {
                return flat_stripe_fail(&(*used_bytes), reserved, COUNT_RANGE_FALLBACK);
            };
            let mut now_len: usize = (*buf).len();
            if ((pos + now_len) >= st.end) {
                use_len = now_len;
            } else {
                let mut nl: usize = std_bytes_find_byte(&((*buf).as_slice()), have, now_len, NL);
                if (nl < now_len) {
                    use_len = (nl + 1usize);
                };
            };
        }
        if (use_len == 0usize) {
            return flat_stripe_fail(&(*used_bytes), reserved, COUNT_RANGE_FALLBACK);
        };
        match scan_flat_stripe_seg(
            &(&((*buf).as_slice())[0usize..use_len]),
            check_nul,
            is_human,
            &(*opts),
            &(*engine),
            stripe_cap,
            agg_cap,
            line_prefix,
            &(*used_bytes),
            &(*peak_bytes),
            &mut (*path_buf),
            &mut (out_buf),
            &mut (reserved),
        ) {
            Ok(c) => total += c,
            Err(c) => return flat_stripe_fail(&(*used_bytes), reserved, c),
        };
        pos += use_len;
    }
    FlatStripeOut {
        count: total,
        err: 0i32,
        out: out_buf.clone(),
    }
}

// apps/bgrep/walk/workers.blood:516
pub fn run_flat_stripe_mapped(
    mut data: &[u8],
    mut names: &Bytes,
    mut sp: walk_RawDirItem,
    mut st: FlatStripe,
    mut used_bytes: &std_sync_Atomic<usize>,
    mut peak_bytes: &std_sync_Atomic<usize>,
    mut agg_cap: usize,
    mut shown_prefix: &[u8],
    mut mode: FlatStripeMode,
    mut opts: &Options,
    mut engine: &Engine,
    mut path_buf: &mut Bytes,
) -> FlatStripeOut {
    let mut off: usize = (sp.off as usize);
    let mut len: usize = (sp.len as usize);
    if ((((off > (*names).len()) || (len > ((*names).len() - off))) || (st.start > st.end))
        || (st.end > (data).len()))
    {
        return flat_stripe_fail(&(*used_bytes), 0usize, COUNT_RANGE_FALLBACK);
    };
    if (st.start == st.end) {
        return flat_stripe_fail(&(*used_bytes), 0usize, 0i32);
    };
    let mut is_human: bool = matches!(mode, FlatStripeMode::Human);
    let mut stripe_cap: usize = 0usize;
    let mut line_prefix: usize = 0usize;
    if is_human {
        let Some((sc, lp)) = (init_flat_stripe_human(
            &(*names),
            off,
            len,
            shown_prefix,
            &(*used_bytes),
            agg_cap,
            &(*opts),
            &mut (*path_buf),
        )) else {
            return flat_stripe_fail(&(*used_bytes), 0usize, COUNT_RANGE_FALLBACK);
        };
        stripe_cap = sc;
        line_prefix = lp;
    };
    let mut slice: &[u8] = (&(data)[st.start..st.end]);
    let mut pos: usize = 0usize;
    let mut total: usize = 0usize;
    let mut reserved: usize = 0usize;
    let mut out_buf: Bytes = Vec::<u8>::new();
    while (pos < (slice).len()) {
        if is_human
            && (((out_buf).len() >= stripe_cap)
                || ((*used_bytes).load(std_sync_Ordering::Relaxed) >= agg_cap))
        {
            return flat_stripe_fail(&(*used_bytes), reserved, COUNT_RANGE_FALLBACK);
        };
        let mut hi: usize = lines_end(slice, pos, CHUNK);
        if ((hi <= pos) || ((hi - pos) > FLAT_STRIPE_LINE_MAX)) {
            return flat_stripe_fail(&(*used_bytes), reserved, COUNT_RANGE_FALLBACK);
        };
        match scan_flat_stripe_seg(
            &(&(slice)[pos..hi]),
            !((*opts).text),
            is_human,
            &(*opts),
            &(*engine),
            stripe_cap,
            agg_cap,
            line_prefix,
            &(*used_bytes),
            &(*peak_bytes),
            &mut (*path_buf),
            &mut (out_buf),
            &mut (reserved),
        ) {
            Ok(c) => total += c,
            Err(c) => return flat_stripe_fail(&(*used_bytes), reserved, c),
        };
        pos = hi;
    }
    FlatStripeOut {
        count: total,
        err: 0i32,
        out: out_buf.clone(),
    }
}

// apps/bgrep/walk/workers.blood:556
pub fn flat_stripe_worker_maps(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut kept: &[walk_RawDirItem],
    mut views: &[&[u8]],
    mut stripes: &[FlatStripe],
    mut order: &[usize],
    mut next: &std_sync_Atomic<usize>,
    mut used_bytes: &std_sync_Atomic<usize>,
    mut peak_bytes: &std_sync_Atomic<usize>,
    mut agg_cap: usize,
    mut shown_prefix: &[u8],
    mut mode: FlatStripeMode,
    mut opts: &Options,
    mut engine: &Engine,
) -> Vec<FlatStripeDone> {
    let mut buf: Bytes = if ((views).len() == 0usize) {
        Vec::<u8>::with_capacity(CHUNK)
    } else {
        Vec::<u8>::new()
    };
    let mut path_buf: Bytes = Vec::<u8>::with_capacity(if let FlatStripeMode::Human = (mode) {
        256usize
    } else {
        0usize
    });
    let mut done: Vec<FlatStripeDone> = Vec::<FlatStripeDone>::new();
    let mut is_human: bool = matches!(mode, FlatStripeMode::Human);
    let mut n: usize = (order).len();
    {
        loop {
            let mut slot: usize = (*next).fetch_add(1usize, std_sync_Ordering::Relaxed);
            if (slot >= n) {
                break;
            };
            let mut idx: usize = (order)[slot];
            if (idx >= (stripes).len()) {
                continue;
            };
            let mut st: FlatStripe = (stripes)[idx];
            if (st.file_idx >= (kept).len()) {
                continue;
            };
            if is_human
                && ((agg_cap == 0usize)
                    || ((*used_bytes).load(std_sync_Ordering::Relaxed) >= agg_cap))
            {
                (done).push(FlatStripeDone {
                    idx: idx,
                    res: flat_stripe_fail(&(*used_bytes), 0usize, COUNT_RANGE_FALLBACK),
                });
                continue;
            };
            let mut res: FlatStripeOut =
                if (st.file_idx < (views).len()) && (((views)[st.file_idx]).len() > 0usize) {
                    run_flat_stripe_mapped(
                        &((views)[st.file_idx]),
                        &(*names),
                        (kept)[st.file_idx],
                        st,
                        &(*used_bytes),
                        &(*peak_bytes),
                        agg_cap,
                        shown_prefix,
                        mode,
                        &(*opts),
                        &(*engine),
                        &mut (path_buf),
                    )
                } else {
                    if ((buf).capacity() < CHUNK) {
                        buf = Vec::<u8>::with_capacity(CHUNK);
                    };
                    run_flat_stripe_one(
                        &(*dir),
                        &(*names),
                        (kept)[st.file_idx],
                        st,
                        &(*used_bytes),
                        &(*peak_bytes),
                        agg_cap,
                        shown_prefix,
                        mode,
                        &(*opts),
                        &(*engine),
                        &mut (buf),
                        &mut (path_buf),
                    )
                };
            (done).push(FlatStripeDone {
                idx: idx,
                res: res.clone(),
            });
        }
    };
    done.clone()
}

// apps/bgrep/walk/workers.blood:589
pub fn fork_flat_stripes_maps(
    mut wi: usize,
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut kept: &[walk_RawDirItem],
    mut views: &[&[u8]],
    mut stripes: &[FlatStripe],
    mut order: &[usize],
    mut next: &std_sync_Atomic<usize>,
    mut used_bytes: &std_sync_Atomic<usize>,
    mut peak_bytes: &std_sync_Atomic<usize>,
    mut agg_cap: usize,
    mut shown_prefix: &[u8],
    mut mode: FlatStripeMode,
    mut opts: &Options,
    mut engine: &Engine,
    mut all: &mut Vec<Vec<FlatStripeDone>>,
) -> () {
    let mut rem_w: usize = if (wi >= PAR_MAX_WORKERS) {
        (PAR_MAX_WORKERS - 1usize)
    } else {
        wi
    };
    if (rem_w == 0usize) {
        (*all).push(flat_stripe_worker_maps(
            &(*dir),
            &(*names),
            &(kept),
            &(views),
            &(stripes),
            &(order),
            &(*next),
            &(*used_bytes),
            &(*peak_bytes),
            agg_cap,
            shown_prefix,
            mode,
            &(*opts),
            &(*engine),
        ));
        return ();
    };
    let mut parts: Vec<Vec<FlatStripeDone>> = std_tasks_run_workers((rem_w + 1usize), |_wi| {
        flat_stripe_worker_maps(
            &(*dir),
            &(*names),
            &(kept),
            &(views),
            &(stripes),
            &(order),
            &(*next),
            &(*used_bytes),
            &(*peak_bytes),
            agg_cap,
            shown_prefix,
            mode,
            &(*opts),
            &(*engine),
        )
    });
    for part in (parts).iter().cloned() {
        (*all).push(part.clone());
    }
}

// apps/bgrep/walk/workers.blood:606
pub fn fork_flat_stripes(
    mut wi: usize,
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut kept: &[walk_RawDirItem],
    mut stripes: &[FlatStripe],
    mut order: &[usize],
    mut next: &std_sync_Atomic<usize>,
    mut used_bytes: &std_sync_Atomic<usize>,
    mut peak_bytes: &std_sync_Atomic<usize>,
    mut agg_cap: usize,
    mut shown_prefix: &[u8],
    mut mode: FlatStripeMode,
    mut opts: &Options,
    mut engine: &Engine,
    mut all: &mut Vec<Vec<FlatStripeDone>>,
) -> () {
    fork_flat_stripes_maps(
        wi,
        &(*dir),
        &(*names),
        &(kept),
        &([]),
        &(stripes),
        &(order),
        &(*next),
        &(*used_bytes),
        &(*peak_bytes),
        agg_cap,
        shown_prefix,
        mode,
        &(*opts),
        &(*engine),
        &mut (*all),
    );
}

// apps/bgrep/walk/workers.blood:617
pub fn find_next_nl_fd(
    mut raw_fd: i32,
    mut from: usize,
    mut file_sz: usize,
    mut max_scan: usize,
    mut peek: &mut Bytes,
) -> Option<usize> {
    if ((from >= file_sz) || (max_scan == 0usize)) {
        return None;
    };
    let mut avail: usize = (file_sz - from);
    let mut limit: usize = if (avail < max_scan) { avail } else { max_scan };
    let mut scanned: usize = 0usize;
    let mut step: usize = PREAD_PEEK;
    while (scanned < limit) {
        let mut rem: usize = (limit - scanned);
        let mut ask: usize = if (rem < step) { rem } else { step };
        (*peek).clear();
        let mut got: usize = match (|| -> Result<_, Errno> {
            Ok({ ((*peek).read_at(raw_fd, (from + scanned), ask))? })
        })() {
            Ok(value) => value,
            Err(Errno { .. }) => return None,
        };
        if (got == 0usize) {
            return None;
        };
        let mut nl: usize = std_bytes_find_byte(&((*peek).as_slice()), 0usize, got, NL);
        if (nl < got) {
            return Some((((from + scanned) + nl) + 1usize));
        };
        scanned += got;
        step = CHUNK;
    }
    None
}

// apps/bgrep/walk/workers.blood:643
pub fn try_search_flat_striped(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut spans: &[walk_RawDirItem],
    mut shown_prefix: &[u8],
    mut excludes: &[walk_Glob],
    mut root_ig: &walk_RootIgnore,
    mut dig: &walk_DirIgnore,
    mut opts: &Options,
    mut engine: &Engine,
    mut cfg: FlatStripeCfg,
    mut root_errors: &[String],
    mut totals: &mut Totals,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
) -> Result<Option<ParDirOutcome>, Errno> {
    Ok({
        if let SinkMode::LineFlush = (cfg.sink_mode) {
            return Ok(None);
        };
        let mut shape: Shape = file_shape(&(*opts));
        let Some(mode) = flat_stripe_mode(opts, cfg.color, shape, cfg.workers, spans.len()) else {
            return Ok(None);
        };
        let mut agg_cap: usize = (sanitize_caps(cfg.caps)).hard_cap;
        if (matches!(mode, FlatStripeMode::Human)) && (agg_cap == 0usize) {
            return Ok(None);
        };
        let mut has_sub: bool = 'done: {
            for i in 0usize..(spans).len() {
                if let std_sys_FileKind::Dir = (((spans)[i]).kind) {
                    break 'done true;
                };
            }
            { false }
        };
        if has_sub {
            return Ok(None);
        };
        let mut glob_prefix: Bytes = glob_prefix_bytes_for(shown_prefix);
        let mut glob_parent: Bytes = make_glob_parent_bytes(&((glob_prefix).as_slice()), b"");
        let mut ig_scratch: walk_EntryScratch = walk_EntryScratch_new();
        let mut glob_scratch: walk_EntryScratch = walk_EntryScratch_new();
        let mut empty_rel: &[u8] = (&((*names).as_slice())[0usize..0usize]);
        let mut kept: Vec<walk_RawDirItem> = Vec::<walk_RawDirItem>::with_capacity((spans).len());
        let mut nlen: usize = (*names).len();
        for i in 0usize..(spans).len() {
            let mut sp: walk_RawDirItem = (spans)[i];
            let mut off: usize = (sp.off as usize);
            let mut len: usize = (sp.len as usize);
            if ((off > nlen) || (len > (nlen - off))) {
                return Ok(None);
            };
            let mut leaf: &[u8] = (&((*names).as_slice())[off..(off + len)]);
            if keep_dir_entry(
                &(*opts),
                &(excludes),
                &(*root_ig),
                &(*dig),
                &((glob_parent).as_slice()),
                empty_rel,
                leaf,
                sp,
                &mut (ig_scratch),
                &mut (glob_scratch),
            ) {
                (kept).push(sp);
            };
        }
        let mut nf: usize = (kept).len();
        if ((nf < 2usize) || (nf > FLAT_PAR_MAX_FILES)) {
            return Ok(None);
        };
        let mut sizes: Vec<usize> = Vec::<usize>::with_capacity(nf);
        let mut skipped: Vec<bool> = Vec::<bool>::with_capacity(nf);
        let mut fallback: Vec<bool> = Vec::<bool>::with_capacity(nf);
        let mut max_sz: usize = 0usize;
        let mut active_files: usize = 0usize;
        for fi in 0usize..nf {
            let mut sp: walk_RawDirItem = (kept)[fi];
            let mut is_reg: bool = matches!(sp.kind, std_sys_FileKind::File);
            let mut sz: usize = if is_reg {
                flat_entry_size(&(*dir), &(*names), sp, sys::AT_SYMLINK_NOFOLLOW)
            } else {
                0usize
            };
            let mut skip: bool = false;
            if let Some(lim) = ((*opts).max_filesize)
                && (sz > lim)
            {
                skip = true;
            };
            (sizes).push(sz);
            (skipped).push(skip);
            (fallback).push((!(is_reg) && !(skip)));
            if !(skip) && is_reg {
                active_files += 1usize;
                if (sz > max_sz) {
                    max_sz = sz;
                };
            };
        }
        if ((active_files < 2usize) || (max_sz < FLAT_STRIPE_MIN)) {
            return Ok(None);
        };
        let mut stripes: Vec<FlatStripe> = Vec::<FlatStripe>::with_capacity((nf * 2usize));
        let mut file_first: Vec<usize> = Vec::<usize>::with_capacity(nf);
        let mut file_count: Vec<usize> = Vec::<usize>::with_capacity(nf);
        let mut maps: Vec<std_ReadMap> = Vec::<std_ReadMap>::with_capacity(nf);
        // Maps close on drop.
        let mut use_mmap: bool = (std_os_linux() && (*opts).walk_mmap);
        let mut mapped_total: usize = 0usize;
        let mut peek: Bytes = Vec::<u8>::new();
        for fi in 0usize..nf {
            let mut first_s: usize = (stripes).len();
            (file_first).push(first_s);
            let mut sz: usize = (sizes)[fi];
            if ((((skipped)[fi] || (fallback)[fi]) || (sz == 0usize)) || (sz <= FLAT_STRIPE_BYTES))
            {
                (maps).push(std_ReadMap_empty());
                if ((skipped)[fi] || (fallback)[fi]) {
                    (file_count).push(0usize);
                } else if (sz == 0usize) {
                    (fallback)[fi] = true;
                    (file_count).push(0usize);
                } else {
                    if ((stripes).len() >= FLAT_MAX_STRIPES) {
                        return Ok(None);
                    };
                    (stripes).push(FlatStripe {
                        file_idx: fi,
                        start: 0usize,
                        end: sz,
                    });
                    (file_count).push(1usize);
                };
                continue;
            };
            let mut sp: walk_RawDirItem = (kept)[fi];
            let mut fd_res: Result<std_os_Fd, i32> = match (|| -> Result<_, Errno> {
                Ok({
                    Ok(((*dir).open_file_at_in(
                        (*names).clone(),
                        (sp.off as usize),
                        (sp.len as usize),
                    ))?)
                })
            })() {
                Ok(value) => value,
                Err(Errno { code: code }) => Err(code),
            };
            let mut planned_ok: bool = false;
            let mut too_many: bool = false;
            let mut pushed_map: bool = false;
            match fd_res.clone() {
                Err(_) => (),
                Ok(fd) => {
                    defer!(std_os_close_quiet(fd.clone()));
                    let mut live_sz: usize = std_os_regular_file_size(fd.clone());
                    if (live_sz == sz)
                        && use_mmap
                        && (sz >= HUGE)
                        && (sz <= WALK_MMAP_MAX)
                        && (sz <= (FLAT_MMAP_TOTAL_MAX - mapped_total))
                    {
                        if let Some(m) = ((std_os_mmap_ro_fd((fd).borrow(), sz)).ok()) {
                            if (std_ReadMap_len(&m) == sz) {
                                (maps).push(m);
                                pushed_map = true;
                            } else {
                                let mut _closed: bool = match (|| -> Result<_, Errno> {
                                    Ok({
                                        (std_ReadMap_close(m))?;
                                        true
                                    })
                                })() {
                                    Ok(value) => value,
                                    Err(Errno { .. }) => false,
                                };
                            };
                        };
                    };
                    let mut raw_fd: i32 = ((fd).borrow()).raw_fd();
                    let mut bom_ok: bool = true;
                    if !(matches!((*opts).encoding, Encoding::None)) && (live_sz >= 2usize) {
                        if pushed_map {
                            bom_ok = matches!(
                                detect_bom(
                                    &(&(std_ReadMap_view_of(&(maps)[fi]))
                                        [0usize..if (sz < 4usize) { sz } else { 4usize }])
                                ),
                                BomKind::None
                            );
                        } else {
                            if ((peek).capacity() < PREAD_PEEK) {
                                peek = Vec::<u8>::with_capacity(PREAD_PEEK);
                            };
                            (peek).clear();
                            let mut pg: usize = match (|| -> Result<_, Errno> {
                                Ok({ ((peek).read_at(raw_fd, 0usize, 4usize))? })
                            })() {
                                Ok(value) => value,
                                Err(Errno { .. }) => 0usize,
                            };
                            bom_ok = ((pg >= 2usize)
                                && (matches!(detect_bom(&((peek).as_slice())), BomKind::None)));
                        };
                    };
                    if bom_ok && (live_sz == sz) {
                        let mut cur: usize = 0usize;
                        let mut cuts_ok: bool = true;
                        while ((sz - cur) > FLAT_STRIPE_BYTES) {
                            if ((stripes).len() >= FLAT_MAX_STRIPES) {
                                too_many = true;
                                cuts_ok = false;
                                break;
                            };
                            let mut target: usize = (cur + FLAT_STRIPE_BYTES);
                            let mut cut_opt: Option<usize> = if pushed_map {
                                let mut lim: usize = if ((sz - target) < FLAT_STRIPE_PEEK_MAX) {
                                    sz
                                } else {
                                    (target + FLAT_STRIPE_PEEK_MAX)
                                };
                                let mut nl: usize = std_bytes_find_byte(
                                    &(std_ReadMap_view_of(&(maps)[fi])),
                                    target,
                                    lim,
                                    NL,
                                );
                                if (nl < lim) {
                                    Some((nl + 1usize))
                                } else {
                                    None
                                }
                            } else {
                                if ((peek).capacity() < PREAD_PEEK) {
                                    peek = Vec::<u8>::with_capacity(PREAD_PEEK);
                                };
                                find_next_nl_fd(
                                    raw_fd,
                                    target,
                                    sz,
                                    FLAT_STRIPE_PEEK_MAX,
                                    &mut (peek),
                                )
                            };
                            let Some(cut) = (cut_opt) else {
                                cuts_ok = false;
                                break;
                            };
                            (stripes).push(FlatStripe {
                                file_idx: fi,
                                start: cur,
                                end: cut,
                            });
                            cur = cut;
                        }
                        if cuts_ok {
                            if (cur < sz) && ((stripes).len() >= FLAT_MAX_STRIPES) {
                                too_many = true;
                            } else {
                                if (cur < sz) {
                                    (stripes).push(FlatStripe {
                                        file_idx: fi,
                                        start: cur,
                                        end: sz,
                                    });
                                };
                                planned_ok = true;
                            };
                        };
                    };
                }
            };
            if too_many {
                return Ok(None);
            };
            if !(pushed_map) {
                (maps).push(std_ReadMap_empty());
            } else if planned_ok {
                mapped_total += sz;
            } else {
                if let Some(m) = (((maps).pop().ok_or(NotFound {})).ok()) {
                    let mut _closed: bool = match (|| -> Result<_, Errno> {
                        Ok({
                            (std_ReadMap_close(m.clone()))?;
                            true
                        })
                    })() {
                        Ok(value) => value,
                        Err(Errno { .. }) => false,
                    };
                };
                (maps).push(std_ReadMap_empty());
            };
            if !(planned_ok) {
                if (sz >= FLAT_STRIPE_MIN) {
                    return Ok(None);
                };
                while ((stripes).len() > first_s) {
                    if ((stripes).pop().ok_or(NotFound {})).is_err() {
                        break;
                    };
                }
                (fallback)[fi] = true;
                (file_count).push(0usize);
            } else {
                (file_count).push(((stripes).len() - first_s));
            };
        }
        let mut ns: usize = (stripes).len();
        if (ns <= 1usize) {
            return Ok(None);
        };
        let mut had_error: bool = ((root_errors).len() > 0usize);
        for ri in 0usize..(root_errors).len() {
            if !((*opts).no_messages) {
                std_sys_Stdio_eprintln(fmt_walk_err(&((root_errors)[ri])));
            };
        }
        let mut order: Vec<usize> = Vec::<usize>::with_capacity(ns);
        for si in 0usize..ns {
            (order).push(si);
        }
        (order).sort_by(|&a, &b| {
            let mut la: usize = (((stripes)[a]).end - ((stripes)[a]).start);
            let mut lb: usize = (((stripes)[b]).end - ((stripes)[b]).start);
            if (la > lb) {
                std_Ordering::Less
            } else if (la < lb) {
                std_Ordering::Greater
            } else {
                std_Ordering::Equal
            }
        });
        let mut capped_w: usize = if (cfg.workers > PAR_MAX_WORKERS) {
            PAR_MAX_WORKERS
        } else {
            cfg.workers
        };
        let mut eff_w: usize = if (capped_w > ns) { ns } else { capped_w };
        let mut next: std_sync_Atomic<usize> = std_sync_Atomic_new(0usize);
        let mut used_bytes: std_sync_Atomic<usize> = std_sync_Atomic_new(0usize);
        let mut peak_bytes: std_sync_Atomic<usize> = std_sync_Atomic_new(0usize);
        let mut all_done: Vec<Vec<FlatStripeDone>> =
            Vec::<Vec<FlatStripeDone>>::with_capacity(eff_w);
        if (mapped_total > 0usize) {
            let mut views: Vec<&[u8]> = Vec::<&[u8]>::with_capacity(nf);
            for fi in 0usize..nf {
                (views).push(std_ReadMap_view_of(&(maps)[fi]));
            }
            fork_flat_stripes_maps(
                (eff_w - 1usize),
                &(*dir),
                &(*names),
                &((kept).as_slice()),
                &((views).as_slice()),
                &((stripes).as_slice()),
                &((order).as_slice()),
                &(next),
                &(used_bytes),
                &(peak_bytes),
                agg_cap,
                shown_prefix,
                mode,
                &(*opts),
                &(*engine),
                &mut (all_done),
            );
        } else {
            fork_flat_stripes(
                (eff_w - 1usize),
                &(*dir),
                &(*names),
                &((kept).as_slice()),
                &((stripes).as_slice()),
                &((order).as_slice()),
                &(next),
                &(used_bytes),
                &(peak_bytes),
                agg_cap,
                shown_prefix,
                mode,
                &(*opts),
                &(*engine),
                &mut (all_done),
            );
        };
        let _ = std_sync_Atomic_into_inner(next.clone());
        let _ = std_sync_Atomic_into_inner(used_bytes.clone());
        let mut peak_buffered_bytes: usize = std_sync_Atomic_into_inner(peak_bytes.clone());
        let mut results: Vec<FlatStripeOut> = Vec::<FlatStripeOut>::with_capacity(ns);
        for _si in 0usize..ns {
            (results).push(FlatStripeOut {
                count: 0usize,
                err: COUNT_RANGE_FALLBACK,
                out: Vec::<u8>::new(),
            });
        }
        while ((all_done).len() > 0usize) {
            let mut part: Vec<FlatStripeDone> = match (|| -> Result<_, NotFound> {
                Ok({ ((all_done).pop().ok_or(NotFound {}))? })
            })() {
                Ok(value) => value,
                Err(NotFound {}) => break,
            };
            while ((part).len() > 0usize) {
                let mut item: FlatStripeDone = match (|| -> Result<_, NotFound> {
                    Ok({ ((part).pop().ok_or(NotFound {}))? })
                })() {
                    Ok(value) => value,
                    Err(NotFound {}) => break,
                };
                if (item.idx < ns) {
                    (results)[item.idx] = item.res.clone();
                };
            }
        }
        let mut matched: bool = false;
        let mut shown_buf: Bytes = Vec::<u8>::with_capacity(256usize);
        let mut scratch: Bytes = Vec::<u8>::new();
        let mut log: FragmentLog = FragmentLog {
            rows: Vec::<u8>::new(),
            dir_rows: Vec::<u8>::new(),
            dirty: false,
        };
        let mut fcfg: WalkFileCfg = WalkFileCfg {
            color: cfg.color,
            shape: shape,
            early_64k: is_early_stream(&(*opts), shape),
            sink_mode: cfg.sink_mode,
            trust_short: lean_trusts_short_eof(&(*dir), false),
            expect_reg: false,
            allow_mmap: false,
        };
        for fi in 0usize..nf {
            if (skipped)[fi] {
                continue;
            };
            let mut sp: walk_RawDirItem = (kept)[fi];
            let mut off: usize = (sp.off as usize);
            let mut len: usize = (sp.len as usize);
            (shown_buf).clear();
            format_shown_dir_into(&mut (shown_buf), shown_prefix, b"");
            (shown_buf).extend_from_slice(&(&((*names).as_slice())[off..(off + len)]));
            let mut first_s: usize = (file_first)[fi];
            let mut cnt_s: usize = (file_count)[fi];
            let mut need_fb: bool = ((fallback)[fi] || (cnt_s == 0usize));
            if !(need_fb) {
                for k in 0usize..cnt_s {
                    if (((results)[(first_s + k)]).err != 0i32) {
                        need_fb = true;
                        break;
                    };
                }
            };
            if need_fb {
                for k in 0usize..cnt_s {
                    ((results)[(first_s + k)]).out = Vec::<u8>::new();
                }
                match search_walked_direct_reuse(
                    &(*dir),
                    &(*names),
                    off,
                    len,
                    &mut (shown_buf),
                    &(*opts),
                    &(*engine),
                    fcfg,
                    b"",
                    &mut (scratch),
                    &mut (*sink),
                    &mut (*ctx),
                    &mut (log),
                ) {
                    Err(code) => {
                        if (code == sys::EPIPE) {
                            return Err(Errno { code: code });
                        };
                        had_error = true;
                        if !((*opts).no_messages) {
                            std_sys_Stdio_eprintln(fmt_errno_msg(&((shown_buf).as_slice()), code));
                        };
                    }
                    Ok(hit) => {
                        if record_hit(&mut (*totals), hit) {
                            matched = true;
                        };
                    }
                };
                if should_flush(cfg.sink_mode, (*sink).len()) {
                    (flush(&mut (*sink)))?;
                };
                continue;
            };
            let mut sum: usize = 0usize;
            for k in 0usize..cnt_s {
                sum += ((results)[(first_s + k)]).count;
            }
            if let FlatStripeMode::Count = (mode) {
                let mut is_hit: bool = emit_summary_mode(
                    &mut (*sink),
                    &((shown_buf).as_slice()),
                    &(*opts),
                    shape,
                    sum,
                    0usize,
                    cfg.color,
                );
                if should_flush(cfg.sink_mode, (*sink).len()) {
                    (flush(&mut (*sink)))?;
                };
                if record_hit(
                    &mut (*totals),
                    FileHit {
                        matched: is_hit,
                        matched_lines: sum,
                        matches: 0usize,
                        searched: (sizes)[fi],
                        bytes_printed: 0,
                        elapsed_ns: 0,
                    },
                ) {
                    matched = true;
                };
            } else {
                for k in 0usize..cnt_s {
                    let mut ov: &[u8] = (((results)[(first_s + k)]).out).as_slice();
                    if ((ov).len() > 0usize) {
                        if let SinkMode::Flush = (cfg.sink_mode) {
                            (write_bytes(&mut (*sink), ov))?;
                        } else {
                            (*sink).extend_from_slice(ov);
                        };
                    };
                    ((results)[(first_s + k)]).out = Vec::<u8>::new();
                }
                if should_flush(cfg.sink_mode, (*sink).len()) {
                    (flush(&mut (*sink)))?;
                };
                if record_hit(
                    &mut (*totals),
                    FileHit {
                        matched: (sum > 0usize),
                        matched_lines: sum,
                        matches: 0usize,
                        searched: (sizes)[fi],
                        bytes_printed: 0,
                        elapsed_ns: 0,
                    },
                ) {
                    matched = true;
                };
            };
        }
        if !(matches!(cfg.sink_mode, SinkMode::Buffer)) && ((*sink).len() > 0usize) {
            (flush(&mut (*sink)))?;
        };
        Some(ParDirOutcome {
            matched: matched,
            had_error: had_error,
            peak_buffered_bytes: peak_buffered_bytes,
        })
    })
}

// apps/bgrep/walk/workers.blood:904
pub fn par_threads(mut requested: usize) -> usize {
    if (requested == 1) {
        return 1;
    };
    if (requested == 0) {
        let mut cpus: usize = std_os_cpu_count();
        if (cpus <= 1) {
            return 1;
        };
        return if (cpus > PAR_AUTO_MAX_WORKERS) {
            PAR_AUTO_MAX_WORKERS
        } else {
            cpus
        };
    };
    if (requested > PAR_MAX_WORKERS) {
        PAR_MAX_WORKERS
    } else {
        requested
    }
}
