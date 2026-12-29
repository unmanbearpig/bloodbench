// Ported from apps/bgrep/walk/ignore.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/walk/ignore.blood:8
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum RootPrefix {
    Keep,
    StripDot,
}

// apps/bgrep/walk/ignore.blood:11
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ListCfg {
    pub has_excludes: bool,
    pub sort_entries: bool,
}

// apps/bgrep/walk/ignore.blood:15
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct DevIno {
    pub dev: usize,
    pub ino: usize,
}

// apps/bgrep/walk/ignore.blood:18
#[inline]
pub fn dir_dev_ino(mut dir: &std_os_DirFd) -> Option<DevIno> {
    match (|| -> Result<_, Errno> {
        Ok({
            let mut st: std_sys_CStat = (((*dir).borrow()).fstat())?;
            Some(DevIno {
                dev: std_sys_stat_dev(st),
                ino: std_sys_stat_ino(st),
            })
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => None,
    }
}

// apps/bgrep/walk/ignore.blood:31
pub fn one_fs_crosses(
    mut opts: &Options,
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
) -> bool {
    if !((*opts).one_file_system) {
        return false;
    };
    let mut parent_dev: usize = 0usize;
    if let Some(id) = (dir_dev_ino(&(*dir))) {
        parent_dev = id.dev;
    } else {
        return false;
    };
    let mut flags: i32 = if (*opts).follow {
        0i32
    } else {
        sys::AT_SYMLINK_NOFOLLOW
    };
    let mut st: std_sys_CStat = std_sys_zero_stat();
    match (|| -> Result<_, Errno> {
        Ok({
            ((*dir).fstatat_in(&(*names), off, len, &mut (st), flags))?;
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => return false,
    };
    (std_sys_stat_dev(st) != parent_dev)
}

// apps/bgrep/walk/ignore.blood:42
#[inline]
pub fn clone_dev_inos(mut anc: &[DevIno]) -> Vec<DevIno> {
    if (anc.len() == 0) {
        return vec![];
    };
    let mut out: Vec<DevIno> = Vec::<DevIno>::with_capacity(anc.len());
    for a in (anc).iter().cloned() {
        (out).push(a);
    }
    out.clone()
}

// apps/bgrep/walk/ignore.blood:50
#[inline]
pub fn ancestors_contain(mut anc: &[DevIno], mut id: DevIno) -> bool {
    for a in (anc).iter().cloned() {
        if (a.dev == id.dev) && (a.ino == id.ino) {
            return true;
        };
    }
    false
}

// apps/bgrep/walk/ignore.blood:58
#[inline]
pub fn can_descend_depth(mut opts: &Options, mut cur_depth: usize) -> bool {
    match (*opts).max_depth {
        Some(md) => ((cur_depth + 1) < md),
        None => true,
    }
}

// apps/bgrep/walk/ignore.blood:66
#[inline]
pub fn gitignore_policy(mut opts: &Options) -> walk_GitIgnorePolicy {
    if (*opts).no_ignore_vcs {
        walk_GitIgnorePolicy::Never
    } else if (*opts).no_require_git {
        walk_GitIgnorePolicy::Always
    } else {
        walk_GitIgnorePolicy::RepoOnly
    }
}

// apps/bgrep/walk/ignore.blood:78
pub fn ignore_opts(mut opts: &Options) -> walk_IgnoreOptions {
    walk_IgnoreOptions {
        no_ignore_dot: (*opts).no_ignore_dot,
        no_ignore_global: (*opts).no_ignore_global,
        no_ignore_exclude: (*opts).no_ignore_exclude,
        no_ignore_files: (*opts).no_ignore_files,
        ignore_file_case_insensitive: (*opts).ignore_file_case_insensitive,
        no_ignore_parent: false,
        report_non_utf8: false,
    }
}

// apps/bgrep/walk/ignore.blood:89
#[inline]
pub fn ignore_in_repo(mut opts: &Options, mut root_in_repo: bool) -> bool {
    (root_in_repo || ((*opts).no_require_git && !((*opts).no_ignore_vcs)))
}

// apps/bgrep/walk/ignore.blood:96
pub fn empty_root_ignore(mut opts: &Options) -> walk_RootIgnore {
    walk_RootIgnore {
        root: walk_Ignore_empty(),
        global: walk_Ignore_empty(),
        custom: walk_Ignore_empty(),
        in_repo: false,
        custom_on: !((*opts).no_ignore_files),
        custom_fold: (*opts).ignore_file_case_insensitive,
    }
}

// apps/bgrep/walk/ignore.blood:105
pub fn build_root_ignore_scoped(
    mut root_path: &[u8],
    mut root_dir: &std_os_DirFd,
    mut dots: walk_DirMeta,
    mut global_ignore: &Option<String>,
    mut opts: &Options,
    mut errors: &mut Vec<String>,
) -> walk_RootIgnore {
    if (*opts).no_ignore {
        return empty_root_ignore(&(*opts));
    };
    let mut full: walk_RootIgnore = walk_build_root_ignore_options(
        root_path,
        &(*root_dir),
        dots,
        gitignore_policy(&(*opts)),
        &(*global_ignore),
        ignore_opts(&(*opts)),
        &mut (*errors),
    );
    if !((*opts).no_ignore_parent) {
        return full.clone();
    };
    walk_RootIgnore {
        root: walk_Ignore_empty(),
        global: full.global.clone(),
        custom: full.custom.clone(),
        in_repo: full.in_repo,
        custom_on: full.custom_on,
        custom_fold: full.custom_fold,
    }
}

// apps/bgrep/walk/ignore.blood:120
pub fn root_dir_ignore(
    mut root_dir: &std_os_DirFd,
    mut root_path: &[u8],
    mut dots: walk_DirMeta,
    mut opts: &Options,
    mut in_repo: bool,
    mut errors: &mut Vec<String>,
) -> walk_DirIgnore {
    let mut dig: walk_DirIgnore = walk_DirIgnore_root(in_repo);
    if ((*opts).no_ignore || !((*opts).no_ignore_parent)) {
        return dig.clone();
    };
    let _ = walk_DirIgnore_extend_in_dir_options(
        &mut (dig),
        &(*root_dir),
        root_path,
        b"",
        dots,
        gitignore_policy(&(*opts)),
        ignore_opts(&(*opts)),
        &mut (*errors),
    );
    dig.clone()
}

// apps/bgrep/walk/ignore.blood:131
#[inline]
pub fn file_exceeds_max_size(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
    mut opts: &Options,
) -> bool {
    let mut max_sz: usize = match (*opts).max_filesize {
        Some(v) => v,
        None => return false,
    };
    let mut st: std_sys_CStat = std_sys_zero_stat();
    let mut flags: i32 = if (*opts).follow {
        0i32
    } else {
        sys::AT_SYMLINK_NOFOLLOW
    };
    let mut ok: bool = match (|| -> Result<_, Errno> {
        Ok({
            ((*dir).fstatat_in(&(*names), off, len, &mut (st), flags))?;
            true
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => false,
    };
    if !(ok) {
        return false;
    };
    let mut sz: i64 = std_sys_stat_size(st);
    ((sz > 0i64) && ((sz as usize) > max_sz))
}

// apps/bgrep/walk/ignore.blood:142
pub fn broken_symlink_errno(
    mut dir: &std_os_DirFd,
    mut names: &Bytes,
    mut off: usize,
    mut len: usize,
) -> i32 {
    let mut st: std_sys_CStat = std_sys_zero_stat();
    match (|| -> Result<_, Errno> {
        Ok({
            ((*dir).fstatat_in(&(*names), off, len, &mut (st), 0i32))?;
            sys::ENOENT
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => code,
    }
}

// apps/bgrep/walk/ignore.blood:148
pub fn fmt_loop_msg(mut path: &[u8]) -> String {
    let mut p: String = path_lossy(path);
    format!("bgrep: File system loop found: {} points to an ancestor", p)
}

// apps/bgrep/walk/ignore.blood:154
pub fn fmt_walk_err(mut bad: &str) -> String {
    if (bad).starts_with("bgrep: ") {
        (bad).to_owned()
    } else {
        format!("bgrep: {}: could not be read", bad)
    }
}

// apps/bgrep/walk/ignore.blood:159
pub fn resolve_walk_errors(mut errs: &mut Vec<String>) -> () {
    for err in (*errs).iter_mut() {
        let mut bad: String = err.to_owned();
        if !((bad).starts_with("bgrep: ")) {
            match (std_os_open(bad.to_owned(), sys::O_RDONLY, 0)) {
                Ok(fd) => std_os_close_quiet(fd),
                Err(Errno { code: code }) => {
                    *err = fmt_errno_msg((bad).as_bytes(), code);
                }
            };
        };
    }
}

// apps/bgrep/walk/ignore.blood:175
pub fn load_custom_ignore_files(
    mut root_ig: &mut walk_RootIgnore,
    mut opts: &Options,
    mut root_prefix: &str,
) -> () {
    if ((*opts).no_ignore_files
        || ((((*opts).ignore_files).len() == 0) && (((*opts).raw_ignore_files).len() == 0)))
    {
        return ();
    };
    let mut use_raw: bool = (((*opts).raw_ignore_files).len() == ((*opts).ignore_files).len());
    let mut count: usize = if use_raw {
        ((*opts).raw_ignore_files).len()
    } else {
        ((*opts).ignore_files).len()
    };
    for idx in 0..count {
        let mut os_p: std_path_OsPath = if use_raw {
            (((*opts).raw_ignore_files)[idx]).clone()
        } else {
            std_path_OsPath_from_str(((*opts).ignore_files)[idx].clone())
        };
        let mut res: Result<Option<Bytes>, i32> = match (|| -> Result<_, Errno> {
            Ok({ Ok((walk_read_ignore_path_bytes(&((os_p).as_slice())))?) })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => Err(code),
        };
        match res.clone() {
            Ok(Some(data)) => walk_RootIgnore_add_custom_ignore_bytes(
                &mut (*root_ig),
                (root_prefix).as_bytes(),
                &((data).as_slice()),
            ),
            Ok(None) => (),
            Err(code) => {
                if !((*opts).no_messages) {
                    std_sys_Stdio_eprintln(fmt_errno_msg(os_p.display_safe().as_bytes(), code));
                }
            }
        };
    }
}

// apps/bgrep/walk/ignore.blood:196
#[inline]
pub fn path_sep_for(mut flavor: std_path_PathFlavor) -> u8 {
    match flavor {
        std_path_PathFlavor::Posix => b'/',
        std_path_PathFlavor::Windows => b'\\',
    }
}

// apps/bgrep/walk/ignore.blood:206
#[inline]
pub fn needs_path_sep_in(mut flavor: std_path_PathFlavor, mut prefix: &[u8]) -> bool {
    let mut n: usize = prefix.len();
    if (n == 0) {
        return false;
    };
    if (matches!(flavor, std_path_PathFlavor::Windows))
        && (n == 2)
        && std_text_is_ascii_alpha((prefix)[0])
        && ((prefix)[1] == b':')
    {
        return false;
    };
    !(std_path_is_sep_in(flavor, (prefix)[(n - 1)]))
}

// apps/bgrep/walk/ignore.blood:216
pub fn make_cstr_bytes(mut s: &[u8]) -> Bytes {
    let mut out: Bytes = Vec::<u8>::with_capacity((s.len() + 1usize));
    (out).extend_from_slice(s);
    (out).push(0u8);
    out.clone()
}

// apps/bgrep/walk/ignore.blood:222
pub fn path_bytes(mut b: &[u8]) -> Bytes {
    let mut out: Bytes = Vec::<u8>::with_capacity(b.len());
    (out).extend_from_slice(b);
    out.clone()
}

// apps/bgrep/walk/ignore.blood:229
pub fn path_lossy(mut p: &[u8]) -> String {
    String::from_utf8_lossy(p).into_owned()
}

// apps/bgrep/walk/ignore.blood:232
pub fn path_cmp(mut a: &[u8], mut b: &[u8]) -> Ordering {
    let mut n: usize = if (a.len() < b.len()) {
        a.len()
    } else {
        b.len()
    };
    let mut i: usize = 0;
    while (i < n) {
        let mut x: u8 = (a)[i];
        let mut y: u8 = (b)[i];
        if (x != y) {
            return if (x < y) {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        };
        i += 1;
    }
    (a.len()).cmp(&b.len())
}

// apps/bgrep/walk/ignore.blood:246
pub fn push_replaced(mut out: &mut Bytes, mut source: &[u8], mut from: u8, mut to: u8) -> () {
    let mut run_start: usize = 0;
    for i in 0..source.len() {
        if ((source)[i] == from) {
            if (i > run_start) {
                (*out).extend_from_slice(&(&(source)[run_start..i]));
            };
            (*out).push(to);
            run_start = (i + 1);
        };
    }
    if (run_start < source.len()) {
        (*out).extend_from_slice(&(&(source)[run_start..source.len()]));
    };
}

// apps/bgrep/walk/ignore.blood:258
pub fn join_rel_bytes_in(
    mut flavor: std_path_PathFlavor,
    mut parent: &[u8],
    mut leaf: &[u8],
) -> Bytes {
    if (parent.len() == 0) {
        return path_bytes(leaf);
    };
    if (leaf.len() == 0) {
        return path_bytes(parent);
    };
    let mut need_sep: bool = needs_path_sep_in(flavor, parent);
    let mut out: Bytes =
        Vec::<u8>::with_capacity(((parent.len() + leaf.len()) + (if need_sep { 1 } else { 0 })));
    (out).extend_from_slice(parent);
    if need_sep {
        (out).push(path_sep_for(flavor));
    };
    (out).extend_from_slice(leaf);
    out.clone()
}

// apps/bgrep/walk/ignore.blood:268
pub fn join_rel_bytes(mut parent: &[u8], mut leaf: &[u8]) -> Bytes {
    join_rel_bytes_in(std_path_host_flavor(), parent, leaf)
}

// apps/bgrep/walk/ignore.blood:272
pub fn join_rel_paths_in(
    mut flavor: std_path_PathFlavor,
    mut parent: &[u8],
    mut leaf: &[u8],
) -> String {
    let mut b: Bytes = join_rel_bytes_in(flavor, parent, leaf);
    path_lossy(&((b).as_slice()))
}

// apps/bgrep/walk/ignore.blood:277
pub fn join_root_rel_bytes_in(
    mut flavor: std_path_PathFlavor,
    mut root: &[u8],
    mut rel: &[u8],
) -> Bytes {
    if (rel.len() == 0) {
        return path_bytes(root);
    };
    if (root.len() == 0) {
        return path_bytes(rel);
    };
    let mut need_sep: bool = needs_path_sep_in(flavor, root);
    let mut out: Bytes =
        Vec::<u8>::with_capacity(((root.len() + rel.len()) + (if need_sep { 1 } else { 0 })));
    (out).extend_from_slice(root);
    if need_sep {
        (out).push(path_sep_for(flavor));
    };
    (out).extend_from_slice(rel);
    out.clone()
}

// apps/bgrep/walk/ignore.blood:287
pub fn join_root_rel_bytes(mut root: &[u8], mut rel: &[u8]) -> Bytes {
    join_root_rel_bytes_in(std_path_host_flavor(), root, rel)
}

// apps/bgrep/walk/ignore.blood:291
pub fn join_root_rel_in(
    mut flavor: std_path_PathFlavor,
    mut root: &[u8],
    mut rel: &[u8],
) -> String {
    let mut b: Bytes = join_root_rel_bytes_in(flavor, root, rel);
    path_lossy(&((b).as_slice()))
}

// apps/bgrep/walk/ignore.blood:296
pub fn join_root_rel(mut root: &[u8], mut rel: &[u8]) -> String {
    join_root_rel_in(std_path_host_flavor(), root, rel)
}

// apps/bgrep/walk/ignore.blood:298
pub fn make_shown_prefix_bytes_in(
    mut root: &[u8],
    mut prefix_mode: RootPrefix,
    mut flavor: std_path_PathFlavor,
) -> Bytes {
    if (matches!(prefix_mode, RootPrefix::StripDot)) && std_bytes_eq(root, b".") {
        return Vec::<u8>::new();
    };
    if !(needs_path_sep_in(flavor, root)) {
        return path_bytes(root);
    };
    let mut out: Bytes = Vec::<u8>::with_capacity((root.len() + 1));
    (out).extend_from_slice(root);
    (out).push(path_sep_for(flavor));
    out.clone()
}

// apps/bgrep/walk/ignore.blood:306
#[inline]
pub fn make_shown_prefix_bytes(mut root: &[u8], mut prefix_mode: RootPrefix) -> Bytes {
    make_shown_prefix_bytes_in(root, prefix_mode, std_path_host_flavor())
}

// apps/bgrep/walk/ignore.blood:310
pub fn format_shown_leaf_bytes_in(
    mut shown_prefix: &[u8],
    mut parent_rel: &[u8],
    mut leaf: &[u8],
    mut need_path: bool,
    mut flavor: std_path_PathFlavor,
) -> Bytes {
    if !(need_path) {
        return Vec::<u8>::new();
    };
    let mut sep: u8 = path_sep_for(flavor);
    let mut out: Bytes =
        Vec::<u8>::with_capacity((((shown_prefix.len() + parent_rel.len()) + leaf.len()) + 1));
    (out).extend_from_slice(shown_prefix);
    if (parent_rel.len() > 0) {
        if let std_path_PathFlavor::Windows = (flavor) {
            push_replaced(&mut (out), parent_rel, b'/', sep);
        } else {
            (out).extend_from_slice(parent_rel);
        };
        if needs_path_sep_in(flavor, parent_rel) {
            (out).push(sep);
        };
    };
    (out).extend_from_slice(leaf);
    out.clone()
}

// apps/bgrep/walk/ignore.blood:327
#[inline]
pub fn format_shown_leaf(
    mut shown_prefix: &[u8],
    mut parent_rel: &[u8],
    mut leaf: &[u8],
    mut need_path: bool,
) -> Bytes {
    format_shown_leaf_bytes_in(
        shown_prefix,
        parent_rel,
        leaf,
        need_path,
        std_path_host_flavor(),
    )
}

// apps/bgrep/walk/ignore.blood:333
pub fn format_shown_dir_into(
    mut out: &mut Bytes,
    mut shown_prefix: &[u8],
    mut parent_rel: &[u8],
) -> () {
    let mut flavor: std_path_PathFlavor = std_path_host_flavor();
    let mut sep: u8 = path_sep_for(flavor);
    (*out).clear();
    (*out).extend_from_slice(shown_prefix);
    if (parent_rel.len() > 0) {
        if let std_path_PathFlavor::Windows = (flavor) {
            push_replaced(&mut (*out), parent_rel, b'/', sep);
        } else {
            (*out).extend_from_slice(parent_rel);
        };
        if needs_path_sep_in(flavor, parent_rel) {
            (*out).push(sep);
        };
    };
}

// apps/bgrep/walk/ignore.blood:348
pub fn current_cwd() -> Option<String> {
    {
        let _layers = layer("std.sys.FsSys");
        {
            match (std_sys_cwd()) {
                Ok(dir) => Some(dir),
                Err(_) => None,
            }
        }
    }
}

// apps/bgrep/walk/ignore.blood:358
#[inline]
pub fn is_win_tail_sep(mut verbatim: bool, mut b: u8) -> bool {
    if verbatim {
        (b == b'\\')
    } else {
        std_path_is_sep_in(std_path_PathFlavor::Windows, b)
    }
}

// apps/bgrep/walk/ignore.blood:363
#[inline]
pub fn win_trim_floor(mut p: &std_path_WinPrefix) -> usize {
    match (*p).kind {
        WinKind::DriveAbs | WinKind::VerbatimDrive | WinKind::Rooted => (*p).root_end,
        WinKind::Unc
        | WinKind::VerbatimUnc
        | WinKind::Verbatim
        | WinKind::Device
        | WinKind::DriveRel => (*p).prefix_end,
        WinKind::Relative => 0,
    }
}

// apps/bgrep/walk/ignore.blood:371
pub fn win_ci_eq_range(
    mut a: &str,
    mut alo: usize,
    mut ahi: usize,
    mut b: &str,
    mut blo: usize,
    mut bhi: usize,
    mut fold_seps: bool,
) -> bool {
    let mut n: usize = (ahi - alo);
    if (n != (bhi - blo)) {
        return false;
    };
    for i in 0..n {
        let mut ca: u8 = (a).as_bytes()[(alo + i)];
        let mut cb: u8 = (b).as_bytes()[(blo + i)];
        if fold_seps
            && std_path_is_sep_in(std_path_PathFlavor::Windows, ca)
            && std_path_is_sep_in(std_path_PathFlavor::Windows, cb)
        {
            continue;
        };
        if (std_text_ascii_upper(&(ca)) != std_text_ascii_upper(&(cb))) {
            return false;
        };
    }
    true
}

// apps/bgrep/walk/ignore.blood:385
pub fn win_same_volume(
    mut s: &str,
    mut sp: &std_path_WinPrefix,
    mut c: &str,
    mut cp: &std_path_WinPrefix,
) -> bool {
    match (*sp).kind {
        WinKind::DriveAbs | WinKind::VerbatimDrive => match (*cp).kind {
            WinKind::DriveAbs | WinKind::VerbatimDrive => ((*sp).drive == (*cp).drive),
            _ => false,
        },
        WinKind::Unc => match (*cp).kind {
            WinKind::Unc => win_ci_eq_range(s, 2, (*sp).prefix_end, c, 2, (*cp).prefix_end, true),
            WinKind::VerbatimUnc => {
                win_ci_eq_range(s, 2, (*sp).prefix_end, c, 8, (*cp).prefix_end, true)
            }
            _ => false,
        },
        WinKind::VerbatimUnc => match (*cp).kind {
            WinKind::VerbatimUnc => {
                win_ci_eq_range(s, 8, (*sp).prefix_end, c, 8, (*cp).prefix_end, false)
            }
            WinKind::Unc => win_ci_eq_range(s, 8, (*sp).prefix_end, c, 2, (*cp).prefix_end, true),
            _ => false,
        },
        WinKind::Rooted => {
            matches!((*cp).kind, WinKind::Rooted)
        }
        WinKind::Verbatim => {
            ((matches!((*cp).kind, WinKind::Verbatim))
                && win_ci_eq_range(s, 4, (*sp).prefix_end, c, 4, (*cp).prefix_end, false))
        }
        WinKind::Device => {
            ((matches!((*cp).kind, WinKind::Device))
                && win_ci_eq_range(s, 2, (*sp).prefix_end, c, 2, (*cp).prefix_end, true))
        }
        WinKind::Relative | WinKind::DriveRel => false,
    }
}

// apps/bgrep/walk/ignore.blood:408
pub fn win_strip_tail_prefix(
    mut s: &str,
    mut s_lo: usize,
    mut s_hi: usize,
    mut s_verb: bool,
    mut c: &str,
    mut c_lo: usize,
    mut c_hi: usize,
    mut c_verb: bool,
) -> Option<usize> {
    if (c_lo >= c_hi) {
        return Some(s_lo);
    };
    let mut si: usize = s_lo;
    let mut ci: usize = c_lo;
    while (ci < c_hi) {
        if (si >= s_hi) {
            return None;
        };
        let mut c_start: usize = ci;
        while (ci < c_hi) && !(is_win_tail_sep(c_verb, (c).as_bytes()[ci])) {
            ci += 1;
        }
        let mut s_start: usize = si;
        while (si < s_hi) && !(is_win_tail_sep(s_verb, (s).as_bytes()[si])) {
            si += 1;
        }
        let mut clen: usize = (ci - c_start);
        let mut slen: usize = (si - s_start);
        if (clen != slen) {
            return None;
        };
        for k in 0..clen {
            if (std_text_ascii_upper(&((s).as_bytes()[(s_start + k)]))
                != std_text_ascii_upper(&((c).as_bytes()[(c_start + k)])))
            {
                return None;
            };
        }
        while (ci < c_hi) && is_win_tail_sep(c_verb, (c).as_bytes()[ci]) {
            ci += 1;
        }
        while (si < s_hi) && is_win_tail_sep(s_verb, (s).as_bytes()[si]) {
            si += 1;
        }
    }
    Some(si)
}

// apps/bgrep/walk/ignore.blood:437
pub fn win_rel_to_posix(mut s: &str, mut lo: usize, mut hi: usize) -> String {
    if (hi <= lo) {
        return "".to_owned();
    };
    let mut out: String = String::with_capacity((hi - lo));
    let mut run_start: usize = lo;
    let mut i: usize = lo;
    while (i < hi) {
        if !(std_path_is_sep_in(std_path_PathFlavor::Windows, (s).as_bytes()[i])) {
            i += 1;
            continue;
        };
        if (i > run_start) {
            (out).push_str(&(&(s)[run_start..i]));
        };
        while (i < hi) && std_path_is_sep_in(std_path_PathFlavor::Windows, (s).as_bytes()[i]) {
            i += 1;
        }
        std_text_push_byte(&mut (out), b'/');
        run_start = i;
    }
    if (run_start < hi) {
        (out).push_str(&(&(s)[run_start..hi]));
    };
    out.to_owned()
}

// apps/bgrep/walk/ignore.blood:454
pub fn win_slashed_prefix(mut s: &str, mut hi: usize) -> String {
    let mut out: String = String::with_capacity(hi);
    let mut run_start: usize = 0;
    for i in 0..hi {
        if ((s).as_bytes()[i] == b'\\') {
            if (i > run_start) {
                (out).push_str(&(&(s)[run_start..i]));
            };
            std_text_push_byte(&mut (out), b'/');
            run_start = (i + 1);
        };
    }
    if (run_start < hi) {
        (out).push_str(&(&(s)[run_start..hi]));
    };
    out.to_owned()
}

// apps/bgrep/walk/ignore.blood:473
pub fn glob_prefix_with_cwd_in(
    mut shown_prefix: &str,
    mut cwd: &str,
    mut flavor: std_path_PathFlavor,
) -> String {
    match flavor {
        std_path_PathFlavor::Posix => {
            if std_path_is_abs_in(std_path_PathFlavor::Posix, shown_prefix.to_owned()) {
                let mut shi: usize = (*shown_prefix).len();
                while (shi > 1) && ((shown_prefix).as_bytes()[(shi - 1)] == b'/') {
                    shi -= 1;
                }
                let mut s: String = (shown_prefix)[0..shi].to_owned();
                if std_path_is_abs_in(std_path_PathFlavor::Posix, cwd.to_owned()) {
                    let mut chi: usize = (*cwd).len();
                    while (chi > 1) && ((cwd).as_bytes()[(chi - 1)] == b'/') {
                        chi -= 1;
                    }
                    let mut c: String = (cwd)[0..chi].to_owned();
                    if (s == c) {
                        return "".to_owned();
                    };
                    if (c == "/") {
                        let mut rlo: usize = 1;
                        while (rlo < s.len()) && ((s).as_bytes()[rlo] == b'/') {
                            rlo += 1;
                        }
                        return if (rlo < s.len()) {
                            (&(s)[rlo..s.len()]).to_owned()
                        } else {
                            "".to_owned()
                        };
                    };
                    if (s.len() > c.len())
                        && (s).starts_with(&(c))
                        && ((s).as_bytes()[c.len()] == b'/')
                    {
                        let mut rlo: usize = (c.len() + 1);
                        while (rlo < s.len()) && ((s).as_bytes()[rlo] == b'/') {
                            rlo += 1;
                        }
                        return if (rlo < s.len()) {
                            (&(s)[rlo..s.len()]).to_owned()
                        } else {
                            "".to_owned()
                        };
                    };
                };
                return (s).to_owned();
            };
            let mut lo: usize = 0;
            while ((lo + 2) <= (*shown_prefix).len())
                && ((shown_prefix).as_bytes()[lo] == b'.')
                && ((shown_prefix).as_bytes()[(lo + 1)] == b'/')
            {
                lo += 2;
                while (lo < (*shown_prefix).len()) && ((shown_prefix).as_bytes()[lo] == b'/') {
                    lo += 1;
                }
            }
            let mut hi: usize = (*shown_prefix).len();
            while (hi > lo) && ((shown_prefix).as_bytes()[(hi - 1)] == b'/') {
                hi -= 1;
            }
            if ((hi <= lo) || (((hi - lo) == 1) && ((shown_prefix).as_bytes()[lo] == b'.'))) {
                "".to_owned()
            } else {
                (&(shown_prefix)[lo..hi]).to_owned()
            }
        }
        std_path_PathFlavor::Windows => {
            let mut sp: std_path_WinPrefix = std_path_parse_win_prefix(shown_prefix.to_owned());
            if std_path_is_abs_in(std_path_PathFlavor::Windows, shown_prefix.to_owned()) {
                let mut s_verb: bool = std_path_win_kind_seps_literal(sp.kind);
                let mut s_floor: usize = win_trim_floor(&(sp));
                let mut shi: usize = (*shown_prefix).len();
                while (shi > s_floor)
                    && is_win_tail_sep(s_verb, (shown_prefix).as_bytes()[(shi - 1)])
                {
                    shi -= 1;
                }
                if std_path_is_abs_in(std_path_PathFlavor::Windows, cwd.to_owned()) {
                    let mut cp: std_path_WinPrefix = std_path_parse_win_prefix(cwd.to_owned());
                    if win_same_volume(shown_prefix, &(sp), cwd, &(cp)) {
                        let mut c_verb: bool = std_path_win_kind_seps_literal(cp.kind);
                        let mut c_floor: usize = win_trim_floor(&(cp));
                        let mut chi: usize = (*cwd).len();
                        while (chi > c_floor)
                            && is_win_tail_sep(c_verb, (cwd).as_bytes()[(chi - 1)])
                        {
                            chi -= 1;
                        }
                        let mut s_lo: usize = sp.root_end;
                        while (s_lo < shi)
                            && is_win_tail_sep(s_verb, (shown_prefix).as_bytes()[s_lo])
                        {
                            s_lo += 1;
                        }
                        let mut c_lo: usize = cp.root_end;
                        while (c_lo < chi) && is_win_tail_sep(c_verb, (cwd).as_bytes()[c_lo]) {
                            c_lo += 1;
                        }
                        if let Some(rem_lo) = (win_strip_tail_prefix(
                            shown_prefix,
                            s_lo,
                            shi,
                            s_verb,
                            cwd,
                            c_lo,
                            chi,
                            c_verb,
                        )) {
                            return win_rel_to_posix(shown_prefix, rem_lo, shi);
                        };
                    };
                };
                return win_slashed_prefix(shown_prefix, shi);
            };
            if let WinKind::DriveRel = (sp.kind) {
                let mut hi: usize = (*shown_prefix).len();
                while (hi > 2)
                    && std_path_is_sep_in(
                        std_path_PathFlavor::Windows,
                        (shown_prefix).as_bytes()[(hi - 1)],
                    )
                {
                    hi -= 1;
                }
                if (hi <= 2) {
                    return (&(shown_prefix)[0..hi]).to_owned();
                };
                let mut out: String = String::with_capacity(hi);
                (out).push_str(&(&(shown_prefix)[0..2]));
                (out).push_str(&(win_rel_to_posix(shown_prefix, 2, hi)));
                return out.to_owned();
            };
            let mut lo: usize = 0;
            while ((lo + 2) <= (*shown_prefix).len())
                && ((shown_prefix).as_bytes()[lo] == b'.')
                && std_path_is_sep_in(
                    std_path_PathFlavor::Windows,
                    (shown_prefix).as_bytes()[(lo + 1)],
                )
            {
                lo += 2;
                while (lo < (*shown_prefix).len())
                    && std_path_is_sep_in(
                        std_path_PathFlavor::Windows,
                        (shown_prefix).as_bytes()[lo],
                    )
                {
                    lo += 1;
                }
            }
            let mut hi: usize = (*shown_prefix).len();
            while (hi > lo)
                && std_path_is_sep_in(
                    std_path_PathFlavor::Windows,
                    (shown_prefix).as_bytes()[(hi - 1)],
                )
            {
                hi -= 1;
            }
            if ((hi <= lo) || (((hi - lo) == 1) && ((shown_prefix).as_bytes()[lo] == b'.'))) {
                "".to_owned()
            } else {
                win_rel_to_posix(shown_prefix, lo, hi)
            }
        }
    }
}

// apps/bgrep/walk/ignore.blood:553
pub fn glob_prefix_with_cwd(mut shown_prefix: &str, mut cwd: &str) -> String {
    glob_prefix_with_cwd_in(shown_prefix, cwd, std_path_host_flavor())
}

// apps/bgrep/walk/ignore.blood:557
pub fn glob_prefix_for(mut shown_prefix: &str) -> String {
    let mut flavor: std_path_PathFlavor = std_path_host_flavor();
    let mut cwd: String = if std_path_is_abs_in(flavor, shown_prefix.to_owned()) {
        (current_cwd()).unwrap_or_else(|| "".to_owned())
    } else {
        "".to_owned()
    };
    glob_prefix_with_cwd_in(shown_prefix, &(cwd), flavor)
}

// apps/bgrep/walk/ignore.blood:565
pub fn glob_prefix_bytes_with_cwd_in(
    mut shown_prefix: &[u8],
    mut cwd: &[u8],
    mut flavor: std_path_PathFlavor,
) -> Bytes {
    match flavor {
        std_path_PathFlavor::Posix => {
            if (shown_prefix.len() > 0) && ((shown_prefix)[0] == b'/') {
                let mut shi: usize = shown_prefix.len();
                while (shi > 1) && ((shown_prefix)[(shi - 1)] == b'/') {
                    shi -= 1;
                }
                let mut s: &[u8] = (&(shown_prefix)[0..shi]);
                if (cwd.len() > 0) && ((cwd)[0] == b'/') {
                    let mut chi: usize = cwd.len();
                    while (chi > 1) && ((cwd)[(chi - 1)] == b'/') {
                        chi -= 1;
                    }
                    let mut c: &[u8] = (&(cwd)[0..chi]);
                    if std_bytes_eq(s, c) {
                        return Vec::<u8>::new();
                    };
                    if std_bytes_eq(c, b"/") {
                        let mut rlo: usize = 1;
                        while (rlo < s.len()) && ((s)[rlo] == b'/') {
                            rlo += 1;
                        }
                        return if (rlo < s.len()) {
                            path_bytes(&(&(s)[rlo..s.len()]))
                        } else {
                            Vec::<u8>::new()
                        };
                    };
                    if (s.len() > c.len())
                        && std_bytes_eq(&(&(s)[0..c.len()]), c)
                        && ((s)[c.len()] == b'/')
                    {
                        let mut rlo: usize = (c.len() + 1);
                        while (rlo < s.len()) && ((s)[rlo] == b'/') {
                            rlo += 1;
                        }
                        return if (rlo < s.len()) {
                            path_bytes(&(&(s)[rlo..s.len()]))
                        } else {
                            Vec::<u8>::new()
                        };
                    };
                };
                return path_bytes(s);
            };
            let mut lo: usize = 0;
            while ((lo + 2) <= shown_prefix.len())
                && ((shown_prefix)[lo] == b'.')
                && ((shown_prefix)[(lo + 1)] == b'/')
            {
                lo += 2;
                while (lo < shown_prefix.len()) && ((shown_prefix)[lo] == b'/') {
                    lo += 1;
                }
            }
            let mut hi: usize = shown_prefix.len();
            while (hi > lo) && ((shown_prefix)[(hi - 1)] == b'/') {
                hi -= 1;
            }
            if ((hi <= lo) || (((hi - lo) == 1) && ((shown_prefix)[lo] == b'.'))) {
                Vec::<u8>::new()
            } else {
                path_bytes(&(&(shown_prefix)[lo..hi]))
            }
        }
        std_path_PathFlavor::Windows => {
            let mut win_s: String = glob_prefix_with_cwd_in(
                &(path_lossy(shown_prefix)),
                &(path_lossy(cwd)),
                std_path_PathFlavor::Windows,
            );
            path_bytes(&((win_s).as_bytes().to_vec()))
        }
    }
}

// apps/bgrep/walk/ignore.blood:606
pub fn glob_prefix_bytes_with_cwd(mut shown_prefix: &[u8], mut cwd: &[u8]) -> Bytes {
    glob_prefix_bytes_with_cwd_in(shown_prefix, cwd, std_path_host_flavor())
}

// apps/bgrep/walk/ignore.blood:610
pub fn glob_prefix_bytes_for(mut shown_prefix: &[u8]) -> Bytes {
    let mut flavor: std_path_PathFlavor = std_path_host_flavor();
    let mut is_abs: bool = match flavor {
        std_path_PathFlavor::Posix => ((shown_prefix.len() > 0) && ((shown_prefix)[0] == b'/')),
        std_path_PathFlavor::Windows => {
            std_path_is_abs_in(std_path_PathFlavor::Windows, path_lossy(shown_prefix))
        }
    };
    let mut cwd: String = if is_abs {
        (current_cwd()).unwrap_or_else(|| "".to_owned())
    } else {
        "".to_owned()
    };
    glob_prefix_bytes_with_cwd_in(shown_prefix, &((cwd).as_bytes().to_vec()), flavor)
}

// apps/bgrep/walk/ignore.blood:620
pub fn make_glob_parent(mut glob_prefix: &str, mut parent_rel: &[u8]) -> String {
    if ((*glob_prefix).len() == 0) {
        path_lossy(parent_rel)
    } else if (parent_rel.len() == 0) {
        (glob_prefix).to_owned()
    } else {
        join_rel_paths_in(
            std_path_PathFlavor::Posix,
            (glob_prefix).as_bytes(),
            parent_rel,
        )
    }
}

// apps/bgrep/walk/ignore.blood:627
pub fn make_glob_parent_bytes(mut glob_prefix: &[u8], mut parent_rel: &[u8]) -> Bytes {
    if (glob_prefix.len() == 0) {
        path_bytes(parent_rel)
    } else if (parent_rel.len() == 0) {
        path_bytes(glob_prefix)
    } else {
        join_rel_bytes_in(std_path_PathFlavor::Posix, glob_prefix, parent_rel)
    }
}

// apps/bgrep/walk/ignore.blood:637
#[inline]
pub fn raw_list_drops_hidden(mut opts: &Options, mut has_excludes: bool) -> bool {
    (((!((*opts).hidden) && !(has_excludes)) && (*opts).no_ignore)
        && (((*opts).ignore_files).len() == 0))
}

// apps/bgrep/walk/ignore.blood:642
pub fn bgrep_list_dir_raw(
    mut dir: &std_os_DirFd,
    mut opts: &Options,
    mut lcfg: ListCfg,
    mut dent_buf: &mut Bytes,
    mut names: &mut Bytes,
    mut spans: &mut Vec<walk_RawDirItem>,
) -> Result<walk_DirMeta, Errno> {
    Ok({
        let mut has_pos_glob: bool = walk_has_positive_glob(&(((*opts).globs).as_slice()));
        let mut pos_type: bool = ((*opts).types.has_inc && !(has_pos_glob));
        let mut has_type: bool =
            (((*opts).types.has_inc || (*opts).types.has_exc) && !(has_pos_glob));
        let mut drop_hidden: bool = raw_list_drops_hidden(&(*opts), lcfg.has_excludes);
        let mut cfg: walk_RawListConfig = walk_RawListConfig {
            scan_ignore_dots: !((*opts).no_ignore),
            sort_entries: lcfg.sort_entries,
            files_and_dirs_only: true,
            drop_hidden: (drop_hidden && !(pos_type)),
            drop_hidden_dirs: drop_hidden,
            nul_terminate: true,
            filter_files: has_type,
            follow: (*opts).follow,
            want_meta: false,
        };
        let mut meta: walk_DirMeta = (walk_list_dir_raw(
            &(*dir),
            cfg,
            &(|leaf| type_filter_allows_bytes(&((*opts).types), leaf)),
            &mut (*dent_buf),
            &mut (*names),
            &mut (*spans),
        ))?;
        if lcfg.sort_entries
            && (matches!((*opts).sort_mode, SortMode::PathRev))
            && ((*spans).len() > 1)
        {
            let mut n: usize = (*spans).len();
            let mut half: usize = (n / 2);
            for i in 0..half {
                let mut tmp: walk_RawDirItem = (*spans)[i];
                (*spans)[i] = (*spans)[((n - 1) - i)];
                (*spans)[((n - 1) - i)] = tmp;
            }
        };
        meta
    })
}

// apps/bgrep/walk/ignore.blood:671
pub fn keep_dir_entry(
    mut opts: &Options,
    mut excludes: &[walk_Glob],
    mut root_ig: &walk_RootIgnore,
    mut dig: &walk_DirIgnore,
    mut glob_parent: &[u8],
    mut parent_rel: &[u8],
    mut leaf: &[u8],
    mut item: walk_RawDirItem,
    mut ig_scratch: &mut walk_EntryScratch,
    mut glob_scratch: &mut walk_EntryScratch,
) -> bool {
    let mut has_pos_glob: bool =
        ((((*opts).globs).len() > 0) && walk_has_positive_glob(&(((*opts).globs).as_slice())));
    keep_dir_entry_with(
        &(*opts),
        &(excludes),
        &(*root_ig),
        &(*dig),
        glob_parent,
        parent_rel,
        leaf,
        item,
        has_pos_glob,
        &mut (*ig_scratch),
        &mut (*glob_scratch),
    )
}

// apps/bgrep/walk/ignore.blood:681
pub fn keep_dir_entry_with(
    mut opts: &Options,
    mut excludes: &[walk_Glob],
    mut root_ig: &walk_RootIgnore,
    mut dig: &walk_DirIgnore,
    mut glob_parent: &[u8],
    mut parent_rel: &[u8],
    mut leaf: &[u8],
    mut item: walk_RawDirItem,
    mut has_pos_glob: bool,
    mut ig_scratch: &mut walk_EntryScratch,
    mut glob_scratch: &mut walk_EntryScratch,
) -> bool {
    let mut is_dir: bool = matches!(item.kind, std_sys_FileKind::Dir);
    let mut is_hidden: bool = (item.hidden || ((leaf.len() > 0) && ((leaf)[0] == b'.')));
    let mut no_globs: bool = (is_dir || (((*opts).globs).len() == 0));
    let mut has_type: bool =
        ((!(is_dir) && ((*opts).types.has_inc || (*opts).types.has_exc)) && !(has_pos_glob));
    if has_type && !(type_filter_allows_bytes(&((*opts).types), leaf)) {
        return false;
    };
    let mut pos_type: bool = ((!(is_dir) && (*opts).types.has_inc) && !(has_pos_glob));
    let mut check_ig: bool =
        (!((*opts).no_ignore) || walk_Ignore_has_any_rules(&((*root_ig).custom)));
    if (excludes.len() == 0)
        && no_globs
        && !(pos_type)
        && (!(check_ig)
            || (((!(walk_Ignore_has_any_rules(&((*root_ig).root)))
                && !(walk_Ignore_has_any_rules(&((*root_ig).custom))))
                && !(walk_DirIgnore_has_rules(&(*dig))))
                && (!((*dig).in_repo) || !(walk_Ignore_has_any_rules(&((*root_ig).global))))))
    {
        return (!(is_hidden) || (*opts).hidden);
    };
    walk_EntryScratch_reset(&mut (*glob_scratch));
    let mut whitelisted: bool = false;
    if (excludes.len() > 0) {
        match walk_exclude_verdict_entry(
            &(excludes),
            glob_parent,
            leaf,
            if is_dir {
                walk_EntryKind::Dir
            } else {
                walk_EntryKind::File
            },
            &mut (*glob_scratch),
        ) {
            Some(true) => return false,
            Some(false) => {
                whitelisted = true;
            }
            None => (),
        };
    };
    let mut verdict: Option<bool> = None;
    if !(whitelisted) && check_ig {
        walk_EntryScratch_reset(&mut (*ig_scratch));
        verdict = walk_RootIgnore_entry_verdict(
            &(*root_ig),
            &(*dig),
            parent_rel,
            leaf,
            if is_dir {
                walk_EntryKind::Dir
            } else {
                walk_EntryKind::File
            },
            &mut (*ig_scratch),
        );
    };
    if is_hidden && !((*opts).hidden) && !(pos_type) && !(walk_hidden_allowed(whitelisted, verdict))
    {
        return false;
    };
    if !(whitelisted) && let Some(true) = (verdict) {
        return false;
    };
    (no_globs
        || walk_allowed_entry(
            &(((*opts).globs).as_slice()),
            glob_parent,
            leaf,
            walk_EntryKind::File,
            &mut (*glob_scratch),
        ))
}

// apps/bgrep/walk/ignore.blood:715
pub fn open_bytes(mut path: &[u8], mut flags: i32) -> Result<std_os_Fd, Errno> {
    Ok({
        let mut cwd: std_os_DirFd = std_os_DirFd_from_raw(sys::AT_FDCWD);
        let mut res: Result<std_os_Fd, i32> = match (|| -> Result<_, Errno> {
            Ok({ Ok(((cwd).open_at_bytes(path, (flags | sys::O_CLOEXEC), 0u32))?) })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => Err(code),
        };
        let _: i32 = std_os_DirFd_into_raw(cwd.clone());
        match res.clone() {
            Ok(fd) => fd.clone(),
            Err(code) => return Err(Errno { code: code }),
        }
    })
}

// apps/bgrep/walk/ignore.blood:728
pub fn open_read_bytes(mut path: &[u8]) -> Result<std_os_Fd, Errno> {
    Ok({ (open_bytes(path, sys::O_RDONLY))? })
}

// apps/bgrep/walk/ignore.blood:734
pub fn stat_at_bytes(mut path: &[u8], mut flags: i32) -> Result<std_sys_CStat, Errno> {
    Ok({
        if (std_os_target_os() == 2u8) {
            let mut st: std_sys_CStat = std_sys_zero_stat();
            (std_sys_win_stat(String::from_utf8_lossy(path).into_owned(), &mut (st)))?;
            return Ok(st);
        };
        let mut cwd: std_os_DirFd = std_os_DirFd_from_raw(sys::AT_FDCWD);
        let mut res: Result<std_sys_CStat, i32> =
            match (|| -> Result<_, Errno> { Ok({ Ok(((cwd).fstatat_bytes(path, flags))?) }) })() {
                Ok(value) => value,
                Err(Errno { code: code }) => Err(code),
            };
        let _: i32 = std_os_DirFd_into_raw(cwd.clone());
        match res.clone() {
            Ok(s) => s,
            Err(code) => return Err(Errno { code: code }),
        }
    })
}

// apps/bgrep/walk/ignore.blood:752
pub fn stat_root_mode_bytes(mut path: &[u8]) -> Result<u16, Errno> {
    Ok({
        let mut st: std_sys_CStat = (stat_at_bytes(path, 0i32))?;
        std_sys_stat_mode(st)
    })
}

// apps/bgrep/walk/ignore.blood:758
pub fn path_dev_ino_bytes(mut path: &[u8]) -> Option<DevIno> {
    match (|| -> Result<_, Errno> {
        Ok({
            let mut st: std_sys_CStat = (stat_at_bytes(path, sys::AT_SYMLINK_NOFOLLOW))?;
            Some(DevIno {
                dev: std_sys_stat_dev(st),
                ino: std_sys_stat_ino(st),
            })
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => None,
    }
}

// apps/bgrep/walk/ignore.blood:768
pub fn parent_path_bytes(mut p: &[u8]) -> Option<Bytes> {
    if (std_os_target_os() == 2u8) {
        let mut flavor: std_path_PathFlavor = std_path_host_flavor();
        match (|| -> Result<_, NotFound> {
            Ok({
                Some(
                    std_path_parent_in(flavor, path_lossy(p))
                        .ok_or(NotFound {})?
                        .into_bytes(),
                )
            })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => None,
        }
    } else {
        let mut end: usize = p.len();
        while (end > 0) && ((p)[(end - 1usize)] == 47u8) {
            end -= 1usize;
        }
        if (end == 0) {
            return None;
        };
        let mut i: usize = end;
        while (i > 0) && ((p)[(i - 1usize)] != 47u8) {
            i -= 1usize;
        }
        if (i == 0) {
            return None;
        };
        let mut hi: usize = i;
        while (hi > 1usize) && ((p)[(hi - 1usize)] == 47u8) {
            hi -= 1usize;
        }
        Some(path_bytes(&(&(p)[0..hi])))
    }
}

// apps/bgrep/walk/ignore.blood:788
pub fn path_is_abs_bytes(mut p: &[u8]) -> bool {
    if (std_os_target_os() == 2u8) {
        std_path_is_abs_in(std_path_host_flavor(), path_lossy(p))
    } else {
        ((p.len() > 0) && ((p)[0usize] == 47u8))
    }
}

// apps/bgrep/walk/ignore.blood:798
pub fn cwd_path_bytes() -> Option<Bytes> {
    match (|| -> Result<_, IoError> { Ok({ Some(std_sys_Fs_resolve(".")?.into_bytes()) }) })() {
        Ok(value) => value,
        Err(IoError { .. }) => None,
    }
}
