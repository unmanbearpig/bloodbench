// Ported from apps/bgrep/test_helpers_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/test_helpers_tests.blood:6
pub fn t_dp(mut path: &[u8], mut strip_dot: bool) -> String {
    let mut b: Bytes = display_path_bytes(path, strip_dot);
    path_lossy(&((b).as_slice()))
}

// apps/bgrep/test_helpers_tests.blood:11
pub fn t_dp_for(mut path: &[u8], mut strip_dot: bool, mut target_os: u8) -> String {
    let mut b: Bytes = display_path_bytes_for(path, strip_dot, target_os);
    path_lossy(&((b).as_slice()))
}

// apps/bgrep/test_helpers_tests.blood:16
pub fn t_msp(mut root: &[u8], mut prefix_mode: RootPrefix) -> String {
    let mut b: Bytes = make_shown_prefix_bytes(root, prefix_mode);
    path_lossy(&((b).as_slice()))
}

// apps/bgrep/test_helpers_tests.blood:21
pub fn t_msp_in(
    mut root: &[u8],
    mut prefix_mode: RootPrefix,
    mut flavor: std_path_PathFlavor,
) -> String {
    let mut b: Bytes = make_shown_prefix_bytes_in(root, prefix_mode, flavor);
    path_lossy(&((b).as_slice()))
}

// apps/bgrep/test_helpers_tests.blood:26
pub fn t_fsl_in(
    mut shown_prefix: &[u8],
    mut parent_rel: &[u8],
    mut leaf: &[u8],
    mut need_path: bool,
    mut flavor: std_path_PathFlavor,
) -> String {
    let mut b: Bytes =
        format_shown_leaf_bytes_in(shown_prefix, parent_rel, leaf, need_path, flavor);
    path_lossy(&((b).as_slice()))
}

// apps/bgrep/test_helpers_tests.blood:32
pub fn t_fresh(mut name: &str) -> Result<String, Many> {
    Ok({
        let mut root: String = (std_os_temp_dir("/tmp".to_owned(), name.to_owned()))?;
        (std_sys_Fs_remove_tree(&(root)))?;
        (std_sys_Fs_make_dir_all(&(root)))?;
        root.to_owned()
    })
}

// apps/bgrep/test_helpers_tests.blood:40
pub fn t_text(mut root: &str, mut name: &str, mut text: &str) -> Result<String, IoError> {
    Ok({
        let mut p: String = t_host_join(root, name);
        let mut v: Vec<u8> = (text).as_bytes().to_vec();
        (std_sys_Fs_write(&(p), &(v)))?;
        (p).to_owned()
    })
}

// apps/bgrep/test_helpers_tests.blood:48
pub fn t_binary(
    mut root: &str,
    mut name: &str,
    mut pre: &str,
    mut nul_run: usize,
    mut post: &str,
) -> Result<String, IoError> {
    Ok({ (t_binary_records(root, name, pre, nul_run, post, 0))? })
}

// apps/bgrep/test_helpers_tests.blood:53
pub fn t_nuls(mut root: &str, mut name: &str, mut n: usize) -> Result<String, IoError> {
    Ok({ (t_binary(root, name, "", n, ""))? })
}

// apps/bgrep/test_helpers_tests.blood:58
pub fn t_record(mut out: &str, mut body: &str) -> bool {
    ((((*out).len() == ((*body).len() + 1)) && (out).starts_with(body))
        && ((out).as_bytes()[((*out).len() - 1)] == 0u8))
}

// apps/bgrep/test_helpers_tests.blood:63
pub fn t_opts(mut argv: &[String]) -> Result<Options, Fault> {
    Ok({
        let mut opts: Options = (parse_argv(&(argv)))?;
        normalize_multiline(&mut (opts));
        apply_output_defaults(
            &mut (opts),
            OutputEnv {
                stdout_tty: false,
                single_file: false,
                sole_stdin: false,
            },
        );
        opts.clone()
    })
}

