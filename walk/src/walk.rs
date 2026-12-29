// Ported from pkg/walk/walk.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/walk.blood:11
pub const MAX_DEPTH: usize = 4096;

// pkg/walk/walk.blood:16
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum GitIgnorePolicy {
    RepoOnly,
    Always,
    ForceRepo,
    Never,
}

// pkg/walk/walk.blood:22
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum ToolIgnore {
    Rgignore,
    FdIgnore,
}

// pkg/walk/walk.blood:27
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum EntryKind {
    File,
    Dir,
}

// pkg/walk/walk.blood:32
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum CaseMode {
    Sensitive,
    Insensitive,
}

// pkg/walk/walk.blood:42
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct IgnoreOptions {
    pub no_ignore_dot: bool,
    pub no_ignore_global: bool,
    pub no_ignore_exclude: bool,
    pub no_ignore_files: bool,
    pub ignore_file_case_insensitive: bool,
    pub no_ignore_parent: bool,
    pub report_non_utf8: bool,
}

// pkg/walk/walk.blood:64
pub fn IgnoreOptions_default() -> IgnoreOptions {
    IgnoreOptions {
        no_ignore_dot: false,
        no_ignore_global: false,
        no_ignore_exclude: false,
        no_ignore_files: false,
        ignore_file_case_insensitive: false,
        no_ignore_parent: false,
        report_non_utf8: false,
    }
}

// pkg/walk/walk.blood:75
pub fn lower_ascii_str(mut s: &str) -> String {
    std_text_ascii_lower_str(s)
}

// pkg/walk/walk.blood:82
pub fn lower_ascii_into(mut out: &mut Bytes, mut s: &[u8]) -> () {
    (*out).clear();
    let mut n: usize = s.len();
    if (n == 0usize) {
        return ();
    };
    (*out).extend_from_slice(s);
    let mut dst: &mut [u8] = {
        let end = n;
        &mut (*out)[0usize..end]
    };
    let mut i: usize = 0usize;
    if (n >= 32usize) {
        let mut lim: usize = (n - 32usize);
        while (i <= lim) {
            std_simd_u8x32_store(Lane::<32>::load(s, i).lower(), &mut (dst), i);
            i += 32usize;
        }
        if (i < n) {
            std_simd_u8x32_store(Lane::<32>::load(s, lim).lower(), &mut (dst), lim);
        };
        return ();
    };
    if (n >= 16usize) {
        std_simd_u8x16_store(Lane::<16>::load(s, 0usize).lower(), &mut (dst), 0usize);
        if (n > 16usize) {
            let mut lim: usize = (n - 16usize);
            std_simd_u8x16_store(Lane::<16>::load(s, lim).lower(), &mut (dst), lim);
        };
        return ();
    };
    while (i < n) {
        let mut c: u8 = (s)[i];
        if (c >= 65u8) && (c <= 90u8) {
            (dst)[i] = (c + 32u8);
        };
        i += 1usize;
    }
}

// pkg/walk/walk.blood:119
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct RawDirItem {
    pub off: u32,
    pub len: u32,
    pub kind: std_sys_FileKind,
    pub hidden: bool,
    pub ino: usize,
    pub meta: BulkMeta,
}

// pkg/walk/walk.blood:124
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct DirMeta {
    pub local_git: Option<std_sys_FileKind>,
    pub has_gitignore: bool,
    pub has_ignore: bool,
    pub has_rgignore: bool,
    pub has_fdignore: bool,
}

// pkg/walk/walk.blood:133
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub path: String,
    pub rel: String,
    pub name: String,
    pub kind: std_sys_FileKind,
    pub depth: usize,
}

// pkg/walk/walk.blood:142
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub roots: Vec<String>,
    pub hidden: bool,
    pub no_ignore: bool,
    pub gitignore: GitIgnorePolicy,
    pub max_depth: usize,
    pub excludes: Vec<Glob>,
    pub enter_git: bool,
    pub sorted: bool,
    pub global_ignore: Option<String>,
    pub ignore: IgnoreOptions,
}

// pkg/walk/walk.blood:159
pub fn Options_new(mut roots: &Vec<String>) -> Options {
    Options {
        roots: (*roots).clone(),
        hidden: false,
        no_ignore: false,
        gitignore: GitIgnorePolicy::RepoOnly,
        max_depth: 0,
        excludes: Vec::<Glob>::new(),
        enter_git: false,
        sorted: true,
        global_ignore: None,
        ignore: IgnoreOptions_default(),
    }
}

// pkg/walk/walk.blood:167
#[derive(Clone, Debug, PartialEq)]
pub struct PendingRawDir {
    pub dir: Bytes,
    pub rel: Bytes,
    pub depth: usize,
}

// pkg/walk/walk.blood:168
#[derive(Clone, Debug, PartialEq)]
pub struct RawAncestor {
    pub dir: Bytes,
    pub prefix: Bytes,
}

// pkg/walk/walk.blood:170
#[derive(Clone, Debug, PartialEq)]
pub struct RawFrame {
    pub dir_sep: Bytes,
    pub rel_sep: Bytes,
    pub rel_len: usize,
    pub slab: Bytes,
    pub entries: Vec<RawDirItem>,
    pub at: usize,
    pub mark: (usize, usize),
    pub depth: usize,
    pub prev_repo: bool,
    pub prev_git_floor: usize,
}

// pkg/walk/walk.blood:183
#[derive(Clone, Debug, PartialEq)]
pub struct WalkCore {
    pub global_ig: Ignore,
    pub global_loaded: bool,
    pub root_dev: usize,
    pub one_fs: bool,
    pub stack: Vec<RawFrame>,
    pub pending: Vec<PendingRawDir>,
    pub scratch: EntryScratch,
    pub dent_buf: Bytes,
    pub free_slabs: Vec<Bytes>,
    pub free_entries: Vec<Vec<RawDirItem>>,
}

// pkg/walk/walk.blood:197
pub fn new_walk_core() -> WalkCore {
    WalkCore {
        global_ig: Ignore_empty(),
        global_loaded: false,
        root_dev: 0usize,
        one_fs: false,
        stack: Vec::<RawFrame>::new(),
        pending: Vec::<PendingRawDir>::new(),
        scratch: EntryScratch_new(),
        dent_buf: Vec::<u8>::new(),
        free_slabs: vec![],
        free_entries: vec![],
    }
}

// pkg/walk/walk.blood:205
pub fn take_frame_bufs(mut core: &mut WalkCore, mut slab_cap: usize) -> (Bytes, Vec<RawDirItem>) {
    let mut slab: Bytes = match (|| -> Result<_, NotFound> {
        Ok({
            let mut b: Bytes = (((*core).free_slabs).pop().ok_or(NotFound {}))?;
            (b).clear();
            b.clone()
        })
    })() {
        Ok(value) => value,
        Err(NotFound {}) => Vec::<u8>::with_capacity(slab_cap),
    };
    let mut entries: Vec<RawDirItem> = match (|| -> Result<_, NotFound> {
        Ok({
            let mut v: Vec<RawDirItem> = (((*core).free_entries).pop().ok_or(NotFound {}))?;
            (v).clear();
            v.clone()
        })
    })() {
        Ok(value) => value,
        Err(NotFound {}) => Vec::<RawDirItem>::new(),
    };
    (slab.clone(), entries.clone())
}

