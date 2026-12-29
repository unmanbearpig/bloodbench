// Ported from apps/bgrep/main.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/main.blood:7
pub fn mode_is_stdin_source(mut mode: u16) -> bool {
    let mut kind: u16 = (mode & 0xF000u16);
    (((kind == 0x1000u16) || (kind == 0x8000u16)) || (kind == 0xC000u16))
}

// apps/bgrep/main.blood:13
pub fn stdin_is_readable() -> bool {
    if std_sys_Stdio_is_tty(0) {
        return false;
    };
    let mut st: std_sys_CStat = std_sys_zero_stat();
    let mut ok: bool = if (std_os_target_os() == 2u8) {
        match (|| -> Result<_, Errno> {
            Ok({
                (std_sys_win_fstat(0, &mut (st)))?;
                true
            })
        })() {
            Ok(value) => value,
            Err(Errno { .. }) => false,
        }
    } else {
        match (|| -> Result<_, Errno> { Ok({ ((std_os_Libc_fstat(0, &mut (st)))? == 0) }) })() {
            Ok(value) => value,
            Err(Errno { .. }) => false,
        }
    };
    (ok && mode_is_stdin_source(std_sys_stat_mode(st)))
}

// apps/bgrep/main.blood:25
pub fn stat_root_mode(mut root: &[u8]) -> Result<u16, Errno> {
    Ok({ (stat_root_mode_bytes(root))? })
}

// apps/bgrep/main.blood:29
pub fn is_single_file_root(mut opts: &Options) -> bool {
    if ((*opts).implicit_root || (((*opts).roots).len() != 1)) {
        return false;
    };
    let mut root: &[u8] = (((*opts).roots)[0]).as_slice();
    if std_bytes_eq(root, b"-") {
        return true;
    };
    match (|| -> Result<_, Errno> { Ok({ (((stat_root_mode(root))? & 0xF000u16) != 0x4000u16) }) })(
    ) {
        Ok(value) => value,
        Err(Errno { .. }) => false,
    }
}

// apps/bgrep/main.blood:40
pub fn mmap_for_run(mut opts: &Options, mut target_os: u8) -> MmapMode {
    if (target_os == 1u8) {
        return MmapMode::Never;
    };
    match (*opts).mmap {
        MmapMode::Always => MmapMode::Always,
        MmapMode::Never => MmapMode::Never,
        MmapMode::Auto => {
            let mut all_files: bool = ((!((*opts).implicit_root) && (((*opts).roots).len() <= 10))
                && 'done: {
                    for ri in 0..((*opts).roots).len() {
                        let mut regular: bool = match (|| -> Result<_, Errno> {
                            Ok({
                                (((stat_root_mode(&((((*opts).roots)[ri]).as_slice())))?
                                    & 0xF000u16)
                                    == 0x8000u16)
                            })
                        })() {
                            Ok(value) => value,
                            Err(Errno { .. }) => false,
                        };
                        if !(regular) {
                            break 'done false;
                        };
                    }
                    { true }
                });
            if all_files {
                MmapMode::Always
            } else {
                MmapMode::Never
            }
        }
    }
}

// apps/bgrep/main.blood:58
pub fn term_disables_color(mut term: &Option<String>, mut target_os: u8) -> bool {
    match (*term).clone() {
        Some(t) => (t == "dumb"),
        None => (target_os != 2u8),
    }
}

// apps/bgrep/main.blood:68
pub fn color_on(mut opts: &Options) -> bool {
    match (*opts).color.clone() {
        std_sys_ColorMode::Never => false,
        std_sys_ColorMode::Always => {
            let _ = std_sys_enable_vt_if_console(1i32);
            true
        }
        std_sys_ColorMode::Auto => {
            let mut no_color: bool = matches!(std_sys_Env_var("NO_COLOR"), Some(_));
            let mut clicolor_off: bool = match std_sys_Env_var("CLICOLOR") {
                Some(v) => (v == "0"),
                None => false,
            };
            let mut term_off: bool =
                term_disables_color(&(std_sys_Env_var("TERM")), std_os_target_os());
            if !(no_color) && !(clicolor_off) && !(term_off) && std_sys_Stdio_is_tty(1) {
                std_sys_enable_vt_if_console(1i32)
            } else {
                false
            }
        }
    }
}

// apps/bgrep/main.blood:94
pub fn sink_mode_for(mut opts: &Options) -> SinkMode {
    match (*opts).buffer {
        BufferMode::Line => SinkMode::LineFlush,
        BufferMode::Block => SinkMode::Flush,
        BufferMode::Auto => {
            if std_sys_Stdio_is_tty(1) {
                SinkMode::LineFlush
            } else {
                SinkMode::Flush
            }
        }
    }
}

// apps/bgrep/main.blood:104
pub fn display_path_bytes_for(mut path: &[u8], mut strip_dot: bool, mut target_os: u8) -> Bytes {
    if strip_dot
        && (path.len() >= 2)
        && ((path)[0] == b'.')
        && (((path)[1] == b'/') || ((target_os == 2u8) && ((path)[1] == b'\\')))
    {
        path_bytes(&(&(path)[2..path.len()]))
    } else {
        path_bytes(path)
    }
}

// apps/bgrep/main.blood:112
pub fn display_path_bytes(mut path: &[u8], mut strip_dot: bool) -> Bytes {
    display_path_bytes_for(path, strip_dot, std_os_target_os())
}

