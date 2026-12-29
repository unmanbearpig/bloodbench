// Ported from pkg/walk/raw_walk.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/raw_walk.blood:7
pub const RAW_DIRENT_CHUNK: usize = 131_072usize;

// pkg/walk/raw_walk.blood:9
pub const RAW_BULK_CHUNK: usize = 32_768usize;

// pkg/walk/raw_walk.blood:12
#[derive(Clone, Debug, PartialEq)]
pub struct RawOptions {
    pub roots: Vec<Bytes>,
    pub hidden: bool,
    pub no_ignore: bool,
    pub gitignore: GitIgnorePolicy,
    pub max_depth: Option<usize>,
    pub excludes: Vec<Glob>,
    pub enter_git: bool,
    pub sorted: bool,
    pub global_ignore: Option<String>,
    pub tool: ToolIgnore,
    pub ignore: IgnoreOptions,
    pub one_file_system: bool,
}

// pkg/walk/raw_walk.blood:33
pub fn RawOptions_new(mut roots: &Vec<Bytes>) -> RawOptions {
    RawOptions {
        roots: (*roots).clone(),
        hidden: false,
        no_ignore: false,
        gitignore: GitIgnorePolicy::RepoOnly,
        max_depth: None,
        excludes: vec![],
        enter_git: false,
        sorted: true,
        global_ignore: None,
        tool: ToolIgnore::Rgignore,
        ignore: IgnoreOptions_default(),
        one_file_system: false,
    }
}

// pkg/walk/raw_walk.blood:35
pub fn RawOptions_from_strs(mut roots: &Vec<String>) -> RawOptions {
    let mut raw: Vec<Bytes> = Vec::<Bytes>::with_capacity((*roots).len());
    for i in 0..(*roots).len() {
        (raw).push(raw_bytes_from_str(&((*roots)[i])));
    }
    RawOptions {
        roots: raw.clone(),
        hidden: false,
        no_ignore: false,
        gitignore: GitIgnorePolicy::RepoOnly,
        max_depth: None,
        excludes: vec![],
        enter_git: false,
        sorted: true,
        global_ignore: None,
        tool: ToolIgnore::Rgignore,
        ignore: IgnoreOptions_default(),
        one_file_system: false,
    }
}

// pkg/walk/raw_walk.blood:42
#[derive(Clone, Debug, PartialEq)]
pub struct RawEntry {
    pub path: Bytes,
    pub rel: Bytes,
    pub name: Bytes,
    pub kind: std_sys_FileKind,
    pub depth: usize,
}

// pkg/walk/raw_walk.blood:50
#[derive(Clone, Debug, PartialEq)]
pub struct RawWalk {
    pub opts: RawOptions,
    pub ig: Ignore,
    pub core: WalkCore,
    pub root_at: usize,
    pub bad: Option<String>,
    pub errors: Vec<String>,
    pub repo: bool,
}

// pkg/walk/raw_walk.blood:60
pub fn RawWalk_new(mut opts: &RawOptions) -> RawWalk {
    RawWalk {
        opts: (*opts).clone(),
        ig: Ignore_empty(),
        core: new_walk_core(),
        root_at: 0usize,
        bad: None,
        errors: Vec::<String>::new(),
        repo: false,
    }
}

// pkg/walk/raw_walk.blood:68
pub fn RawWalk_all_errors(mut w: &RawWalk) -> &[String] {
    ((*w).errors).as_slice()
}