// pkg/walk/walk.blood:212
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct WalkCfg {
    pub hidden: bool,
    pub no_ignore: bool,
    pub max_depth: Option<usize>,
    pub enter_git: bool,
    pub tool: ToolIgnore,
}

// pkg/walk/walk.blood:218
#[derive(Clone, Debug, PartialEq)]
pub enum ReadFileRes {
    Ok { data: Bytes },
    Skip,
    Err,
}

// pkg/walk/walk.blood:219
#[derive(Clone, Debug, PartialEq)]
pub enum NextStep {
    Yield { entry: RawEntry },
    NeedRoot,
}

// pkg/walk/walk.blood:220
#[derive(Clone, Debug, PartialEq)]
pub enum RootAction {
    PushDir { dir: Bytes },
    Yield { entry: RawEntry },
    Skip,
}

// pkg/walk/walk.blood:222
#[derive(Clone, Debug, PartialEq)]
pub enum RootIgnoreJob {
    GitExclude {
        dir: Bytes,
        base: Bytes,
        bkind: BaseKind,
        kind: std_sys_FileKind,
    },
    File {
        path: Bytes,
        base: Bytes,
        bkind: BaseKind,
        tier: Tier,
    },
}

// pkg/walk/walk.blood:227
#[derive(Clone, Debug, PartialEq)]
pub struct Walk {
    pub opts: Options,
    pub ig: Ignore,
    pub core: WalkCore,
    pub root_at: usize,
    pub bad: Option<String>,
    pub errors: Vec<String>,
    pub repo: bool,
}

// pkg/walk/walk.blood:237
pub fn Walk_new(mut opts: &Options) -> Walk {
    Walk {
        opts: (*opts).clone(),
        ig: Ignore_empty(),
        core: new_walk_core(),
        root_at: 0usize,
        bad: None,
        errors: Vec::<String>::new(),
        repo: false,
    }
}

// pkg/walk/walk.blood:245
pub fn Walk_all_errors(mut w: &Walk) -> &[String] {
    ((*w).errors).as_slice()
}

// pkg/walk/walk.blood:247
pub fn note_walk_err(
    mut bad: &mut Option<String>,
    mut errors: &mut Vec<String>,
    mut path: String,
) -> () {
    if let None = ((*bad).clone()) {
        (*bad) = Some((path).to_owned());
    };
    (*errors).push(path.to_owned());
}

// pkg/walk/walk.blood:252
pub fn resolve_rel_dir_bytes_in(
    mut base: &[u8],
    mut raw: &str,
    mut flavor: std_path_PathFlavor,
) -> Bytes {
    let mut wr: WinRoot = win_root_prefix((raw).as_bytes(), flavor);
    if ((*raw).len() > 0usize)
        && (std_path_is_sep_in(flavor, (raw).as_bytes()[0usize])
            || !(matches!(wr.kind, WinRootKind::None)))
    {
        normalize_raw_path_in((raw).as_bytes(), flavor)
    } else {
        let mut joined: Bytes = join_path_bytes_in(base, (raw).as_bytes(), flavor);
        normalize_raw_path_in(&((joined).as_slice()), flavor)
    }
}

// pkg/walk/walk.blood:262
pub fn resolve_rel_dir_bytes(mut base: &[u8], mut raw: &str) -> Bytes {
    resolve_rel_dir_bytes_in(base, raw, std_path_host_flavor())
}

// pkg/walk/walk.blood:266
pub fn first_line(mut text: &str) -> String {
    let mut i: usize = 0usize;
    while (i < (*text).len()) && ((text).as_bytes()[i] != 10u8) {
        i = (i + 1usize);
    }
    if (i > 0usize) && ((text).as_bytes()[(i - 1usize)] == 13u8) {
        i = (i - 1usize);
    };
    (&(text)[0..i]).to_owned()
}

// pkg/walk/walk.blood:273
pub fn trim_ws(mut s: &str) -> String {
    let mut lo: usize = 0usize;
    while (lo < (*s).len()) && is_space_or_tab((s).as_bytes()[lo]) {
        lo = (lo + 1usize);
    }
    let mut hi: usize = (*s).len();
    while (hi > lo)
        && (is_space_or_tab((s).as_bytes()[(hi - 1usize)])
            || ((s).as_bytes()[(hi - 1usize)] == 13u8))
    {
        hi = (hi - 1usize);
    }
    (&(s)[lo..hi]).to_owned()
}

// pkg/walk/walk.blood:281
pub fn is_space_or_tab(mut b: u8) -> bool {
    ((b == 32u8) || (b == 9u8))
}

// pkg/walk/walk.blood:284
pub fn gitfile_paths(mut repo_dir: &[u8], mut ptr_text: &str) -> Option<(Bytes, Bytes)> {
    let mut line: String = trim_ws(&(first_line(ptr_text)));
    if !((line).starts_with("gitdir:")) {
        return None;
    };
    let mut target: String = trim_ws(&(&(line)[7usize..line.len()]));
    if (target.len() == 0usize) {
        return None;
    };
    let mut gitdir: Bytes = resolve_rel_dir_bytes(repo_dir, &(target));
    let mut common_path: Bytes = join_path_bytes(&((gitdir).as_slice()), b"commondir");
    Some((gitdir.clone(), common_path.clone()))
}

// pkg/walk/walk.blood:295
pub fn gitfile_exclude_path(mut gitdir: &[u8], mut commondir_text: &Option<String>) -> Bytes {
    let mut excl_root: Bytes = match (*commondir_text).clone() {
        Some(cd_text) => {
            let mut cd: String = trim_ws(&(first_line(&(cd_text))));
            if (cd.len() > 0usize) {
                resolve_rel_dir_bytes(gitdir, &(cd))
            } else {
                raw_bytes_from_slice(gitdir)
            }
        }
        None => raw_bytes_from_slice(gitdir),
    };
    join_path_bytes(&((excl_root).as_slice()), b"info/exclude")
}