// apps/bgrep/main.blood:117
pub fn walk_opts(
    mut roots: &Vec<String>,
    mut opts: &Options,
    mut gitignore: walk_GitIgnorePolicy,
) -> walk_Options {
    let mut wo: walk_Options = walk_Options_new(&(*roots));
    wo.hidden = (*opts).hidden;
    wo.no_ignore = (*opts).no_ignore;
    wo.gitignore = gitignore;
    wo.max_depth = ((*opts).max_depth).unwrap_or_else(|| 0);
    wo.enter_git = true;
    wo.sorted = ((Options_is_sorted(&(*opts)) && !(Options_stop_on_match(&(*opts))))
        && !(Options_sorts_by_time(&(*opts))));
    wo.ignore = ignore_opts(&(*opts));
    if !((*opts).no_ignore) && !((*opts).no_ignore_vcs) && !((*opts).no_ignore_global) {
        wo.global_ignore = walk_resolve_global_ignore_env();
    };
    wo.excludes = walk_excludes(&((*opts).globs));
    wo.clone()
}

// apps/bgrep/main.blood:136
pub fn copy_glob(mut g: &walk_Glob, mut negated: bool) -> walk_Glob {
    walk_Glob {
        pattern: ((*g).pattern).to_owned(),
        negated: negated,
        dir_only: (*g).dir_only,
        anchored: (*g).anchored,
        case_insensitive: (*g).case_insensitive,
        brace_pattern: "".to_owned(),
        brace_variants: vec![],
    }
}

// apps/bgrep/main.blood:140
pub fn walk_excludes(mut globs: &Vec<walk_Glob>) -> Vec<walk_Glob> {
    let mut out: Vec<walk_Glob> = Vec::<walk_Glob>::with_capacity((*globs).len());
    for g in (*globs).iter().cloned() {
        if (g.pattern.len() == 0) {
            continue;
        };
        (out).push(copy_glob(&(g), !(g.negated)));
    }
    out.clone()
}

// apps/bgrep/main.blood:150
pub fn clone_globs(mut globs: &Vec<walk_Glob>) -> Vec<walk_Glob> {
    let mut out: Vec<walk_Glob> = Vec::<walk_Glob>::with_capacity((*globs).len());
    for g in (*globs).iter().cloned() {
        (out).push(copy_glob(&(g), g.negated));
    }
    out.clone()
}

// apps/bgrep/main.blood:159
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Totals {
    pub searches: usize,
    pub matched_files: usize,
    pub bytes: usize,
    pub lines: usize,
    pub matches: usize,
    pub bytes_printed: usize,
    pub elapsed_ns: usize,
}

// apps/bgrep/main.blood:169
pub fn Totals_add(mut t: &mut Totals, mut other: Totals) -> () {
    (*t).searches += other.searches;
    (*t).matched_files += other.matched_files;
    (*t).bytes += other.bytes;
    (*t).lines += other.lines;
    (*t).matches += other.matches;
    (*t).bytes_printed += other.bytes_printed;
    (*t).elapsed_ns += other.elapsed_ns;
}