// pkg/walk/raw_walk.blood:71
pub fn dir_dev(mut fd: &std_os_DirFd) -> Option<usize> {
    match (|| -> Result<_, Errno> {
        Ok({
            let mut st: std_sys_CStat = (((*fd).borrow()).fstat())?;
            Some(std_sys_stat_dev(st))
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => None,
    }
}

// pkg/walk/raw_walk.blood:80
pub fn root_dev_of(mut path: &[u8]) -> usize {
    if (path.len() == 0usize) {
        return 0usize;
    };
    let mut cwd: std_os_DirFd = std_os_DirFd_from_raw(sys::AT_FDCWD);
    let mut res: Result<std_sys_CStat, i32> =
        match (|| -> Result<_, Errno> { Ok({ Ok(((cwd).fstatat_bytes(path, 0i32))?) }) })() {
            Ok(value) => value,
            Err(Errno { code: code }) => Err(code),
        };
    let _: i32 = std_os_DirFd_into_raw(cwd.clone());
    match res.clone() {
        Ok(st) => std_sys_stat_dev(st),
        Err(_) => 0usize,
    }
}

// pkg/walk/raw_walk.blood:89
pub fn new_cstr(mut s: &str) -> Bytes {
    let mut out: Bytes = Vec::<u8>::with_capacity(((*s).len() + 1usize));
    (out).extend_from_slice((s).as_bytes());
    (out).push(0u8);
    out.clone()
}

// pkg/walk/raw_walk.blood:97
pub fn join_path_cstr_in(
    mut flavor: std_path_PathFlavor,
    mut parent_cstr: &Bytes,
    mut leaf: &[u8],
) -> Bytes {
    let mut plen: usize = if ((*parent_cstr).len() > 0usize) {
        ((*parent_cstr).len() - 1usize)
    } else {
        0usize
    };
    let mut pview: &[u8] = (&((*parent_cstr).as_slice())[0..plen]);
    let mut bare_drive: bool = ((((matches!(flavor, std_path_PathFlavor::Windows))
        && (plen == 2usize))
        && std_text_is_ascii_alpha((pview)[0usize]))
        && ((pview)[1usize] == 58u8));
    let mut need_sep: bool = (((plen > 0usize) && !(bare_drive))
        && !(std_path_is_sep_in(flavor, (pview)[(plen - 1usize)])));
    let mut sep: u8 = match flavor {
        std_path_PathFlavor::Posix => 47u8,
        std_path_PathFlavor::Windows => 92u8,
    };
    let mut out: Bytes =
        Vec::<u8>::with_capacity(((plen + leaf.len()) + (if need_sep { 2usize } else { 1usize })));
    if (plen > 0usize) {
        (out).extend_from_slice(pview);
    };
    if need_sep {
        (out).push(sep);
    };
    (out).extend_from_slice(leaf);
    (out).push(0u8);
    out.clone()
}

// pkg/walk/raw_walk.blood:113
pub fn join_path_cstr(mut parent_cstr: &Bytes, mut leaf: &[u8]) -> Bytes {
    join_path_cstr_in(std_path_host_flavor(), &(*parent_cstr), leaf)
}

// pkg/walk/raw_walk.blood:119
pub fn open_dir_under_opt(
    mut root_dir: &std_os_DirFd,
    mut path_cstr: &Bytes,
    mut rel_off: u32,
    mut follow: bool,
) -> Result<std_os_DirFd, Errno> {
    Ok({
        let mut flen: usize = if ((*path_cstr).len() > 0usize) {
            ((*path_cstr).len() - 1usize)
        } else {
            0usize
        };
        let mut ro: usize = (rel_off as usize);
        if (ro >= flen) {
            return Ok(((*root_dir).open_dir_at(".".to_owned()))?);
        };
        let mut fast_lim: usize = if std_os_linux() { 3500usize } else { 900usize };
        if ((flen - ro) < fast_lim) {
            return Ok(if follow {
                ((*root_dir).open_dir_at_in(&(*path_cstr), ro, (flen - ro)))?
            } else {
                ((*root_dir).open_dir_at_nofollow_in(&(*path_cstr), ro, (flen - ro)))?
            });
        };
        (std_os_DirFd_open_path_bytes(&(&((*path_cstr).as_slice())[0..flen]), follow))?
    })
}

// pkg/walk/raw_walk.blood:135
pub fn open_dir_under(
    mut root_dir: &std_os_DirFd,
    mut path_cstr: &Bytes,
    mut rel_off: u32,
) -> Result<std_os_DirFd, Errno> {
    Ok({ (open_dir_under_opt(&(*root_dir), &(*path_cstr), rel_off, false))? })
}

// pkg/walk/raw_walk.blood:139
pub fn raw_stat_at(mut path: &[u8], mut follow: bool) -> Result<std_sys_Stat, IoError> {
    Ok({
        if (path.len() == 0usize) {
            return Err(std_sys_io_of(sys::ENOENT, ""));
        };
        if (std_bytes_find_byte(&(path), 0usize, path.len(), 0u8) < path.len()) {
            return Err(std_sys_io_of(sys::EINVAL, &(lossy_path_bytes(path))));
        };
        let mut flags: i32 = if follow {
            0i32
        } else {
            sys::AT_SYMLINK_NOFOLLOW
        };
        let mut cwd: std_os_DirFd = std_os_DirFd_from_raw(sys::AT_FDCWD);
        let mut res: Result<std_sys_CStat, i32> =
            match (|| -> Result<_, Errno> { Ok({ Ok(((cwd).fstatat_bytes(path, flags))?) }) })() {
                Ok(value) => value,
                Err(Errno { code: code }) => Err(code),
            };
        let _: i32 = std_os_DirFd_into_raw(cwd.clone());
        match res.clone() {
            Ok(st) => std_sys_stat_meta(st),
            Err(code) => return Err(std_sys_io_of(code, &(lossy_path_bytes(path)))),
        }
    })
}

// pkg/walk/raw_walk.blood:150
pub fn raw_root_stat(mut root: &[u8]) -> Result<std_sys_Stat, IoError> {
    Ok({ (raw_stat_at(root, true))? })
}

// pkg/walk/raw_walk.blood:155
#[inline]
pub fn resolve_dirent_kind(
    mut dir: &std_os_DirFd,
    mut dent_buf: &Bytes,
    mut ent: &RawDirent,
    mut st: &mut std_sys_CStat,
) -> std_sys_FileKind {
    if ((*ent).dtype == 8u8) {
        return std_sys_FileKind::File;
    };
    if ((*ent).dtype == 4u8) {
        return std_sys_FileKind::Dir;
    };
    if ((*ent).dtype == 10u8) {
        return std_sys_FileKind::Symlink;
    };
    if ((*ent).dtype != 0u8) {
        return std_sys_FileKind::Other;
    };
    let mut ok: bool = match (|| -> Result<_, Errno> {
        Ok({
            ((*dir).fstatat_in(
                &(*dent_buf),
                (*ent).name_off,
                (*ent).name_len,
                &mut (*st),
                sys::AT_SYMLINK_NOFOLLOW,
            ))?;
            true
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => false,
    };
    if ok {
        (std_sys_stat_meta((*st))).kind
    } else {
        std_sys_FileKind::Other
    }
}

// pkg/walk/raw_walk.blood:166
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct RawListConfig {
    pub scan_ignore_dots: bool,
    pub sort_entries: bool,
    pub files_and_dirs_only: bool,
    pub drop_hidden: bool,
    pub drop_hidden_dirs: bool,
    pub nul_terminate: bool,
    pub filter_files: bool,
    pub follow: bool,
    pub want_meta: bool,
}

// pkg/walk/raw_walk.blood:185
#[inline]
pub fn list_entry_kept(
    mut cfg: RawListConfig,
    mut keep_file: &dyn Fn(&[u8]) -> bool,
    mut leaf: &[u8],
    mut kind: std_sys_FileKind,
    mut is_hidden: bool,
) -> bool {
    if cfg.files_and_dirs_only
        && !(matches!(kind, std_sys_FileKind::File))
        && !(matches!(kind, std_sys_FileKind::Dir))
        && !(cfg.follow && (matches!(kind, std_sys_FileKind::Symlink)))
    {
        return false;
    };
    if is_hidden && cfg.drop_hidden_dirs && (matches!(kind, std_sys_FileKind::Dir)) {
        return false;
    };
    if cfg.filter_files && (matches!(kind, std_sys_FileKind::File)) && !(keep_file(leaf)) {
        return false;
    };
    true
}

// pkg/walk/raw_walk.blood:195
#[inline]
pub fn list_push(
    mut names: &mut Bytes,
    mut items: &mut Vec<RawDirItem>,
    mut leaf: &[u8],
    mut kind: std_sys_FileKind,
    mut hidden: bool,
    mut ino: usize,
    mut meta: BulkMeta,
    mut nul_terminate: bool,
) -> Result<(), Errno> {
    Ok({
        let mut off: usize = (*names).len();
        if ((off > 0xffff_fffeusize) || (leaf.len() > 0xffff_fffeusize)) {
            return Err(Errno { code: sys::ENOMEM });
        };
        (*names).extend_from_slice(leaf);
        if nul_terminate {
            (*names).push(0u8);
        };
        (*items).push(RawDirItem {
            off: (off as u32),
            len: (leaf.len() as u32),
            kind: kind,
            hidden: hidden,
            ino: ino,
            meta: meta,
        });
    })
}

// pkg/walk/raw_walk.blood:206
pub fn list_dir_linux_chunk(
    mut dir: &std_os_DirFd,
    mut cfg: RawListConfig,
    mut keep_file: &dyn Fn(&[u8]) -> bool,
    mut dent_buf: &Bytes,
    mut filled: usize,
    mut st: &mut std_sys_CStat,
    mut dm: &mut DirMeta,
    mut names: &mut Bytes,
    mut items: &mut Vec<RawDirItem>,
) -> Result<(), Errno> {
    Ok({
        if (filled > (*dent_buf).len()) {
            return Err(Errno { code: sys::EINVAL });
        };
        let mut dv: &[u8] = (&(*dent_buf)[0usize..filled]);
        (*names).reserve(filled);
        (*items).reserve(((filled / 24usize) + 1usize));
        let mut at: usize = 0usize;
        while (at < filled) {
            if ((filled - at) < 21usize) {
                return Err(Errno { code: sys::EINVAL });
            };
            let mut rl: usize = (std_bytes_load_u16_le(dv, (at + 16usize)) as usize);
            if ((rl < 21usize) || (rl > (filled - at))) {
                return Err(Errno { code: sys::EINVAL });
            };
            let mut na: usize = (at + 19usize);
            let mut re: usize = (at + rl);
            let mut is_dot: bool = ((dv)[na] == 46u8);
            if is_dot
                && (((dv)[(na + 1usize)] == 0u8)
                    || ((((dv)[(na + 1usize)] == 46u8) && ((na + 2usize) < re))
                        && ((dv)[(na + 2usize)] == 0u8)))
            {
                at = re;
                continue;
            };
            let mut ne: usize = std_bytes_find_byte(&(dv), na, re, 0u8);
            if ((ne <= na) || (ne >= re)) {
                return Err(Errno { code: sys::EINVAL });
            };
            let mut nl: usize = (ne - na);
            let mut dt: u8 = (dv)[(at + 18usize)];
            let mut leaf: &[u8] = (&(dv)[na..ne]);
            let mut kind_known: bool = false;
            let mut kind: std_sys_FileKind = std_sys_FileKind::Other;
            if is_dot && cfg.scan_ignore_dots {
                if (nl == 4usize) && std_bytes_eq(leaf, b".git") {
                    kind = resolve_dirent_kind(
                        &(*dir),
                        &(*dent_buf),
                        &(RawDirent {
                            name_off: na,
                            name_len: nl,
                            dtype: dt,
                            ..Default::default()
                        }),
                        &mut (*st),
                    );
                    kind_known = true;
                    if !(matches!(kind, std_sys_FileKind::Other)) {
                        (*dm).local_git = Some(kind);
                    };
                } else {
                    record_dot_entry(leaf, std_sys_FileKind::Other, &mut (*dm));
                };
            };
            if is_dot && cfg.drop_hidden {
                at = re;
                continue;
            };
            if !(kind_known) {
                kind = if (dt == 8u8) {
                    std_sys_FileKind::File
                } else if (dt == 4u8) {
                    std_sys_FileKind::Dir
                } else if (dt == 10u8) {
                    std_sys_FileKind::Symlink
                } else if (dt != 0u8) {
                    std_sys_FileKind::Other
                } else {
                    resolve_dirent_kind(
                        &(*dir),
                        &(*dent_buf),
                        &(RawDirent {
                            name_off: na,
                            name_len: nl,
                            dtype: 0u8,
                            ..Default::default()
                        }),
                        &mut (*st),
                    )
                };
            };
            if list_entry_kept(cfg, &(*keep_file), leaf, kind, is_dot) {
                (list_push(
                    &mut (*names),
                    &mut (*items),
                    leaf,
                    kind,
                    false,
                    std_bytes_load_u64_le(dv, at),
                    BulkMeta_none(),
                    cfg.nul_terminate,
                ))?;
            };
            at = re;
        }
    })
}

// pkg/walk/raw_walk.blood:249
pub fn list_dir_cursor(
    mut dir: &std_os_DirFd,
    mut cfg: RawListConfig,
    mut keep_file: &dyn Fn(&[u8]) -> bool,
    mut dent_buf: &mut Bytes,
    mut names: &mut Bytes,
    mut items: &mut Vec<RawDirItem>,
) -> Result<DirMeta, Errno> {
    Ok({
        let mut dm: DirMeta = DirMeta {
            local_git: None,
            has_gitignore: false,
            has_ignore: false,
            has_rgignore: false,
            has_fdignore: false,
        };
        let mut st: std_sys_CStat = std_sys_zero_stat();
        let mut cur: std_os_DirCursor = std_os_DirCursor_new();
        while ((cur).read_chunk((*dir).clone(), &mut (*dent_buf), RAW_DIRENT_CHUNK))? {
            if std_os_linux() && !(cfg.follow) {
                (list_dir_linux_chunk(
                    &(*dir),
                    cfg,
                    &(*keep_file),
                    &(*dent_buf),
                    (cur).chunk_bytes(),
                    &mut (st),
                    &mut (dm),
                    &mut (*names),
                    &mut (*items),
                ))?;
                continue;
            };
            let mut dv: &[u8] = (*dent_buf).as_slice();
            while let Some(ent) = (((cur).next_in_chunk(&(*dent_buf)))?) {
                let mut nend: usize = (ent.name_off + ent.name_len);
                let mut is_dot: bool = ((dv)[ent.name_off] == 46u8);
                let mut is_hidden: bool = (is_dot || ent.hidden);
                let mut kind_known: bool = false;
                let mut kind: std_sys_FileKind = std_sys_FileKind::Other;
                if is_dot && cfg.scan_ignore_dots {
                    let mut leaf: &[u8] = (&(dv)[ent.name_off..nend]);
                    if (ent.name_len == 4usize) && std_bytes_eq(leaf, b".git") {
                        kind = resolve_dirent_kind(&(*dir), &(*dent_buf), &(ent), &mut (st));
                        kind_known = true;
                        if !(matches!(kind, std_sys_FileKind::Other)) {
                            dm.local_git = Some(kind);
                        };
                    } else {
                        record_dot_entry(leaf, std_sys_FileKind::Other, &mut (dm));
                    };
                };
                if is_hidden && cfg.drop_hidden && !(cfg.follow) {
                    continue;
                };
                if !(kind_known) {
                    kind = resolve_dirent_kind(&(*dir), &(*dent_buf), &(ent), &mut (st));
                };
                if cfg.follow && (matches!(kind, std_sys_FileKind::Symlink)) {
                    let mut ok_f: bool = match (|| -> Result<_, Errno> {
                        Ok({
                            ((*dir).fstatat_in(
                                &(*dent_buf),
                                ent.name_off,
                                ent.name_len,
                                &mut (st),
                                0i32,
                            ))?;
                            true
                        })
                    })() {
                        Ok(value) => value,
                        Err(Errno { .. }) => false,
                    };
                    if ok_f {
                        kind = (std_sys_stat_meta(st)).kind;
                    };
                };
                let mut leaf: &[u8] = (&(dv)[ent.name_off..nend]);
                if !(list_entry_kept(cfg, &(*keep_file), leaf, kind, is_hidden)) {
                    continue;
                };
                (list_push(
                    &mut (*names),
                    &mut (*items),
                    leaf,
                    kind,
                    ent.hidden,
                    ent.ino,
                    BulkMeta_none(),
                    cfg.nul_terminate,
                ))?;
            }
        }
        dm
    })
}

// pkg/walk/raw_walk.blood:299
pub fn list_dir_bulk(
    mut dir: &std_os_DirFd,
    mut cfg: RawListConfig,
    mut keep_file: &dyn Fn(&[u8]) -> bool,
    mut first: i32,
    mut dent_buf: &mut Bytes,
    mut names: &mut Bytes,
    mut items: &mut Vec<RawDirItem>,
) -> Result<DirMeta, Errno> {
    Ok({
        let mut dm: DirMeta = DirMeta {
            local_git: None,
            has_gitignore: false,
            has_ignore: false,
            has_rgignore: false,
            has_fdignore: false,
        };
        let mut st: std_sys_CStat = std_sys_zero_stat();
        let mut count: i32 = first;
        {
            loop {
                if (count <= 0) {
                    break;
                };
                let mut raw: &[u8] = (*dent_buf).as_slice();
                let mut rec_at: usize = 0usize;
                for _idx in 0..(count as usize) {
                    let mut parsed: BulkRec = bulk_decode_rec(raw, rec_at, 0usize);
                    match parsed {
                        BulkRec::Truncated => return Err(Errno { code: sys::EINVAL }),
                        BulkRec::DotSkip { rec_end: rec_end } => rec_at = rec_end,
                        BulkRec::Malformed { rec_end: rec_end } => rec_at = rec_end,
                        BulkRec::Entry {
                            rec_end: rec_end,
                            noff: noff,
                            raw_len: raw_len,
                            entry_err: entry_err,
                            ret_cmn: ret_cmn,
                            has_objtype: has_objtype,
                            objtype: objtype,
                            has_mode: has_mode,
                            mode: mode,
                            ret_file: ret_file,
                            ino: ino,
                            dsize: dsize,
                            asize: asize,
                            mtime_ns: mtime_ns,
                            ..
                        } => {
                            rec_at = rec_end;
                            let mut leaf: &[u8] = (&(raw)[noff..(noff + raw_len)]);
                            let mut has_kind: bool = (has_objtype && (objtype != 0u32));
                            let mut kind: std_sys_FileKind = if has_kind {
                                darwin_objtype_kind(objtype)
                            } else if has_mode {
                                darwin_mode_kind(mode)
                            } else {
                                std_sys_FileKind::Other
                            };
                            let mut file_attrs_ok: bool =
                                ((!(matches!(kind, std_sys_FileKind::File))
                                    && !(matches!(kind, std_sys_FileKind::Symlink)))
                                    || ((ret_file & DARWIN_FILE_ATTRS_REQUIRED)
                                        == DARWIN_FILE_ATTRS_REQUIRED));
                            let mut complete: bool = (((((entry_err == 0) && has_kind)
                                && has_mode)
                                && ((ret_cmn & DARWIN_ATTR_CMN_MODTIME) != 0u32))
                                && file_attrs_ok);
                            let mut meta: BulkMeta = BulkMeta {
                                present: complete,
                                size: asize,
                                disk: dsize,
                                mtime_ns: mtime_ns,
                                mode: if complete {
                                    darwin_mode_with_ifmt(mode, objtype)
                                } else {
                                    0u16
                                },
                            };
                            if !(complete) {
                                let mut stat_ok: bool = match (|| -> Result<_, Errno> {
                                    Ok({
                                        ((*dir).fstatat_in(
                                            &(*dent_buf),
                                            noff,
                                            raw_len,
                                            &mut (st),
                                            sys::AT_SYMLINK_NOFOLLOW,
                                        ))?;
                                        true
                                    })
                                })() {
                                    Ok(value) => value,
                                    Err(Errno { .. }) => false,
                                };
                                if stat_ok {
                                    let mut sm: std_sys_Stat = std_sys_stat_meta(st);
                                    let mut blocks: i64 = std_sys_stat_blocks(st);
                                    let mut disk: usize = if (blocks > 0i64) {
                                        let mut bu: usize = (blocks as usize);
                                        if (bu > (usize::MAX / 512usize)) {
                                            usize::MAX
                                        } else {
                                            (bu * 512usize)
                                        }
                                    } else {
                                        0usize
                                    };
                                    kind = sm.kind;
                                    meta = BulkMeta {
                                        present: true,
                                        size: if let std_sys_FileKind::Dir = (kind) {
                                            0usize
                                        } else {
                                            sm.len
                                        },
                                        disk: disk,
                                        mtime_ns: sm.modified.ns,
                                        mode: sm.mode,
                                    };
                                };
                            };
                            let mut is_dot: bool = ((leaf.len() > 0usize) && ((leaf)[0] == 46u8));
                            if is_dot && cfg.scan_ignore_dots {
                                if (leaf.len() == 4usize) && std_bytes_eq(leaf, b".git") {
                                    if !(matches!(kind, std_sys_FileKind::Other)) {
                                        dm.local_git = Some(kind);
                                    };
                                } else {
                                    record_dot_entry(leaf, std_sys_FileKind::Other, &mut (dm));
                                };
                            };
                            if is_dot && cfg.drop_hidden && !(cfg.follow) {
                                continue;
                            };
                            if !(list_entry_kept(cfg, &(*keep_file), leaf, kind, is_dot)) {
                                continue;
                            };
                            (list_push(
                                &mut (*names),
                                &mut (*items),
                                leaf,
                                kind,
                                is_dot,
                                ino,
                                meta,
                                cfg.nul_terminate,
                            ))?;
                        }
                    };
                }
                count = (bulk_read_dir_chunk(
                    &(*dir),
                    BulkWant::Metadata,
                    &mut (*dent_buf),
                    RAW_BULK_CHUNK,
                ))?;
            }
        };
        dm
    })
}

// pkg/walk/raw_walk.blood:396
pub fn list_dir_raw(
    mut dir: &std_os_DirFd,
    mut cfg: RawListConfig,
    mut keep_file: &dyn Fn(&[u8]) -> bool,
    mut dent_buf: &mut Bytes,
    mut names: &mut Bytes,
    mut items: &mut Vec<RawDirItem>,
) -> Result<DirMeta, Errno> {
    Ok({
        (*names).clear();
        (*items).clear();
        let mut dm: DirMeta = DirMeta {
            local_git: None,
            has_gitignore: false,
            has_ignore: false,
            has_rgignore: false,
            has_fdignore: false,
        };
        let mut took_bulk: bool = false;
        if cfg.want_meta && !(cfg.follow) && (std_os_target_os() == 1u8) {
            match (bulk_try_first_chunk(
                &(*dir),
                BulkWant::Metadata,
                &mut (*dent_buf),
                RAW_BULK_CHUNK,
            ))? {
                BulkFirst::Unsupported => (),
                BulkFirst::Count { value: n } => {
                    dm = (list_dir_bulk(
                        &(*dir),
                        cfg,
                        &(*keep_file),
                        n,
                        &mut (*dent_buf),
                        &mut (*names),
                        &mut (*items),
                    ))?;
                    took_bulk = true;
                }
            };
        };
        if !(took_bulk) {
            dm = (list_dir_cursor(
                &(*dir),
                cfg,
                &(*keep_file),
                &mut (*dent_buf),
                &mut (*names),
                &mut (*items),
            ))?;
        };
        if cfg.sort_entries && ((*items).len() > 1usize) {
            sort_raw_items(&((*names).as_slice()), &mut (*items));
        };
        dm
    })
}

// pkg/walk/raw_walk.blood:423
pub fn read_fd_bounded_ignore(mut fd: &std_os_Fd) -> Result<Option<Bytes>, Errno> {
    Ok({
        let mut st: std_sys_Stat = std_sys_stat_meta(((*fd).fstat())?);
        if let std_sys_FileKind::Dir = (st.kind) {
            return Err(Errno { code: sys::EISDIR });
        };
        if !(matches!(st.kind, std_sys_FileKind::File)) {
            return Ok(None);
        };
        if (st.len > MAX_IGNORE_FILE_BYTES) {
            return Ok(None);
        };
        let mut cap: usize = if (st.len > 0usize) && (st.len < MAX_IGNORE_FILE_BYTES) {
            (st.len + 1usize)
        } else {
            1024usize
        };
        let mut data: Bytes = Vec::<u8>::with_capacity(cap);
        {
            loop {
                let mut rem: usize = (MAX_IGNORE_FILE_BYTES - (data).len());
                let mut chunk: usize = if (rem < 65_536usize) {
                    (rem + 1usize)
                } else {
                    65_536usize
                };
                let mut got: usize = ((data).read_from_fd((*fd).clone(), chunk))?;
                if (got == 0usize) {
                    break;
                };
                if ((data).len() > MAX_IGNORE_FILE_BYTES) {
                    return Ok(None);
                };
            }
        };
        Some(data.clone())
    })
}

// pkg/walk/raw_walk.blood:442
pub fn errno_to_read_res(mut code: i32, mut optional: bool, mut quiet_dir: bool) -> ReadFileRes {
    if quiet_dir && (code == sys::EISDIR) {
        return ReadFileRes::Skip;
    };
    if optional && (((code == sys::ENOENT) || (code == sys::ENOTDIR)) || (code == sys::EACCES)) {
        ReadFileRes::Skip
    } else {
        ReadFileRes::Err
    }
}

// pkg/walk/raw_walk.blood:447
pub fn read_at_res(
    mut dir: &std_os_DirFd,
    mut name: &[u8],
    mut optional: bool,
    mut quiet_dir: bool,
) -> ReadFileRes {
    match (|| -> Result<_, Errno> {
        Ok({
            let mut fd: std_os_Fd =
                ((*dir).open_at_bytes(name, (sys::O_RDONLY | sys::O_NONBLOCK), 0u32))?;
            defer!(std_os_close_quiet(fd.clone()));
            match (read_fd_bounded_ignore(&(fd)))? {
                Some(data) => ReadFileRes::Ok { data: data.clone() },
                None => ReadFileRes::Skip,
            }
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => errno_to_read_res(code, optional, quiet_dir),
    }
}

// pkg/walk/raw_walk.blood:462
pub fn read_ignore_path_bytes(mut path: &[u8]) -> Result<Option<Bytes>, Errno> {
    Ok({
        if (path.len() == 0usize) {
            return Err(Errno { code: sys::ENOENT });
        };
        if (std_bytes_find_byte(&(path), 0usize, path.len(), 0u8) < path.len()) {
            return Err(Errno { code: sys::EINVAL });
        };
        let mut cwd: std_os_DirFd = std_os_DirFd_from_raw(sys::AT_FDCWD);
        let mut opened: Result<std_os_Fd, i32> = match (|| -> Result<_, Errno> {
            Ok({ Ok(((cwd).open_at_bytes(path, (sys::O_RDONLY | sys::O_NONBLOCK), 0u32))?) })
        })() {
            Ok(value) => value,
            Err(Errno { code: code }) => Err(code),
        };
        let _: i32 = std_os_DirFd_into_raw(cwd.clone());
        match opened.clone() {
            Ok(fd) => {
                defer!(std_os_close_quiet(fd.clone()));
                (read_fd_bounded_ignore(&(fd)))?
            }
            Err(code) => return Err(Errno { code: code }),
        }
    })
}

// pkg/walk/raw_walk.blood:478
pub fn raw_read_file_res(mut path: &[u8], mut optional: bool, mut quiet_dir: bool) -> ReadFileRes {
    match (|| -> Result<_, Errno> {
        Ok({
            match (read_ignore_path_bytes(path))? {
                Some(data) => ReadFileRes::Ok { data: data.clone() },
                None => ReadFileRes::Skip,
            }
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: code }) => errno_to_read_res(code, optional, quiet_dir),
    }
}

// pkg/walk/raw_walk.blood:487
pub fn raw_read_text_quiet(mut path: &[u8]) -> Option<String> {
    match raw_read_file_res(path, true, true) {
        ReadFileRes::Ok { data: data } => {
            match (|| -> Result<_, Malformed> { Ok({ Some((utf8(&(data)))?) }) })() {
                Ok(value) => value,
                Err(Malformed { .. }) => None,
            }
        }
        _ => None,
    }
}

// pkg/walk/raw_walk.blood:494
pub fn raw_load_gitdir_text_exclude(
    mut ig: &mut Ignore,
    mut repo_dir: &[u8],
    mut ptr_text: &str,
    mut base: &[u8],
    mut bkind: BaseKind,
    mut report_non_utf8: bool,
    mut quiet_dir: bool,
    mut bad: &mut Option<String>,
    mut errors: &mut Vec<String>,
) -> () {
    let (gitdir, common_path) = match gitfile_paths(repo_dir, ptr_text) {
        Some(value) => value.clone(),
        None => return (),
    };
    let mut excl: Bytes = gitfile_exclude_path(
        &((gitdir).as_slice()),
        &(raw_read_text_quiet(&((common_path).as_slice()))),
    );
    apply_read_res_opt(
        &mut (*ig),
        base,
        bkind,
        &(raw_read_file_res(&((excl).as_slice()), true, quiet_dir)),
        Tier::Exclude,
        &((excl).as_slice()),
        report_non_utf8,
        &mut (*bad),
        &mut (*errors),
    );
}

// pkg/walk/raw_walk.blood:503
pub fn raw_load_git_exclude(
    mut ig: &mut Ignore,
    mut dir: &[u8],
    mut base: &[u8],
    mut bkind: BaseKind,
    mut git_kind: std_sys_FileKind,
    mut report_non_utf8: bool,
    mut quiet_dir: bool,
    mut bad: &mut Option<String>,
    mut errors: &mut Vec<String>,
) -> () {
    let mut git_path: Bytes = join_path_bytes(dir, b".git");
    let mut eff: std_sys_FileKind = match git_kind {
        std_sys_FileKind::Symlink => {
            match (|| -> Result<_, IoError> {
                Ok({ ((raw_stat_at(&((git_path).as_slice()), true))?).kind })
            })() {
                Ok(value) => value,
                Err(IoError { .. }) => std_sys_FileKind::Other,
            }
        }
        _ => git_kind,
    };
    if let std_sys_FileKind::Dir = (eff) {
        let mut excl: Bytes = join_path_bytes(&((git_path).as_slice()), b"info/exclude");
        apply_read_res_opt(
            &mut (*ig),
            base,
            bkind,
            &(raw_read_file_res(&((excl).as_slice()), true, quiet_dir)),
            Tier::Exclude,
            &((excl).as_slice()),
            report_non_utf8,
            &mut (*bad),
            &mut (*errors),
        );
    } else if let std_sys_FileKind::File = (eff) {
        if let Some(ptr) = (raw_read_text_quiet(&((git_path).as_slice()))) {
            raw_load_gitdir_text_exclude(
                &mut (*ig),
                dir,
                &(ptr),
                base,
                bkind,
                report_non_utf8,
                quiet_dir,
                &mut (*bad),
                &mut (*errors),
            );
        };
    };
}

// pkg/walk/raw_walk.blood:522
pub fn resolve_raw_dir(mut dir: &[u8]) -> Bytes {
    let mut utf8_end: usize = 0usize;
    let mut i: usize = 0usize;
    while (i < dir.len()) {
        let mut j: usize = i;
        while (j < dir.len()) && ((dir)[j] != 47u8) {
            j = (j + 1usize);
        }
        let mut ok: bool = match (|| -> Result<_, Malformed> {
            Ok({
                (std_bytes_validate_utf8(&(&(dir)[i..j])))?;
                true
            })
        })() {
            Ok(value) => value,
            Err(Malformed { .. }) => false,
        };
        if !(ok) {
            break;
        };
        utf8_end = j;
        while (j < dir.len()) && ((dir)[j] == 47u8) {
            j = (j + 1usize);
        }
        i = j;
    }
    if (utf8_end > 0usize)
        && let Some(pfx) = (decode_utf8_line(&(&(dir)[0..utf8_end])))
    {
        let mut resolved: Option<String> =
            match (|| -> Result<_, IoError> { Ok({ Some((std_sys_Fs_resolve(&(pfx)))?) }) })() {
                Ok(value) => value,
                Err(IoError { .. }) => None,
            };
        if let Some(r) = (resolved.clone()) {
            if (utf8_end == dir.len()) {
                return raw_bytes_from_str(&(r));
            };
            let mut joined: Bytes =
                Vec::<u8>::with_capacity(((r.len() + (dir.len() - utf8_end)) + 1usize));
            (joined).extend_from_slice((r).as_bytes());
            if ((dir)[utf8_end] != 47u8)
                && ((r.len() == 0usize) || ((r).as_bytes()[(r.len() - 1usize)] != b'/'))
            {
                (joined).push(47u8);
            };
            (joined).extend_from_slice(&(&(dir)[utf8_end..dir.len()]));
            return normalize_raw_path(&((joined).as_slice()));
        };
    };
    if (dir.len() > 0usize) && ((dir)[0usize] == 47u8) {
        return normalize_raw_path(dir);
    };
    let mut cwd_opt: Option<String> =
        match (|| -> Result<_, IoError> { Ok({ Some((std_sys_Fs_resolve("."))?) }) })() {
            Ok(value) => value,
            Err(IoError { .. }) => None,
        };
    if let Some(cwd) = (cwd_opt.clone())
        && (cwd.len() > 0usize)
    {
        let mut joined: Bytes = join_path_bytes((cwd).as_bytes(), dir);
        return normalize_raw_path(&((joined).as_slice()));
    };
    normalize_raw_path(dir)
}

// pkg/walk/raw_walk.blood:554
pub fn raw_ensure_global_ignore(
    mut global_ig: &mut Ignore,
    mut global_loaded: &mut bool,
    mut global_ignore: &Option<String>,
) -> () {
    if (*global_loaded) {
        return ();
    };
    (*global_loaded) = true;
    if let Some(p) = ((*global_ignore).clone())
        && (p.len() > 0usize)
    {
        let mut raw_opt: Option<Bytes> = match (|| -> Result<_, Errno> {
            Ok({ (read_ignore_path_bytes((p).as_bytes()))? })
        })() {
            Ok(value) => value,
            Err(Errno { .. }) => read_bytes_quiet(&(p)),
        };
        if let Some(raw) = (raw_opt.clone()) {
            Ignore_add_bytes_tiered_raw(
                &mut (*global_ig),
                b"",
                BaseKind::UnderRoot,
                &((raw).as_slice()),
                Tier::Global,
            );
        };
    };
}

// pkg/walk/raw_walk.blood:564
pub fn raw_load_root_ignores_into(
    mut ig: &mut Ignore,
    mut global_ig: &mut Ignore,
    mut global_loaded: &mut bool,
    mut repo: &mut bool,
    mut dir: &[u8],
    mut local_git: Option<std_sys_FileKind>,
    mut policy: GitIgnorePolicy,
    mut global_ignore: &Option<String>,
    mut eager_global: bool,
    mut report_non_utf8: bool,
    mut tool: ToolIgnore,
    mut iopts: IgnoreOptions,
    mut bad: &mut Option<String>,
    mut errors: &mut Vec<String>,
) -> () {
    let mut case_mode: CaseMode = if iopts.ignore_file_case_insensitive {
        CaseMode::Insensitive
    } else {
        CaseMode::Sensitive
    };
    Ignore_set_fold(&mut (*ig), case_mode);
    Ignore_set_fold(&mut (*global_ig), case_mode);
    let mut canon: Bytes = resolve_raw_dir(dir);
    let mut ancestors: Vec<RawAncestor> = collect_ancestors_bytes(&((canon).as_slice()));
    let mut anc_git: Option<(usize, std_sys_FileKind)> = None;
    if (matches!(local_git, None)) && !(matches!(policy, GitIgnorePolicy::Never)) {
        for i in 0..(ancestors).len() {
            let mut probe: Bytes = join_path_bytes(&((((ancestors)[i]).dir).as_slice()), b".git");
            let mut res: Option<std_sys_FileKind> = match (|| -> Result<_, IoError> {
                Ok({ Some(((raw_stat_at(&((probe).as_slice()), false))?).kind) })
            })() {
                Ok(value) => value,
                Err(IoError { .. }) => None,
            };
            if let Some(kind) = (res) {
                anc_git = Some((i, kind));
                break;
            };
        }
    };
    let (is_repo, jobs) =
        plan_root_ignores(dir, &(ancestors), local_git, anc_git, policy, tool, iopts);
    let mut quiet_dir: bool = matches!(tool, ToolIgnore::Rgignore);
    (*repo) = is_repo;
    if ((*repo) || (eager_global && !(matches!(policy, GitIgnorePolicy::Never))))
        && !(iopts.no_ignore_global)
    {
        raw_ensure_global_ignore(&mut (*global_ig), &mut (*global_loaded), &(*global_ignore));
    };
    for job in (jobs).iter().cloned() {
        match job.clone() {
            RootIgnoreJob::GitExclude {
                dir: gd,
                base: base,
                bkind: bkind,
                kind: kind,
            } => raw_load_git_exclude(
                &mut (*ig),
                &((gd).as_slice()),
                &((base).as_slice()),
                bkind,
                kind,
                report_non_utf8,
                quiet_dir,
                &mut (*bad),
                &mut (*errors),
            ),
            RootIgnoreJob::File {
                path: path,
                base: base,
                bkind: bkind,
                tier: tier,
            } => apply_read_res_opt(
                &mut (*ig),
                &((base).as_slice()),
                bkind,
                &(raw_read_file_res(&((path).as_slice()), true, quiet_dir)),
                tier,
                &((path).as_slice()),
                report_non_utf8,
                &mut (*bad),
                &mut (*errors),
            ),
        };
    }
}

// pkg/walk/raw_walk.blood:598
pub fn load_at_tier(
    mut ig: &mut Ignore,
    mut dir: &std_os_DirFd,
    mut display_dir: &[u8],
    mut dir_rel: &[u8],
    mut leaf: &[u8],
    mut tier: Tier,
    mut optional: bool,
    mut report_non_utf8: bool,
    mut quiet_dir: bool,
    mut bad: &mut Option<String>,
    mut errors: &mut Vec<String>,
) -> () {
    match read_at_res(&(*dir), leaf, optional, quiet_dir) {
        ReadFileRes::Skip => (),
        res => {
            let mut full: Bytes = join_path_bytes(display_dir, leaf);
            apply_read_res_opt(
                &mut (*ig),
                dir_rel,
                BaseKind::UnderRoot,
                &(res),
                tier,
                &((full).as_slice()),
                report_non_utf8,
                &mut (*bad),
                &mut (*errors),
            );
        }
    };
}

// pkg/walk/raw_walk.blood:616
pub fn load_open_dir_ignores_into(
    mut ig: &mut Ignore,
    mut dir: &std_os_DirFd,
    mut display_dir: &[u8],
    mut dir_rel: &[u8],
    mut dots: DirMeta,
    mut policy: GitIgnorePolicy,
    mut in_repo: bool,
    mut load_git_excl: bool,
    mut report_non_utf8: bool,
    mut tool: ToolIgnore,
    mut iopts: IgnoreOptions,
    mut bad: &mut Option<String>,
    mut errors: &mut Vec<String>,
) -> () {
    Ignore_set_fold(
        &mut (*ig),
        if iopts.ignore_file_case_insensitive {
            CaseMode::Insensitive
        } else {
            CaseMode::Sensitive
        },
    );
    let mut quiet_dir: bool = matches!(tool, ToolIgnore::Rgignore);
    if load_git_excl
        && !(iopts.no_ignore_exclude)
        && let Some(gk) = (dots.local_git)
        && !(matches!(policy, GitIgnorePolicy::Never))
    {
        match gk {
            std_sys_FileKind::Dir => load_at_tier(
                &mut (*ig),
                &(*dir),
                display_dir,
                dir_rel,
                b".git/info/exclude",
                Tier::Exclude,
                true,
                report_non_utf8,
                quiet_dir,
                &mut (*bad),
                &mut (*errors),
            ),
            std_sys_FileKind::File => {
                if let ReadFileRes::Ok { data: data } = (read_at_res(&(*dir), b".git", true, false))
                {
                    if let Some(ptr) = (decode_utf8_line(&((data).as_slice()))) {
                        raw_load_gitdir_text_exclude(
                            &mut (*ig),
                            display_dir,
                            &(ptr),
                            dir_rel,
                            BaseKind::UnderRoot,
                            report_non_utf8,
                            quiet_dir,
                            &mut (*bad),
                            &mut (*errors),
                        );
                    };
                };
            }
            std_sys_FileKind::Symlink => raw_load_git_exclude(
                &mut (*ig),
                display_dir,
                dir_rel,
                BaseKind::UnderRoot,
                gk,
                report_non_utf8,
                quiet_dir,
                &mut (*bad),
                &mut (*errors),
            ),
            std_sys_FileKind::Other => (),
        };
    };
    if dots.has_gitignore
        && !(matches!(policy, GitIgnorePolicy::Never))
        && (in_repo || (matches!(policy, GitIgnorePolicy::Always)))
    {
        load_at_tier(
            &mut (*ig),
            &(*dir),
            display_dir,
            dir_rel,
            b".gitignore",
            Tier::Gitignore,
            true,
            report_non_utf8,
            quiet_dir,
            &mut (*bad),
            &mut (*errors),
        );
    };
    if !(iopts.no_ignore_dot) {
        if dots.has_ignore {
            load_at_tier(
                &mut (*ig),
                &(*dir),
                display_dir,
                dir_rel,
                b".ignore",
                Tier::Ignore,
                true,
                report_non_utf8,
                quiet_dir,
                &mut (*bad),
                &mut (*errors),
            );
        };
        if let ToolIgnore::Rgignore = (tool)
            && dots.has_rgignore
        {
            load_at_tier(
                &mut (*ig),
                &(*dir),
                display_dir,
                dir_rel,
                b".rgignore",
                Tier::Rgignore,
                true,
                report_non_utf8,
                quiet_dir,
                &mut (*bad),
                &mut (*errors),
            );
        };
        if let ToolIgnore::FdIgnore = (tool)
            && dots.has_fdignore
        {
            load_at_tier(
                &mut (*ig),
                &(*dir),
                display_dir,
                dir_rel,
                b".fdignore",
                Tier::FdIgnore,
                true,
                report_non_utf8,
                quiet_dir,
                &mut (*bad),
                &mut (*errors),
            );
        };
    };
}

// pkg/walk/raw_walk.blood:648
pub fn raw_walk_push(mut w: &mut RawWalk, mut dir: Bytes, mut rel: Bytes, mut depth: usize) -> () {
    let mut fd: std_os_DirFd = match (|| -> Result<_, Errno> {
        Ok({ (std_os_DirFd_open_path_bytes(&((dir).as_slice()), (depth == 0usize)))? })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => {
            note_walk_err(
                &mut ((*w).bad),
                &mut ((*w).errors),
                lossy_path_bytes(&((dir).as_slice())),
            );
            return ();
        }
    };
    defer!(std_os_DirFd_close_quiet(fd.clone()));
    if (depth > 0usize) && (*w).opts.one_file_system && (*w).core.one_fs {
        if let Some(d) = (dir_dev(&(fd)))
            && (d != (*w).core.root_dev)
        {
            return ();
        };
    };
    let mut scan_ig: bool = !((*w).opts.no_ignore);
    let mut drop_hid: bool =
        ((!((*w).opts.hidden) && !(scan_ig)) && (((*w).opts.excludes).len() == 0usize));
    let mut lcfg: RawListConfig = RawListConfig {
        scan_ignore_dots: scan_ig,
        sort_entries: (*w).opts.sorted,
        drop_hidden: drop_hid,
        files_and_dirs_only: false,
        drop_hidden_dirs: false,
        nul_terminate: false,
        filter_files: false,
        follow: false,
        want_meta: false,
    };
    let (mut slab, mut entries) = take_frame_bufs(&mut ((*w).core), 256usize);
    let mut dm: DirMeta = match (|| -> Result<_, Errno> {
        Ok({
            (list_dir_raw(
                &(fd),
                lcfg,
                &(|_leaf| true),
                &mut ((*w).core.dent_buf),
                &mut (slab),
                &mut (entries),
            ))?
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => {
            note_walk_err(
                &mut ((*w).bad),
                &mut ((*w).errors),
                lossy_path_bytes(&((dir).as_slice())),
            );
            return ();
        }
    };
    let mut mark: (usize, usize) = Ignore_mark(&((*w).ig));
    let mut prev_repo: bool = (*w).repo;
    let mut prev_git_floor: usize = Ignore_peek_repo(&((*w).ig));
    if scan_ig {
        let mut dv: &[u8] = (dir).as_slice();
        let mut rv: &[u8] = (rel).as_slice();
        let mut report_non_utf8: bool =
            ((*w).opts.ignore.report_non_utf8 || (matches!((*w).opts.tool, ToolIgnore::FdIgnore)));
        let mut load_nested_git: bool = false;
        if (rv.len() == 0usize) {
            raw_load_root_ignores_into(
                &mut ((*w).ig),
                &mut ((*w).core.global_ig),
                &mut ((*w).core.global_loaded),
                &mut ((*w).repo),
                dv,
                dm.local_git,
                (*w).opts.gitignore,
                &((*w).opts.global_ignore),
                false,
                report_non_utf8,
                (*w).opts.tool,
                (*w).opts.ignore,
                &mut ((*w).bad),
                &mut ((*w).errors),
            );
        } else if let Some(_) = (dm.local_git)
            && !(matches!((*w).opts.gitignore, GitIgnorePolicy::Never))
        {
            (*w).repo = true;
            prev_git_floor = Ignore_enter_repo(&mut ((*w).ig));
            if !((*w).opts.ignore.no_ignore_global) {
                raw_ensure_global_ignore(
                    &mut ((*w).core.global_ig),
                    &mut ((*w).core.global_loaded),
                    &((*w).opts.global_ignore),
                );
            };
            load_nested_git = true;
        };
        if ((((((rv.len() == 0usize) || !(matches!(dm.local_git, None))) || dm.has_gitignore)
            || dm.has_ignore)
            || dm.has_rgignore)
            || dm.has_fdignore)
        {
            load_open_dir_ignores_into(
                &mut ((*w).ig),
                &(fd),
                dv,
                rv,
                dm,
                (*w).opts.gitignore,
                (*w).repo,
                load_nested_git,
                report_non_utf8,
                (*w).opts.tool,
                (*w).opts.ignore,
                &mut ((*w).bad),
                &mut ((*w).errors),
            );
        };
    };
    push_walk_frame(
        &mut ((*w).core),
        dir.clone(),
        rel.clone(),
        slab.clone(),
        entries.clone(),
        mark,
        depth,
        prev_repo,
        prev_git_floor,
    );
}

// pkg/walk/raw_walk.blood:686
pub fn RawWalk_next(mut w: &mut RawWalk) -> Option<RawEntry> {
    let mut cfg: WalkCfg = WalkCfg {
        hidden: (*w).opts.hidden,
        no_ignore: (*w).opts.no_ignore,
        max_depth: (*w).opts.max_depth,
        enter_git: (*w).opts.enter_git,
        tool: (*w).opts.tool,
    };
    if (((*w).core.pending).len() > 0usize) {
        let mut p: PendingRawDir = ((*w).core.pending).pop().expect("nonempty buffer");
        raw_walk_push(&mut (*w), p.dir.clone(), p.rel.clone(), p.depth);
    };
    {
        loop {
            match walk_step_pure(
                cfg,
                &(((*w).opts.excludes).as_slice()),
                &mut ((*w).core),
                &mut ((*w).ig),
                &mut ((*w).repo),
                &mut ((*w).bad),
                &mut ((*w).errors),
            ) {
                NextStep::Yield { entry: entry } => return Some(entry.clone()),
                NextStep::NeedRoot => {
                    if ((*w).root_at >= ((*w).opts.roots).len()) {
                        return None;
                    };
                    let mut root: Bytes = (((*w).opts.roots)[(*w).root_at]).clone();
                    (*w).root_at = ((*w).root_at + 1usize);
                    let mut st: std_sys_Stat = match (|| -> Result<_, IoError> {
                        Ok({ (raw_root_stat(&((root).as_slice())))? })
                    })() {
                        Ok(value) => value,
                        Err(IoError { .. }) => {
                            note_walk_err(
                                &mut ((*w).bad),
                                &mut ((*w).errors),
                                lossy_path_bytes(&((root).as_slice())),
                            );
                            continue;
                        }
                    };
                    (*w).core.one_fs = (*w).opts.one_file_system;
                    (*w).core.root_dev = if (*w).core.one_fs {
                        root_dev_of(&((root).as_slice()))
                    } else {
                        0usize
                    };
                    match classify_root_stat(root.clone(), st, cfg.max_depth) {
                        RootAction::PushDir { dir: dir } => {
                            raw_walk_push(&mut (*w), dir.clone(), Vec::<u8>::new(), 0usize)
                        }
                        RootAction::Yield { entry: entry } => return Some(entry.clone()),
                        RootAction::Skip => (),
                    };
                }
            };
        }
    }
}

// pkg/walk/raw_walk.blood:722
#[derive(Clone, Debug, PartialEq)]
pub struct RootIgnore {
    pub root: Ignore,
    pub global: Ignore,
    pub custom: Ignore,
    pub in_repo: bool,
    pub custom_on: bool,
    pub custom_fold: bool,
}

// pkg/walk/raw_walk.blood:730
pub fn RootIgnore_empty() -> RootIgnore {
    RootIgnore {
        root: Ignore_empty(),
        global: Ignore_empty(),
        custom: Ignore_empty(),
        in_repo: false,
        custom_on: true,
        custom_fold: false,
    }
}

// pkg/walk/raw_walk.blood:736
pub fn RootIgnore_add_custom_ignore_bytes(
    mut r: &mut RootIgnore,
    mut base: &[u8],
    mut data: &[u8],
) -> () {
    if !((*r).custom_on) {
        return ();
    };
    Ignore_set_fold(
        &mut ((*r).custom),
        if (*r).custom_fold {
            CaseMode::Insensitive
        } else {
            CaseMode::Sensitive
        },
    );
    let mut kind: BaseKind = if (base.len() == 0usize) {
        BaseKind::UnderRoot
    } else {
        BaseKind::Ancestor
    };
    Ignore_add_bytes_tiered_raw(&mut ((*r).custom), base, kind, data, Tier::Gitignore);
}

// pkg/walk/raw_walk.blood:745
#[inline]
pub fn RootIgnore_has_any_rules(mut r: &RootIgnore) -> bool {
    ((Ignore_has_any_rules(&((*r).root)) || Ignore_has_any_rules(&((*r).custom)))
        || Ignore_has_any_rules(&((*r).global)))
}

// pkg/walk/raw_walk.blood:751
#[derive(Clone, Debug, PartialEq)]
pub struct DirIgnore {
    pub in_repo: bool,
    pub hide_root_git: bool,
    pub ig_slot: Vec<Ignore>,
}

// pkg/walk/raw_walk.blood:752
pub fn DirIgnore_root(mut in_repo: bool) -> DirIgnore {
    DirIgnore {
        in_repo: in_repo,
        hide_root_git: false,
        ig_slot: Vec::<Ignore>::new(),
    }
}

// pkg/walk/raw_walk.blood:753
pub fn DirIgnore_has_rules(mut d: &DirIgnore) -> bool {
    (((*d).ig_slot).len() > 0usize)
}

// pkg/walk/raw_walk.blood:755
pub fn DirIgnore_clone_state(mut d: &DirIgnore) -> DirIgnore {
    let mut slot: Vec<Ignore> = Vec::<Ignore>::new();
    if (((*d).ig_slot).len() > 0usize) {
        (slot).push((((*d).ig_slot)[0usize]).clone());
    };
    DirIgnore {
        in_repo: (*d).in_repo,
        hide_root_git: (*d).hide_root_git,
        ig_slot: slot.clone(),
    }
}

// pkg/walk/raw_walk.blood:765
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct DirIgnoreMark {
    pub has_slot: bool,
    pub rule: usize,
    pub base: usize,
    pub git_floor: usize,
    pub in_repo: bool,
    pub hide_root_git: bool,
}

// pkg/walk/raw_walk.blood:776
pub fn DirIgnore_checkpoint(mut dig: &DirIgnore) -> DirIgnoreMark {
    let mut rule: usize = 0usize;
    let mut base: usize = 0usize;
    let mut floor: usize = 0usize;
    let mut has: bool = (((*dig).ig_slot).len() > 0usize);
    if has {
        let (b, r) = Ignore_mark(&(((*dig).ig_slot)[0usize]));
        base = b;
        rule = r;
        floor = Ignore_peek_repo(&(((*dig).ig_slot)[0usize]));
    };
    DirIgnoreMark {
        has_slot: has,
        rule: rule,
        base: base,
        git_floor: floor,
        in_repo: (*dig).in_repo,
        hide_root_git: (*dig).hide_root_git,
    }
}

// pkg/walk/raw_walk.blood:792
pub fn DirIgnore_rollback(mut dig: &mut DirIgnore, mut mark: DirIgnoreMark) -> () {
    if mark.has_slot {
        if (((*dig).ig_slot).len() > 0usize) {
            Ignore_rewind(&mut (((*dig).ig_slot)[0usize]), (mark.base, mark.rule));
            Ignore_restore_repo(&mut (((*dig).ig_slot)[0usize]), mark.git_floor);
        };
    } else if (((*dig).ig_slot).len() > 0usize) {
        ((*dig).ig_slot).truncate(0usize);
    };
    (*dig).in_repo = mark.in_repo;
    (*dig).hide_root_git = mark.hide_root_git;
}

// pkg/walk/raw_walk.blood:807
pub fn build_root_ignore_options(
    mut root_path: &[u8],
    mut root_dir: &std_os_DirFd,
    mut dots: DirMeta,
    mut policy: GitIgnorePolicy,
    mut global_ignore: &Option<String>,
    mut iopts: IgnoreOptions,
    mut errors: &mut Vec<String>,
) -> RootIgnore {
    build_root_ignore_with_tool_options(
        root_path,
        &(*root_dir),
        dots,
        policy,
        &(*global_ignore),
        ToolIgnore::Rgignore,
        iopts,
        &mut (*errors),
    )
}

// pkg/walk/raw_walk.blood:816
pub fn DirIgnore_extend_in_dir_options(
    mut dig: &mut DirIgnore,
    mut dir: &std_os_DirFd,
    mut display_dir: &[u8],
    mut dir_rel: &[u8],
    mut dots: DirMeta,
    mut policy: GitIgnorePolicy,
    mut iopts: IgnoreOptions,
    mut errors: &mut Vec<String>,
) -> bool {
    extend_dir_ignore_with_tool_options(
        &mut (*dig),
        &(*dir),
        display_dir,
        dir_rel,
        dots,
        policy,
        ToolIgnore::Rgignore,
        iopts,
        &mut (*errors),
    )
}

// pkg/walk/raw_walk.blood:825
#[inline]
pub fn RootIgnore_is_ignored_entry(
    mut root_ig: &RootIgnore,
    mut dig: &DirIgnore,
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut scratch: &mut EntryScratch,
) -> bool {
    match RootIgnore_entry_verdict(
        &(*root_ig),
        &(*dig),
        parent_rel,
        name,
        kind,
        &mut (*scratch),
    ) {
        Some(value) => value,
        None => false,
    }
}

// pkg/walk/raw_walk.blood:837
pub fn RootIgnore_entry_verdict(
    mut root_ig: &RootIgnore,
    mut dig: &DirIgnore,
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut scratch: &mut EntryScratch,
) -> Option<bool> {
    let mut has_sub: bool = (((*dig).ig_slot).len() > 0usize);
    let mut has_custom: bool = Ignore_has_any_rules(&((*root_ig).custom));
    if !(Ignore_has_any_rules(&((*root_ig).root)))
        && !(has_sub)
        && !(has_custom)
        && (!((*dig).in_repo) || !(Ignore_has_any_rules(&((*root_ig).global))))
    {
        return None;
    };
    let mut d_ver: Option<(u8, bool)> = if has_sub {
        ignore_verdict_ranked_entry(
            &(((*dig).ig_slot)[0usize]),
            parent_rel,
            name,
            kind,
            false,
            &mut (*scratch),
        )
    } else {
        None
    };
    if let Some(dv) = (d_ver)
        && (dv.0 >= (*root_ig).root.max_tier)
    {
        return Some(dv.1);
    };
    let mut r_ver: Option<(u8, bool)> = if Ignore_has_any_rules(&((*root_ig).root)) {
        ignore_verdict_ranked_entry(
            &((*root_ig).root),
            parent_rel,
            name,
            kind,
            ((*dig).hide_root_git || !((*dig).in_repo)),
            &mut (*scratch),
        )
    } else {
        None
    };
    match d_ver {
        Some(dv) => match r_ver {
            Some(rv) => return Some((if (dv.0 >= rv.0) { dv.1 } else { rv.1 })),
            None => return Some(dv.1),
        },
        None => {
            if let Some(rv) = (r_ver) {
                return Some(rv.1);
            }
        }
    };
    if has_custom {
        if let Some(value) = (ignore_verdict_entry(
            &((*root_ig).custom),
            parent_rel,
            name,
            kind,
            &mut (*scratch),
        )) {
            return Some(value);
        };
    };
    if (!((*dig).in_repo) || !(Ignore_has_any_rules(&((*root_ig).global)))) {
        return None;
    };
    ignore_verdict_entry(
        &((*root_ig).global),
        parent_rel,
        name,
        kind,
        &mut (*scratch),
    )
}