// pkg/walk/walk.blood:309
pub fn plan_root_ignores(
    mut dir: &[u8],
    mut ancestors: &Vec<RawAncestor>,
    mut local_git: Option<std_sys_FileKind>,
    mut anc_git: Option<(usize, std_sys_FileKind)>,
    mut policy: GitIgnorePolicy,
    mut tool: ToolIgnore,
    mut iopts: IgnoreOptions,
) -> (bool, Vec<RootIgnoreJob>) {
    let mut has_local: bool = matches!(local_git, Some(_));
    let mut git_root: Option<(usize, std_sys_FileKind)> = None;
    let mut all_anc_gitignore: bool = false;
    let mut repo: bool = match policy {
        GitIgnorePolicy::Never => false,
        GitIgnorePolicy::ForceRepo => {
            if !(has_local) {
                git_root = anc_git;
            };
            true
        }
        GitIgnorePolicy::RepoOnly => {
            if has_local {
                true
            } else if let Some(_) = (anc_git) {
                git_root = anc_git;
                true
            } else {
                false
            }
        }
        GitIgnorePolicy::Always => {
            if !(has_local) {
                if let Some(_) = (anc_git) {
                    git_root = anc_git;
                } else {
                    all_anc_gitignore = true;
                };
            };
            true
        }
    };
    let mut jobs: Vec<RootIgnoreJob> = Vec::<RootIgnoreJob>::new();
    let mut k: usize = (*ancestors).len();
    while (k > 0usize) {
        k = (k - 1usize);
        let mut ad: &[u8] = (((*ancestors)[k]).dir).as_slice();
        let mut ap: &[u8] = (((*ancestors)[k]).prefix).as_slice();
        if iopts.no_ignore_parent {
            continue;
        };
        let mut want_gitignore: bool = match git_root {
            Some(gr) => {
                if (k == gr.0) && !(iopts.no_ignore_exclude) {
                    (jobs).push(RootIgnoreJob::GitExclude {
                        dir: raw_bytes_from_slice(ad),
                        base: raw_bytes_from_slice(ap),
                        bkind: BaseKind::Ancestor,
                        kind: gr.1,
                    });
                };
                (k <= gr.0)
            }
            None => all_anc_gitignore,
        };
        if want_gitignore {
            (jobs).push(RootIgnoreJob::File {
                path: join_path_bytes(ad, b".gitignore"),
                base: raw_bytes_from_slice(ap),
                bkind: BaseKind::Ancestor,
                tier: Tier::Gitignore,
            });
        };
        if !(iopts.no_ignore_dot) {
            (jobs).push(RootIgnoreJob::File {
                path: join_path_bytes(ad, b".ignore"),
                base: raw_bytes_from_slice(ap),
                bkind: BaseKind::Ancestor,
                tier: Tier::Ignore,
            });
            if let ToolIgnore::Rgignore = (tool) {
                (jobs).push(RootIgnoreJob::File {
                    path: join_path_bytes(ad, b".rgignore"),
                    base: raw_bytes_from_slice(ap),
                    bkind: BaseKind::Ancestor,
                    tier: Tier::Rgignore,
                });
            };
            if let ToolIgnore::FdIgnore = (tool) {
                (jobs).push(RootIgnoreJob::File {
                    path: join_path_bytes(ad, b".fdignore"),
                    base: raw_bytes_from_slice(ap),
                    bkind: BaseKind::Ancestor,
                    tier: Tier::FdIgnore,
                });
            };
        };
    }
    if repo
        && let Some(gk) = (local_git)
        && !(iopts.no_ignore_exclude)
    {
        (jobs).push(RootIgnoreJob::GitExclude {
            dir: raw_bytes_from_slice(dir),
            base: Vec::<u8>::new(),
            bkind: BaseKind::UnderRoot,
            kind: gk,
        });
    };
    (repo, jobs.clone())
}

// pkg/walk/walk.blood:369
pub fn decode_utf8_lines(mut data: &[u8]) -> String {
    let mut out: String = String::with_capacity(data.len());
    let mut lo: usize = 0usize;
    while (lo < data.len()) {
        let mut hi: usize = std_bytes_find_byte(&(data), lo, data.len(), 10u8);
        if (hi > lo)
            && let Some(s) = (decode_utf8_line(&(&(data)[lo..hi])))
        {
            (out).push_str(&(s));
            (out).push_str("\n");
        };
        if (hi >= data.len()) {
            break;
        };
        lo = (hi + 1usize);
    }
    out.to_owned()
}

// pkg/walk/walk.blood:381
pub fn apply_read_res_opt(
    mut ig: &mut Ignore,
    mut base: &[u8],
    mut bkind: BaseKind,
    mut res: &ReadFileRes,
    mut tier: Tier,
    mut diag_path: &[u8],
    mut report_non_utf8: bool,
    mut bad: &mut Option<String>,
    mut errors: &mut Vec<String>,
) -> () {
    match (*res).clone() {
        ReadFileRes::Ok { data: data } => {
            let mut v: &[u8] = (data).as_slice();
            let mut valid: bool = match (|| -> Result<_, Malformed> {
                Ok({
                    Ignore_add_tiered_bytes(
                        &mut (*ig),
                        base,
                        bkind,
                        &((std_bytes_to_str(v))?),
                        tier,
                    );
                    true
                })
            })() {
                Ok(value) => value,
                Err(Malformed { .. }) => false,
            };
            if !(valid) {
                if report_non_utf8 {
                    note_walk_err(&mut (*bad), &mut (*errors), lossy_path_bytes(diag_path));
                };
                Ignore_add_bytes_tiered_raw(&mut (*ig), base, bkind, v, tier);
            };
        }
        ReadFileRes::Skip => (),
        ReadFileRes::Err => note_walk_err(&mut (*bad), &mut (*errors), lossy_path_bytes(diag_path)),
    };
}

// pkg/walk/walk.blood:399
pub fn push_walk_frame(
    mut core: &mut WalkCore,
    mut dir: Bytes,
    mut rel: Bytes,
    mut slab: Bytes,
    mut entries: Vec<RawDirItem>,
    mut mark: (usize, usize),
    mut depth: usize,
    mut prev_repo: bool,
    mut prev_git_floor: usize,
) -> () {
    let mut dir_sep: Bytes = dir.clone();
    append_trailing_slash_bytes(&mut (dir_sep));
    let mut rel_len: usize = (rel).len();
    let mut rel_sep: Bytes = rel.clone();
    if (rel_len > 0usize) && ((rel_sep).as_bytes()[(rel_len - 1usize)] != 47u8) {
        (rel_sep).push(47u8);
    };
    ((*core).stack).push(RawFrame {
        dir_sep: dir_sep.clone(),
        rel_sep: rel_sep.clone(),
        rel_len: rel_len,
        slab: slab.clone(),
        entries: entries.clone(),
        at: 0usize,
        mark: mark,
        depth: depth,
        prev_repo: prev_repo,
        prev_git_floor: prev_git_floor,
    });
}

// pkg/walk/walk.blood:412
pub fn classify_root_stat(
    mut root: Bytes,
    mut st: std_sys_Stat,
    mut max_depth: Option<usize>,
) -> RootAction {
    if let std_sys_FileKind::Dir = (st.kind) {
        let mut descend: bool = match max_depth {
            None => true,
            Some(md) => (md > 0usize),
        };
        return if descend {
            RootAction::PushDir { dir: root.clone() }
        } else {
            RootAction::Skip
        };
    };
    let mut name: Bytes = raw_bytes_from_slice(&(leaf_of_bytes(&((root).as_slice()))));
    RootAction::Yield {
        entry: RawEntry {
            path: root.clone(),
            rel: Vec::<u8>::new(),
            name: name.clone(),
            kind: st.kind,
            depth: 0usize,
        },
    }
}