// apps/bgrep/main.blood:180
pub fn load_pattern_files(mut opts: &mut Options) -> Result<bool, Fault> {
    Ok({
        let mut used_stdin: bool = false;
        let mut raw: Bytes = Vec::<u8>::with_capacity(4096);
        let mut use_raw: bool =
            (((*opts).raw_pattern_files).len() == ((*opts).pattern_files).len());
        let mut count: usize = if use_raw {
            ((*opts).raw_pattern_files).len()
        } else {
            ((*opts).pattern_files).len()
        };
        for idx in 0..count {
            let mut pf_os: std_path_OsPath = if use_raw {
                (((*opts).raw_pattern_files)[idx]).clone()
            } else {
                std_path_OsPath_from_str(((*opts).pattern_files)[idx].clone())
            };
            let mut pf_shown: String = (pf_os).display_safe();
            (raw).clear();
            if (pf_os).is_dash() {
                used_stdin = true;
                let mut fd0: std_os_Fd = std_os_from_raw(0);
                defer!({
                    let mut _raw: i32 = std_os_into_raw(fd0.clone());
                    ();
                });
                let mut ok: bool = match (|| -> Result<_, Errno> {
                    Ok({
                        {
                            loop {
                                if (((raw).read_from_fd(fd0.clone(), 4096))? == 0) {
                                    break;
                                };
                            }
                        };
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(Errno { code: code }) => {
                        return Err(Fault::Usage {
                            msg: fmt_errno_msg(("<stdin>").as_bytes(), code),
                        });
                    }
                };
                let _ = ok;
            } else {
                let mut fd: std_os_Fd = match (|| -> Result<_, Errno> {
                    Ok({ (std_os_open_bytes((pf_os).as_slice(), sys::O_RDONLY, 0))? })
                })() {
                    Ok(value) => value,
                    Err(Errno { code: code }) => {
                        return Err(Fault::Usage {
                            msg: fmt_errno_msg((pf_shown).as_bytes(), code),
                        });
                    }
                };
                defer!(std_os_close_quiet(fd.clone()));
                let mut ok: bool = match (|| -> Result<_, Errno> {
                    Ok({
                        {
                            loop {
                                if (((raw).read_from_fd(fd.clone(), 4096))? == 0) {
                                    break;
                                };
                            }
                        };
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(Errno { code: code }) => {
                        return Err(Fault::Usage {
                            msg: fmt_errno_msg((pf_shown).as_bytes(), code),
                        });
                    }
                };
                let _ = ok;
            };
            let mut v: &[u8] = (raw).as_slice();
            let mut shown: String = if (pf_os).is_dash() {
                "<stdin>".to_owned()
            } else {
                pf_shown.to_owned()
            };
            let mut lo: usize = 0;
            while (lo < v.len()) {
                let mut nl: usize = std_bytes_find_byte(&(v), lo, v.len(), NL);
                let mut hi: usize = nl;
                if (hi > lo) && ((v)[(hi - 1)] == 13u8) {
                    hi -= 1;
                };
                let mut pat: String = match (|| -> Result<_, Malformed> {
                    Ok({ (std_text_from_utf8_slice(&(&(v)[lo..hi])))? })
                })() {
                    Ok(value) => value,
                    Err(Malformed { .. }) => {
                        return Err(Fault::Usage {
                            msg: format!("bgrep: {}: found invalid UTF-8 in pattern", shown),
                        });
                    }
                };
                ((*opts).patterns).push(pat.to_owned());
                if (nl >= v.len()) {
                    break;
                };
                lo = (nl + 1);
            }
        }
        if (((*opts).patterns).len() > 0) {
            (*opts).query = (((*opts).patterns)[0]).to_owned();
        };
        (*opts).ignore_case = resolve_case(
            (*opts).case_mode,
            &(((*opts).patterns).as_slice()),
            (*opts).fixed,
            (*opts).engine,
        );
        used_stdin
    })
}

// apps/bgrep/main.blood:230
pub const OUT_CHUNK: usize = std_io::STDOUT_BUFFER_BYTES;

// apps/bgrep/main.blood:233
pub fn flush(mut out: &mut Bytes) -> Result<(), Errno> {
    Ok({
        if ((*out).len() > 0) {
            (std_os_write_raw_all(1, (*out).as_slice()))?;
            (*out).clear();
        };
    })
}

// apps/bgrep/main.blood:241
pub fn write_bytes(mut sink: &mut Bytes, mut data: &[u8]) -> Result<(), Errno> {
    Ok({
        if (data.len() >= OUT_CHUNK) {
            (flush(&mut (*sink)))?;
            (std_os_write_raw_all(1, data))?;
        } else if (data.len() > 0) {
            (*sink).extend_from_slice(data);
            if ((*sink).len() >= OUT_CHUNK) {
                (flush(&mut (*sink)))?;
            };
        };
    })
}

// apps/bgrep/main.blood:251
pub fn record_hit(mut totals: &mut Totals, mut h: FileHit) -> bool {
    (*totals).searches += 1;
    (*totals).bytes += h.searched;
    (*totals).lines += h.matched_lines;
    (*totals).matches += h.matches;
    (*totals).bytes_printed += h.bytes_printed;
    (*totals).elapsed_ns += h.elapsed_ns;
    if (h.matched_lines > 0) {
        (*totals).matched_files += 1;
    };
    h.matched
}

// apps/bgrep/main.blood:266
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct RunResult {
    pub matched: bool,
    pub had_error: bool,
    pub quiet: bool,
}

// apps/bgrep/main.blood:268
pub fn exit_code_for(mut res: RunResult) -> u8 {
    if res.quiet && res.matched {
        0u8
    } else if res.had_error {
        2u8
    } else if res.matched {
        0u8
    } else {
        1u8
    }
}

// apps/bgrep/main.blood:274
pub fn note_unit_errno(
    mut shown: &str,
    mut opts: &Options,
    mut code: i32,
    mut status: &mut RunResult,
) -> Result<(), Errno> {
    Ok({
        if (code == sys::EPIPE) {
            return Err(Errno { code: code });
        };
        (*status).had_error = true;
        if !((*opts).no_messages) {
            std_sys_Stdio_eprintln(fmt_errno_msg((shown).as_bytes(), code));
        };
    })
}

// apps/bgrep/main.blood:281
pub fn admit_unit(mut hit: Option<FileHit>, mut totals: &mut Totals) -> bool {
    match hit {
        None => false,
        Some(h) => record_hit(&mut (*totals), h),
    }
}

// apps/bgrep/main.blood:285
pub fn search_one_seq(
    mut path: &[u8],
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut origin: PathOrigin,
    mut totals: &mut Totals,
    mut status: &mut RunResult,
    mut scratch: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
) -> Result<bool, Many> {
    Ok({
        let mut hit: Option<FileHit> = match (|| -> Result<_, Many> {
            Ok({
                if (*opts).search_zip && zip_file_is_compressed(path) {
                    Some(
                        (search_compressed_path(
                            path,
                            &(*opts),
                            &(*e),
                            color,
                            file_shape(&(*opts)),
                            &mut (*sink),
                            &mut (*ctx),
                            sink_mode,
                        ))?,
                    )
                } else {
                    Some(
                        (search_file(
                            path,
                            &(*opts),
                            &(*e),
                            color,
                            origin,
                            &mut (*scratch),
                            &mut (*sink),
                            &mut (*ctx),
                            sink_mode,
                        ))?,
                    )
                }
            })
        })() {
            Ok(value) => value,
            Err(Many::Errno(Errno { code: code })) => {
                (note_unit_errno(&(path_lossy(path)), &(*opts), code, &mut (*status)))?;
                None
            }
            Err(e) => return Err(e),
        };
        admit_unit(hit, &mut (*totals))
    })
}

// apps/bgrep/main.blood:305
pub fn run_stdin(
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut totals: &mut Totals,
    mut status: &mut RunResult,
    mut scratch: &mut Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
) -> Result<bool, Many> {
    Ok({
        let mut hit: Option<FileHit> = match (|| -> Result<_, Many> {
            Ok({
                Some(
                    (search_stdin(
                        &(*opts),
                        &(*e),
                        color,
                        &mut (*scratch),
                        &mut (*sink),
                        &mut (*ctx),
                        sink_mode,
                    ))?,
                )
            })
        })() {
            Ok(value) => value,
            Err(Many::Errno(Errno { code: code })) => {
                (note_unit_errno("<stdin>", &(*opts), code, &mut (*status)))?;
                None
            }
            Err(e) => return Err(e),
        };
        admit_unit(hit, &mut (*totals))
    })
}

// apps/bgrep/main.blood:320
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct TimeSortOutcome {
    pub matched: bool,
    pub had_error: bool,
}

// apps/bgrep/main.blood:324
#[derive(Clone, Debug, PartialEq)]
pub struct SortEntry {
    pub path: Bytes,
    pub origin: PathOrigin,
    pub when_sec: i64,
    pub when_nsec: i64,
}

// apps/bgrep/main.blood:328
pub fn stat_time(mut st: std_sys_CStat, mut key: SortKey) -> (i64, i64) {
    let mut n: std_sys_StatLayout = std_sys_stat_layout();
    let mut at: usize = match key {
        SortKey::Accessed => n.atime_at,
        SortKey::Created => {
            if std_os_macos() {
                (n.mtime_at + 4)
            } else {
                n.ctime_at
            }
        }
        _ => n.mtime_at,
    };
    ((st.words)[at], (st.words)[(at + 1)])
}

// apps/bgrep/main.blood:343
pub fn time_entry_cmp(mut a: &SortEntry, mut b: &SortEntry) -> Ordering {
    let mut by_sec: Ordering = ((*a).when_sec).cmp(&(*b).when_sec);
    let mut by_time: Ordering = if let Ordering::Equal = (by_sec) {
        ((*a).when_nsec).cmp(&(*b).when_nsec)
    } else {
        by_sec
    };
    if let Ordering::Equal = (by_time) {
        path_cmp(&(((*a).path).as_slice()), &(((*b).path).as_slice()))
    } else {
        by_time
    }
}

// apps/bgrep/main.blood:350
pub fn stat_of(mut path: &[u8], mut st: &mut std_sys_CStat) -> Result<bool, Errno> {
    Ok({
        (*st) = (stat_at_bytes(path, 0i32))?;
        true
    })
}

// apps/bgrep/main.blood:359
pub fn collect_time_entries(
    mut root: &[u8],
    mut opts: &Options,
    mut key: SortKey,
    mut entries: &mut Vec<SortEntry>,
    mut had_error: &mut bool,
) -> () {
    let mut wopts: Options = copy_options(&(*opts));
    wopts.mode = Mode::Files;
    wopts.quiet = false;
    wopts.null_sep = true;
    wopts.path_separator = None;
    wopts.sort_mode = SortMode::None;
    wopts.limit = None;
    let mut engine: Engine =
        match (|| -> Result<_, rx_Refused> { Ok({ (Engine_new(&(wopts)))? }) })() {
            Ok(value) => value,
            Err(rx_Refused { .. }) => return (),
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
    let mut sink: Bytes = Vec::<u8>::new();
    let mut ctx: Ctx = Ctx_new(0, 0);
    let mut prefix_mode: RootPrefix = if (*opts).implicit_root {
        RootPrefix::StripDot
    } else {
        RootPrefix::Keep
    };
    let mut wo: walk_Options = walk_opts(
        &(vec![path_lossy(root)]),
        &(*opts),
        gitignore_policy(&(*opts)),
    );
    let mut res: ParDirOutcome = match (|| -> Result<_, Errno> {
        Ok({
            (par_search_dir(
                root,
                prefix_mode,
                &(wo.global_ignore),
                &((wo.excludes).as_slice()),
                &(wopts),
                &(engine),
                false,
                1usize,
                SinkMode::Buffer,
                &mut (totals),
                &mut (sink),
                &mut (ctx),
            ))?
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => {
            (*had_error) = true;
            return ();
        }
    };
    if res.had_error {
        (*had_error) = true;
    };
    let mut data: &[u8] = (sink).as_slice();
    let mut at: usize = 0;
    while (at < data.len()) {
        let mut end: usize = std_bytes_find_byte(&(data), at, data.len(), 0u8);
        if (end > at) {
            let mut p: Bytes = path_bytes(&(&(data)[at..end]));
            let mut st: std_sys_CStat = std_sys_zero_stat();
            let mut here: bool = match (|| -> Result<_, Errno> {
                Ok({
                    (stat_of(&((p).as_slice()), &mut (st)))?;
                    true
                })
            })() {
                Ok(value) => value,
                Err(Errno { code: code }) => {
                    (*had_error) = true;
                    if !((*opts).no_messages) {
                        std_sys_Stdio_eprintln(fmt_errno_msg(&((p).as_slice()), code));
                    };
                    false
                }
            };
            if here {
                let (sec, nsec): (i64, i64) = stat_time(st, key);
                (*entries).push(SortEntry {
                    path: p.clone(),
                    origin: PathOrigin::Walked,
                    when_sec: sec,
                    when_nsec: nsec,
                });
            };
        };
        if (end >= data.len()) {
            break;
        };
        at = (end + 1);
    }
}

// apps/bgrep/main.blood:408
pub fn search_time_sorted(
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut totals: &mut Totals,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut sink_mode: SinkMode,
    mut status: &mut RunResult,
) -> Result<TimeSortOutcome, Many> {
    Ok({
        let mut key: SortKey = SortMode_key((*opts).sort_mode);
        let mut entries: Vec<SortEntry> = vec![];
        let mut out: TimeSortOutcome = TimeSortOutcome {
            matched: false,
            had_error: false,
        };
        let mut scratch: Bytes = Vec::<u8>::new();
        let mut stdin_roots: usize = 0;
        for ri in 0..((*opts).roots).len() {
            let mut root: Bytes = (((*opts).roots)[ri]).clone();
            if std_bytes_eq(&((root).as_slice()), b"-") {
                stdin_roots += 1;
                continue;
            };
            let mut st: std_sys_CStat = std_sys_zero_stat();
            let mut here: bool = match (|| -> Result<_, Errno> {
                Ok({
                    (stat_of(&((root).as_slice()), &mut (st)))?;
                    true
                })
            })() {
                Ok(value) => value,
                Err(Errno { code: code }) => {
                    out.had_error = true;
                    if !((*opts).no_messages) {
                        std_sys_Stdio_eprintln(fmt_errno_msg(&((root).as_slice()), code));
                    };
                    false
                }
            };
            if !(here) {
                continue;
            };
            if ((std_sys_stat_mode(st) & 0xF000u16) == 0x4000u16) {
                collect_time_entries(
                    &((root).as_slice()),
                    &(*opts),
                    key,
                    &mut (entries),
                    &mut (out.had_error),
                );
            } else {
                let (sec, nsec): (i64, i64) = stat_time(st, key);
                (entries).push(SortEntry {
                    path: display_path_bytes(&((root).as_slice()), (*opts).implicit_root),
                    origin: PathOrigin::Explicit,
                    when_sec: sec,
                    when_nsec: nsec,
                });
            };
        }
        (entries).sort_by(|a, b| time_entry_cmp(&(a), &(b)));
        if SortMode_reverse((*opts).sort_mode) {
            (entries).reverse();
        };
        if (stdin_roots > 0) {
            if (run_stdin(
                &(*opts),
                &(*e),
                color,
                &mut (*totals),
                &mut (*status),
                &mut (scratch),
                &mut (*sink),
                &mut (*ctx),
                sink_mode,
            ))? {
                out.matched = true;
            };
        };
        for i in 0..(entries).len() {
            if Options_stop_on_match(&(*opts)) && out.matched {
                break;
            };
            let mut ent: SortEntry = (entries)[i].clone();
            if let Mode::Files = ((*opts).mode) {
                if !((*opts).quiet) {
                    push_path(&mut (*sink), &((ent.path).as_slice()), &(*opts), color);
                };
                out.matched = true;
            } else if (search_one_seq(
                &((ent.path).as_slice()),
                &(*opts),
                &(*e),
                color,
                ent.origin,
                &mut (*totals),
                &mut (*status),
                &mut (scratch),
                &mut (*sink),
                &mut (*ctx),
                sink_mode,
            ))? {
                out.matched = true;
            };
            if should_flush(sink_mode, (*sink).len()) {
                (flush(&mut (*sink)))?;
            };
        }
        if (*opts).implicit_root
            && !(matches!((*opts).mode, Mode::Files))
            && ((*totals).searches == 0)
        {
            out.had_error = true;
            if !((*opts).no_messages) {
                std_sys_Stdio_eprintln("bgrep: No files were searched, which means bgrep probably applied a filter you didn't expect.
Try running with --no-ignore or --hidden.".to_owned());
            };
        };
        if (*status).had_error {
            out.had_error = true;
        };
        out
    })
}

// apps/bgrep/main.blood:471
pub fn run_with_args(mut argv: &[String], mut raw_words: &Vec<Bytes>) -> Result<RunResult, Many> {
    Ok({
        if ((*raw_words).len() > 0) {
            return Ok((run_with_raw_args(&(*raw_words)))?);
        };
        (run_with_raw_args(&(roots_from_text(&(argv)))))?
    })
}

// apps/bgrep/main.blood:478
pub fn run_with_raw_args(mut raw_words: &Vec<Bytes>) -> Result<RunResult, Many> {
    Ok({
        (check_argv_utf8_cli(&((*raw_words).as_slice()), std_os_target_os()))?;
        let mut eff_argv: Vec<Bytes> = expand_config_argv_bytes(&((*raw_words).as_slice()));
        let mut opts: Options = (parse_argv_bytes(&((eff_argv).as_slice())))?;
        let mut used_stdin_patterns: bool = if ((opts.pattern_files).len() > 0) {
            (load_pattern_files(&mut (opts)))?
        } else {
            false
        };
        if !(matches!(opts.mode, Mode::Files))
            && (budget_spent(opts.limit)
                || ((((opts.patterns).len() == 0) && ((opts.pattern_files).len() > 0))
                    && !(opts.invert)))
        {
            return Ok(RunResult {
                matched: false,
                had_error: false,
                quiet: opts.quiet,
            });
        };
        let mut run_start_ns: usize = if (opts.json || opts.stats) {
            std_perf_now_ns()
        } else {
            0
        };
        let mut e: Engine = (Engine_new(&(opts)))?;
        normalize_multiline(&mut (opts));
        let mut color: bool = color_on(&(opts));
        let mut sink_mode: SinkMode = sink_mode_for(&(opts));
        let mut stdout_tty: bool = std_sys_Stdio_is_tty(1);
        let mut workers: usize = par_threads(opts.threads);
        let mut totals: Totals = Totals {
            searches: 0,
            matched_files: 0,
            bytes: 0,
            lines: 0,
            matches: 0,
            bytes_printed: 0,
            elapsed_ns: 0,
        };
        let mut status: RunResult = RunResult {
            quiet: opts.quiet,
            matched: false,
            had_error: false,
        };
        let mut scratch: Bytes = Vec::<u8>::new();
        let mut sink: Bytes = Vec::<u8>::new();
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
        let mut implicit_stdin: bool = (((opts.implicit_root && !(used_stdin_patterns))
            && !(matches!(opts.mode, Mode::Files)))
            && stdin_is_readable());
        let mut sole_stdin: bool = (implicit_stdin
            || ((((opts.roots).len() == 1)
                && std_bytes_eq(&(((opts.roots)[0]).as_slice()), b"-"))
                && !(matches!(opts.mode, Mode::Files))));
        let single = is_single_file_root(&opts);
        apply_output_defaults(
            &mut (opts),
            OutputEnv {
                stdout_tty: stdout_tty,
                single_file: (sole_stdin || single),
                sole_stdin: sole_stdin,
            },
        );
        opts.walk_mmap = (std_os_linux() && !(matches!(opts.mmap, MmapMode::Never)));
        opts.mmap = mmap_for_run(&(opts), std_os_target_os());
        let (frag_opt, frag_map) = if !(sole_stdin) {
            open_fragments(&(opts), &(e))
        } else {
            (None, std_ReadMap_empty())
        };

        opts.fragments = frag_opt;
        let mut frag_bytes: &[u8] = std_ReadMap_view_of(&frag_map);
        if sole_stdin {
            if (run_stdin(
                &(opts),
                &(e),
                color,
                &mut (totals),
                &mut (status),
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                sink_mode,
            ))? {
                status.matched = true;
            };
        } else if Options_sorts_by_time(&(opts)) {
            let mut tsort: TimeSortOutcome = (search_time_sorted(
                &(opts),
                &(e),
                color,
                &mut (totals),
                &mut (sink),
                &mut (ctx),
                sink_mode,
                &mut (status),
            ))?;
            if tsort.had_error {
                status.had_error = true;
            };
            if tsort.matched {
                status.matched = true;
            };
        } else if can_par_explicit_roots(&(opts), color, workers, sink_mode) {
            let mut all_roots: &[Bytes] = (opts.roots).as_slice();
            let mut w_opts: Options = make_explicit_worker_opts(&(opts));
            let mut run_lo: usize = 0usize;
            while (run_lo < all_roots.len()) {
                if std_bytes_eq(&(((all_roots)[run_lo]).as_slice()), b"-") {
                    if (run_stdin(
                        &(opts),
                        &(e),
                        color,
                        &mut (totals),
                        &mut (status),
                        &mut (scratch),
                        &mut (sink),
                        &mut (ctx),
                        sink_mode,
                    ))? {
                        status.matched = true;
                    };
                    if should_flush(sink_mode, (sink).len()) {
                        (flush(&mut (sink)))?;
                    };
                    run_lo += 1usize;
                    continue;
                };
                let mut run_hi: usize = (run_lo + 1usize);
                while (run_hi < all_roots.len())
                    && !(std_bytes_eq(&(((all_roots)[run_hi]).as_slice()), b"-"))
                {
                    run_hi += 1usize;
                }
                let mut slice: &[Bytes] = (&(all_roots)[run_lo..run_hi]);
                let (dir_idxs, serial_idxs) = (par_search_explicit_roots(
                    &(slice),
                    &(w_opts),
                    &(e),
                    color,
                    workers,
                    sink_mode,
                    &mut (totals),
                    &mut (status),
                    &mut (sink),
                ))?;
                (drain_explicit_deferred(
                    &(slice),
                    &((dir_idxs).as_slice()),
                    &((serial_idxs).as_slice()),
                    &(opts),
                    &(e),
                    color,
                    workers,
                    sink_mode,
                    &mut (totals),
                    &mut (status),
                    &mut (scratch),
                    &mut (sink),
                    &mut (ctx),
                ))?;
                run_lo = run_hi;
            }
        } else {
            let mut strip_dot: bool = opts.implicit_root;
            let mut prefix_mode: RootPrefix = if strip_dot {
                RootPrefix::StripDot
            } else {
                RootPrefix::Keep
            };
            let mut pending_dirs: Vec<Bytes> = vec![];
            for ri in 0..(opts.roots).len() {
                let mut root: Bytes = ((opts.roots)[ri]).clone();
                if std_bytes_eq(&((root).as_slice()), b"-") && !(matches!(opts.mode, Mode::Files)) {
                    if ((pending_dirs).len() > 0) {
                        let mut dir_out: ParDirOutcome = (par_search_dirs_unsorted(
                            &((pending_dirs).as_slice()),
                            prefix_mode,
                            &(opts),
                            &(e),
                            color,
                            workers,
                            sink_mode,
                            &mut (totals),
                            &mut (sink),
                            &mut (ctx),
                        ))?;
                        (pending_dirs).clear();
                        if dir_out.had_error {
                            status.had_error = true;
                        };
                        if dir_out.matched {
                            status.matched = true;
                            if Options_stop_on_match(&(opts)) {
                                break;
                            };
                        };
                    };
                    if (run_stdin(
                        &(opts),
                        &(e),
                        color,
                        &mut (totals),
                        &mut (status),
                        &mut (scratch),
                        &mut (sink),
                        &mut (ctx),
                        sink_mode,
                    ))? {
                        status.matched = true;
                        if Options_stop_on_match(&(opts)) {
                            break;
                        };
                    };
                    if should_flush(sink_mode, (sink).len()) {
                        (flush(&mut (sink)))?;
                    };
                    continue;
                };
                let mut root_mode: u16 = match (|| -> Result<_, Errno> {
                    Ok({ (stat_root_mode(&((root).as_slice())))? })
                })() {
                    Ok(value) => value,
                    Err(Errno { code: code }) => {
                        status.had_error = true;
                        if !(opts.no_messages) {
                            std_sys_Stdio_eprintln(fmt_errno_msg(&((root).as_slice()), code));
                        };
                        continue;
                    }
                };
                let mut root_kind: u16 = (root_mode & 0xF000u16);
                if (root_kind == 0x4000u16) {
                    if !(Options_is_sorted(&(opts))) && (workers > 1) && ((opts.roots).len() > 1) {
                        (pending_dirs).push((root).clone());
                    } else {
                        let mut wo: walk_Options = walk_opts(
                            &(vec![path_lossy(&((root).as_slice()))]),
                            &(opts),
                            gitignore_policy(&(opts)),
                        );
                        let mut dir_out: ParDirOutcome = (par_search_dir_cached(
                            &((root).as_slice()),
                            prefix_mode,
                            &(wo.global_ignore),
                            &((wo.excludes).as_slice()),
                            &(opts),
                            &(e),
                            color,
                            workers,
                            sink_mode,
                            frag_bytes,
                            &mut (totals),
                            &mut (sink),
                            &mut (ctx),
                        ))?;
                        if dir_out.had_error {
                            status.had_error = true;
                        };
                        if dir_out.matched {
                            status.matched = true;
                            if Options_stop_on_match(&(opts)) {
                                break;
                            };
                        };
                    };
                } else {
                    if ((pending_dirs).len() > 0) {
                        let mut dir_out: ParDirOutcome = (par_search_dirs_unsorted(
                            &((pending_dirs).as_slice()),
                            prefix_mode,
                            &(opts),
                            &(e),
                            color,
                            workers,
                            sink_mode,
                            &mut (totals),
                            &mut (sink),
                            &mut (ctx),
                        ))?;
                        (pending_dirs).clear();
                        if dir_out.had_error {
                            status.had_error = true;
                        };
                        if dir_out.matched {
                            status.matched = true;
                            if Options_stop_on_match(&(opts)) {
                                break;
                            };
                        };
                    };
                    if let Mode::Files = (opts.mode) {
                        let mut shown: Bytes = display_path_bytes(&((root).as_slice()), strip_dot);
                        if !(opts.quiet) {
                            push_path(&mut (sink), &((shown).as_slice()), &(opts), color);
                        };
                        status.matched = true;
                        if Options_stop_on_match(&(opts)) {
                            break;
                        };
                        if should_flush(sink_mode, (sink).len()) {
                            (flush(&mut (sink)))?;
                        };
                    } else {
                        let mut shown: Bytes = display_path_bytes(&((root).as_slice()), strip_dot);
                        if (search_one_seq(
                            &((shown).as_slice()),
                            &(opts),
                            &(e),
                            color,
                            PathOrigin::Explicit,
                            &mut (totals),
                            &mut (status),
                            &mut (scratch),
                            &mut (sink),
                            &mut (ctx),
                            sink_mode,
                        ))? {
                            status.matched = true;
                            if Options_stop_on_match(&(opts)) {
                                break;
                            };
                        };
                        if should_flush(sink_mode, (sink).len()) {
                            (flush(&mut (sink)))?;
                        };
                    };
                };
            }
            if ((pending_dirs).len() > 0) && !(Options_stop_on_match(&(opts)) && status.matched) {
                let mut dir_out: ParDirOutcome = (par_search_dirs_unsorted(
                    &((pending_dirs).as_slice()),
                    prefix_mode,
                    &(opts),
                    &(e),
                    color,
                    workers,
                    sink_mode,
                    &mut (totals),
                    &mut (sink),
                    &mut (ctx),
                ))?;
                if dir_out.had_error {
                    status.had_error = true;
                };
                if dir_out.matched {
                    status.matched = true;
                };
            };
            if opts.implicit_root && !(matches!(opts.mode, Mode::Files)) && (totals.searches == 0) {
                status.had_error = true;
                if !(opts.no_messages) {
                    std_sys_Stdio_eprintln("bgrep: No files were searched, which means bgrep probably applied a filter you didn't expect.
Try running with --no-ignore or --hidden.".to_owned());
                };
            };
        };
        push_run_summary(&mut (sink), &(opts), totals, elapsed_since(run_start_ns));
        (flush(&mut (sink)))?;
        status
    })
}

// apps/bgrep/main.blood:621
pub fn push_run_summary(
    mut sink: &mut Bytes,
    mut opts: &Options,
    mut totals: Totals,
    mut total_ns: usize,
) -> () {
    if (*opts).json {
        (*sink).extend_from_slice(("{\"data\":{\"elapsed_total\":").as_bytes());
        push_json_duration(&mut (*sink), total_ns, true);
        (*sink).extend_from_slice((",\"stats\":{\"bytes_printed\":").as_bytes());
        (*sink).push_u64(totals.bytes_printed);
        (*sink).extend_from_slice((",\"bytes_searched\":").as_bytes());
        (*sink).push_u64(totals.bytes);
        (*sink).extend_from_slice((",\"elapsed\":").as_bytes());
        push_json_duration(&mut (*sink), totals.elapsed_ns, true);
        (*sink).extend_from_slice((",\"matched_lines\":").as_bytes());
        (*sink).push_u64(totals.lines);
        (*sink).extend_from_slice((",\"matches\":").as_bytes());
        (*sink).push_u64(totals.matches);
        (*sink).extend_from_slice((",\"searches\":").as_bytes());
        (*sink).push_u64(totals.searches);
        (*sink).extend_from_slice((",\"searches_with_match\":").as_bytes());
        (*sink).push_u64(totals.matched_files);
        (*sink).extend_from_slice(("}},\"type\":\"summary\"}\n").as_bytes());
    } else if (*opts).stats && !(matches!((*opts).mode, Mode::Files)) {
        push_human_stats(&mut (*sink), totals, total_ns);
    };
}

// apps/bgrep/main.blood:648
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum MainExit {
    Code { code: u8 },
    BrokenPipe,
}

// apps/bgrep/main.blood:650
pub fn write_info_line(mut text: &str) -> MainExit {
    let mut out: Bytes = Vec::<u8>::with_capacity(((*text).len() + 1));
    (out).extend_from_slice((text).as_bytes());
    (out).push(NL);
    match (|| -> Result<_, Errno> {
        Ok({
            (flush(&mut (out)))?;
            MainExit::Code { code: 0u8 }
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => {
            if (code == sys::EPIPE) {
                MainExit::BrokenPipe
            } else {
                MainExit::Code {
                    code: errno_exit(code),
                }
            }
        }
    }
}

// apps/bgrep/main.blood:665
pub fn errno_exit(mut code: i32) -> u8 {
    std_sys_Stdio_eprintln(format!("bgrep: {}", (Errno { code: code }).message()));
    2u8
}

// apps/bgrep/main.blood:670
pub fn regex_error(mut from: usize, mut to: usize, mut why: &str) -> u8 {
    std_sys_Stdio_eprintln(format!("bgrep: regex: {} (bytes {}..{})", why, from, to));
    2u8
}

// apps/bgrep/main.blood:675
pub fn blood_main() -> u8 {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemEnv,std.sys.SystemStdio,std.sys.SystemProcess,std.os.Libc,std.tasks.Tasks=std.tasks.PoolTasks,std.sys.Clock.Live",
        );
        {
            let mut guard: Option<std_sys_SigpipeGuard> = match (|| -> Result<_, Errno> {
                Ok({ Some((std_sys_ignore_sigpipe_scoped())?) })
            })() {
                Ok(value) => value,
                Err(Errno { .. }) => None,
            };
            let mut raw_args: Vec<Bytes> = std_os_args_bytes();
            let mut outcome: MainExit = match (|| -> Result<_, Many> {
                Ok({
                    MainExit::Code {
                        code: exit_code_for((run_with_raw_args(&(raw_args)))?),
                    }
                })
            })() {
                Ok(value) => value,
                Err(Many::Fault(Fault::Help)) => write_info_line(&(help_text())),
                Err(Many::Fault(Fault::Version)) => write_info_line(&(VERSION_TEXT)),
                Err(Many::Fault(Fault::TypeList)) => {
                    let mut eff_argv: Vec<Bytes> =
                        expand_config_argv_bytes(&((raw_args).as_slice()));
                    write_info_line(&(format_type_list_for_argv_bytes(&((eff_argv).as_slice()))))
                }
                Err(Many::Fault(Fault::Usage { msg: msg })) => {
                    std_sys_Stdio_eprintln(msg.to_owned());
                    MainExit::Code { code: 2u8 }
                }
                Err(Many::rx_Refused(rx_Refused {
                    from: from,
                    to: to,
                    why: why,
                })) => MainExit::Code {
                    code: regex_error(from, to, &(why)),
                },
                Err(Many::IoError(IoError {
                    kind: kind,
                    path: path,
                })) => {
                    std_sys_Stdio_eprintln(format!("bgrep: {}: {}", path, kind));
                    MainExit::Code { code: 2u8 }
                }
                Err(Many::Malformed(Malformed { .. })) => {
                    std_sys_Stdio_eprintln("bgrep: a .gitignore is not UTF-8".to_owned());
                    MainExit::Code { code: 2u8 }
                }
                Err(Many::Errno(Errno { code: code })) => {
                    if (code == sys::EPIPE) {
                        MainExit::BrokenPipe
                    } else {
                        MainExit::Code {
                            code: errno_exit(code),
                        }
                    }
                }
                Err(Many::NotFound(NotFound { .. })) => {
                    std_sys_Stdio_eprintln("bgrep: internal: an empty context window".to_owned());
                    MainExit::Code { code: 2u8 }
                }
                Err(e) => unreachable!("{e:?}"),
            };
            match guard.clone() {
                Some(g) => {
                    if let MainExit::BrokenPipe = (outcome) {
                        (g).reraise();
                    } else {
                        (g).restore();
                    }
                }
                None => (),
            };
            match outcome {
                MainExit::BrokenPipe => errno_exit(sys::EPIPE),
                MainExit::Code { code: code } => code,
            }
        }
    }
}