// apps/bgrep/test_helpers_tests.blood:71
pub fn t_parse_fails(mut argv: &[String]) -> bool {
    match (|| -> Result<_, Fault> {
        Ok({
            let mut _o: Options = (parse_argv(&(argv)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help | Fault::Version | Fault::TypeList) => false,
        Err(e) => unreachable!("{e:?}"),
    }
}

// apps/bgrep/test_helpers_tests.blood:82
pub fn t_search(
    mut path: &str,
    mut args: &[String],
    mut origin: PathOrigin,
) -> Result<(FileHit, String), Many> {
    Ok({
        let mut opts: Options = (t_opts(&(args)))?;
        let mut e: Engine = (Engine_new(&(opts)))?;
        let mut color: bool = matches!(opts.color, std_sys_ColorMode::Always);
        let mut shape: Shape = file_shape(&(opts));
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
        if let Shape::Context = (shape) {
            Ctx_begin_file(&mut (ctx));
        };
        let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
        let mut sink: Bytes = Vec::<u8>::new();
        let mut hit: FileHit = (search_file(
            (path).as_bytes(),
            &(opts),
            &(e),
            color,
            origin,
            &mut (scratch),
            &mut (sink),
            &mut (ctx),
            SinkMode::Buffer,
        ))?;
        (
            hit,
            String::from_utf8_lossy(&((sink).as_slice())).into_owned(),
        )
    })
}

// apps/bgrep/test_helpers_tests.blood:96
pub fn t_zip(mut path: &str, mut argv: &[String]) -> Result<(FileHit, String), Many> {
    Ok({
        let mut opts: Options = (t_opts(&(argv)))?;
        let mut e: Engine = (Engine_new(&(opts)))?;
        let mut color: bool = matches!(opts.color, std_sys_ColorMode::Always);
        let mut sink: Bytes = Vec::<u8>::new();
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
        let mut hit: FileHit = (search_compressed_path(
            (path).as_bytes(),
            &(opts),
            &(e),
            color,
            file_shape(&(opts)),
            &mut (sink),
            &mut (ctx),
            SinkMode::Buffer,
        ))?;
        (
            hit,
            String::from_utf8_lossy(&((sink).as_slice())).into_owned(),
        )
    })
}

// apps/bgrep/test_helpers_tests.blood:106
pub fn t_cleanup(mut root: &str) -> () {
    let mut _ok: bool = match (|| -> Result<_, IoError> {
        Ok({
            (std_sys_Fs_remove_tree(root))?;
            true
        })
    })() {
        Ok(value) => value,
        Err(IoError { .. }) => false,
    };
    ();
}

// apps/bgrep/test_helpers_tests.blood:122
pub fn t_host_join(mut base: &str, mut rel: &str) -> String {
    let mut part: String = t_host_path(rel);
    std_path_join_in(std_path_host_flavor(), base.to_owned(), part.to_owned())
}

// apps/bgrep/test_helpers_tests.blood:128
pub fn t_host_path(mut posix_rel: &str) -> String {
    let mut sep: u8 = path_sep_for(std_path_host_flavor());
    if (sep == b'/') {
        return (posix_rel).to_owned();
    };
    let mut out: String = String::with_capacity((*posix_rel).len());
    let mut run_start: usize = 0;
    for i in 0..(*posix_rel).len() {
        if ((posix_rel).as_bytes()[i] == b'/') {
            if (i > run_start) {
                (out).push_str(&(&(posix_rel)[run_start..i]));
            };
            (out).push_str(&(std_text_from_scalar((sep as u32))));
            run_start = (i + 1);
        };
    }
    if (run_start < (*posix_rel).len()) {
        (out).push_str(&(&(posix_rel)[run_start..(*posix_rel).len()]));
    };
    out.to_owned()
}

// apps/bgrep/test_helpers_tests.blood:147
pub fn argv_opts(mut argv: &[String]) -> Result<Options, Fault> {
    Ok({
        let mut opts: Options = (parse_argv(&(argv)))?;
        normalize_multiline(&mut (opts));
        opts.clone()
    })
}

// apps/bgrep/test_helpers_tests.blood:154
pub fn parse_fails(mut argv: &Vec<String>) -> bool {
    t_parse_fails(&((*argv).as_slice()))
}

// apps/bgrep/test_helpers_tests.blood:159
pub fn t_walk_hits(mut root: &str, mut args: &[String]) -> Result<(bool, String), Many> {
    Ok({
        let (res, out) = (t_walk_result(root, &(args)))?;
        (res.matched, out.to_owned())
    })
}

// apps/bgrep/test_helpers_tests.blood:165
pub fn t_parallel_walk(
    mut root: &str,
    mut opts: &Options,
    mut workers: usize,
) -> Result<(bool, bool, String), Many> {
    Ok({
        let mut e: Engine = (Engine_new(&(*opts)))?;
        let mut totals: Totals = Totals {
            searches: 0,
            matched_files: 0,
            bytes: 0,
            lines: 0,
            matches: 0,
            bytes_printed: 0,
            elapsed_ns: 0,
        };
        let mut sink: Bytes = Vec::<u8>::with_capacity(4096);
        let mut ctx: Ctx = Ctx_new((*opts).before, (*opts).after);
        let mut excludes: Vec<walk_Glob> = walk_excludes(&((*opts).globs));
        let mut out: ParDirOutcome = (par_search_dir(
            (root).as_bytes(),
            RootPrefix::Keep,
            &(None),
            &((excludes).as_slice()),
            &(*opts),
            &(e),
            false,
            workers,
            SinkMode::Buffer,
            &mut (totals),
            &mut (sink),
            &mut (ctx),
        ))?;
        (out.matched, out.had_error, (utf8(&(sink)))?)
    })
}

// apps/bgrep/test_helpers_tests.blood:179
pub fn t_link_file(mut target: &str, mut link: &str) -> Result<bool, IoError> {
    Ok({ (std_test_try_make_file_link(link.to_owned(), target.to_owned()))? })
}

// apps/bgrep/test_helpers_tests.blood:183
pub fn traversal_bytes(mut s: &str) -> Vec<u8> {
    (s).as_bytes().to_vec()
}

// apps/bgrep/test_helpers_tests.blood:186
pub fn t_mkfifo(mut path: &str) -> bool {
    let mut cmd: std_sys_Command = std_sys_command("mkfifo");
    std_sys_arg(&mut (cmd), path);
    match (|| -> Result<_, IoError> {
        Ok({
            let mut _o: std_sys_Output = (std_sys_Process_run_status(cmd.clone()))?;
            true
        })
    })() {
        Ok(value) => value,
        Err(IoError { .. }) => false,
        Err(_) => false,
    }
}

// apps/bgrep/test_helpers_tests.blood:193
pub fn t_walk_result(mut root: &str, mut args: &[String]) -> Result<(ParDirOutcome, String), Many> {
    Ok({
        let mut opts: Options = (t_opts(&(args)))?;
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
        let mut res: ParDirOutcome = (par_search_dir(
            (root).as_bytes(),
            RootPrefix::Keep,
            &(None),
            &([]),
            &(opts),
            &((Engine_new(&(opts)))?),
            false,
            2,
            SinkMode::Buffer,
            &mut (totals),
            &mut (sink),
            &mut (ctx),
        ))?;
        (
            res,
            String::from_utf8_lossy(&((sink).as_slice())).into_owned(),
        )
    })
}

// apps/bgrep/test_helpers_tests.blood:203
pub fn t_binary_records(
    mut root: &str,
    mut name: &str,
    mut head: &str,
    mut nuls: usize,
    mut tail: &str,
    mut tail_nuls: usize,
) -> Result<String, IoError> {
    Ok({
        let mut p: String = t_host_join(root, name);
        let mut v: Vec<u8> = (head).as_bytes().to_vec();
        for _i in 0..nuls {
            (v).push(0u8);
        }
        let mut tb: Vec<u8> = (tail).as_bytes().to_vec();
        (v).extend_from_slice(&((tb).as_slice()));
        for _i in 0..tail_nuls {
            (v).push(0u8);
        }
        (std_sys_Fs_write(&(p), &(v)))?;
        (p).to_owned()
    })
}

// apps/bgrep/test_helpers_tests.blood:215
pub fn argv_has_no_config(mut argv: &[String]) -> bool {
    let mut raw: Vec<Bytes> = roots_from_text(&(argv));
    argv_has_no_config_bytes(&((raw).as_slice()))
}

// apps/bgrep/test_helpers_tests.blood:221
pub fn format_type_list_for_argv(mut argv: &[String]) -> String {
    let mut raw: Vec<Bytes> = roots_from_text(&(argv));
    format_type_list_for_argv_bytes(&((raw).as_slice()))
}

// apps/bgrep/test_helpers_tests.blood:227
pub fn parse_argv(mut argv: &[String]) -> Result<Options, Fault> {
    Ok({
        let mut raw: Vec<Bytes> = roots_from_text(&(argv));
        (parse_argv_bytes(&((raw).as_slice())))?
    })
}