// pkg/walk/walk.blood:427
#[inline]
pub fn hidden_allowed(mut whitelisted: bool, mut verdict: Option<bool>) -> bool {
    if whitelisted {
        return true;
    };
    matches!(verdict, Some(false))
}

// pkg/walk/walk.blood:435
#[inline]
pub fn core_entry_verdict(
    mut ig: &Ignore,
    mut global_ig: &Ignore,
    mut repo: bool,
    mut parent_rel: &[u8],
    mut name: &[u8],
    mut kind: EntryKind,
    mut scratch: &mut EntryScratch,
) -> Option<bool> {
    if Ignore_has_any_rules(&(*ig)) {
        if let Some(value) = (ignore_verdict_entry(&(*ig), parent_rel, name, kind, &mut (*scratch)))
        {
            return Some(value);
        };
    };
    if (!(repo) || !(Ignore_has_any_rules(&(*global_ig)))) {
        return None;
    };
    ignore_verdict_entry(&(*global_ig), parent_rel, name, kind, &mut (*scratch))
}

// pkg/walk/walk.blood:449
pub fn walk_step_pure(
    mut cfg: WalkCfg,
    mut excludes: &[Glob],
    mut core: &mut WalkCore,
    mut ig: &mut Ignore,
    mut repo: &mut bool,
    mut bad: &mut Option<String>,
    mut errors: &mut Vec<String>,
) -> NextStep {
    {
        loop {
            if (((*core).stack).len() == 0usize) {
                return NextStep::NeedRoot;
            };
            let mut top: usize = (((*core).stack).len() - 1usize);
            let mut at: usize = (((*core).stack)[top]).at;
            if (at >= ((((*core).stack)[top]).entries).len()) {
                match (((*core).stack).pop().ok_or(NotFound {})) {
                    Ok(fr) => {
                        let RawFrame {
                            slab: slab,
                            entries: entries,
                            mark: mark,
                            prev_repo: prev_repo,
                            prev_git_floor: prev_git_floor,
                            ..
                        } = fr.clone();
                        (*repo) = prev_repo;
                        Ignore_rewind(&mut (*ig), mark);
                        Ignore_restore_repo(&mut (*ig), prev_git_floor);
                        if (((*core).free_slabs).len() < 16usize)
                            && ((slab).capacity() <= 65_536usize)
                        {
                            ((*core).free_slabs).push(slab.clone());
                        };
                        if (((*core).free_entries).len() < 16usize)
                            && ((entries).capacity() <= 1024usize)
                        {
                            ((*core).free_entries).push(entries.clone());
                        };
                    }
                    Err(NotFound {}) => (),
                };
                continue;
            };
            (((*core).stack)[top]).at = (at + 1usize);
            let mut item: RawDirItem = ((((*core).stack)[top]).entries)[at];
            let mut nst: usize = (item.off as usize);
            let mut name_v: &[u8] =
                (&(((((*core).stack)[top]).slab).as_slice())[nst..(nst + (item.len as usize))]);
            let mut is_dot: bool = ((name_v.len() > 0usize) && ((name_v)[0usize] == 46u8));
            let mut is_hidden: bool = (is_dot || item.hidden);
            let mut has_excludes: bool = (excludes.len() > 0usize);
            let mut has_ig: bool = (!(cfg.no_ignore)
                && (Ignore_has_any_rules(&(*ig))
                    || ((*repo) && Ignore_has_any_rules(&((*core).global_ig)))));
            if is_hidden && !(cfg.hidden) && !(has_excludes) && !(has_ig) {
                continue;
            };
            let mut is_git: bool =
                ((is_dot && (name_v.len() == 4usize)) && std_bytes_eq(name_v, b".git"));
            let mut rel_v: &[u8] =
                (&(((((*core).stack)[top]).rel_sep).as_slice())[0..(((*core).stack)[top]).rel_len]);
            let mut is_dir: bool = matches!(item.kind, std_sys_FileKind::Dir);
            let mut kind: EntryKind = if is_dir {
                EntryKind::Dir
            } else {
                EntryKind::File
            };
            EntryScratch_reset(&mut ((*core).scratch));
            let mut whitelisted: bool = false;
            if has_excludes {
                match exclude_verdict_entry(
                    &(excludes),
                    rel_v,
                    name_v,
                    kind,
                    &mut ((*core).scratch),
                ) {
                    Some(true) => continue,
                    Some(false) => {
                        if !(matches!(cfg.tool, ToolIgnore::FdIgnore)) {
                            whitelisted = true;
                        }
                    }
                    None => (),
                };
            };
            let mut verdict: Option<bool> = None;
            if has_ig && (!(whitelisted) || (is_git && !(cfg.enter_git))) {
                verdict = core_entry_verdict(
                    &(*ig),
                    &((*core).global_ig),
                    (*repo),
                    rel_v,
                    name_v,
                    kind,
                    &mut ((*core).scratch),
                );
            };
            if is_git && !(cfg.enter_git) && !(matches!(verdict, Some(false))) {
                continue;
            };
            if is_hidden && !(cfg.hidden) && !(hidden_allowed(whitelisted, verdict)) {
                continue;
            };
            if !(whitelisted) && let Some(true) = (verdict) {
                continue;
            };
            let mut depth: usize = ((((*core).stack)[top]).depth + 1usize);
            let mut name: Bytes = raw_bytes_from_slice(name_v);
            let mut child: Bytes = if (*core).scratch.ready {
                ((*core).scratch.buf).clone()
            } else {
                join_prefixed_bytes(&(((((*core).stack)[top]).rel_sep).as_slice()), name_v)
            };
            let mut path: Bytes =
                join_prefixed_bytes(&(((((*core).stack)[top]).dir_sep).as_slice()), name_v);
            let mut can_descend: bool = match cfg.max_depth {
                None => true,
                Some(md) => (depth < md),
            };
            if is_dir && can_descend {
                if (depth < MAX_DEPTH) {
                    (*core).pending.push(
                        (PendingRawDir {
                            dir: raw_bytes_from_slice_p1(&((path).as_slice())),
                            rel: raw_bytes_from_slice_p1(&((child).as_slice())),
                            depth: depth,
                        }),
                    );
                } else {
                    let mut capped: String = lossy_path_bytes(&((path).as_slice()));
                    note_walk_err(&mut (*bad), &mut (*errors), capped.to_owned());
                };
            };
            return NextStep::Yield {
                entry: RawEntry {
                    path: path.clone(),
                    rel: child.clone(),
                    name: name.clone(),
                    kind: item.kind,
                    depth: depth,
                },
            };
        }
    }
}

// pkg/walk/walk.blood:519
pub const MAX_IGNORE_FILE_BYTES: usize = 4_194_304;

// pkg/walk/walk.blood:522
#[derive(Clone, Debug, PartialEq)]
pub enum IgnoreRead {
    Ok { data: Bytes },
    Skipped,
    Io { kind: std_sys_IoKind },
}

// pkg/walk/walk.blood:534
pub fn read_ignore_file_fs(mut path: &str) -> IgnoreRead {
    let mut opened: Result<std_os_Fd, std_sys_IoKind> = match (|| -> Result<_, IoError> {
        Ok({ Ok((std_sys_Fs_open(path, std_sys_OpenHow::ReadNonBlock))?) })
    })() {
        Ok(value) => value,
        Err(IoError { kind: kind, .. }) => Err(kind),
    };
    match opened.clone() {
        Ok(fd) => {
            defer!({
                let _ = std_sys_Fs_close(fd.clone());
            });
            let mut fst: std_sys_Stat =
                match (|| -> Result<_, IoError> { Ok({ (std_sys_Fs_stat_fd(fd.clone()))? }) })() {
                    Ok(value) => value,
                    Err(IoError { kind: kind, .. }) => return IgnoreRead::Io { kind: kind },
                };
            if let std_sys_FileKind::Dir = (fst.kind) {
                return IgnoreRead::Io {
                    kind: std_sys_IoKind::IsDir,
                };
            };
            if (!(matches!(fst.kind, std_sys_FileKind::File)) || (fst.len > MAX_IGNORE_FILE_BYTES))
            {
                return IgnoreRead::Skipped;
            };
            let mut cap: usize = if (fst.len > 0usize) && (fst.len < MAX_IGNORE_FILE_BYTES) {
                fst.len
            } else {
                1024usize
            };
            let mut buf: Bytes = Vec::<u8>::with_capacity(cap);
            {
                loop {
                    let mut got: usize = match (|| -> Result<_, IoError> {
                        Ok({ (std_sys_Fs_read_some(fd.clone(), &mut (buf)))? })
                    })() {
                        Ok(value) => value,
                        Err(IoError { kind: kind, .. }) => return IgnoreRead::Io { kind: kind },
                    };
                    if (got == 0usize) {
                        break;
                    };
                    if ((buf).len() > MAX_IGNORE_FILE_BYTES) {
                        return IgnoreRead::Skipped;
                    };
                }
            };
            IgnoreRead::Ok { data: buf.clone() }
        }
        Err(kind) => {
            if !(matches!(kind, std_sys_IoKind::Invalid)) {
                return IgnoreRead::Io { kind: kind };
            };
            let mut text_res: Result<String, Option<std_sys_IoKind>> =
                match (|| -> Result<_, ReadError> { Ok({ Ok((std_sys_Fs_read_text(path))?) }) })() {
                    Ok(value) => value,
                    Err(ReadError::Io(IoError { kind: rk, .. })) => Err(Some(rk)),
                    Err(ReadError::Bad(Malformed { .. })) => Err(None),
                };
            match text_res.clone() {
                Ok(s) => {
                    if (s.len() > MAX_IGNORE_FILE_BYTES) {
                        return IgnoreRead::Skipped;
                    };
                    IgnoreRead::Ok {
                        data: raw_bytes_from_str(&(s)),
                    }
                }
                Err(Some(rk)) => IgnoreRead::Io { kind: rk },
                Err(None) => {
                    let mut buf: Bytes = Vec::<u8>::with_capacity(1024usize);
                    match (|| -> Result<_, IoError> {
                        Ok({
                            (std_sys_Fs_read_into(path, &mut (buf)))?;
                        })
                    })() {
                        Ok(value) => value,
                        Err(IoError { kind: rk, .. }) => return IgnoreRead::Io { kind: rk },
                    };
                    if ((buf).len() > MAX_IGNORE_FILE_BYTES) {
                        return IgnoreRead::Skipped;
                    };
                    IgnoreRead::Ok { data: buf.clone() }
                }
            }
        }
    }
}

// pkg/walk/walk.blood:588
pub fn fs_load_file_tier(
    mut ig: &mut Ignore,
    mut base: &[u8],
    mut bkind: BaseKind,
    mut path: &[u8],
    mut tier: Tier,
    mut optional: bool,
    mut report_non_utf8: bool,
    mut quiet_dir: bool,
    mut bad: &mut Option<String>,
    mut errors: &mut Vec<String>,
) -> () {
    let mut s: String = match decode_utf8_line(path) {
        Some(value) => value.to_owned(),
        None => {
            if !(optional) {
                note_walk_err(&mut (*bad), &mut (*errors), lossy_path_bytes(path));
            };
            return ();
        }
    };
    let mut res: ReadFileRes = match read_ignore_file_fs(&(s)) {
        IgnoreRead::Ok { data: data } => ReadFileRes::Ok { data: data.clone() },
        IgnoreRead::Skipped => ReadFileRes::Skip,
        IgnoreRead::Io { kind: kind } => {
            let mut quiet: bool = ((if quiet_dir && let std_sys_IoKind::IsDir = (kind) {
                true
            } else {
                false
            }) || (optional
                && ((matches!(kind, std_sys_IoKind::NotFound)
                    || matches!(kind, std_sys_IoKind::NotDir))
                    || matches!(kind, std_sys_IoKind::Denied))));
            if quiet {
                ReadFileRes::Skip
            } else {
                ReadFileRes::Err
            }
        }
    };
    apply_read_res_opt(
        &mut (*ig),
        base,
        bkind,
        &(res),
        tier,
        path,
        report_non_utf8,
        &mut (*bad),
        &mut (*errors),
    );
}

// pkg/walk/walk.blood:608
pub fn fs_read_text_quiet(mut path: &[u8]) -> Option<String> {
    let mut s: String = match decode_utf8_line(path) {
        Some(value) => value.to_owned(),
        None => return None,
    };
    match read_ignore_file_fs(&(s)) {
        IgnoreRead::Ok { data: data } => {
            match (|| -> Result<_, Malformed> { Ok({ Some((utf8(&(data)))?) }) })() {
                Ok(value) => value,
                Err(Malformed { .. }) => None,
            }
        }
        _ => None,
    }
}

// pkg/walk/walk.blood:619
pub fn git_exclude_path(mut dir: &[u8], mut kind: std_sys_FileKind) -> Option<Bytes> {
    let mut git_path: Bytes = join_path_bytes(dir, b".git");
    match kind {
        std_sys_FileKind::Dir => Some(join_path_bytes(&((git_path).as_slice()), b"info/exclude")),
        std_sys_FileKind::File => gitfile_exclude_at(dir, &((git_path).as_slice())),
        std_sys_FileKind::Symlink => {
            let mut s: String = match decode_utf8_line(&((git_path).as_slice())) {
                Some(value) => value.to_owned(),
                None => return None,
            };
            let mut resolved: Option<(String, std_sys_FileKind)> =
                match (|| -> Result<_, IoError> {
                    Ok({
                        let mut target: String = (std_sys_Fs_resolve(&(s)))?;
                        Some((target.to_owned(), ((std_sys_Fs_stat(&(target)))?).kind))
                    })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => None,
                };
            match resolved.clone() {
                Some(pair) => {
                    if let std_sys_FileKind::Dir = (pair.1) {
                        Some(join_path_bytes((pair.0).as_bytes(), b"info/exclude"))
                    } else if let std_sys_FileKind::File = (pair.1) {
                        gitfile_exclude_at(dir, (pair.0).as_bytes())
                    } else {
                        None
                    }
                }
                None => None,
            }
        }
        std_sys_FileKind::Other => None,
    }
}

// pkg/walk/walk.blood:647
pub fn gitfile_exclude_at(mut repo_dir: &[u8], mut git_file: &[u8]) -> Option<Bytes> {
    let mut ptr: String = match fs_read_text_quiet(git_file) {
        Some(value) => value.to_owned(),
        None => return None,
    };
    let (gitdir, common_path) = match gitfile_paths(repo_dir, &(ptr)) {
        Some(value) => value.clone(),
        None => return None,
    };
    Some(gitfile_exclude_path(
        &((gitdir).as_slice()),
        &(fs_read_text_quiet(&((common_path).as_slice()))),
    ))
}

// pkg/walk/walk.blood:653
pub fn fs_load_git_exclude(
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
    if let Some(excl) = (git_exclude_path(dir, git_kind)) {
        fs_load_file_tier(
            &mut (*ig),
            base,
            bkind,
            &((excl).as_slice()),
            Tier::Exclude,
            true,
            report_non_utf8,
            quiet_dir,
            &mut (*bad),
            &mut (*errors),
        );
    };
}

// pkg/walk/walk.blood:663
pub fn fs_ensure_global_ignore(mut core: &mut WalkCore, mut global_ignore: &Option<String>) -> () {
    if (*core).global_loaded {
        return ();
    };
    (*core).global_loaded = true;
    if let Some(p) = ((*global_ignore).clone())
        && (p.len() > 0usize)
    {
        if let Some(raw) = (read_bytes_quiet(&(p))) {
            Ignore_add_bytes_tiered_raw(
                &mut ((*core).global_ig),
                b"",
                BaseKind::UnderRoot,
                &((raw).as_slice()),
                Tier::Global,
            );
        };
    };
}

// pkg/walk/walk.blood:673
pub fn fs_push_root_ignores(
    mut w: &mut Walk,
    mut dir: &[u8],
    mut local_git: Option<std_sys_FileKind>,
) -> () {
    let mut canon: Bytes = match decode_utf8_line(dir) {
        Some(s) => raw_bytes_from_str(
            &(match (|| -> Result<_, IoError> { Ok({ (std_sys_Fs_resolve(&(s)))? }) })() {
                Ok(value) => value,
                Err(IoError { .. }) => std_path_normalize(&(s)),
            }),
        ),
        None => normalize_raw_path(dir),
    };
    let mut ancestors: Vec<RawAncestor> = collect_ancestors_bytes(&((canon).as_slice()));
    let mut anc_git: Option<(usize, std_sys_FileKind)> = None;
    if (matches!(local_git, None)) && !(matches!((*w).opts.gitignore, GitIgnorePolicy::Never)) {
        for i in 0..(ancestors).len() {
            let mut probe: Bytes = join_path_bytes(&((((ancestors)[i]).dir).as_slice()), b".git");
            if let Some(ps) = (decode_utf8_line(&((probe).as_slice()))) {
                let mut res: Option<std_sys_FileKind> = match (|| -> Result<_, IoError> {
                    Ok({ Some(((std_sys_Fs_stat(&(ps)))?).kind) })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => None,
                };
                if let Some(kind) = (res) {
                    anc_git = Some((i, kind));
                    break;
                };
            };
        }
    };
    let (is_repo, jobs) = plan_root_ignores(
        dir,
        &(ancestors),
        local_git,
        anc_git,
        (*w).opts.gitignore,
        ToolIgnore::Rgignore,
        (*w).opts.ignore,
    );
    let mut report_non_utf8: bool = (*w).opts.ignore.report_non_utf8;
    let mut quiet_dir: bool = true;
    (*w).repo = is_repo;
    let mut case_mode: CaseMode = if (*w).opts.ignore.ignore_file_case_insensitive {
        CaseMode::Insensitive
    } else {
        CaseMode::Sensitive
    };
    Ignore_set_fold(&mut ((*w).ig), case_mode);
    Ignore_set_fold(&mut ((*w).core.global_ig), case_mode);
    if (*w).repo && !((*w).opts.ignore.no_ignore_global) {
        fs_ensure_global_ignore(&mut ((*w).core), &((*w).opts.global_ignore));
    };
    for job in (jobs).iter().cloned() {
        match job.clone() {
            RootIgnoreJob::GitExclude {
                dir: gd,
                base: base,
                bkind: bkind,
                kind: kind,
            } => fs_load_git_exclude(
                &mut ((*w).ig),
                &((gd).as_slice()),
                &((base).as_slice()),
                bkind,
                kind,
                report_non_utf8,
                quiet_dir,
                &mut ((*w).bad),
                &mut ((*w).errors),
            ),
            RootIgnoreJob::File {
                path: path,
                base: base,
                bkind: bkind,
                tier: tier,
            } => fs_load_file_tier(
                &mut ((*w).ig),
                &((base).as_slice()),
                bkind,
                &((path).as_slice()),
                tier,
                true,
                report_non_utf8,
                quiet_dir,
                &mut ((*w).bad),
                &mut ((*w).errors),
            ),
        };
    }
}

// pkg/walk/walk.blood:705
pub fn fs_walk_push(mut w: &mut Walk, mut dir: Bytes, mut rel: Bytes, mut depth: usize) -> () {
    let mut list: Vec<std_sys_DirEntry> = match decode_utf8_line(&((dir).as_slice())) {
        Some(ds) => match (|| -> Result<_, IoError> { Ok({ (std_sys_Fs_list(&(ds)))? }) })() {
            Ok(value) => value,
            Err(IoError { .. }) => {
                note_walk_err(
                    &mut ((*w).bad),
                    &mut ((*w).errors),
                    lossy_path_bytes(&((dir).as_slice())),
                );
                return ();
            }
        },
        None => {
            note_walk_err(
                &mut ((*w).bad),
                &mut ((*w).errors),
                lossy_path_bytes(&((dir).as_slice())),
            );
            return ();
        }
    };
    let (mut slab, mut entries) = take_frame_bufs(&mut ((*w).core), 256usize);
    (entries).reserve((list).len());
    let mut dm: DirMeta = DirMeta {
        local_git: None,
        has_gitignore: false,
        has_ignore: false,
        has_rgignore: false,
        has_fdignore: false,
    };
    let mut scan_ig: bool = !((*w).opts.no_ignore);
    let mut quiet_dir: bool = true;
    for i in 0..(list).len() {
        let mut name: String = ((list)[i]).name.clone();
        let mut kind: std_sys_FileKind = ((list)[i]).kind;
        let mut hidden: bool = ((list)[i]).hidden;
        if scan_ig && (name.len() > 0usize) && ((name).as_bytes()[0usize] == 46u8) {
            record_dot_entry((name).as_bytes(), kind, &mut (dm));
        };
        let mut off: usize = (slab).len();
        if ((off > 0xffff_fffeusize) || (name.len() > 0xffff_fffeusize)) {
            note_walk_err(
                &mut ((*w).bad),
                &mut ((*w).errors),
                lossy_path_bytes(&((dir).as_slice())),
            );
            return ();
        };
        (slab).extend_from_slice((name).as_bytes());
        (entries).push(RawDirItem {
            off: (off as u32),
            len: (name.len() as u32),
            kind: kind,
            hidden: hidden,
            ino: 0usize,
            meta: BulkMeta {
                present: false,
                size: 0usize,
                disk: 0usize,
                mtime_ns: 0i64,
                mode: 0u16,
            },
        });
    }
    if (*w).opts.sorted && ((entries).len() > 1usize) {
        sort_raw_items(&((slab).as_slice()), &mut (entries));
    };
    let mut mark: (usize, usize) = Ignore_mark(&((*w).ig));
    let mut prev_repo: bool = (*w).repo;
    let mut prev_git_floor: usize = Ignore_peek_repo(&((*w).ig));
    if scan_ig {
        let mut dv: &[u8] = (dir).as_slice();
        let mut rv: &[u8] = (rel).as_slice();
        let mut report_non_utf8: bool = (*w).opts.ignore.report_non_utf8;
        let mut case_mode: CaseMode = if (*w).opts.ignore.ignore_file_case_insensitive {
            CaseMode::Insensitive
        } else {
            CaseMode::Sensitive
        };
        Ignore_set_fold(&mut ((*w).ig), case_mode);
        Ignore_set_fold(&mut ((*w).core.global_ig), case_mode);
        if (rv.len() == 0usize) {
            fs_push_root_ignores(&mut (*w), dv, dm.local_git);
        } else if let Some(gk) = (dm.local_git)
            && !(matches!((*w).opts.gitignore, GitIgnorePolicy::Never))
        {
            (*w).repo = true;
            prev_git_floor = Ignore_enter_repo(&mut ((*w).ig));
            if !((*w).opts.ignore.no_ignore_global) {
                fs_ensure_global_ignore(&mut ((*w).core), &((*w).opts.global_ignore));
            };
            if !((*w).opts.ignore.no_ignore_exclude) {
                fs_load_git_exclude(
                    &mut ((*w).ig),
                    dv,
                    rv,
                    BaseKind::UnderRoot,
                    gk,
                    report_non_utf8,
                    quiet_dir,
                    &mut ((*w).bad),
                    &mut ((*w).errors),
                );
            };
        };
        if dm.has_gitignore
            && ((*w).repo || (matches!((*w).opts.gitignore, GitIgnorePolicy::Always)))
        {
            let mut p: Bytes = join_path_bytes(dv, b".gitignore");
            fs_load_file_tier(
                &mut ((*w).ig),
                rv,
                BaseKind::UnderRoot,
                &((p).as_slice()),
                Tier::Gitignore,
                false,
                report_non_utf8,
                quiet_dir,
                &mut ((*w).bad),
                &mut ((*w).errors),
            );
        };
        if dm.has_ignore && !((*w).opts.ignore.no_ignore_dot) {
            let mut p: Bytes = join_path_bytes(dv, b".ignore");
            fs_load_file_tier(
                &mut ((*w).ig),
                rv,
                BaseKind::UnderRoot,
                &((p).as_slice()),
                Tier::Ignore,
                false,
                report_non_utf8,
                quiet_dir,
                &mut ((*w).bad),
                &mut ((*w).errors),
            );
        };
        if dm.has_rgignore && !((*w).opts.ignore.no_ignore_dot) {
            let mut p: Bytes = join_path_bytes(dv, b".rgignore");
            fs_load_file_tier(
                &mut ((*w).ig),
                rv,
                BaseKind::UnderRoot,
                &((p).as_slice()),
                Tier::Rgignore,
                false,
                report_non_utf8,
                quiet_dir,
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

// pkg/walk/walk.blood:765
pub fn Walk_next(mut w: &mut Walk) -> Option<Entry> {
    let mut cfg: WalkCfg = WalkCfg {
        hidden: (*w).opts.hidden,
        no_ignore: (*w).opts.no_ignore,
        max_depth: if ((*w).opts.max_depth == 0usize) {
            None
        } else {
            Some((*w).opts.max_depth)
        },
        enter_git: (*w).opts.enter_git,
        tool: ToolIgnore::Rgignore,
    };
    if (((*w).core.pending).len() > 0usize) {
        let mut p: PendingRawDir = ((*w).core.pending).pop().expect("nonempty buffer");
        fs_walk_push(&mut (*w), p.dir.clone(), p.rel.clone(), p.depth);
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
                NextStep::Yield { entry: entry } => return Some(raw_to_entry(entry.clone())),
                NextStep::NeedRoot => {
                    if ((*w).root_at >= ((*w).opts.roots).len()) {
                        return None;
                    };
                    let mut root: String = ((*w).opts.roots)[(*w).root_at].clone();
                    (*w).root_at = ((*w).root_at + 1usize);
                    let mut st: std_sys_Stat = match (|| -> Result<_, IoError> {
                        Ok({ (root_stat(&(root)))? })
                    })() {
                        Ok(value) => value,
                        Err(IoError { .. }) => {
                            note_walk_err(&mut ((*w).bad), &mut ((*w).errors), (root).to_owned());
                            continue;
                        }
                    };
                    match classify_root_stat(raw_bytes_from_str(&(root)), st, cfg.max_depth) {
                        RootAction::PushDir { dir: dir } => {
                            fs_walk_push(&mut (*w), dir.clone(), Vec::<u8>::new(), 0usize)
                        }
                        RootAction::Yield { entry: entry } => {
                            return Some(raw_to_entry(entry.clone()));
                        }
                        RootAction::Skip => (),
                    };
                }
            };
        }
    }
}

// pkg/walk/walk.blood:795
pub fn read_bytes_quiet(mut path: &str) -> Option<Bytes> {
    match read_ignore_file_fs(path) {
        IgnoreRead::Ok { data: data } => Some(data.clone()),
        _ => None,
    }
}

// pkg/walk/walk.blood:804
pub fn resolve_global_ignore(mut home: &str, mut xdg_config_home: &str) -> Option<String> {
    if ((*home).len() > 0usize) {
        if let Some(cfg_raw) = (read_bytes_quiet(&(std_path_join(home, ".gitconfig")))) {
            let mut cfg: String =
                match (|| -> Result<_, Malformed> { Ok({ (utf8(&(cfg_raw)))? }) })() {
                    Ok(value) => value,
                    Err(Malformed { .. }) => decode_utf8_lines(&((cfg_raw).as_slice())),
                };
            if let Some(excl) = (parse_gitconfig_excludes(&(cfg), home)) {
                return Some(excl.to_owned());
            };
        };
    };
    if ((*xdg_config_home).len() > 0usize) {
        return Some(std_path_join(xdg_config_home, "git/ignore"));
    };
    if ((*home).len() > 0usize) {
        return Some(std_path_join(home, ".config/git/ignore"));
    };
    None
}

// pkg/walk/walk.blood:818
pub fn resolve_global_ignore_env() -> Option<String> {
    let mut home: String = match std_sys_Env_var("HOME") {
        Some(h) => {
            if (h.len() > 0usize) {
                h
            } else {
                (std_sys_Env_var("USERPROFILE")).unwrap_or_else(|| "".to_owned())
            }
        }
        None => (std_sys_Env_var("USERPROFILE")).unwrap_or_else(|| "".to_owned()),
    };
    let mut xdg: String = (std_sys_Env_var("XDG_CONFIG_HOME")).unwrap_or_else(|| "".to_owned());
    resolve_global_ignore(&(home), &(xdg))
}

// pkg/walk/walk.blood:827
pub fn parse_gitconfig_excludes(mut text: &str, mut home: &str) -> Option<String> {
    let mut in_core: bool = false;
    let mut found: Option<String> = None;
    for raw in (std_text_split(text, "\n".to_owned())).iter().cloned() {
        let mut line: String = trim_ws(&(raw));
        if (((line.len() == 0usize) || ((line).as_bytes()[0usize] == 35u8))
            || ((line).as_bytes()[0usize] == 59u8))
        {
            continue;
        };
        if ((line).as_bytes()[0usize] == 91u8) {
            let mut rb: usize = 1usize;
            while (rb < line.len()) && ((line).as_bytes()[rb] != 93u8) {
                rb = (rb + 1usize);
            }
            if (rb >= line.len()) {
                continue;
            };
            in_core = std_text_eq_ignore_ascii_case(&(trim_ws(&(&(line)[1usize..rb]))), "core");
            line = trim_ws(&(&(line)[(rb + 1usize)..line.len()]));
            if (((line.len() == 0usize) || ((line).as_bytes()[0usize] == 35u8))
                || ((line).as_bytes()[0usize] == 59u8))
            {
                continue;
            };
        };
        if !(in_core) {
            continue;
        };
        let mut eq: usize = 0usize;
        while (eq < line.len()) && ((line).as_bytes()[eq] != 61u8) {
            eq = (eq + 1usize);
        }
        if ((eq >= line.len())
            || !(std_text_eq_ignore_ascii_case(&(trim_ws(&(&(line)[0..eq]))), "excludesfile")))
        {
            continue;
        };
        if let Some(val) = (parse_gitconfig_value(&(&(line)[(eq + 1usize)..line.len()]))) {
            found = if (val.len() == 0usize) {
                None
            } else {
                expand_tilde(&(val), home)
            };
        };
    }
    found.clone()
}

// pkg/walk/walk.blood:852
pub fn parse_gitconfig_value(mut raw: &str) -> Option<String> {
    let mut i: usize = 0usize;
    while (i < (*raw).len()) && is_space_or_tab((raw).as_bytes()[i]) {
        i = (i + 1usize);
    }
    let mut buf: Bytes = Vec::<u8>::with_capacity(((*raw).len() - i));
    let mut in_quote: bool = false;
    let mut last_non_ws: usize = 0usize;
    while (i < (*raw).len()) {
        let mut b: u8 = (raw).as_bytes()[i];
        if in_quote {
            if (b == 34u8) {
                in_quote = false;
                last_non_ws = (buf).len();
                i = (i + 1usize);
            } else if (b == 92u8) && ((i + 1usize) < (*raw).len()) {
                let mut n: u8 = (raw).as_bytes()[(i + 1usize)];
                (buf).push(if (n == 116u8) {
                    9u8
                } else if (n == 110u8) {
                    10u8
                } else {
                    n
                });
                last_non_ws = (buf).len();
                i = (i + 2usize);
            } else {
                (buf).push(b);
                last_non_ws = (buf).len();
                i = (i + 1usize);
            };
        } else if (((b == 35u8) || (b == 59u8)) || (b == 13u8)) {
            break;
        } else if (b == 34u8) {
            in_quote = true;
            i = (i + 1usize);
        } else if (b == 92u8) && ((i + 1usize) < (*raw).len()) {
            (buf).push((raw).as_bytes()[(i + 1usize)]);
            last_non_ws = (buf).len();
            i = (i + 2usize);
        } else {
            (buf).push(b);
            if !(is_space_or_tab(b)) {
                last_non_ws = (buf).len();
            };
            i = (i + 1usize);
        };
    }
    (buf).truncate(last_non_ws);
    match (|| -> Result<_, Malformed> { Ok({ Some((utf8(&(buf)))?) }) })() {
        Ok(value) => value,
        Err(Malformed { .. }) => None,
    }
}

// pkg/walk/walk.blood:881
pub fn expand_tilde_in(
    mut path: &str,
    mut home: &str,
    mut flavor: std_path_PathFlavor,
) -> Option<String> {
    if ((*path).len() == 0usize) {
        return None;
    };
    if ((path).as_bytes()[0usize] != 126u8) {
        return Some((path).to_owned());
    };
    if ((*home).len() == 0usize) {
        return None;
    };
    if ((*path).len() == 1usize) {
        return Some((home).to_owned());
    };
    if !(std_path_is_sep_in(flavor, (path).as_bytes()[1usize])) {
        return None;
    };
    if ((*path).len() == 2usize) {
        return Some((home).to_owned());
    };
    Some(std_path_join(
        home,
        &((&(path)[2usize..(*path).len()]).to_owned()),
    ))
}

// pkg/walk/walk.blood:891
pub fn expand_tilde(mut path: &str, mut home: &str) -> Option<String> {
    expand_tilde_in(path, home, std_path_host_flavor())
}

// pkg/walk/walk.blood:896
pub fn root_stat(mut root: &str) -> Result<std_sys_Stat, IoError> {
    Ok({
        let mut st: std_sys_Stat = (std_sys_Fs_stat(root))?;
        if !(matches!(st.kind, std_sys_FileKind::Symlink)) {
            return Ok(st);
        };
        (std_sys_Fs_stat(&((std_sys_Fs_resolve(root))?)))?
    })
}
