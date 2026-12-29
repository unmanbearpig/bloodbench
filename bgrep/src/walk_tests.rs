// Ported from apps/bgrep/walk_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/walk_tests.blood:4
/// colour writes ripgrep's escapes around the path, line number and match
#[test]
fn test_walk_tests_4() -> Result<(), TestError> {
    let mut data: Vec<u8> = text("x\nfoo foo\n");
    let mut needle: Vec<u8> = text("foo");
    let mut got: Scan = lit_scan(&((data).as_slice()), &((needle).as_slice()), false);
    let mut out: Bytes = Vec::<u8>::with_capacity(256);
    render_human(
        &mut (out),
        ("a.txt").as_bytes(),
        &((data).as_slice()),
        &(got),
        1,
        0,
        ":",
        t_fmt(true, true, true),
        &(None),
        &(t_empty_engine()),
    );
    assert!(
        ((utf8(&(out)))?
            == "\x1b[0m\x1b[35ma.txt\x1b[0m:\x1b[0m\x1b[32m2\x1b[0m:\x1b[0m\x1b[1m\x1b[31mfoo\x1b[0m \x1b[0m\x1b[1m\x1b[31mfoo\x1b[0m\n")
    );
    Ok(())
}

// apps/bgrep/walk_tests.blood:13
/// the walk reads .gitignore, .git/info/exclude and .ignore, with .ignore winning
#[test]
fn test_walk_tests_13() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,EmptyEnv,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_walk".to_owned()))?;
            (std_os_mkdir_all(std_path_join(&(root), "src")))?;
            (std_os_mkdir_all(std_path_join(&(root), "build")))?;
            (std_os_mkdir_all(std_path_join(&(root), ".hid")))?;
            (std_os_mkdir_all(std_path_join(&(root), ".git/info")))?;
            (std_sys_write_text(&(std_path_join(&(root), "a.log")), "x\n"))?;
            (std_sys_write_text(&(std_path_join(&(root), "keep.log")), "x\n"))?;
            (std_sys_write_text(&(std_path_join(&(root), "excluded.txt")), "x\n"))?;
            (std_sys_write_text(&(std_path_join(&(root), "any.txt")), "x\n"))?;
            (std_sys_write_text(&(std_path_join(&(root), "build/x.txt")), "x\n"))?;
            (std_sys_write_text(&(std_path_join(&(root), "src/c.txt")), "x\n"))?;
            (std_sys_write_text(&(std_path_join(&(root), "src/d.log")), "x\n"))?;
            (std_sys_write_text(&(std_path_join(&(root), "src/keep.log")), "x\n"))?;
            (std_sys_write_text(&(std_path_join(&(root), ".hid/h.txt")), "x\n"))?;
            (std_sys_write_text(
                &(std_path_join(&(root), ".gitignore")),
                "*.log\n!keep.log\nbuild/\nsrc/c.txt\n",
            ))?;
            (std_sys_write_text(
                &(std_path_join(&(root), ".git/info/exclude")),
                "excluded.txt\n",
            ))?;
            (std_sys_write_text(
                &(std_path_join(&(root), ".ignore")),
                "any.txt\n!src/c.txt\n",
            ))?;
            let mut out: Vec<String> = Vec::<String>::new();
            assert!(matches!(
                collect_files(
                    &(root),
                    &(Options_new()),
                    walk_GitIgnorePolicy::ForceRepo,
                    &mut (out)
                ),
                None
            ));
            assert!(((out).len() == 3));
            assert!(((out)[0]).ends_with(&(t_host_path("/keep.log"))));
            assert!(((out)[1]).ends_with(&(t_host_path("/src/c.txt"))));
            assert!(((out)[2]).ends_with(&(t_host_path("/src/keep.log"))));
            let mut plain: Vec<String> = Vec::<String>::new();
            assert!(matches!(
                collect_files(
                    &(root),
                    &(Options_new()),
                    walk_GitIgnorePolicy::Never,
                    &mut (plain)
                ),
                None
            ));
            assert!(((plain).len() == 7));
            let mut g: walk_Glob = walk_Glob_parse("!**/skip.me");
            assert!(walk_Glob_matches(&(g), "a/skip.me", walk_EntryKind::File));
            assert!(!(walk_Glob_matches(&(g), "a/skip.me.not", walk_EntryKind::File)));
            let mut only: Vec<walk_Glob> =
                vec![walk_Glob_parse("*.txt"), walk_Glob_parse("!no.txt")];
            assert!(walk_allowed(&(only), "a.txt", walk_EntryKind::File));
            assert!(!(walk_allowed(&(only), "a.md", walk_EntryKind::File)));
            assert!(!(walk_allowed(&(only), "no.txt", walk_EntryKind::File)));
            (std_os_remove_all(root.to_owned()))?;
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:52
/// metacharacter-free patterns stay on the literal SIMD path
#[test]
fn test_walk_tests_52() -> Result<(), TestError> {
    assert!(!(needs_regex("fn main")));
    assert!(!(needs_regex("hello world")));
    assert!(needs_regex("fn [a-z_]+\\("));
    assert!(needs_regex("struct|enum"));
    assert!(needs_regex("a.b"));
    assert!(needs_regex("^fn "));
    let mut fn_hints: Vec<String> = (literal_hints("fn [a-z_]+\\("))?;
    assert!((((fn_hints).len() == 1) && ((fn_hints)[0] == "fn ")));
    let mut anchor_hints: Vec<String> = (literal_hints("^fn "))?;
    assert!((((anchor_hints).len() == 1) && ((anchor_hints)[0] == "fn ")));
    let mut alt_hints: Vec<String> = (literal_hints("struct|enum"))?;
    assert!(
        ((((alt_hints).len() == 2) && ((alt_hints)[0] == "struct")) && ((alt_hints)[1] == "enum"))
    );
    let mut grp_hints: Vec<String> = (literal_hints("(foo|bar)"))?;
    assert!(((((grp_hints).len() == 2) && ((grp_hints)[0] == "foo")) && ((grp_hints)[1] == "bar")));
    assert!((((literal_hints("(foo|bar)?"))?).len() == 0));
    Ok(())
}

// apps/bgrep/walk_tests.blood:70
/// a streamed file prints exactly what the whole-buffer path prints
#[test]
fn test_walk_tests_70() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_huge".to_owned()))?;
            let mut path: String = std_path_join(&(root), "big.log");
            let mut needle_line: Vec<u8> = text("needle here\n");
            let mut filler_line: Vec<u8> = text("lorem ipsum dolor sit amet consectetur\n");
            let mut body: Vec<u8> = Vec::<u8>::with_capacity(5400000);
            let mut i: usize = 0;
            while ((body).len() < 5300000) {
                if ((i % 1000) == 0) {
                    (body).extend_from_slice(&((needle_line).as_slice()));
                } else {
                    (body).extend_from_slice(&((filler_line).as_slice()));
                };
                i = (i + 1);
            }
            (std_sys_Fs_write(&(path), &(body)))?;
            let mut data: Vec<u8> = (std_sys_Fs_read(path.to_owned()))?;
            assert!(((data).len() > 4194304));
            let mut opts: Options = Options_new();
            opts.query = "needle".to_owned();
            opts.fixed = true;
            let mut e: Engine = (Engine_new(&(opts)))?;
            let mut scratch: Bytes = Vec::<u8>::with_capacity(65536);
            let mut sink: Bytes = Vec::<u8>::with_capacity(65536);
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut hit: FileHit = (search_file(
                (path).as_bytes(),
                &(opts),
                &(e),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut streamed: String = (utf8(&(sink)))?;
            let mut none: Option<usize> = None;
            let mut found: Scan = (scan_whole(&((data).as_slice()), &(opts), &(e), none, false))?;
            let mut want: Bytes = Vec::<u8>::with_capacity(65536);
            render_human(
                &mut (want),
                (path).as_bytes(),
                &((data).as_slice()),
                &(found),
                1,
                0,
                ":",
                t_fmt(false, true, true),
                &(None),
                &(t_empty_engine()),
            );
            assert!((streamed == (utf8(&(want)))?));
            assert!((hit.matched_lines == (found.lines).len()));
            assert!((hit.searched == (data).len()));
            (std_os_remove_all(root.to_owned()))?;
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:109
/// a gitignore glob matches a ** prefix at any depth
#[test]
fn test_walk_tests_109() -> Result<(), TestError> {
    assert!(walk_glob_at(
        "**/*.log",
        0,
        "x.log",
        0,
        walk_CaseMode::Sensitive
    ));
    assert!(walk_glob_at(
        "**/*.log",
        0,
        "a/x.log",
        0,
        walk_CaseMode::Sensitive
    ));
    assert!(walk_glob_at(
        "**/*.log",
        0,
        "a/b/x.log",
        0,
        walk_CaseMode::Sensitive
    ));
    assert!(walk_glob_at(
        "**/*.log",
        0,
        "a/b/c/x.log",
        0,
        walk_CaseMode::Sensitive
    ));
    assert!(!(walk_glob_at("**/*.log", 0, "x.log/y", 0, walk_CaseMode::Sensitive)));
    assert!(!(walk_glob_at("**/*.log", 0, "a/b/x.log.keep", 0, walk_CaseMode::Sensitive)));
    assert!(walk_glob_at(
        "**/foo",
        0,
        "foo",
        0,
        walk_CaseMode::Sensitive
    ));
    assert!(walk_glob_at(
        "**/foo",
        0,
        "a/foo",
        0,
        walk_CaseMode::Sensitive
    ));
    assert!(walk_glob_at(
        "**/foo",
        0,
        "a/b/foo",
        0,
        walk_CaseMode::Sensitive
    ));
    assert!(!(walk_glob_at("**/foo", 0, "a/xfoo", 0, walk_CaseMode::Sensitive)));
    assert!(walk_glob_at(
        "a/**/b",
        0,
        "a/b",
        0,
        walk_CaseMode::Sensitive
    ));
    assert!(walk_glob_at(
        "a/**/b",
        0,
        "a/x/b",
        0,
        walk_CaseMode::Sensitive
    ));
    assert!(walk_glob_at(
        "a/**/b",
        0,
        "a/x/y/b",
        0,
        walk_CaseMode::Sensitive
    ));
    assert!(!(walk_glob_at("a/**/b", 0, "a/b/c", 0, walk_CaseMode::Sensitive)));
    assert!(!(walk_glob_at("a/**/b", 0, "ab", 0, walk_CaseMode::Sensitive)));
    assert!(walk_glob_at("a/**", 0, "a/b", 0, walk_CaseMode::Sensitive));
    assert!(!(walk_glob_at("a/**", 0, "a", 0, walk_CaseMode::Sensitive)));
    assert!(walk_glob_at(
        "**",
        0,
        "anything/at/all",
        0,
        walk_CaseMode::Sensitive
    ));
    Ok(())
}

// apps/bgrep/walk_tests.blood:130
/// an empty negation or slash line in an ignore file is skipped
#[test]
fn test_walk_tests_130() -> Result<(), TestError> {
    let mut ig: walk_Ignore = walk_Ignore_empty();
    walk_Ignore_add(&mut (ig), "", "!\n/\n!/\n**/*.log\n");
    assert!(((ig.rules).len() == 1));
    assert!(walk_Ignore_ignored(
        &(ig),
        "a/b/x.log",
        walk_EntryKind::File
    ));
    assert!(!(walk_Ignore_ignored(&(ig), "a/b/x.txt", walk_EntryKind::File)));
    Ok(())
}

// apps/bgrep/walk_tests.blood:138
/// bgrep walk surfaces bad ignore files, prunes negated dirs, and honors glob order
#[test]
fn test_walk_tests_138() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,EmptyEnv,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_wbad".to_owned()))?;
            (std_os_mkdir_all(std_path_join(&(root), "drop")))?;
            (std_os_mkdir_all(std_path_join(&(root), "sub/drop")))?;
            let mut drop_gi: Vec<u8> = ("*.none\n").as_bytes().to_vec();
            (drop_gi).push(0xffu8);
            (std_sys_Fs_write(&(std_path_join(&(root), "drop/.gitignore")), &(drop_gi)))?;
            (std_sys_write_text(&(std_path_join(&(root), "drop/x.txt")), "x\n"))?;
            (std_sys_write_text(&(std_path_join(&(root), "sub/drop/y.txt")), "x\n"))?;
            (std_sys_write_text(&(std_path_join(&(root), "a.log")), "x\n"))?;
            (std_sys_write_text(&(std_path_join(&(root), "keep.log")), "x\n"))?;
            (std_sys_write_text(&(std_path_join(&(root), "plain.txt")), "x\n"))?;
            let mut prune: Options = Options_new();
            (prune.globs).push(walk_Glob_parse("!/drop/"));
            let mut pfiles: Vec<String> = Vec::<String>::new();
            let mut pbad: Option<String> = collect_files(
                &(root),
                &(prune),
                walk_GitIgnorePolicy::ForceRepo,
                &mut (pfiles),
            );
            assert!(matches!(pbad, None));
            assert!(((pfiles).len() == 4));
            let mut pwo: walk_Options = walk_opts(
                &(vec![(root).to_owned()]),
                &(prune),
                walk_GitIgnorePolicy::ForceRepo,
            );
            pwo.ignore.report_non_utf8 = true;
            let mut pw: walk_Walk = walk_Walk_new(&(pwo));
            while let Some(_) = (walk_Walk_next(&mut (pw))) {}
            assert!(matches!(pw.bad, None));
            let mut all: Vec<String> = Vec::<String>::new();
            assert!(matches!(
                collect_files(
                    &(root),
                    &(Options_new()),
                    walk_GitIgnorePolicy::ForceRepo,
                    &mut (all)
                ),
                None
            ));
            let mut rwo: walk_Options = walk_opts(
                &(vec![(root).to_owned()]),
                &(Options_new()),
                walk_GitIgnorePolicy::ForceRepo,
            );
            rwo.ignore.report_non_utf8 = true;
            let mut rw: walk_Walk = walk_Walk_new(&(rwo));
            while let Some(_) = (walk_Walk_next(&mut (rw))) {}
            assert!(matches!(rw.bad, Some(_)));
            let mut order: Options = Options_new();
            (order.globs).push(walk_Glob_parse("!*.log"));
            (order.globs).push(walk_Glob_parse("keep.log"));
            let mut ofiles: Vec<String> = Vec::<String>::new();
            let mut _obad: Option<String> = collect_files(
                &(root),
                &(order),
                walk_GitIgnorePolicy::Never,
                &mut (ofiles),
            );
            assert!(
                (((ofiles).len() == 1) && ((ofiles)[0]).ends_with(&(t_host_path("/keep.log"))))
            );
            let mut st: std_sys_Stat = (walk_root_stat(&(root)))?;
            assert!(matches!(st.kind, std_sys_FileKind::Dir));
            (std_os_remove_all(root.to_owned()))?;
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:193
/// parse_argv supports -g, -gPAT, --glob, and --glob=
#[test]
fn test_walk_tests_193() -> Result<(), TestError> {
    let mut o: Options = (argv_opts(
        &([
            "-g".to_owned(),
            "*.blood".to_owned(),
            "-g!*.tmp".to_owned(),
            "--glob".to_owned(),
            "src/**".to_owned(),
            "--glob=!target/**".to_owned(),
            "needle".to_owned(),
            "dir".to_owned(),
        ]),
    ))?;
    assert!(((o.globs).len() == 4));
    assert!(((((o.globs)[0]).pattern == "*.blood") && !(((o.globs)[0]).negated)));
    assert!(((((o.globs)[1]).pattern == "*.tmp") && ((o.globs)[1]).negated));
    assert!(((((o.globs)[2]).pattern == "src/**") && !(((o.globs)[2]).negated)));
    assert!(((((o.globs)[3]).pattern == "target/**") && ((o.globs)[3]).negated));
    assert!((o.query == "needle"));
    assert!((((o.roots).len() == 1) && root_is(&(o), 0, "dir")));
    assert!(parse_fails(&(vec!["-g".to_owned()])));
    assert!(parse_fails(&(vec!["--glob".to_owned()])));
    Ok(())
}

// apps/bgrep/walk_tests.blood:206
/// -e and --regexp collect multiple patterns and treat all positionals as paths
#[test]
fn test_walk_tests_206() -> Result<(), TestError> {
    let mut o: Options = (argv_opts(
        &([
            "dir1".to_owned(),
            "-e".to_owned(),
            "foo".to_owned(),
            "-ebar".to_owned(),
            "--regexp".to_owned(),
            "baz".to_owned(),
            "--regexp=qux".to_owned(),
            "dir2".to_owned(),
        ]),
    ))?;
    assert!(((o.patterns).len() == 4));
    assert!(
        (((((o.patterns)[0] == "foo") && ((o.patterns)[1] == "bar"))
            && ((o.patterns)[2] == "baz"))
            && ((o.patterns)[3] == "qux"))
    );
    assert!(((((o.roots).len() == 2) && root_is(&(o), 0, "dir1")) && root_is(&(o), 1, "dir2")));
    let mut dash: Options = (argv_opts(&(["-e".to_owned(), "-foo".to_owned()])))?;
    assert!((((dash.patterns).len() == 1) && ((dash.patterns)[0] == "-foo")));
    assert!((((dash.roots).len() == 1) && root_is(&(dash), 0, ".")));
    assert!(parse_fails(&(vec!["-e".to_owned()])));
    assert!(parse_fails(&(vec!["--regexp".to_owned()])));
    let mut empty: Vec<String> = Vec::<String>::new();
    assert!(parse_fails(&(empty)));
    let mut scoped: Options = (argv_opts(
        &([
            "-e".to_owned(),
            "(?i)foo".to_owned(),
            "-e".to_owned(),
            "bar".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("FOO\nBAR\nbar\n", &(scoped)))? == "a.txt:1:FOO\na.txt:3:bar\n"));
    let mut fixed: Options = (argv_opts(
        &([
            "-F".to_owned(),
            "-e".to_owned(),
            "a+b".to_owned(),
            "-e".to_owned(),
            "c*d".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("a+b\naab\nc*d\n", &(fixed)))? == "a.txt:1:a+b\na.txt:3:c*d\n"));
    let mut fixed_word_empty: Options = (argv_opts(
        &([
            "-F".to_owned(),
            "-w".to_owned(),
            "-e".to_owned(),
            "".to_owned(),
            "-e".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("foobar\nfoo bar\n", &(fixed_word_empty)))? == "a.txt:2:foo bar\n"));
    let mut fixed_nl: Options = (argv_opts(
        &([
            "-F".to_owned(),
            "-e".to_owned(),
            "a\nb".to_owned(),
            "-e".to_owned(),
            "ok".to_owned(),
        ]),
    ))?;
    let mut nl_refused: bool = match (|| -> Result<_, rx_Refused> {
        Ok({
            let mut _e: Engine = (Engine_new(&(fixed_nl)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(rx_Refused { .. }) => true,
    };
    assert!(nl_refused);
    Ok(())
}

// apps/bgrep/walk_tests.blood:233
/// walk skips per-dir exists/stat probes and preserves deterministic sorted order
#[test]
fn test_walk_tests_233() -> Result<(), TestError> {
    {
        let _layers = layer("WalkSpyFs,EmptyEnv");
        {
            let mut got: Vec<String> = Vec::<String>::new();
            assert!(matches!(
                collect_files(
                    "/r",
                    &(Options_new()),
                    walk_GitIgnorePolicy::RepoOnly,
                    &mut (got)
                ),
                None
            ));
            assert!(
                (got == vec![
                    "/r/a/keep.txt".to_owned(),
                    "/r/b/a.txt".to_owned(),
                    "/r/b/sub/m.txt".to_owned(),
                    "/r/b/z.txt".to_owned()
                ])
            );
            assert!(((std_sys_Fs_read_link("@counts".to_owned()))? == "5,1,0,3"));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:242
/// walk respects target/ via .gitignore and --no-ignore without hardcoded skip
#[test]
fn test_walk_tests_242() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,EmptyEnv,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_target".to_owned()))?;
            for d in ([
                ".git".to_owned(),
                "target".to_owned(),
                "drivers/target".to_owned(),
                "src".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_os_mkdir_all(std_path_join(&(root), &(d))))?;
            }
            for f in ([
                "target/hit.txt".to_owned(),
                "drivers/target/t.c".to_owned(),
                "src/hit.txt".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_sys_write_text(&(std_path_join(&(root), &(f))), "needle\n"))?;
            }
            let mut plain: Vec<String> = Vec::<String>::new();
            assert!(matches!(
                collect_files(
                    &(root),
                    &(Options_new()),
                    walk_GitIgnorePolicy::RepoOnly,
                    &mut (plain)
                ),
                None
            ));
            assert!(
                (((((plain).len() == 3)
                    && ((plain)[0]).ends_with(&(t_host_path("/drivers/target/t.c"))))
                    && ((plain)[1]).ends_with(&(t_host_path("/src/hit.txt"))))
                    && ((plain)[2]).ends_with(&(t_host_path("/target/hit.txt"))))
            );
            (std_sys_write_text(&(std_path_join(&(root), ".gitignore")), "target/\n"))?;
            let mut ig: Vec<String> = Vec::<String>::new();
            assert!(
                (if let None = (collect_files(
                    &(root),
                    &(Options_new()),
                    walk_GitIgnorePolicy::RepoOnly,
                    &mut (ig)
                )) && ((ig).len() == 1)
                    && ((ig)[0]).ends_with(&(t_host_path("/src/hit.txt")))
                {
                    true
                } else {
                    false
                })
            );
            let mut no_ig_o: Options = Options_new();
            no_ig_o.no_ignore = true;
            let mut no_ig: Vec<String> = Vec::<String>::new();
            assert!(
                (if let None = (collect_files(
                    &(root),
                    &(no_ig_o),
                    walk_GitIgnorePolicy::RepoOnly,
                    &mut (no_ig)
                )) && ((no_ig).len() == 3)
                {
                    true
                } else {
                    false
                })
            );
            (std_sys_write_text(&(std_path_join(&(root), ".gitignore")), "/target/\n"))?;
            let mut anc: Vec<String> = Vec::<String>::new();
            assert!(
                (if let None = (collect_files(
                    &(root),
                    &(Options_new()),
                    walk_GitIgnorePolicy::RepoOnly,
                    &mut (anc)
                )) && ((anc).len() == 2)
                    && ((anc)[0]).ends_with(&(t_host_path("/drivers/target/t.c")))
                    && ((anc)[1]).ends_with(&(t_host_path("/src/hit.txt")))
                {
                    true
                } else {
                    false
                })
            );
            (std_os_remove_all(root.to_owned()))?;
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:264
/// explicit CLI root symlinks are followed, nested symlinks skipped, and explicit files bypass --glob
#[test]
fn test_walk_tests_264() -> Result<(), TestError> {
    {
        let _layers = layer("WalkSpyFs,EmptyEnv");
        {
            let mut go: Options = Options_new();
            (go.globs).push(walk_Glob_parse("*.blood"));
            (go.globs).push(walk_Glob_parse("!*.txt"));
            let mut fc: Vec<String> = Vec::<String>::new();
            assert!(
                (if let None =
                    (collect_files("/a/chain", &(go), walk_GitIgnorePolicy::RepoOnly, &mut (fc)))
                    && (fc == vec!["/a/chain".to_owned()])
                {
                    true
                } else {
                    false
                })
            );
            let mut fr: Vec<String> = Vec::<String>::new();
            assert!(
                (if let None = (collect_files(
                    "/b/real.txt",
                    &(go),
                    walk_GitIgnorePolicy::RepoOnly,
                    &mut (fr)
                )) && (fr == vec!["/b/real.txt".to_owned()])
                {
                    true
                } else {
                    false
                })
            );
            let mut dd: Vec<String> = Vec::<String>::new();
            assert!(
                (if let None = (collect_files(
                    "/link_dir",
                    &(Options_new()),
                    walk_GitIgnorePolicy::RepoOnly,
                    &mut (dd)
                )) && (dd == vec!["/link_dir/inner.txt".to_owned()])
                {
                    true
                } else {
                    false
                })
            );
            let mut ds: Vec<String> = Vec::<String>::new();
            assert!(
                (if let None = (collect_files(
                    "/link_dir/",
                    &(Options_new()),
                    walk_GitIgnorePolicy::RepoOnly,
                    &mut (ds)
                )) && (ds == vec!["/link_dir/inner.txt".to_owned()])
                {
                    true
                } else {
                    false
                })
            );
            let mut bo: Vec<String> = Vec::<String>::new();
            assert!(
                (if let Some(bad) = (collect_files(
                    "/broken",
                    &(Options_new()),
                    walk_GitIgnorePolicy::RepoOnly,
                    &mut (bo)
                )) && bad == "/broken"
                    && ((bo).len() == 0)
                {
                    true
                } else {
                    false
                })
            );
            let mut lo: Vec<String> = Vec::<String>::new();
            assert!(
                (if let Some(bad) = (collect_files(
                    "/loop_a",
                    &(Options_new()),
                    walk_GitIgnorePolicy::RepoOnly,
                    &mut (lo)
                )) && bad == "/loop_a"
                    && ((lo).len() == 0)
                {
                    true
                } else {
                    false
                })
            );
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:284
/// PairSet 3/4-col triple filter handles adaptive swap, min_len == 3, and ASCII fold-twin fast path
#[test]
fn test_walk_tests_284() -> Result<(), TestError> {
    let mut none: Option<usize> = None;
    let mut crypto: Vec<Vec<u8>> = vec![
        text("HalfConn"),
        text("ChaCha"),
        text("Poly1305"),
        text("X25519"),
        text("Ed25519"),
        text("Sha256"),
        text("Hkdf"),
        text("AesGcm"),
    ];
    let mut pc: AltPlan = AltPlan_build(&(crypto), true);
    match pc.pair_set {
        Some(ps) => {
            assert!((((!(ps.has_fast) && ps.has_pair) && ps.has_trip) && (ps.c3 != ps.c2)))
        }
        None => {
            assert!(false)
        }
    };
    let mut hay: Bytes = Vec::<u8>::with_capacity(4096);
    for _i in 0..240 {
        (hay).extend_from_slice(("region check status ").as_bytes());
    }
    (hay).extend_from_slice(("\nhkdf and AESGCM and x25519\n").as_bytes());
    let mut sc: Scan = scan_alternation_plan(
        &((hay).as_slice()),
        &(pc),
        MatchFlags {
            fold: true,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        none,
    );
    assert!((((sc.lines).len() == 1) && ((((sc.lines)[0]).matches).len() == 3)));
    let mut log8: Vec<Vec<u8>> = vec![
        text("ERR"),
        text("WARN"),
        text("FATAL"),
        text("PANIC"),
        text("TIMEOUT"),
        text("REFUSED"),
        text("CORRUPT"),
        text("DENIED"),
    ];
    let mut pl: AltPlan = AltPlan_build(&(log8), true);
    match pl.pair_set {
        Some(ps) => {
            assert!((ps.has_trip && (ps.c3 == ps.c2)))
        }
        None => {
            assert!(false)
        }
    };
    let mut lhay: Bytes = Vec::<u8>::with_capacity(1200);
    for _i in 0..80 {
        (lhay).extend_from_slice(("info ok pass ").as_bytes());
    }
    (lhay).extend_from_slice(("\ndenied and err\n").as_bytes());
    assert!(
        (count_alternation_plan(
            &((lhay).as_slice()),
            &(pl),
            MatchFlags {
                fold: true,
                word: false,
                spans: false,
                pike_spans: false,
                crlf: false,
                ascii_fold: false,
                anchor_hit: usize::MAX
            },
            none
        ) == 1)
    );
    let mut thay: Bytes = Vec::<u8>::with_capacity(1024);
    for _i in 0..40 {
        (thay).extend_from_slice(("plain line no hits\n").as_bytes());
    }
    (thay).extend_from_slice(("hKdf then hkdf\nſha256 and chacha\n").as_bytes());
    let mut o_ic: Options = (argv_opts(
        &([
            "-i".to_owned(),
            "HalfConn|ChaCha|Poly1305|X25519|Ed25519|Sha256|Hkdf|AesGcm".to_owned(),
        ]),
    ))?;
    let mut e_ic: Engine = (Engine_new(&(o_ic)))?;
    let mut tsc: Scan = (scan_block(&((thay).as_slice()), &(o_ic), &(e_ic), none, true))?;
    assert!(
        ((((tsc.lines).len() == 2) && ((((tsc.lines)[0]).matches).len() == 2))
            && ((((tsc.lines)[1]).matches).len() == 2))
    );
    assert!(
        ((((((tsc.lines)[0]).matches)[0]).start == 0)
            && (((((tsc.lines)[0]).matches)[0]).end == 6))
    );
    assert!(((count_block(&((thay).as_slice()), &(o_ic), &(e_ic), none))? == 2));
    Ok(())
}

// apps/bgrep/walk_tests.blood:320
/// unsorted walk.Options for -q yields exact same file set as sorted walk
#[test]
fn test_walk_tests_320() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,EmptyEnv,std.tasks.Tasks.Deterministic");
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_raw".to_owned()))?;
            (std_sys_Fs_make_dir_all(&(format!("{}/.git", root))))?;
            (std_sys_Fs_make_dir_all(&(format!("{}/sub", root))))?;
            (std_sys_Fs_make_dir_all(&(format!("{}/ignored_dir", root))))?;
            (std_sys_Fs_write(
                &(format!("{}/.gitignore", root)),
                &(text("*.tmp\nignored_dir/\n")),
            ))?;
            (std_sys_Fs_write(&(format!("{}/a.txt", root)), &(text("alpha\n"))))?;
            (std_sys_Fs_write(&(format!("{}/skip.tmp", root)), &(text("nope\n"))))?;
            (std_sys_Fs_write(&(format!("{}/.hidden", root)), &(text("nope\n"))))?;
            (std_sys_Fs_write(&(format!("{}/sub/b.txt", root)), &(text("beta\n"))))?;
            (std_sys_Fs_write(&(format!("{}/ignored_dir/c.txt", root)), &(text("nope\n"))))?;
            let mut o_sorted: Options = (argv_opts(
                &([
                    "--sort=path".to_owned(),
                    "beta".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            let mut o_quiet: Options = (argv_opts(
                &([
                    "--sort=path".to_owned(),
                    "-q".to_owned(),
                    "beta".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            let mut wo_sorted: walk_Options = walk_opts(
                &(vec![(root).to_owned()]),
                &(o_sorted),
                walk_GitIgnorePolicy::RepoOnly,
            );
            let mut wo_quiet: walk_Options = walk_opts(
                &(vec![(root).to_owned()]),
                &(o_quiet),
                walk_GitIgnorePolicy::RepoOnly,
            );
            assert!((wo_sorted.sorted && !(wo_quiet.sorted)));
            let mut ws_sorted: walk_Walk = walk_Walk_new(&(wo_sorted));
            let mut ws_raw: walk_Walk = walk_Walk_new(&(wo_quiet));
            let mut a: Vec<String> = Vec::<String>::new();
            let mut b: Vec<String> = Vec::<String>::new();
            {
                loop {
                    match walk_Walk_next(&mut (ws_sorted)) {
                        Some(e) => {
                            if entry_allowed(&(e), &(o_sorted.globs)) {
                                (a).push(e.rel.to_owned());
                            }
                        }
                        None => break,
                    };
                }
            };
            {
                loop {
                    match walk_Walk_next(&mut (ws_raw)) {
                        Some(e) => {
                            if entry_allowed(&(e), &(o_quiet.globs)) {
                                (b).push(e.rel.to_owned());
                            }
                        }
                        None => break,
                    };
                }
            };
            (std_sys_Fs_remove_tree(&(root)))?;
            (b).sort_by(|x, y| (x).cmp(y));
            assert!((((a).len() == (b).len()) && ((a).len() == 2)));
            for i in 0..(a).len() {
                assert!(((a)[i] == (b)[i]));
            }
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:360
/// P1-5b & newline pattern rejection: ignores hint with NL and refuses embedded newlines
#[test]
fn test_walk_tests_360() -> Result<(), TestError> {
    let mut m: rx_Matcher = (rx_Matcher_compile(
        "foo",
        rx_CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut bad_hint: Vec<u8> = text("foo\nbar");
    let mut data: Vec<u8> = text("foo\nbar\nfoo\n");
    let mut flags: MatchFlags = MatchFlags {
        fold: false,
        word: false,
        spans: false,
        pike_spans: false,
        crlf: false,
        ascii_fold: false,
        anchor_hit: usize::MAX,
    };
    assert!(
        (((scan_regex_prefix(
            &((data).as_slice()),
            &(m),
            &(None),
            &((bad_hint).as_slice()),
            false,
            flags,
            None
        ))
        .lines)
            .len()
            == 0)
    );
    assert!(matches!(
        ((rx_analyze("a\nb"))?).literal_newline_at,
        Some(1)
    ));
    assert!(matches!(
        ((rx_analyze("a\\nb"))?).literal_newline_at,
        Some(1)
    ));
    assert!(matches!(
        ((rx_analyze("a\\x0ab"))?).literal_newline_at,
        Some(1)
    ));
    assert!(matches!(
        ((rx_analyze("a\\x{0a}b"))?).literal_newline_at,
        Some(1)
    ));
    assert!(matches!(
        ((rx_analyze("[\\n]"))?).literal_newline_at,
        Some(1)
    ));
    assert!(matches!(
        ((rx_analyze("[^\\n]+"))?).literal_newline_at,
        None
    ));
    assert!(matches!(
        ((rx_analyze("a\\\\nb"))?).literal_newline_at,
        None
    ));
    assert!(matches!(((rx_analyze("\\s+"))?).literal_newline_at, None));
    assert!(matches!(
        ((rx_analyze("(?x)a\nb # comment\nc"))?).literal_newline_at,
        None
    ));
    let mut ro1: Options = (argv_opts(&(["a\\nb".to_owned()])))?;
    let mut ro2: Options = (argv_opts(&(["-F".to_owned(), "a\nb".to_owned()])))?;
    let mut ro3: Options = (argv_opts(&(["a\nb".to_owned()])))?;
    let mut ro4: Options = (argv_opts(&(["[\\n]".to_owned()])))?;
    assert!(match (|| -> Result<_, rx_Refused> {
        Ok({
            let _ = (Engine_new(&(ro1)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(rx_Refused { .. }) => {
            true
        }
    });
    assert!(match (|| -> Result<_, rx_Refused> {
        Ok({
            let _ = (Engine_new(&(ro2)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(rx_Refused { .. }) => {
            true
        }
    });
    assert!(match (|| -> Result<_, rx_Refused> {
        Ok({
            let _ = (Engine_new(&(ro3)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(rx_Refused { .. }) => {
            true
        }
    });
    assert!(match (|| -> Result<_, rx_Refused> {
        Ok({
            let _ = (Engine_new(&(ro4)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(rx_Refused { .. }) => {
            true
        }
    });
    assert!(
        ((whole_out(
            "a\\nb\n",
            &((argv_opts(&(["-F".to_owned(), "a\\nb".to_owned()])))?)
        ))? == "a.txt:1:a\\nb\n")
    );
    assert!(
        ((whole_out(
            "abc\n",
            &((argv_opts(&(["-o".to_owned(), "[^\\n]+".to_owned()])))?)
        ))? == "a.txt:1:abc\n")
    );
    Ok(())
}

// apps/bgrep/walk_tests.blood:389
/// missing path records had_error = true on both seq and par_search_dir paths
#[test]
fn test_walk_tests_389() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemProcess,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut opts: Options = (argv_opts(&(["--no-messages".to_owned(), "foo".to_owned()])))?;
            let mut e: Engine = (Engine_new(&(opts)))?;
            let mut totals: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut st_seq: RunResult = RunResult {
                matched: false,
                had_error: false,
                quiet: false,
            };
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut hit: bool = (search_one_seq(
                ("/no/such/bgrep_test_file_1").as_bytes(),
                &(opts),
                &(e),
                false,
                PathOrigin::Explicit,
                &mut (totals),
                &mut (st_seq),
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(hit) && st_seq.had_error));
            let mut dir_out: ParDirOutcome = (par_search_dir(
                ("/no/such/bgrep_test_dir_2").as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(opts),
                &(e),
                false,
                4,
                SinkMode::Buffer,
                &mut (totals),
                &mut (sink),
                &mut (ctx),
            ))?;
            assert!((!(dir_out.matched) && dir_out.had_error));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:406
/// walk_opts wires walk.resolve_global_ignore via HOME and XDG_CONFIG_HOME and skips on --no-ignore
#[test]
fn test_walk_tests_406() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_global_ig".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut repo: String = std_path_join(&(root), "repo");
            let mut home: String = std_path_join(&(root), "home");
            let mut xdg: String = std_path_join(&(root), "xdg");
            (std_sys_Fs_make_dir_all(&(format!("{}/.git", repo))))?;
            (std_sys_Fs_make_dir_all(&(format!("{}/.config/git", home))))?;
            (std_sys_Fs_make_dir_all(&(format!("{}/git", xdg))))?;
            (std_sys_Fs_write(&(format!("{}/keep.txt", repo)), &(text("hit\n"))))?;
            (std_sys_Fs_write(&(format!("{}/home.swp", repo)), &(text("hit\n"))))?;
            (std_sys_Fs_write(&(format!("{}/xdg.bak", repo)), &(text("hit\n"))))?;
            (std_sys_Fs_write(&(format!("{}/cfg.tmp", repo)), &(text("hit\n"))))?;
            (std_sys_Fs_write(
                &(format!("{}/.config/git/ignore", home)),
                &(text("*.swp\n")),
            ))?;
            (std_sys_Fs_write(&(format!("{}/git/ignore", xdg)), &(text("*.bak\n"))))?;
            (std_sys_Fs_write(&(format!("{}/.custom_ignore", home)), &(text("*.tmp\n"))))?;
            {
                let _layers = layer("std.sys.Env.Test");
                {
                    std_sys_Env_Test_set("HOME".to_owned(), home.to_owned());
                    let mut f_home: Vec<String> = Vec::<String>::new();
                    assert!(matches!(
                        collect_files(
                            &(repo),
                            &(Options_new()),
                            walk_GitIgnorePolicy::RepoOnly,
                            &mut (f_home)
                        ),
                        None
                    ));
                    assert!(
                        (((((f_home).len() == 3) && !(((f_home)[0]).ends_with(".swp")))
                            && !(((f_home)[1]).ends_with(".swp")))
                            && !(((f_home)[2]).ends_with(".swp")))
                    );
                    let mut f_q: Vec<String> = Vec::<String>::new();
                    assert!(matches!(
                        collect_files(
                            &(repo),
                            &((argv_opts(
                                &(["-q".to_owned(), "hit".to_owned(), (repo).to_owned()])
                            ))?),
                            walk_GitIgnorePolicy::RepoOnly,
                            &mut (f_q)
                        ),
                        None
                    ));
                    assert!(((f_q).len() == 3));
                    std_sys_Env_Test_set("XDG_CONFIG_HOME".to_owned(), xdg.to_owned());
                    let mut f_xdg: Vec<String> = Vec::<String>::new();
                    assert!(matches!(
                        collect_files(
                            &(repo),
                            &(Options_new()),
                            walk_GitIgnorePolicy::RepoOnly,
                            &mut (f_xdg)
                        ),
                        None
                    ));
                    assert!(
                        (((((f_xdg).len() == 3) && !(((f_xdg)[0]).ends_with(".bak")))
                            && !(((f_xdg)[1]).ends_with(".bak")))
                            && !(((f_xdg)[2]).ends_with(".bak")))
                    );
                    (std_sys_Fs_write(
                        &(format!("{}/.gitconfig", home)),
                        &(text("[core]\n\texcludesFile = ~/.custom_ignore\n")),
                    ))?;
                    let mut f_cfg: Vec<String> = Vec::<String>::new();
                    assert!(matches!(
                        collect_files(
                            &(repo),
                            &(Options_new()),
                            walk_GitIgnorePolicy::RepoOnly,
                            &mut (f_cfg)
                        ),
                        None
                    ));
                    assert!(
                        (((((f_cfg).len() == 3) && !(((f_cfg)[0]).ends_with(".tmp")))
                            && !(((f_cfg)[1]).ends_with(".tmp")))
                            && !(((f_cfg)[2]).ends_with(".tmp")))
                    );
                    let mut no_ig: Options = (argv_opts(
                        &([
                            "--no-ignore".to_owned(),
                            "hit".to_owned(),
                            (repo).to_owned(),
                        ]),
                    ))?;
                    let mut wo_no: walk_Options = walk_opts(
                        &(vec![(repo).to_owned()]),
                        &(no_ig),
                        walk_GitIgnorePolicy::RepoOnly,
                    );
                    assert!(matches!(wo_no.global_ignore, None));
                    let mut f_all: Vec<String> = Vec::<String>::new();
                    assert!(matches!(
                        collect_files(
                            &(repo),
                            &(no_ig),
                            walk_GitIgnorePolicy::RepoOnly,
                            &mut (f_all)
                        ),
                        None
                    ));
                    assert!(((f_all).len() == 4));
                }
            };
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:456
/// Engine.Literals single-needle arm honours plan.fold even when opts.ignore_case is false
#[test]
fn test_walk_tests_456() -> Result<(), TestError> {
    let mut plan: AltPlan = AltPlan_build(&(vec![text("Foo")]), true);
    let mut e: Engine = Engine::Literals {
        plan: plan.clone(),
        fold_needles: vec![],
        has_empty: true,
        probe: None,
        has_nl: false,
        sk_teddy: None,
    };
    let mut o: Options = Options_new();
    o.ignore_case = false;
    o.word = true;
    let mut d: Vec<u8> = text("foo\nbar\n");
    assert!(((((scan_block(&((d).as_slice()), &(o), &(e), None, false))?).lines).len() == 1));
    assert!(((count_block(&((d).as_slice()), &(o), &(e), None))? == 1));
    Ok(())
}

// apps/bgrep/walk_tests.blood:467
/// --heading emits path header with blank line between files and -- within files
#[test]
fn test_walk_tests_467() -> Result<(), TestError> {
    let mut opts: Options = (argv_opts(
        &([
            "--heading".to_owned(),
            "-n".to_owned(),
            "-C1".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    let mut e: Engine = (Engine_new(&(opts)))?;
    let mut shape: Shape = file_shape(&(opts));
    let mut sink: Bytes = Vec::<u8>::new();
    let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
    let mut d1: Vec<u8> = text("foo\n");
    let mut d2: Vec<u8> = text("1\nfoo\n3\n4\n5\n6\nfoo\n8\n");
    Ctx_begin_file(&mut (ctx));
    let _ = (search_slice(
        ("h.txt").as_bytes(),
        &(opts),
        &(e),
        false,
        &((d1).as_slice()),
        BinaryCheck::Checked,
        &mut (sink),
        &mut (ctx),
        &(make_paint(("h.txt").as_bytes(), &(opts), false, shape)),
        shape,
    ))?;
    Ctx_begin_file(&mut (ctx));
    let _ = (search_slice(
        ("g.txt").as_bytes(),
        &(opts),
        &(e),
        false,
        &((d2).as_slice()),
        BinaryCheck::Checked,
        &mut (sink),
        &mut (ctx),
        &(make_paint(("g.txt").as_bytes(), &(opts), false, shape)),
        shape,
    ))?;
    assert!(((utf8(&(sink)))? == "h.txt\n1:foo\n\ng.txt\n1-1\n2:foo\n3-3\n--\n6-6\n7:foo\n8-8\n"));
    let mut p_opts: Options =
        (argv_opts(&(["--heading".to_owned(), "-n".to_owned(), "foo".to_owned()])))?;
    let mut p_shape: Shape = file_shape(&(p_opts));
    let mut p_sink: Bytes = Vec::<u8>::new();
    let mut p_ctx: Ctx = Ctx_new(0, 0);
    let _ = (search_slice(
        ("h.txt").as_bytes(),
        &(p_opts),
        &(e),
        false,
        &((d1).as_slice()),
        BinaryCheck::Checked,
        &mut (p_sink),
        &mut (p_ctx),
        &(make_paint(("h.txt").as_bytes(), &(p_opts), false, p_shape)),
        p_shape,
    ))?;
    let _ = (search_slice(
        ("g.txt").as_bytes(),
        &(p_opts),
        &(e),
        false,
        &((d2).as_slice()),
        BinaryCheck::Checked,
        &mut (p_sink),
        &mut (p_ctx),
        &(make_paint(("g.txt").as_bytes(), &(p_opts), false, p_shape)),
        p_shape,
    ))?;
    assert!(((utf8(&(p_sink)))? == "h.txt\n1:foo\n\ng.txt\n2:foo\n7:foo\n"));
    Ok(())
}

// apps/bgrep/walk_tests.blood:491
/// -x, -u/-uu/-uuu, -0, --count-matches, --files-without-match, --column, -b, and -M
#[test]
fn test_walk_tests_491() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "foo\nfoobar\nbar\n",
            &((argv_opts(&(["-x".to_owned(), "foo|bar".to_owned()])))?)
        ))? == "a.txt:1:foo\na.txt:3:bar\n")
    );
    assert!(
        ((whole_out(
            "a.b\naxb\n",
            &((argv_opts(&(["-F".to_owned(), "-x".to_owned(), "a.b".to_owned()])))?)
        ))? == "a.txt:1:a.b\n")
    );
    assert!(
        ((whole_out(
            "a\n\nb\n",
            &((argv_opts(&(["-x".to_owned(), "".to_owned()])))?)
        ))? == "a.txt:2:\n")
    );
    let mut u1: Options = (argv_opts(&(["-u".to_owned(), "p".to_owned()])))?;
    assert!((((u1.no_ignore && !(u1.hidden)) && !(u1.text)) && !(u1.binary)));
    let mut u2: Options = (argv_opts(&(["-uu".to_owned(), "p".to_owned()])))?;
    assert!((((u2.no_ignore && u2.hidden) && !(u2.text)) && !(u2.binary)));
    let mut u3: Options = (argv_opts(&(["-uuu".to_owned(), "p".to_owned()])))?;
    assert!((((u3.no_ignore && u3.hidden) && u3.binary) && !(u3.text)));
    let mut n_list: String = (whole_out(
        "foo\n",
        &((argv_opts(&(["-0".to_owned(), "-l".to_owned(), "foo".to_owned()])))?),
    ))?;
    assert!(((n_list.len() == 6) && ((n_list).as_bytes()[5] == 0u8)));
    let mut n_line: String = (whole_out(
        "foo\n",
        &((argv_opts(&(["-0".to_owned(), "-N".to_owned(), "foo".to_owned()])))?),
    ))?;
    assert!((((n_line).as_bytes()[5] == 0u8) && ((&(n_line)[6..n_line.len()]) == "foo\n")));
    assert!(
        ((whole_out(
            "foo foo\nbar\nfoo foo foo\n",
            &((argv_opts(
                &([
                    "--count-matches".to_owned(),
                    "-I".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "5\n")
    );
    assert!(
        ((whole_out(
            "foo foo\nbar\nfoo foo foo\n",
            &((argv_opts(
                &([
                    "--count-matches".to_owned(),
                    "-I".to_owned(),
                    "-m1".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "2\n")
    );
    assert!(
        ((whole_out(
            "foo foo\nbar\nfoo foo foo\n",
            &((argv_opts(
                &([
                    "--count-matches".to_owned(),
                    "-I".to_owned(),
                    "-v".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "1\n")
    );
    assert!(
        ((whole_out(
            "alpha\n",
            &((argv_opts(&(["--files-without-match".to_owned(), "foo".to_owned()])))?)
        ))? == "a.txt\n")
    );
    assert!(
        ((whole_out(
            "foo\n",
            &((argv_opts(&(["--files-without-match".to_owned(), "foo".to_owned()])))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "alpha\nfoo bar foo\nbaz\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "--column".to_owned(),
                    "-b".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "2:1:6:foo bar foo\n")
    );
    assert!(
        ((whole_out(
            "alpha\nfoo bar foo\nbaz\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "--column".to_owned(),
                    "-b".to_owned(),
                    "-o".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "2:1:6:foo\n2:9:14:foo\n")
    );
    assert!(
        ((whole_out(
            "alpha\nfoo bar foo\nbaz\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "--column".to_owned(),
                    "-A1".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "2:1:foo bar foo\n3-baz\n")
    );
    assert!(
        ((whole_out(
            "alpha\nfoo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "--column".to_owned(),
                    "-v".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "1:alpha\n")
    );
    assert!(
        ((whole_out(
            "123456789\nfoo12345\n123456789\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-M5".to_owned(),
                    "-C1".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "1-[Omitted long context line]\n2:[Omitted long matching line]\n3-[Omitted long context line]\n")
    );
    assert!(
        ((whole_out(
            "123456789foo\n",
            &((argv_opts(&(["-I".to_owned(), "-M0".to_owned(), "foo".to_owned()])))?)
        ))? == "1:123456789foo\n")
    );
    Ok(())
}

// apps/bgrep/walk_tests.blood:531
/// --sort=path, --sortr=path, and --sort=none CLI flags parse (default SortMode.None) and reject invalid modes
#[test]
fn test_walk_tests_531() -> Result<(), TestError> {
    assert!((((argv_opts(&(["needle".to_owned()])))?).sort_mode == SortMode::None));
    assert!(!(Options_is_sorted(&((argv_opts(&(["needle".to_owned()])))?))));
    assert!(
        (((argv_opts(&(["--sort".to_owned(), "path".to_owned(), "needle".to_owned()])))?)
            .sort_mode
            == SortMode::Path)
    );
    assert!(Options_is_sorted(
        &((argv_opts(&(["--sort=path".to_owned(), "needle".to_owned()])))?)
    ));
    assert!(
        (((argv_opts(&(["--sortr".to_owned(), "path".to_owned(), "needle".to_owned()])))?)
            .sort_mode
            == SortMode::PathRev)
    );
    assert!(Options_is_sorted(
        &((argv_opts(&(["--sortr=path".to_owned(), "needle".to_owned()])))?)
    ));
    assert!(
        (((argv_opts(&(["--sort".to_owned(), "none".to_owned(), "needle".to_owned()])))?)
            .sort_mode
            == SortMode::None)
    );
    assert!(
        (((argv_opts(&(["--sort=none".to_owned(), "needle".to_owned()])))?).sort_mode
            == SortMode::None)
    );
    assert!(
        (((argv_opts(&(["--sortr=none".to_owned(), "needle".to_owned()])))?).sort_mode
            == SortMode::None)
    );
    assert!(
        (((argv_opts(
            &([
                "--sort=none".to_owned(),
                "--sort=path".to_owned(),
                "needle".to_owned()
            ])
        ))?)
        .sort_mode
            == SortMode::Path)
    );
    assert!(
        (((argv_opts(
            &([
                "--sort=path".to_owned(),
                "--sortr=path".to_owned(),
                "needle".to_owned()
            ])
        ))?)
        .sort_mode
            == SortMode::PathRev)
    );
    assert!(
        (((argv_opts(
            &([
                "--sortr=path".to_owned(),
                "--sort=none".to_owned(),
                "needle".to_owned()
            ])
        ))?)
        .sort_mode
            == SortMode::None)
    );
    assert!(parse_fails(&(vec!["--sort".to_owned()])));
    assert!(parse_fails(&(vec!["--sortr".to_owned()])));
    assert!(parse_fails(
        &(vec!["--sort=".to_owned(), "needle".to_owned()])
    ));
    assert!(parse_fails(
        &(vec!["--sort=size".to_owned(), "needle".to_owned()])
    ));
    assert!(parse_fails(
        &(vec!["--sortr=size".to_owned(), "needle".to_owned()])
    ));
    assert!(
        (((argv_opts(
            &([
                "--sort".to_owned(),
                "modified".to_owned(),
                "needle".to_owned()
            ])
        ))?)
        .sort_mode
            == SortMode::Modified)
    );
    Ok(())
}

// apps/bgrep/walk_tests.blood:552
/// par_search_dir multi-level walk honors .gitignore, .ignore, .rgignore, nested .git, hidden, --glob, and symlinks
#[test]
fn test_walk_tests_552() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,EmptyEnv,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_ig".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git/info"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".git/info/exclude")),
                &(("excl.txt\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(("*.gen.txt\nignored_dir/\nparent_only.txt\n")
                    .as_bytes()
                    .to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".ignore")),
                &(("!keep.gen.txt\ndrop_by_ignore.txt\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".rgignore")),
                &(("!rescue_by_rgignore.gen.txt\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "excl.txt")),
                &(("TARGET excl\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "skip.gen.txt")),
                &(("TARGET skip_gen\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "keep.gen.txt")),
                &(("TARGET keep_gen\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "drop_by_ignore.txt")),
                &(("TARGET drop_ig\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "rescue_by_rgignore.gen.txt")),
                &(("TARGET rescue_rg\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".hidden.txt")),
                &(("TARGET hidden_root\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "ignored_dir"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "ignored_dir/inside.txt")),
                &(("TARGET ignored_dir\n").as_bytes().to_vec()),
            ))?;
            let mut subrepo: String = std_path_join(&(root), "subrepo");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(subrepo), ".git"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(subrepo), "parent_only.txt")),
                &(("TARGET nested_repo_visible\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(subrepo), ".gitignore")),
                &(("local_sub.txt\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(subrepo), "local_sub.txt")),
                &(("TARGET local_sub_ignored\n").as_bytes().to_vec()),
            ))?;
            let mut outside: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_sym".to_owned()))?;
            defer!({
                let mut _ok: bool = match (|| -> Result<_, IoError> {
                    Ok({
                        (std_sys_Fs_remove_tree(&(outside)))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => false,
                };
                ();
            });
            (std_sys_Fs_write(
                &(std_path_join(&(outside), "sym.txt")),
                &(("TARGET outside_sym\n").as_bytes().to_vec()),
            ))?;
            (t_make_dir_link(&(outside), &(t_host_join(&(root), "link_dir"))))?;
            let _ = (t_try_make_file_link(
                &(t_host_join(&(outside), "sym.txt")),
                &(t_host_join(&(root), "link_file.txt")),
            ))?;
            assert!((par_parity_ok(&(root), &(vec!["TARGET".to_owned()])))?);
            assert!((par_parity_ok(&(root), &(vec!["--hidden".to_owned(), "TARGET".to_owned()])))?);
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["--no-ignore".to_owned(), "TARGET".to_owned()])
                ))?
            );
            assert!((par_parity_ok(&(root), &(vec!["-uu".to_owned(), "TARGET".to_owned()])))?);
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["-g".to_owned(), "*.gen.txt".to_owned(), "TARGET".to_owned()])
                ))?
            );
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec![
                        "-g".to_owned(),
                        "!**/subrepo/**".to_owned(),
                        "TARGET".to_owned()
                    ])
                ))?
            );
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:594
/// par_search_dir reorder gate bounds memory under 16 KiB flood cap while keeping exact -j1 order and --sort=none totals
#[test]
fn test_walk_tests_594() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemProcess,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_flood".to_owned()))?;
            defer!(t_cleanup(&(root)));
            for d in 0..5 {
                let mut dir: String = std_path_join(&(root), &(format!("dir_0{}", d)));
                (std_sys_Fs_make_dir_all(&(dir)))?;
                for f in 0..8 {
                    let mut p: String = std_path_join(&(dir), &(format!("file_0{}.txt", f)));
                    let mut body: Vec<u8> = Vec::<u8>::with_capacity(2560);
                    for ln in 0..32 {
                        let mut row: Vec<u8> = (format!("FLOOD_TOKEN d={} f={} line={} payload=0123456789abcdef0123456789abcdef\n",d,f,ln)).as_bytes().to_vec();
                        (body).extend_from_slice(&((row).as_slice()));
                    }
                    (std_sys_Fs_write(&(p), &(body)))?;
                }
            }
            let mut opts_sorted: Options = (argv_opts(
                &([
                    "--sort=path".to_owned(),
                    "-H".to_owned(),
                    "-n".to_owned(),
                    "FLOOD_TOKEN".to_owned(),
                ]),
            ))?;
            let (_, _, t_seq, out_seq): (bool, bool, Totals, String) =
                (run_seq_dir(&(root), &(opts_sorted), false))?;
            assert!((out_seq.len() > 81920));
            let mut e: Engine = (Engine_new(&(opts_sorted)))?;
            let mut tight_caps: ReorderCaps = ReorderCaps {
                soft_cap: 12288,
                hard_cap: 16384,
                flush_bytes: 4096,
            };
            let mut t_par: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sink_par: Bytes = Vec::<u8>::new();
            let mut ctx_par: Ctx = Ctx_new(0, 0);
            let mut res_par: ParDirOutcome = (par_search_dir_with_caps(
                (root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(opts_sorted),
                &(e),
                false,
                8,
                tight_caps,
                SinkMode::Buffer,
                &mut (t_par),
                &mut (sink_par),
                &mut (ctx_par),
            ))?;
            assert!((res_par.matched && !(res_par.had_error)));
            assert!(totals_eq(t_par, t_seq));
            assert!(((utf8(&(sink_par)))? == out_seq));
            assert!((res_par.peak_buffered_bytes < out_seq.len()));
            let mut opts_unsorted: Options = (argv_opts(
                &([
                    "--sort=none".to_owned(),
                    "-H".to_owned(),
                    "-n".to_owned(),
                    "FLOOD_TOKEN".to_owned(),
                ]),
            ))?;
            let mut t_unsorted: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sink_unsorted: Bytes = Vec::<u8>::new();
            let mut ctx_unsorted: Ctx = Ctx_new(0, 0);
            let mut res_unsorted: ParDirOutcome = (par_search_dir(
                (root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(opts_unsorted),
                &((Engine_new(&(opts_unsorted)))?),
                false,
                8,
                SinkMode::Buffer,
                &mut (t_unsorted),
                &mut (sink_unsorted),
                &mut (ctx_unsorted),
            ))?;
            assert!((res_unsorted.matched && !(res_unsorted.had_error)));
            assert!(totals_eq(t_unsorted, t_seq));
            assert!(((sink_unsorted).len() == out_seq.len()));
            assert!((res_unsorted.peak_buffered_bytes == 0));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:641
/// par_search_dir traverses 30-level-deep directory tree within 14-permit FD budget without leaking descriptors
#[test]
fn test_walk_tests_641() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemProcess,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_deep30".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut cur: String = (root).to_owned();
            for lvl in 0..30 {
                cur = std_path_join(&(cur), &(format!("lvl_{}", lvl)));
                (std_sys_Fs_make_dir_all(&(cur)))?;
                if (((lvl % 5) == 0) || (lvl == 29)) {
                    (std_sys_Fs_write(
                        &(std_path_join(&(cur), &(format!("hit_{}.txt", lvl)))),
                        &((format!("DEEP_NEEDLE level={}\n", lvl)).as_bytes().to_vec()),
                    ))?;
                };
            }
            let mut probe_path: String = if (std_os_target_os() == 2u8) {
                t_host_join(&(cur), "hit_29.txt")
            } else {
                sys::NULL_DEVICE.to_owned()
            };
            let mut probe_fd_before: std_os_Fd =
                (std_os_open((probe_path).to_owned(), sys::O_RDONLY, 0u32))?;
            let mut probe_before: i32 = ((probe_fd_before).borrow()).raw_fd();
            std_os_close_quiet(probe_fd_before);
            let mut opts: Options =
                (argv_opts(&(["-H".to_owned(), "-n".to_owned(), "DEEP_NEEDLE".to_owned()])))?;
            let (m1, e1, t1, o1): (bool, bool, Totals, String) =
                (run_seq_dir(&(root), &(opts), false))?;
            let (m16, e16, t16, o16): (bool, bool, Totals, String) =
                (run_par_dir(&(root), &(opts), false, 16))?;
            let mut probe_fd_after: std_os_Fd =
                (std_os_open(probe_path.to_owned(), sys::O_RDONLY, 0u32))?;
            let mut probe_after: i32 = ((probe_fd_after).borrow()).raw_fd();
            std_os_close_quiet(probe_fd_after);
            assert!(((m1 && !(e1)) && (t1.matched_files == 7)));
            assert!(((((m16 == m1) && (e16 == e1)) && totals_eq(t16, t1)) && (o16 == o1)));
            assert!(if (std_os_target_os() == 2u8) {
                ((probe_after >= 0) && (probe_after < (probe_before + 64)))
            } else {
                (probe_after == probe_before)
            });
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:672
/// bgrep overhaul P0/P1: --sort=none walk_errors, flush_bytes=0 clamp, 1-subdir -j8, --hidden .git, nested worktree .git & global ignore, 260-deep >PATH_MAX tree, 8/80-way Slim Teddy, and >=2 MiB pread
#[test]
fn test_walk_tests_672() -> Result<(), TestError> {
    let mut hay80: Vec<u8> = text("noise line\npub structure and static ReceiptBank\n");
    let mut plan8: AltPlan = AltPlan_build(
        &(vec![
            text("alpha0"),
            text("bravo1"),
            text("charlie2"),
            text("delta3"),
            text("struct"),
            text("structure"),
            text("static"),
            text("ReceiptBank"),
        ]),
        false,
    );
    match plan8.teddy.clone() {
        Some(td) => {
            assert!((!(rx_Teddy_is_fat(&(td))) && (rx_Teddy_len(&(td)) == 8)))
        }
        None => {
            assert!(false)
        }
    };
    let mut sc8: Scan = scan_alternation_plan(
        &((hay80).as_slice()),
        &(plan8),
        MatchFlags {
            fold: false,
            word: false,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        None,
    );
    assert!((((sc8.lines).len() == 1) && ((((sc8.lines)[0]).matches).len() == 3)));
    assert!(((((((sc8.lines)[0]).matches)[0]).end - ((((sc8.lines)[0]).matches)[0]).start) == 6));
    let mut needles64: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(64);
    for k in 0..60 {
        (needles64).push(text(&(format!("zz_unused_kw_{}_end", k))));
    }
    (needles64).push(text("struct"));
    (needles64).push(text("structure"));
    (needles64).push(text("static"));
    (needles64).push(text("ReceiptBank"));
    let mut plan64: AltPlan = AltPlan_build(&(needles64), false);
    match plan64.teddy.clone() {
        Some(td) => {
            assert!((rx_Teddy_is_fat(&(td)) && (rx_Teddy_len(&(td)) == 64)))
        }
        None => {
            assert!(false)
        }
    };
    let mut sc64: Scan = scan_alternation_plan(
        &((hay80).as_slice()),
        &(plan64),
        MatchFlags {
            fold: false,
            word: false,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        None,
    );
    assert!((((sc64.lines).len() == 1) && ((((sc64.lines)[0]).matches).len() == 3)));
    assert!(((((((sc64.lines)[0]).matches)[0]).end - ((((sc64.lines)[0]).matches)[0]).start) == 6));
    let mut needles80: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(80);
    for k in 0..76 {
        (needles80).push(text(&(format!("zz_unused_kw_{}_end", k))));
    }
    (needles80).push(text("struct"));
    (needles80).push(text("structure"));
    (needles80).push(text("static"));
    (needles80).push(text("ReceiptBank"));
    let mut plan80: AltPlan = AltPlan_build(&(needles80), false);
    assert!(((matches!(plan80.teddy, None)) && (matches!(plan80.set_range, Some(_)))));
    let mut sc80: Scan = scan_alternation_plan(
        &((hay80).as_slice()),
        &(plan80),
        MatchFlags {
            fold: false,
            word: false,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        None,
    );
    assert!((((sc80.lines).len() == 1) && ((((sc80.lines)[0]).matches).len() == 3)));
    assert!(((((((sc80.lines)[0]).matches)[0]).end - ((((sc80.lines)[0]).matches)[0]).start) == 6));
    let mut sk_opts: Options = (argv_opts(&(["-i".to_owned(), "(status|kind)[0-9]+".to_owned()])))?;
    assert!(
        ((whole_out("note — header\nSTATUS404 and Kind7\n", &(sk_opts)))?
            == "a.txt:2:STATUS404 and Kind7\n")
    );
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut err_root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_p01".to_owned()))?;
            defer!({
                let mut _ok: bool = match (|| -> Result<_, IoError> {
                    Ok({
                        (std_sys_Fs_remove_tree(&(err_root)))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => false,
                };
                ();
            });
            (std_sys_Fs_make_dir_all(&(std_path_join(&(err_root), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(err_root), "only_sub"))))?;
            let mut locked: String = t_host_join(&(err_root), "only_sub/locked.txt");
            (std_sys_Fs_write(&(locked), &(text("LOCKED_HIT\n"))))?;
            (std_sys_Fs_write(
                &(t_host_join(&(err_root), "only_sub/.ignore")),
                &(text("*.skip\n")),
            ))?;
            (std_sys_Fs_write(
                &(t_host_join(&(err_root), "only_sub/hit.txt")),
                &(text("ONE_SUB_HIT\n")),
            ))?;
            (std_sys_Fs_write(
                &(t_host_join(&(err_root), "only_sub/drop.skip")),
                &(text("ONE_SUB_HIT\n")),
            ))?;
            let mut o_unsorted: Options = (argv_opts(
                &([
                    "--sort=none".to_owned(),
                    "--no-messages".to_owned(),
                    "ONE_SUB_HIT".to_owned(),
                ]),
            ))?;
            let mut t_u: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut s_u: Bytes = Vec::<u8>::new();
            let mut c_u: Ctx = Ctx_new(0, 0);
            let mut out_u: ParDirOutcome = if (std_os_target_os() == 2u8) {
                (t_win_deny_read(&(locked)))?;
                defer!(t_win_restore_read(&(locked)));
                (par_search_dir_with_caps(
                    (err_root).as_bytes(),
                    RootPrefix::Keep,
                    &(None),
                    &([]),
                    &(o_unsorted),
                    &((Engine_new(&(o_unsorted)))?),
                    false,
                    8,
                    ReorderCaps {
                        soft_cap: 0,
                        hard_cap: 0,
                        flush_bytes: 0,
                    },
                    SinkMode::Buffer,
                    &mut (t_u),
                    &mut (s_u),
                    &mut (c_u),
                ))?
            } else {
                let mut lfd: std_os_Fd = (std_os_open(locked.to_owned(), sys::O_RDONLY, 0u32))?;
                let mut raw_lfd: i32 = ((lfd).borrow()).raw_fd();
                defer!(std_os_close_quiet(lfd.clone()));
                (std_os_fchmod(raw_lfd, 0u32))?;
                defer!({
                    let _ = std_os_fchmod(raw_lfd, 420u32);
                });
                (par_search_dir_with_caps(
                    (err_root).as_bytes(),
                    RootPrefix::Keep,
                    &(None),
                    &([]),
                    &(o_unsorted),
                    &((Engine_new(&(o_unsorted)))?),
                    false,
                    8,
                    ReorderCaps {
                        soft_cap: 0,
                        hard_cap: 0,
                        flush_bytes: 0,
                    },
                    SinkMode::Buffer,
                    &mut (t_u),
                    &mut (s_u),
                    &mut (c_u),
                ))?
            };
            assert!(((out_u.matched && out_u.had_error) && (t_u.matched_files == 1)));
            (std_sys_Fs_write(
                &(t_host_join(&(err_root), ".git/HEAD_TOKEN")),
                &(text("GIT_INTERNAL_HIT\n")),
            ))?;
            let mut o_def: Options = (argv_opts(&(["GIT_INTERNAL_HIT".to_owned()])))?;
            let (m_def, _, _, _) = (run_par_dir(&(err_root), &(o_def), false, 4))?;
            assert!(!(m_def));
            assert!(
                (par_parity_ok(
                    &(err_root),
                    &(vec!["--hidden".to_owned(), "GIT_INTERNAL_HIT".to_owned()])
                ))?
            );
            let (m_hid, _, _, txt_hid) = (run_par_dir(
                &(err_root),
                &((argv_opts(&(["--hidden".to_owned(), "GIT_INTERNAL_HIT".to_owned()])))?),
                false,
                4,
            ))?;
            assert!((m_hid && (txt_hid).contains(&(t_host_path(".git/HEAD_TOKEN")))));
            let mut o_excl_git: Options = (argv_opts(
                &([
                    "--hidden".to_owned(),
                    "-g".to_owned(),
                    "!**/.git/**".to_owned(),
                    "GIT_INTERNAL_HIT".to_owned(),
                ]),
            ))?;
            let mut w_ex: Vec<walk_Glob> = walk_excludes(&(o_excl_git.globs));
            let mut t_eg: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut s_eg: Bytes = Vec::<u8>::new();
            let mut c_eg: Ctx = Ctx_new(0, 0);
            let mut out_eg: ParDirOutcome = (par_search_dir(
                (err_root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &((w_ex).as_slice()),
                &(o_excl_git),
                &((Engine_new(&(o_excl_git)))?),
                false,
                4,
                SinkMode::Buffer,
                &mut (t_eg),
                &mut (s_eg),
                &mut (c_eg),
            ))?;
            assert!(!(out_eg.matched));
            let mut ws_root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_wt".to_owned()))?;
            defer!({
                let mut _ok: bool = match (|| -> Result<_, IoError> {
                    Ok({
                        (std_sys_Fs_remove_tree(&(ws_root)))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => false,
                };
                ();
            });
            let mut glob_ig: String = std_path_join(&(ws_root), "global_ig");
            (std_sys_Fs_write(&(glob_ig), &(text("*.glob_ignored\n"))))?;
            let mut common_git: String = std_path_join(&(ws_root), "real_git");
            let mut wt_git: String = std_path_join(&(common_git), "worktrees/sub");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(common_git), "info"))))?;
            (std_sys_Fs_make_dir_all(&(wt_git)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(common_git), "info/exclude")),
                &(text("commondir_excl.txt\n")),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(wt_git), "commondir")), &(text("../..\n"))))?;
            let mut nested_wt: String = std_path_join(&(ws_root), "workspace/nested_wt");
            (std_sys_Fs_make_dir_all(&(nested_wt)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(nested_wt), ".git")),
                &(text(&(format!("gitdir: {}\n", wt_git)))),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(nested_wt), "commondir_excl.txt")),
                &(text("WT_NEEDLE\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(nested_wt), "skip.glob_ignored")),
                &(text("WT_NEEDLE\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(nested_wt), "keep.txt")),
                &(text("WT_NEEDLE\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(ws_root), "workspace/top.glob_ignored")),
                &(text("WT_NEEDLE\n")),
            ))?;
            let mut o_wt: Options = (argv_opts(&(["WT_NEEDLE".to_owned()])))?;
            let mut t_wt: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut s_wt: Bytes = Vec::<u8>::new();
            let mut c_wt: Ctx = Ctx_new(0, 0);
            let mut out_wt: ParDirOutcome = (par_search_dir(
                std_path_join(&(ws_root), "workspace").as_bytes(),
                RootPrefix::Keep,
                &(Some(glob_ig.to_owned())),
                &([]),
                &(o_wt),
                &((Engine_new(&(o_wt)))?),
                false,
                4,
                SinkMode::Buffer,
                &mut (t_wt),
                &mut (s_wt),
                &mut (c_wt),
            ))?;
            assert!(((out_wt.matched && !(out_wt.had_error)) && (t_wt.matched_files == 2)));
            let mut txt_wt: String = (utf8(&(s_wt)))?;
            assert!(((txt_wt).contains("keep.txt") && (txt_wt).contains("top.glob_ignored")));
            assert!(
                (!((txt_wt).contains("commondir_excl.txt"))
                    && !((txt_wt).contains("skip.glob_ignored")))
            );
            let mut p03_path: String = std_path_join(&(ws_root), "late_nul_explicit.bin");
            let mut p03_buf: Vec<u8> = Vec::<u8>::with_capacity(80000);
            (p03_buf).append_move(text("EARLY_HIT_ONLY\n"));
            let mut pad64: Vec<u8> =
                text("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n");
            while ((p03_buf).len() < 70000) {
                (p03_buf).extend_from_slice(&((pad64).as_slice()));
            }
            let mut p03_nul: usize = (p03_buf).len();
            (p03_buf).push(0u8);
            (p03_buf).append_move(text("no_more_hits_in_tail\n"));
            (std_sys_Fs_write(&(p03_path), &(p03_buf)))?;
            let mut o_p03: Options =
                (argv_opts(&(["-H".to_owned(), "EARLY_HIT_ONLY".to_owned()])))?;
            let mut scr_p03: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let mut snk_p03: Bytes = Vec::<u8>::new();
            let mut ctx_p03: Ctx = Ctx_new(0, 0);
            let mut h_p03: FileHit = (search_file(
                (p03_path).as_bytes(),
                &(o_p03),
                &((Engine_new(&(o_p03)))?),
                false,
                PathOrigin::Explicit,
                &mut (scr_p03),
                &mut (snk_p03),
                &mut (ctx_p03),
                SinkMode::Buffer,
            ))?;
            let mut txt_p03: String = (utf8(&(snk_p03)))?;
            assert!((h_p03.matched && (txt_p03).contains("EARLY_HIT_ONLY")));
            assert!((txt_p03).contains(
                &(format!(
                    "binary file matches (found \"\\0\" byte around offset {})",
                    p03_nul
                ))
            ));
            let mut deep_root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_dp".to_owned()))?;
            defer!({
                let mut _ok: bool = match (|| -> Result<_, IoError> {
                    Ok({
                        (std_sys_Fs_remove_tree(&(deep_root)))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => false,
                };
                ();
            });
            {
                let mut rfd: std_os_DirFd = (std_os_DirFd_open_dir_nofollow(deep_root.to_owned()))?;
                let mut leaf265: std_os_DirFd = {
                    let mut cur: std_os_DirFd = rfd.clone();
                    let mut lvl: usize = 0;
                    loop {
                        if (lvl == 265) {
                            break cur.clone();
                        };
                        let mut nxt: std_os_DirFd = match (|| -> Result<_, Errno> {
                            Ok({
                                ((cur).mkdir_at_bytes(b"d0", 493u32))?;
                                ((cur).open_dir_at_nofollow_bytes(b"d0"))?
                            })
                        })() {
                            Ok(value) => value,
                            Err(Errno { code: code }) => {
                                std_os_DirFd_close_quiet(cur.clone());
                                return Err(Errno { code: code }.into());
                            }
                        };
                        std_os_DirFd_close_quiet(cur.clone());
                        {
                            (cur, lvl) = (nxt.clone(), (lvl + 1));
                            continue;
                        };
                    }
                };
                defer!(std_os_DirFd_close_quiet(leaf265.clone()));
                let mut f1: std_os_Fd = ((leaf265).open_at_bytes(
                    b"h.txt",
                    ((sys::O_WRONLY | sys::O_CREAT) | sys::O_TRUNC),
                    420u32,
                ))?;
                defer!(std_os_close_quiet(f1.clone()));
                (std_os_write_all(f1.clone(), b"BEYOND_256_AND_HOP_LIMIT\n"))?;
            };
            {
                let mut rfd2: std_os_DirFd =
                    (std_os_DirFd_open_dir_nofollow(deep_root.to_owned()))?;
                let mut seg58_b: [u8; 58] =
                    *b"s0123456789abcdef0123456789abcdef0123456789abcdef012345678";
                let mut leafhop: std_os_DirFd = {
                    let mut cur: std_os_DirFd = rfd2.clone();
                    let mut lvl: usize = 0;
                    loop {
                        if (lvl == 16) {
                            break cur.clone();
                        };
                        let mut nxt: std_os_DirFd = match (|| -> Result<_, Errno> {
                            Ok({
                                ((cur).mkdir_at_bytes(&seg58_b, 493u32))?;
                                ((cur).open_dir_at_nofollow_bytes(seg58_b))?
                            })
                        })() {
                            Ok(value) => value,
                            Err(Errno { code: code }) => {
                                std_os_DirFd_close_quiet(cur.clone());
                                return Err(Errno { code: code }.into());
                            }
                        };
                        std_os_DirFd_close_quiet(cur.clone());
                        {
                            (cur, lvl) = (nxt.clone(), (lvl + 1));
                            continue;
                        };
                    }
                };
                defer!(std_os_DirFd_close_quiet(leafhop.clone()));
                let mut f2: std_os_Fd = ((leafhop).open_at_bytes(
                    b"hop_leaf.txt",
                    ((sys::O_WRONLY | sys::O_CREAT) | sys::O_TRUNC),
                    420u32,
                ))?;
                defer!(std_os_close_quiet(f2.clone()));
                (std_os_write_all(f2.clone(), b"BEYOND_256_AND_HOP_LIMIT\n"))?;
            };
            let mut o_deep: Options = (argv_opts(
                &([
                    "--sort=path".to_owned(),
                    "BEYOND_256_AND_HOP_LIMIT".to_owned(),
                ]),
            ))?;
            let (md1, ed1, td1, od1) = (run_par_dir(&(deep_root), &(o_deep), false, 1))?;
            let (md8, ed8, td8, od8) = (run_par_dir(&(deep_root), &(o_deep), false, 8))?;
            assert!(((md1 && !(ed1)) && (td1.matched_files == 2)));
            assert!((((md8 && !(ed8)) && (td8.matched_files == 2)) && (od8 == od1)));
            let mut p2m: String = std_path_join(&(ws_root), "two_mib.txt");
            let mut b2m: Vec<u8> = Vec::<u8>::with_capacity((PAR_HUGE_MIN + 131072));
            let mut noise64: Vec<u8> =
                text("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n");
            let mut ln_i: usize = 0;
            while ((b2m).len() < (PAR_HUGE_MIN + 65536)) {
                if ((ln_i % 4096) == 0) {
                    (b2m).append_move(text(&(format!("row {} ReceiptBank SegStore\n", ln_i))));
                } else {
                    (b2m).extend_from_slice(&((noise64).as_slice()));
                };
                ln_i += 1;
            }
            (std_sys_Fs_write(&(p2m), &(b2m)))?;
            let (h2m_1, o2m_1) = (huge_file_run(
                &(p2m),
                &(vec!["-I".to_owned(), "ReceiptBank".to_owned()]),
                1,
            ))?;
            let (h2m_8, o2m_8) = (huge_file_run(
                &(p2m),
                &(vec!["-I".to_owned(), "ReceiptBank".to_owned()]),
                8,
            ))?;
            assert!(
                ((h2m_8.matched && (h2m_8.matched_lines == h2m_1.matched_lines))
                    && (o2m_8 == o2m_1))
            );
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:905
/// drop-in walk parity: -d, -L loops/broken, --max-filesize, --iglob, --no-ignore-vcs, --ignore-file, Latin-1 .gitignore
#[test]
fn test_walk_tests_905() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,EmptyEnv,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_dropin".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "sub/deep"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "TOP.TXT")), &(text("hello top\n"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "sub/mid.txt")),
                &(text("hello sub\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "sub/deep/leaf.txt")),
                &(text("hello deep\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "git_ign.txt")),
                &(text("hello git\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "dot_ign.txt")),
                &(text("hello dot\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "custom_ign.txt")),
                &(text("hello custom\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(text("git_ign.txt\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".ignore")),
                &(text("dot_ign.txt\n")),
            ))?;
            let mut custom_ig_path: String = std_path_join(&(root), "extra.ignore");
            (std_sys_Fs_write(&(custom_ig_path), &(text("custom_ign.txt\n"))))?;
            let (md1, ed1, td1, od1) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "-d".to_owned(),
                        "1".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                4,
            ))?;
            assert!(
                ((((md1 && !(ed1)) && (td1.matched_files == 2)) && (od1).contains("TOP.TXT"))
                    && !((od1).contains("mid.txt")))
            );
            let (md1_1, ed1_1, td1_1, od1_1) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "-d".to_owned(),
                        "1".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                1,
            ))?;
            assert!(
                ((((md1_1 == md1) && (ed1_1 == ed1)) && totals_eq(td1_1, td1)) && (od1_1 == od1))
            );
            let (md2_1, ed2_1, td2_1, od2_1) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "--max-depth".to_owned(),
                        "2".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                1,
            ))?;
            let (md2_4, ed2_4, td2_4, od2_4) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "--max-depth".to_owned(),
                        "2".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                4,
            ))?;
            assert!(
                (((((md2_1 && !(ed2_1)) && (md2_1 == md2_4)) && (ed2_1 == ed2_4))
                    && totals_eq(td2_1, td2_4))
                    && (od2_1 == od2_4))
            );
            assert!(((od2_4).contains("mid.txt") && !((od2_4).contains("leaf.txt"))));
            let (md0, ed0, td0, _) = (run_par_dir(
                &(root),
                &((argv_opts(&(["-d".to_owned(), "0".to_owned(), "hello".to_owned()])))?),
                false,
                4,
            ))?;
            assert!(((!(md0) && !(ed0)) && (td0.searches == 0)));
            let mut big_buf: Vec<u8> = text("hello ");
            for _i in 0..2048 {
                (big_buf).push(120u8);
            }
            (big_buf).push(10u8);
            (std_sys_Fs_write(&(std_path_join(&(root), "big.dat")), &(big_buf)))?;
            let (mf_m1, mf_e1, mf_t1, mf_o1) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "--max-filesize".to_owned(),
                        "1K".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                1,
            ))?;
            let (mf_m4, mf_e4, mf_t4, mf_o4) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "--max-filesize".to_owned(),
                        "1K".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                4,
            ))?;
            assert!(
                (((mf_m4 && !(mf_e4)) && !((mf_o4).contains("big.dat")))
                    && (mf_o4).contains("TOP.TXT"))
            );
            assert!(
                ((((mf_m1 == mf_m4) && (mf_e1 == mf_e4)) && totals_eq(mf_t1, mf_t4))
                    && (mf_o1 == mf_o4))
            );
            let (mff_1, mffe_1, _, mff_o1) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "--max-filesize".to_owned(),
                        "1K".to_owned(),
                        "--files".to_owned(),
                    ]),
                ))?),
                false,
                1,
            ))?;
            let (mff_4, mffe_4, _, mff_o4) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "--max-filesize".to_owned(),
                        "1K".to_owned(),
                        "--files".to_owned(),
                    ]),
                ))?),
                false,
                4,
            ))?;
            assert!(
                (((((mff_1 && !(mffe_1)) && (mff_1 == mff_4)) && (mffe_1 == mffe_4))
                    && (mff_o1 == mff_o4))
                    && !((mff_o4).contains("big.dat")))
            );
            let mut o_ig: Options =
                (argv_opts(&(["--iglob".to_owned(), "*.txt".to_owned(), "hello".to_owned()])))?;
            let mut ex_ig: Vec<walk_Glob> = walk_excludes(&(o_ig.globs));
            let mut t_ig: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut s_ig: Bytes = Vec::<u8>::new();
            let mut c_ig: Ctx = Ctx_new(0, 0);
            let mut out_ig: ParDirOutcome = (par_search_dir(
                (root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &((ex_ig).as_slice()),
                &(o_ig),
                &((Engine_new(&(o_ig)))?),
                false,
                4,
                SinkMode::Buffer,
                &mut (t_ig),
                &mut (s_ig),
                &mut (c_ig),
            ))?;
            let mut txt_ig: String = (utf8(&(s_ig)))?;
            assert!(
                ((((out_ig.matched && !(out_ig.had_error)) && (txt_ig).contains("TOP.TXT"))
                    && (txt_ig).contains("mid.txt"))
                    && !((txt_ig).contains("big.dat")))
            );
            let (nv_m1, nv_e1, nv_t1, nv_o1) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "--no-ignore-vcs".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                1,
            ))?;
            let (nv_m4, nv_e4, nv_t4, nv_o4) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "--no-ignore-vcs".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                4,
            ))?;
            assert!(
                (((nv_m4 && !(nv_e4)) && (nv_o4).contains("git_ign.txt"))
                    && !((nv_o4).contains("dot_ign.txt")))
            );
            assert!(
                ((((nv_m1 == nv_m4) && (nv_e1 == nv_e4)) && totals_eq(nv_t1, nv_t4))
                    && (nv_o1 == nv_o4))
            );
            let (if_m1, if_e1, if_t1, if_o1) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "--no-ignore".to_owned(),
                        "--ignore-file".to_owned(),
                        (custom_ig_path).to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                1,
            ))?;
            let (if_m4, if_e4, if_t4, if_o4) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "--no-ignore".to_owned(),
                        "--ignore-file".to_owned(),
                        custom_ig_path.to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                4,
            ))?;
            assert!(
                ((((if_m4 && !(if_e4)) && !((if_o4).contains("custom_ign.txt")))
                    && (if_o4).contains("git_ign.txt"))
                    && (if_o4).contains("dot_ign.txt"))
            );
            assert!(
                ((((if_m1 == if_m4) && (if_e1 == if_e4)) && totals_eq(if_t1, if_t4))
                    && (if_o1 == if_o4))
            );
            let mut lroot: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_follow".to_owned()))?;
            defer!({
                let _ = match (|| -> Result<_, IoError> {
                    Ok({
                        (std_sys_Fs_remove_tree(&(lroot)))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => false,
                };
                ();
            });
            (std_sys_Fs_make_dir_all(&(std_path_join(&(lroot), "a"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(lroot), "b"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(lroot), "a/fa.txt")),
                &(text("FOLLOW_HIT a\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(lroot), "b/fb.txt")),
                &(text("FOLLOW_HIT b\n")),
            ))?;
            (t_make_dir_link(
                &(t_host_join(&(lroot), "b")),
                &(t_host_join(&(lroot), "a/link_b")),
            ))?;
            (t_make_dir_link(
                &(t_host_join(&(lroot), "a")),
                &(t_host_join(&(lroot), "a/loop_a")),
            ))?;
            let _ = (t_try_make_file_link(
                &(t_host_join(&(lroot), "missing_x")),
                &(t_host_join(&(lroot), "broken")),
            ))?;
            let (fl_m1, fl_e1, _, fl_o1) = (run_par_dir(
                &(lroot),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "-L".to_owned(),
                        "--no-messages".to_owned(),
                        "FOLLOW_HIT".to_owned(),
                    ]),
                ))?),
                false,
                1,
            ))?;
            let (fl_m4, fl_e4, _, fl_o4) = (run_par_dir(
                &(lroot),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "-L".to_owned(),
                        "--no-messages".to_owned(),
                        "FOLLOW_HIT".to_owned(),
                    ]),
                ))?),
                false,
                4,
            ))?;
            assert!(((((fl_m1 && fl_e1) && fl_m4) && fl_e4) && (fl_o1 == fl_o4)));
            assert!(
                ((fl_o4).contains(&(t_host_path("a/link_b/fb.txt")))
                    && (fl_o4).contains(&(t_host_path("a/fa.txt"))))
            );
            let (fl_mu, fl_eu, _, _) = (run_par_dir(
                &(lroot),
                &((argv_opts(
                    &([
                        "-L".to_owned(),
                        "--sort=none".to_owned(),
                        "--no-messages".to_owned(),
                        "FOLLOW_HIT".to_owned(),
                    ]),
                ))?),
                false,
                4,
            ))?;
            assert!((fl_mu && fl_eu));
            let mut nroot: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_latin1".to_owned()))?;
            defer!({
                let _ = match (|| -> Result<_, IoError> {
                    Ok({
                        (std_sys_Fs_remove_tree(&(nroot)))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => false,
                };
                ();
            });
            (std_sys_Fs_make_dir_all(&(std_path_join(&(nroot), ".git"))))?;
            let mut lgi: Vec<u8> = text("caf");
            (lgi).push(0xe9u8);
            push_s(&mut (lgi), ".txt\n*.skip\n");
            (std_sys_Fs_write(&(std_path_join(&(nroot), ".gitignore")), &(lgi)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(nroot), "ok.txt")),
                &(text("LATIN1_HIT ok\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(nroot), "drop.skip")),
                &(text("LATIN1_HIT skip\n")),
            ))?;
            let (la_m1, la_e1, la_t1, la_o1) = (run_par_dir(
                &(nroot),
                &((argv_opts(&(["--sort=path".to_owned(), "LATIN1_HIT".to_owned()])))?),
                false,
                1,
            ))?;
            let (la_m4, la_e4, la_t4, la_o4) = (run_par_dir(
                &(nroot),
                &((argv_opts(&(["--sort=path".to_owned(), "LATIN1_HIT".to_owned()])))?),
                false,
                4,
            ))?;
            assert!(
                ((((la_m4 && !(la_e4)) && (la_t4.matched_files == 1))
                    && (la_o4).contains("ok.txt"))
                    && !((la_o4).contains("drop.skip")))
            );
            assert!(
                ((((la_m1 == la_m4) && (la_e1 == la_e4)) && totals_eq(la_t1, la_t4))
                    && (la_o1 == la_o4))
            );
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1005
/// RSS & speed paths: multi-root par_search_dirs_unsorted, non_ascii_req/whole_buf_ok regex, and -j1 huge streaming
#[test]
fn test_walk_tests_1005() -> Result<(), TestError> {
    let mut e_grk: Engine = (Engine_new(&((argv_opts(&(["\\p{Greek}+".to_owned()])))?)))?;
    assert!(matches!(
        e_grk,
        Engine::Regex {
            whole_buf_ok: true,
            non_ascii_req: true,
            ..
        }
    ));
    let mut e_lat: Engine = (Engine_new(&((argv_opts(&(["\\p{Latin}+".to_owned()])))?)))?;
    assert!(matches!(
        e_lat,
        Engine::Regex {
            whole_buf_ok: true,
            non_ascii_req: false,
            ..
        }
    ));
    let mut e_neg: Engine = (Engine_new(&((argv_opts(&(["\\p{^Greek}+".to_owned()])))?)))?;
    assert!(matches!(
        e_neg,
        Engine::Regex {
            whole_buf_ok: false,
            non_ascii_req: false,
            ..
        }
    ));
    assert!(
        ((whole_out(
            "plain ascii only\nsecond line\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "\\p{Greek}+".to_owned()])))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "plain ascii\nhello αβγ world\nplain\nΩ\n",
            &((argv_opts(&(["-I".to_owned(), "-n".to_owned(), "\\p{Greek}+".to_owned()])))?)
        ))? == "2:hello αβγ world\n4:Ω\n")
    );
    assert!(
        ((whole_out(
            "plain ascii\nhello αβγ world\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-v".to_owned(),
                    "\\p{Greek}+".to_owned()
                ])
            ))?)
        ))? == "plain ascii\n")
    );
    assert!(
        ((whole_out(
            "plain ascii\nhello αβγ world\n",
            &((argv_opts(&(["-I".to_owned(), "-c".to_owned(), "\\p{Greek}+".to_owned()])))?)
        ))? == "1\n")
    );
    assert!(
        ((whole_out(
            "plain ascii\r\nhello αβγ\r\n",
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "\\p{Greek}+".to_owned()
                ])
            ))?)
        ))? == "hello αβγ\r\n")
    );
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.PoolTasks",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_rss_spd".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut d1: String = std_path_join(&(root), "r1");
            let mut d2: String = std_path_join(&(root), "r2");
            let mut d2sub: String = std_path_join(&(d2), "nested");
            (std_sys_Fs_make_dir_all(&(d1)))?;
            (std_sys_Fs_make_dir_all(&(d2sub)))?;
            for i in 0..36 {
                (std_sys_Fs_write(
                    &(std_path_join(&(d1), &(format!("f_{}.txt", i)))),
                    &(text(&(format!("line alpha HIT_{}\n", i)))),
                ))?;
            }
            (std_sys_Fs_write(&(std_path_join(&(d2), "top.txt")), &(text("HIT_top\n"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(d2sub), "deep.txt")),
                &(text("HIT_deep\n")),
            ))?;
            let mut opts_u: Options = (argv_opts(
                &([
                    "--sort".to_owned(),
                    "none".to_owned(),
                    "-H".to_owned(),
                    "-N".to_owned(),
                    "HIT_".to_owned(),
                ]),
            ))?;
            let mut eng_u: Engine = (Engine_new(&(opts_u)))?;
            let mut tot_u: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sink_u: Bytes = Vec::<u8>::new();
            let mut ctx_u: Ctx = Ctx_new(0, 0);
            let mut rpaths: Vec<Bytes> =
                vec![path_bytes((d1).as_bytes()), path_bytes((d2).as_bytes())];
            let mut out_u: ParDirOutcome = (par_search_dirs_unsorted(
                &((rpaths).as_slice()),
                RootPrefix::Keep,
                &(opts_u),
                &(eng_u),
                false,
                4,
                SinkMode::Buffer,
                &mut (tot_u),
                &mut (sink_u),
                &mut (ctx_u),
            ))?;
            assert!((out_u.matched && !(out_u.had_error)));
            assert!(
                (((tot_u.searches == 38) && (tot_u.lines == 38)) && (tot_u.matched_files == 38))
            );
            let mut txt_u: String = (utf8(&(sink_u)))?;
            assert!(((txt_u).contains("HIT_0\n") && (txt_u).contains("HIT_35\n")));
            assert!(((txt_u).contains("HIT_top\n") && (txt_u).contains("HIT_deep\n")));
            let mut p_big: String = std_path_join(&(root), "big_stream.txt");
            let mut big: Vec<u8> = Vec::<u8>::with_capacity(2300000);
            for _i in 0..48000 {
                push_s(
                    &mut (big),
                    "filler line 0123456789 abcdefghijklmnopqrstuvwxyz\n",
                );
            }
            push_s(&mut (big), "TAIL_STREAM_NEEDLE\n");
            (std_sys_Fs_write(&(p_big), &(big)))?;
            let mut sc: Bytes = Vec::<u8>::new();
            let mut sk: Bytes = Vec::<u8>::new();
            let mut cx: Ctx = Ctx_new(0, 0);
            let mut o_bl: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-l".to_owned(),
                    "TAIL_STREAM_NEEDLE".to_owned(),
                ]),
            ))?;
            let mut h_bl: FileHit = (search_file(
                (p_big).as_bytes(),
                &(o_bl),
                &((Engine_new(&(o_bl)))?),
                false,
                PathOrigin::Explicit,
                &mut (sc),
                &mut (sk),
                &mut (cx),
                SinkMode::Buffer,
            ))?;
            assert!((h_bl.matched && ((utf8(&(sk)))? == format!("{}\n", p_big))));
            (sk).clear();
            let mut o_bc: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "TAIL_STREAM_NEEDLE".to_owned(),
                ]),
            ))?;
            let mut h_bc: FileHit = (search_file(
                (p_big).as_bytes(),
                &(o_bc),
                &((Engine_new(&(o_bc)))?),
                false,
                PathOrigin::Explicit,
                &mut (sc),
                &mut (sk),
                &mut (cx),
                SinkMode::Buffer,
            ))?;
            assert!(((h_bc.matched && (h_bc.matched_lines == 1)) && ((utf8(&(sk)))? == "1\n")));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1066
/// S-Tier Wave 1 regressions: NEW-BUG-1..6, Cliff #1, A14-P1-3/4, SortMode.None default, and --sortr=path
#[test]
fn test_walk_tests_1066() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "]\n|\n^\n$\na\nb\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-x".to_owned(),
                    "[]|^a]".to_owned()
                ])
            ))?)
        ))? == "]\n|\n^\na\n")
    );
    assert!(
        ((whole_out(
            "]\n|\n^\n$\na\nb\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-x".to_owned(),
                    "[]$|a]".to_owned()
                ])
            ))?)
        ))? == "]\n|\n$\na\n")
    );
    assert!(
        ((whole_out(
            "fooBAR\nfoobar\nFOOBAR\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-S".to_owned(),
                    "-P".to_owned(),
                    "foo(?=BAR)".to_owned()
                ])
            ))?)
        ))? == "fooBAR\n")
    );
    assert!(
        ((whole_out(
            "fooBAR\nfoobar\nFOOBAR\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-S".to_owned(),
                    "-P".to_owned(),
                    "FOO(?=bar)".to_owned()
                ])
            ))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "fooBAR\nfoobar\nFOOBAR\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-S".to_owned(),
                    "-P".to_owned(),
                    "foo(?=bar)".to_owned()
                ])
            ))?)
        ))? == "fooBAR\nfoobar\nFOOBAR\n")
    );
    assert!(
        ((whole_out(
            "_Foo\n_foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-S".to_owned(),
                    "-P".to_owned(),
                    "\\Dfoo".to_owned()
                ])
            ))?)
        ))? == "_Foo\n_foo\n")
    );
    assert!(
        ((whole_out(
            "afoo\nAFOO\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-S".to_owned(),
                    "-P".to_owned(),
                    "\\p{Ll}foo".to_owned()
                ])
            ))?)
        ))? == "afoo\n")
    );
    assert!(
        ((whole_out(
            "afoo\naFOO\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-S".to_owned(),
                    "-P".to_owned(),
                    "\\p{lower}foo".to_owned()
                ])
            ))?)
        ))? == "afoo\naFOO\n")
    );
    let mut o_stdin_tty: Options = (argv_opts(&(["hello".to_owned()])))?;
    apply_output_defaults(
        &mut (o_stdin_tty),
        OutputEnv {
            stdout_tty: true,
            single_file: true,
            sole_stdin: true,
        },
    );
    assert!((!(o_stdin_tty.line_number) && !(o_stdin_tty.with_filename)));
    let mut o_stdin_n: Options = (argv_opts(&(["-n".to_owned(), "hello".to_owned()])))?;
    apply_output_defaults(
        &mut (o_stdin_n),
        OutputEnv {
            stdout_tty: true,
            single_file: true,
            sole_stdin: true,
        },
    );
    assert!(o_stdin_n.line_number);
    let mut o_file_tty: Options = (argv_opts(&(["hello".to_owned(), "f.txt".to_owned()])))?;
    apply_output_defaults(
        &mut (o_file_tty),
        OutputEnv {
            stdout_tty: true,
            single_file: true,
            sole_stdin: false,
        },
    );
    assert!(o_file_tty.line_number);
    let mut o_col: Options = Options_new();
    o_col.color = std_sys_ColorMode::Auto;
    assert!(
        !({
            let _layers = layer("EnvTermDumb,FakeTty,std.os.Libc");
            { color_on(&(o_col)) }
        })
    );
    assert!(
        !({
            let _layers = layer("EnvTermDumbForced,FakeTty,std.os.Libc");
            { color_on(&(o_col)) }
        })
    );
    o_col.color = std_sys_ColorMode::Always;
    assert!({
        let _layers = layer("EnvTermDumb,FakeTty,std.os.Libc");
        { color_on(&(o_col)) }
    });
    assert!(
        ((whole_out(
            "000100000000000\n000000000000000\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "[01]*1[01]{11}".to_owned()
                ])
            ))?)
        ))? == "000100000000000\n")
    );
    assert!(
        ((whole_out(
            "xx 100000000000 yy\nxx_100000000000_yy\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-w".to_owned(),
                    "[01]*1[01]{11}".to_owned()
                ])
            ))?)
        ))? == "xx 100000000000 yy\n")
    );
    let mut cls70: String = String::with_capacity(640);
    for ci in 0..70 {
        if (ci > 0) {
            (cls70).push_str("|");
        };
        (cls70).push_str("[");
        if (ci < 26) {
            std_text_push_byte(&mut (cls70), ((65usize + ci) as u8));
        } else if (ci < 52) {
            std_text_push_byte(&mut (cls70), ((97usize + (ci - 26)) as u8));
        } else if (ci < 62) {
            std_text_push_byte(&mut (cls70), ((48usize + (ci - 52)) as u8));
        } else {
            let mut d: u8 = ((48usize + (ci - 62)) as u8);
            (cls70).push_str("\\x{010");
            std_text_push_byte(&mut (cls70), d);
            (cls70).push_str("}");
        };
        (cls70).push_str("]Z");
    }
    assert!(
        ((whole_out(
            "AZ\nno\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), cls70.to_owned()])))?)
        ))? == "AZ\n")
    );
    let mut caps70: String = String::with_capacity(320);
    for _k in 0..70 {
        (caps70).push_str("(a?)");
    }
    (caps70).push_str("TARGET");
    assert!(
        ((whole_out(
            "TARGET\nmiss\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), caps70.to_owned()])))?)
        ))? == "TARGET\n")
    );
    assert!((Engine_new(&((argv_opts(&(["foo(?=bar)".to_owned()])))?))).is_err());
    assert!((Engine_new(&((argv_opts(&(["(a)\\1".to_owned()])))?))).is_err());
    assert!(
        ((whole_out(
            "a\nb1\na\nb2\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-U".to_owned(),
                    "-P".to_owned(),
                    "-o".to_owned(),
                    "(a)\n(?=b[0-9])".to_owned()
                ])
            ))?)
        ))? == "a\na\n")
    );
    assert!(
        ((whole_out(
            "RARE_ALPHA NOPE\nRARE_ALPHA RARE_BETA\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-P".to_owned(),
                    "RARE_ALPHA(?= RARE_BETA)".to_owned()
                ])
            ))?)
        ))? == "RARE_ALPHA RARE_BETA\n")
    );
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_w1".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_u16_late: String = std_path_join(&(root), "late_u16le.bin");
            let mut u16_buf: Vec<u8> = vec![0xFFu8, 0xFEu8];
            let mut row_bytes: Vec<u8> = ("alpha line\n").as_bytes().to_vec();
            for _ln in 0..4500 {
                for b in (row_bytes).iter().cloned() {
                    (u16_buf).push(b);
                    (u16_buf).push(0u8);
                }
            }
            (u16_buf).push(0u8);
            (u16_buf).push(0u8);
            for b in (("TAIL_NO_NL").as_bytes().to_vec()).iter().cloned() {
                (u16_buf).push(b);
                (u16_buf).push(0u8);
            }
            (std_sys_Fs_write(&(p_u16_late), &(u16_buf)))?;
            let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut o_pre: Options =
                (argv_opts(&(["-I".to_owned(), "-N".to_owned(), "alpha".to_owned()])))?;
            let mut h_pre: FileHit = (search_file(
                ((p_u16_late).to_owned()).as_bytes(),
                &(o_pre),
                &((Engine_new(&(o_pre)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut out_pre: String = (utf8(&(sink)))?;
            assert!((h_pre.matched && (h_pre.matched_lines == 4468)));
            assert!((out_pre).starts_with("alpha line\n"));
            assert!(
                (out_pre).contains("binary file matches (found \"\\0\" byte around offset 49500)")
            );
            (sink).clear();
            let mut o_tail: Options =
                (argv_opts(&(["-I".to_owned(), "-N".to_owned(), "TAIL_NO_NL".to_owned()])))?;
            let mut h_tail: FileHit = (search_file(
                (p_u16_late).as_bytes(),
                &(o_tail),
                &((Engine_new(&(o_tail)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                (h_tail.matched
                    && ((utf8(&(sink)))?
                        == "binary file matches (found \"\\0\" byte around offset 49500)\n"))
            );
            let mut hid_dir: String = std_path_join(&(root), "hid_a14");
            (std_sys_Fs_make_dir_all(&(hid_dir)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(hid_dir), ".secret")),
                &(text("FIND_HID\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(hid_dir), "visible.txt")),
                &(text("FIND_HID\n")),
            ))?;
            let mut ig_empty: String = std_path_join(&(root), "empty.ig");
            let mut ig_comment: String = std_path_join(&(root), "comment.ig");
            (std_sys_Fs_write(&(ig_empty), &(text(""))))?;
            (std_sys_Fs_write(&(ig_comment), &(text("# comment only\n   \n"))))?;
            for igf in ([ig_empty.to_owned(), ig_comment.to_owned()])
                .iter()
                .cloned()
            {
                let (mh, eh, th, oh) = (run_par_dir(
                    &(hid_dir),
                    &((argv_opts(
                        &([
                            "--sort=none".to_owned(),
                            "--no-ignore".to_owned(),
                            "--ignore-file".to_owned(),
                            (igf).to_owned(),
                            "FIND_HID".to_owned(),
                        ]),
                    ))?),
                    false,
                    4,
                ))?;
                assert!(
                    ((((mh && !(eh)) && (th.matched_files == 1)) && (oh).contains("visible.txt"))
                        && !((oh).contains(".secret")))
                );
            }
            let mut git_dir: String = std_path_join(&(root), "git_a14");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(git_dir), ".git"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(git_dir), ".git/HEAD")),
                &(text("GIT_HEAD_HIT\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(git_dir), ".gitignore")),
                &(text("!.git/\n")),
            ))?;
            let mut o_gw: Options = (argv_opts(
                &([
                    "-g".to_owned(),
                    "**/.git/**".to_owned(),
                    "GIT_HEAD_HIT".to_owned(),
                ]),
            ))?;
            let mut ex_gw: Vec<walk_Glob> = walk_excludes(&(o_gw.globs));
            let mut t_gw: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut s_gw: Bytes = Vec::<u8>::new();
            let mut c_gw: Ctx = Ctx_new(0, 0);
            let mut r_gw: ParDirOutcome = (par_search_dir(
                (git_dir).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &((ex_gw).as_slice()),
                &(o_gw),
                &((Engine_new(&(o_gw)))?),
                false,
                2,
                SinkMode::Buffer,
                &mut (t_gw),
                &mut (s_gw),
                &mut (c_gw),
            ))?;
            assert!(
                ((r_gw.matched && !(r_gw.had_error))
                    && std_text_contains(&((utf8(&(s_gw)))?), t_host_path(".git/HEAD")))
            );
            let mut sr_dir: String = t_host_join(&(root), "sortr_tree");
            (std_sys_Fs_make_dir_all(&(t_host_join(&(sr_dir), "a"))))?;
            (std_sys_Fs_make_dir_all(&(t_host_join(&(sr_dir), "b"))))?;
            (std_sys_Fs_write(&(t_host_join(&(sr_dir), "a/1.txt")), &(text("SR_HIT\n"))))?;
            (std_sys_Fs_write(&(t_host_join(&(sr_dir), "a/2.txt")), &(text("SR_HIT\n"))))?;
            (std_sys_Fs_write(&(t_host_join(&(sr_dir), "b/1.txt")), &(text("SR_HIT\n"))))?;
            (std_sys_Fs_write(&(t_host_join(&(sr_dir), "c.txt")), &(text("SR_HIT\n"))))?;
            let (_, _, _, sr_o1) = (run_par_dir(
                &(sr_dir),
                &((argv_opts(
                    &([
                        "--sortr=path".to_owned(),
                        "-I".to_owned(),
                        "--files".to_owned(),
                    ]),
                ))?),
                false,
                1,
            ))?;
            let (_, _, _, sr_o4) = (run_par_dir(
                &(sr_dir),
                &((argv_opts(
                    &([
                        "--sortr=path".to_owned(),
                        "-I".to_owned(),
                        "--files".to_owned(),
                    ]),
                ))?),
                false,
                4,
            ))?;
            let mut sr_c: String = t_host_join(&(sr_dir), "c.txt");
            let mut sr_b1: String = t_host_join(&(sr_dir), "b/1.txt");
            let mut sr_a2: String = t_host_join(&(sr_dir), "a/2.txt");
            let mut sr_a1: String = t_host_join(&(sr_dir), "a/1.txt");
            let mut want_sr: String = format!("{}\n{}\n{}\n{}\n", sr_c, sr_b1, sr_a2, sr_a1);
            assert!(((sr_o1 == want_sr) && (sr_o4 == want_sr)));
            let mut missing_ig: String = std_path_join(&(root), "no_such_dir/.gitignore");
            let mut raw_werrs: Vec<String> = vec![(missing_ig).to_owned()];
            resolve_walk_errors(&mut (raw_werrs));
            assert!(((raw_werrs)[0]).starts_with("bgrep: "));
            assert!(!(((raw_werrs)[0]).contains("could not be read")));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1217
/// BGREP_CONFIG_PATH and RIPGREP_CONFIG_PATH prepend config args unless --no-config is passed
#[test]
fn test_walk_tests_1217() -> Result<(), TestError> {
    let mut parsed_cfg: Vec<String> = parse_config_bytes(
        b"\xef\xbb\xbf# top comment\n  # indented\r\n\n  --ignore-case  \r\n-g\n  *.txt  \n",
    );
    assert!(((parsed_cfg).len() == 3));
    assert!(
        ((((parsed_cfg)[0] == "--ignore-case") && ((parsed_cfg)[1] == "-g"))
            && ((parsed_cfg)[2] == "*.txt"))
    );
    assert!(argv_has_no_config(
        &([
            "--no-config".to_owned(),
            "ALPHA".to_owned(),
            "f.txt".to_owned()
        ])
    ));
    assert!(argv_has_no_config(
        &([
            "-ePAT".to_owned(),
            "--no-config".to_owned(),
            "f.txt".to_owned()
        ])
    ));
    assert!(
        !(argv_has_no_config(
            &([
                "--".to_owned(),
                "--no-config".to_owned(),
                "f.txt".to_owned()
            ])
        ))
    );
    assert!(
        !(argv_has_no_config(
            &([
                "-e".to_owned(),
                "--no-config".to_owned(),
                "f.txt".to_owned()
            ])
        ))
    );
    assert!(
        !(argv_has_no_config(
            &([
                "-ie".to_owned(),
                "--no-config".to_owned(),
                "f.txt".to_owned()
            ])
        ))
    );
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,std.tasks.Tasks.Deterministic,std.sys.Env.Test,std.sys.Stdio.Capture,std.sys.Clock.Live,",
        );
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_cfg".to_owned()))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            let mut target: String = std_path_join(&(root), "sample.txt");
            let mut rgrc: String = std_path_join(&(root), "rgrc");
            let mut bgrc: String = std_path_join(&(root), "bgrc");
            (std_sys_Fs_write(
                &(target),
                &(("alpha line\n--no-config\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(rgrc),
                &(("# comment\n\n--ignore-case\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(&(bgrc), &(("--case-sensitive\n").as_bytes().to_vec())))?;
            std_sys_Env_Test_set("RIPGREP_CONFIG_PATH".to_owned(), rgrc.to_owned());
            assert!(
                ((run_with_args(
                    &(["-q".to_owned(), "ALPHA".to_owned(), (target).to_owned()]),
                    &(vec![])
                ))?)
                .matched
            );
            assert!(
                !(((run_with_args(
                    &([
                        "-q".to_owned(),
                        "-s".to_owned(),
                        "ALPHA".to_owned(),
                        (target).to_owned()
                    ]),
                    &(vec![])
                ))?)
                .matched)
            );
            assert!(
                !(((run_with_args(
                    &([
                        "--no-config".to_owned(),
                        "-q".to_owned(),
                        "ALPHA".to_owned(),
                        (target).to_owned()
                    ]),
                    &(vec![])
                ))?)
                .matched)
            );
            assert!(
                ((run_with_args(
                    &([
                        "-q".to_owned(),
                        "--".to_owned(),
                        "--NO-CONFIG".to_owned(),
                        (target).to_owned()
                    ]),
                    &(vec![])
                ))?)
                .matched
            );
            std_sys_Env_Test_set("BGREP_CONFIG_PATH".to_owned(), bgrc.to_owned());
            assert!(
                !(((run_with_args(
                    &(["-q".to_owned(), "ALPHA".to_owned(), (target).to_owned()]),
                    &(vec![])
                ))?)
                .matched)
            );
            std_sys_Env_Test_set("BGREP_CONFIG_PATH".to_owned(), "".to_owned());
            assert!(
                ((run_with_args(
                    &(["-q".to_owned(), "ALPHA".to_owned(), (target).to_owned()]),
                    &(vec![])
                ))?)
                .matched
            );
            std_sys_Stdio_Capture_clear_stderr();
            std_sys_Env_Test_set(
                "RIPGREP_CONFIG_PATH".to_owned(),
                std_path_join(&(root), "missing_rgrc"),
            );
            let mut res_miss: RunResult = (run_with_args(
                &(["-q".to_owned(), "alpha".to_owned(), target.to_owned()]),
                &(vec![]),
            ))?;
            assert!((res_miss.matched && !(res_miss.had_error)));
            assert!(((std_sys_Stdio_Capture_stderr_text())?).contains("RIPGREP_CONFIG_PATH"));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1267
/// --glob-case-insensitive makes every -g/--glob match case-insensitively, in any flag order
#[test]
fn test_walk_tests_1267() -> Result<(), TestError> {
    let mut before: Options = (argv_opts(
        &([
            "--glob-case-insensitive".to_owned(),
            "-g".to_owned(),
            "*.TXT".to_owned(),
            "pat".to_owned(),
            "d".to_owned(),
        ]),
    ))?;
    assert!((before.glob_case_insensitive && ((before.globs).len() == 1)));
    assert!(
        (walk_Glob_matches(&((before.globs)[0]), "a.txt", walk_EntryKind::File)
            && walk_Glob_matches(&((before.globs)[0]), "A.TXT", walk_EntryKind::File))
    );
    let mut after: Options = (argv_opts(
        &([
            "-g".to_owned(),
            "*.txt".to_owned(),
            "--glob-case-insensitive".to_owned(),
            "pat".to_owned(),
            "d".to_owned(),
        ]),
    ))?;
    assert!(walk_Glob_matches(
        &((after.globs)[0]),
        "A.TXT",
        walk_EntryKind::File
    ));
    let mut iglob: Options = (argv_opts(
        &([
            "--iglob".to_owned(),
            "*.MD".to_owned(),
            "pat".to_owned(),
            "d".to_owned(),
        ]),
    ))?;
    assert!(walk_Glob_matches(
        &((iglob.globs)[0]),
        "readme.md",
        walk_EntryKind::File
    ));
    let mut plain: Options = (argv_opts(
        &([
            "-g".to_owned(),
            "*.txt".to_owned(),
            "pat".to_owned(),
            "d".to_owned(),
        ]),
    ))?;
    assert!(
        (walk_Glob_matches(&((plain.globs)[0]), "a.txt", walk_EntryKind::File)
            && !(walk_Glob_matches(&((plain.globs)[0]), "A.TXT", walk_EntryKind::File)))
    );
    Ok(())
}

// apps/bgrep/walk_tests.blood:1279
/// --no-require-git applies .gitignore outside a repository; roots keep their own rules
#[test]
fn test_walk_tests_1279() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,FakePipe,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_noreq".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(root)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(("*.skip\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "keep.skip")),
                &(("needle\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "keep.txt")),
                &(("needle\n").as_bytes().to_vec()),
            ))?;
            let mut o: Options = (argv_opts(&(["needle".to_owned()])))?;
            o.sort_mode = SortMode::Path;
            o.with_filename = false;
            o.line_number = false;
            assert!(((dir_search_out(&(root), &(o)))? == "needle\nneedle\n"));
            o.no_require_git = true;
            assert!(((dir_search_out(&(root), &(o)))? == "needle\n"));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1298
/// --no-ignore-parent skips ancestor ignore files but keeps the root's own .gitignore
#[test]
fn test_walk_tests_1298() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,FakePipe,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_noparent".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "sub"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(("*.skip\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "keep.skip")),
                &(("needle\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "sub/keep.skip")),
                &(("needle\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "sub/keep.txt")),
                &(("needle\n").as_bytes().to_vec()),
            ))?;
            let mut o: Options = (argv_opts(&(["needle".to_owned()])))?;
            o.sort_mode = SortMode::Path;
            o.with_filename = false;
            o.line_number = false;
            assert!(((dir_search_out(&(std_path_join(&(root), "sub")), &(o)))? == "needle\n"));
            o.no_ignore_parent = true;
            assert!(
                ((dir_search_out(&(std_path_join(&(root), "sub")), &(o)))? == "needle\nneedle\n")
            );
            assert!(((dir_search_out(&(root), &(o)))? == "needle\n"));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1322
/// 0.1.2 -U line-mode fast path keeps trim, context-separator, and ignore/glob flags
#[test]
fn test_walk_tests_1322() -> Result<(), TestError> {
    let mut o: Options = Options_new();
    o.trim = true;
    o.context_separator = None;
    o.no_ignore_parent = true;
    o.no_require_git = true;
    o.glob_case_insensitive = true;
    let mut f: Options = opts_without_multiline(&(o));
    assert!((((f.trim && f.no_ignore_parent) && f.no_require_git) && f.glob_case_insensitive));
    assert!(matches!(f.context_separator, None));
    let mut custom: Options = Options_new();
    custom.context_separator = Some("~~".to_owned());
    let mut fc: Options = opts_without_multiline(&(custom));
    assert!(match fc.context_separator.clone() {
        Some(s) => {
            (s == "~~")
        }
        None => {
            false
        }
    });
    Ok(())
}

// apps/bgrep/walk_tests.blood:1338
/// -U --trim without -o cannot bypass trimming through the plain multiline fast path
#[test]
fn test_walk_tests_1338() -> Result<(), TestError> {
    let mut o: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-U".to_owned(),
            "--trim".to_owned(),
            "alpha\n +beta".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("   alpha\n   beta\n", &(o)))? == "alpha\nbeta\n"));
    Ok(())
}

// apps/bgrep/walk_tests.blood:1343
/// mapped huge-line human path trims before the >= 64 KiB branch
#[test]
fn test_walk_tests_1343() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let mut data: Vec<u8> = Vec::<u8>::with_capacity((OUT_CHUNK + 8));
            for _i in 0..OUT_CHUNK {
                (data).push(32u8);
            }
            (data).push(97u8);
            (data).push(10u8);
            let mut opts: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "--trim".to_owned(),
                    "a".to_owned(),
                ]),
            ))?;
            let mut e: Engine = (Engine_new(&(opts)))?;
            let mut sink: Bytes = Vec::<u8>::new();
            let mut hit: FileHit = (stream_human_mapped(
                ("a.txt").as_bytes(),
                &(opts),
                &(e),
                &((data).as_slice()),
                None,
                &mut (sink),
            ))?;
            assert!(hit.matched);
            assert!(((utf8(&(sink)))? == "a\n"));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1358
/// regression: --sort path -U matches across a newline in a walked 320 KiB file
#[test]
fn test_walk_tests_1358() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_walked_u".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut sub: String = std_path_join(&(root), "sub");
            (std_sys_Fs_make_dir_all(&(sub)))?;
            let mut path: String = std_path_join(&(sub), "big.txt");
            let mut pad: String =
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n".to_owned();
            let mut b: Bytes = Vec::<u8>::with_capacity(340_000);
            while ((b).len() < 300_000) {
                (b).extend_from_slice((pad).as_bytes());
            }
            (b).extend_from_slice(("HEADTAIL\nNEXTLINE\n").as_bytes());
            while ((b).len() < 327_680) {
                (b).extend_from_slice((pad).as_bytes());
            }
            (std_sys_Fs_write(&(path), &((b).into_vec())))?;
            let mut opts: Options = (argv_opts(
                &([
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "-U".to_owned(),
                    "HEADTAIL\nNEXTLINE".to_owned(),
                ]),
            ))?;
            let (m, _, _, out): (bool, bool, Totals, String) =
                (run_par_dir(&(root), &(opts), false, 2))?;
            assert!(m);
            assert!((out).contains("big.txt"));
            assert!((out).contains("HEADTAIL"));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1380
/// walk_opts falls back from HOME to USERPROFILE for global gitignore
#[test]
fn test_walk_tests_1380() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,UserProfileOnlyEnv");
        {
            let mut wo: walk_Options = walk_opts(
                &(vec![".".to_owned()]),
                &(Options_new()),
                walk_GitIgnorePolicy::RepoOnly,
            );
            assert!(
                (if let Some(p) = (wo.global_ignore.clone())
                    && (p).ends_with(".config/git/ignore")
                {
                    true
                } else {
                    false
                })
            );
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1387
/// regression: --ignore-file leading-slash rules anchor at the cwd for relative, '.' and absolute roots
#[test]
fn test_walk_tests_1387() -> Result<(), TestError> {
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,EmptyEnv,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_iganchor".to_owned()))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            let mut ig: String = std_path_join(&(root), "ig");
            (std_sys_Fs_write(
                &(ig),
                &(text("/root.txt\n/sub/x.txt\nsub/x.txt\n/sub/deep/\n")),
            ))?;
            let mut p_dot: String =
                glob_prefix_with_cwd(&(t_msp((".").as_bytes(), RootPrefix::Keep)), "");
            let mut p_sub: String =
                glob_prefix_with_cwd(&(t_msp(("sub").as_bytes(), RootPrefix::Keep)), "");
            let mut p_pwd: String =
                glob_prefix_with_cwd(&(t_msp((root).as_bytes(), RootPrefix::Keep)), &(root));
            let mut p_pwd_sub: String = glob_prefix_with_cwd(
                &(t_msp(std_path_join(&(root), "sub").as_bytes(), RootPrefix::Keep)),
                &(root),
            );
            assert!(
                ((((p_dot == "") && (p_sub == "sub")) && (p_pwd == "")) && (p_pwd_sub == "sub"))
            );
            assert!(matches!(
                ((t_ig_verdict(&(ig), &(p_dot), b"", b"root.txt", false))?),
                Some(true)
            ));
            assert!(matches!(
                ((t_ig_verdict(&(ig), &(p_pwd), b"", b"root.txt", false))?),
                Some(true)
            ));
            assert!(matches!(
                ((t_ig_verdict(&(ig), &(p_dot), b"sub", b"x.txt", false))?),
                Some(true)
            ));
            assert!(matches!(
                ((t_ig_verdict(&(ig), &(p_dot), b"sub", b"deep", true))?),
                Some(true)
            ));
            assert!(matches!(
                ((t_ig_verdict(&(ig), &(p_dot), b"", b"x.txt", false))?),
                None
            ));
            assert!(matches!(
                ((t_ig_verdict(&(ig), &(p_sub), b"", b"x.txt", false))?),
                Some(true)
            ));
            assert!(matches!(
                ((t_ig_verdict(&(ig), &(p_pwd_sub), b"", b"x.txt", false))?),
                Some(true)
            ));
            assert!(matches!(
                ((t_ig_verdict(&(ig), &(p_sub), b"", b"root.txt", false))?),
                None
            ));
            assert!(matches!(
                ((t_ig_verdict(&(ig), &(p_sub), b"", b"deep", true))?),
                Some(true)
            ));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1418
/// regression: unreadable .gitignore/.ignore/.rgignore are skipped without an error exit
#[test]
fn test_walk_tests_1418() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.sys.SystemProcess,std.os.Libc,EmptyEnv,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_badign".to_owned()))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "a.txt")), &(text("needle\n"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "b.log")), &(text("needle\n"))))?;
            let (m_gi, err_gi, out_gi): (bool, bool, String) =
                (t_scan_with_unreadable_ignore(&(root), ".gitignore"))?;
            assert!(
                (((m_gi && !(err_gi)) && (out_gi).contains("a.txt")) && (out_gi).contains("b.log"))
            );
            let (m_ig, err_ig, out_ig): (bool, bool, String) =
                (t_scan_with_unreadable_ignore(&(root), ".ignore"))?;
            assert!(
                (((m_ig && !(err_ig)) && (out_ig).contains("a.txt")) && (out_ig).contains("b.log"))
            );
            let (m_rg, err_rg, out_rg): (bool, bool, String) =
                (t_scan_with_unreadable_ignore(&(root), ".rgignore"))?;
            assert!(
                (((m_rg && !(err_rg)) && (out_rg).contains("a.txt")) && (out_rg).contains("b.log"))
            );
            let mut gi: String = std_path_join(&(root), ".ignore");
            (std_sys_Fs_write(&(gi), &(text("*.log\n"))))?;
            let (m_ok, err_ok, _t2, out_ok): (bool, bool, Totals, String) = (run_par_dir(
                &((root).to_owned()),
                &((argv_opts(&(["--files".to_owned()])))?),
                false,
                2,
            ))?;
            assert!(
                (((m_ok && !(err_ok)) && (out_ok).contains("a.txt"))
                    && !((out_ok).contains("b.log")))
            );
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1443
/// rg parity aliases: --sort-files, --no-sort-files, --maxdepth, --mmap, --no-mmap, --no-hidden
#[test]
fn test_walk_tests_1443() -> Result<(), TestError> {
    let mut s: Options =
        (argv_opts(&(["--sort-files".to_owned(), "x".to_owned(), "d".to_owned()])))?;
    assert!(
        (if Options_is_sorted(&(s))
            && let SortMode::Path = (s.sort_mode)
        {
            true
        } else {
            false
        })
    );
    let mut ns: Options = (argv_opts(
        &([
            "--sort-files".to_owned(),
            "--no-sort-files".to_owned(),
            "x".to_owned(),
            "d".to_owned(),
        ]),
    ))?;
    assert!(
        (if !(Options_is_sorted(&(ns)))
            && let SortMode::None = (ns.sort_mode)
        {
            true
        } else {
            false
        })
    );
    let mut back: Options = (argv_opts(
        &([
            "--no-sort-files".to_owned(),
            "--sort-files".to_owned(),
            "x".to_owned(),
            "d".to_owned(),
        ]),
    ))?;
    assert!(Options_is_sorted(&(back)));
    let mut md: Options = (argv_opts(
        &([
            "--maxdepth".to_owned(),
            "2".to_owned(),
            "x".to_owned(),
            "d".to_owned(),
        ]),
    ))?;
    assert!(match md.max_depth {
        Some(v) => {
            (v == 2)
        }
        None => {
            false
        }
    });
    let mut mde: Options =
        (argv_opts(&(["--maxdepth=3".to_owned(), "x".to_owned(), "d".to_owned()])))?;
    assert!(match mde.max_depth {
        Some(v) => {
            (v == 3)
        }
        None => {
            false
        }
    });
    let mut both: Options = (argv_opts(
        &([
            "-d".to_owned(),
            "5".to_owned(),
            "--maxdepth=2".to_owned(),
            "x".to_owned(),
        ]),
    ))?;
    assert!(match both.max_depth {
        Some(v) => {
            (v == 2)
        }
        None => {
            false
        }
    });
    assert!((((argv_opts(&(["--mmap".to_owned(), "x".to_owned()])))?).query == "x"));
    assert!((((argv_opts(&(["--no-mmap".to_owned(), "x".to_owned()])))?).query == "x"));
    assert!(
        !(((argv_opts(
            &([
                "--hidden".to_owned(),
                "--no-hidden".to_owned(),
                "x".to_owned()
            ])
        ))?)
        .hidden)
    );
    assert!(
        ((argv_opts(
            &([
                "--no-hidden".to_owned(),
                "--hidden".to_owned(),
                "x".to_owned()
            ])
        ))?)
        .hidden
    );
    assert!(
        !(((argv_opts(&(["-uu".to_owned(), "--no-hidden".to_owned(), "x".to_owned()])))?).hidden)
    );
    assert!(((argv_opts(&(["--no-hidden".to_owned(), "-uu".to_owned(), "x".to_owned()])))?).hidden);
    assert!(((argv_opts(&(["-uu".to_owned(), "x".to_owned()])))?).hidden);
    Ok(())
}

// apps/bgrep/walk_tests.blood:1467
/// lisp globs match rg and --version/--help share one 0.1.6 constant
#[test]
fn test_walk_tests_1467() -> Result<(), TestError> {
    let mut tl: String = format_type_list();
    assert!((tl).contains("\nlisp: *.el, *.jl, *.lisp, *.lsp\n"));
    assert!(!((tl).contains("\nlisp: *.el, *.jl, *.lisp, *.lsp, *.sc")));
    assert!((tl).contains("\nscheme: *.sc, *.scm, *.sld, *.ss\n"));
    let mut defs: Vec<TypeDef> = type_defs_builtin();
    let mut tf: TypeFilter = TypeFilter_empty();
    (type_filter_add_from(&((defs).as_slice()), &mut (tf), "lisp", true))?;
    assert!(
        (type_filter_allows_bytes(&(tf), ("a.el").as_bytes())
            && type_filter_allows_bytes(&(tf), ("a.lsp").as_bytes()))
    );
    assert!(
        (type_filter_allows_bytes(&(tf), ("a.jl").as_bytes())
            && !(type_filter_allows_bytes(&(tf), ("a.sc").as_bytes())))
    );
    assert!(!(type_filter_allows_bytes(&(tf), ("a.scm").as_bytes())));
    assert!((VERSION_TEXT == format!("bgrep {}", VERSION_TRIPLE)));
    assert!((help_text()).starts_with(&(format!("{}\n", VERSION_TEXT))));
    assert!((help_text()).contains("\n  -V, --version"));
    assert!((help_text()).contains("\n  -., --hidden"));
    let mut ver: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (parse_argv(&(["--version".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Version) => true,
        Err(Fault::Help) => false,
        Err(Fault::Usage { .. }) => false,
        Err(Fault::TypeList) => false,
    };
    assert!(ver);
    Ok(())
}

// apps/bgrep/walk_tests.blood:1492
/// PathFlavor matrix: glob_prefix_with_cwd_in anchors Windows/POSIX roots and emits slash-separated relative keys
#[test]
fn test_walk_tests_1492() -> Result<(), TestError> {
    let mut posix: std_path_PathFlavor = std_path_PathFlavor::Posix;
    let mut win: std_path_PathFlavor = std_path_PathFlavor::Windows;
    assert!((glob_prefix_with_cwd_in("/work/repo/sub/deep/", "/work/repo", posix) == "sub/deep"));
    assert!((glob_prefix_with_cwd_in("/work/repo/", "/work/repo", posix) == ""));
    assert!((glob_prefix_with_cwd_in("/work/repo", "/work/repo/", posix) == ""));
    assert!(
        (glob_prefix_with_cwd_in("/work/repo2/sub/", "/work/repo", posix) == "/work/repo2/sub")
    );
    assert!((glob_prefix_with_cwd_in("/other/dir/", "/work/repo", posix) == "/other/dir"));
    assert!((glob_prefix_with_cwd_in("/", "/work/repo", posix) == "/"));
    assert!((glob_prefix_with_cwd_in("/sub/deep", "/", posix) == "sub/deep"));
    assert!((glob_prefix_with_cwd_in("././sub/deep/", "", posix) == "sub/deep"));
    assert!((glob_prefix_with_cwd_in("./", "", posix) == ""));
    assert!((glob_prefix_with_cwd_in(".", "", posix) == ""));
    assert!((glob_prefix_with_cwd_in("sub\\deep/", "", posix) == "sub\\deep"));
    assert!((glob_prefix_with_cwd_in("/work/repo/a\\b/", "/work/repo", posix) == "a\\b"));
    assert!(
        (glob_prefix_with_cwd_in("C:\\work\\repo\\sub\\deep\\", "C:\\work\\repo", win)
            == "sub/deep")
    );
    assert!(
        (glob_prefix_with_cwd_in("c:/work/repo/sub\\deep/", "C:\\work\\repo\\", win) == "sub/deep")
    );
    assert!((glob_prefix_with_cwd_in("C:\\Work\\Repo\\", "c:/work/repo", win) == ""));
    assert!(
        (glob_prefix_with_cwd_in("C:\\work\\repo2\\sub\\", "C:\\work\\repo", win)
            == "C:/work/repo2/sub")
    );
    assert!((glob_prefix_with_cwd_in("C:\\work\\", "C:\\work\\repo", win) == "C:/work"));
    assert!((glob_prefix_with_cwd_in("D:\\other\\dir\\", "C:\\work\\repo", win) == "D:/other/dir"));
    assert!((glob_prefix_with_cwd_in("C:\\\\", "D:\\work", win) == "C:/"));
    assert!((glob_prefix_with_cwd_in("C:\\sub\\deep\\", "c:\\", win) == "sub/deep"));
    assert!((glob_prefix_with_cwd_in("C:\\", "c:/", win) == ""));
    assert!(
        (glob_prefix_with_cwd_in("\\\\SERVER\\Share\\sub\\deep\\", "//server/share", win)
            == "sub/deep")
    );
    assert!((glob_prefix_with_cwd_in("//server/share/sub/", "\\\\SERVER\\Share\\", win) == "sub"));
    assert!((glob_prefix_with_cwd_in("\\\\SERVER\\Share\\", "//server/share", win) == ""));
    assert!((glob_prefix_with_cwd_in("\\\\server\\share\\", "C:\\work", win) == "//server/share"));
    assert!(
        (glob_prefix_with_cwd_in("\\\\?\\C:\\work\\repo\\sub\\", "C:\\work\\repo", win) == "sub")
    );
    assert!(
        (glob_prefix_with_cwd_in("C:\\work\\repo\\sub\\", "\\\\?\\C:\\work\\repo", win) == "sub")
    );
    assert!((glob_prefix_with_cwd_in(".\\.\\.\\sub\\deep\\", "", win) == "sub/deep"));
    assert!((glob_prefix_with_cwd_in("./.\\sub/deep\\", "", win) == "sub/deep"));
    assert!((glob_prefix_with_cwd_in(".\\", "", win) == ""));
    assert!((glob_prefix_with_cwd_in(".", "", win) == ""));
    assert!((glob_prefix_with_cwd_in("C:", "C:\\work", win) == "C:"));
    assert!((glob_prefix_with_cwd_in("C:sub\\deep\\", "", win) == "C:sub/deep"));
    let mut pfx_win: String =
        glob_prefix_with_cwd_in("C:\\work\\repo\\sub\\deep\\", "C:\\work\\repo", win);
    assert!((pfx_win == "sub/deep"));
    let mut rig: walk_RootIgnore = walk_RootIgnore_empty();
    walk_RootIgnore_add_custom_ignore_bytes(
        &mut (rig),
        (pfx_win).as_bytes(),
        b"/sub/deep/hit.txt\n/other.txt\n",
    );
    let mut sc: walk_EntryScratch = walk_EntryScratch_new();
    assert!(matches!(
        walk_RootIgnore_entry_verdict(
            &(rig),
            &(walk_DirIgnore_root(false)),
            b"",
            b"hit.txt",
            walk_EntryKind::File,
            &mut (sc)
        ),
        Some(true)
    ));
    walk_EntryScratch_reset(&mut (sc));
    assert!(matches!(
        walk_RootIgnore_entry_verdict(
            &(rig),
            &(walk_DirIgnore_root(false)),
            b"",
            b"other.txt",
            walk_EntryKind::File,
            &mut (sc)
        ),
        None
    ));
    Ok(())
}

// apps/bgrep/walk_tests.blood:1545
/// PathFlavor matrix: display path joining and shown_path_in keep Posix/Windows parity
#[test]
fn test_walk_tests_1545() -> Result<(), TestError> {
    let mut posix: std_path_PathFlavor = std_path_PathFlavor::Posix;
    let mut win: std_path_PathFlavor = std_path_PathFlavor::Windows;
    assert!(!(needs_path_sep_in(posix, b"")));
    assert!(!(needs_path_sep_in(posix, b"/tmp/")));
    assert!(needs_path_sep_in(posix, b"/tmp"));
    assert!(needs_path_sep_in(posix, b"C:"));
    assert!(!(needs_path_sep_in(win, b"")));
    assert!(!(needs_path_sep_in(win, b"C:")));
    assert!(!(needs_path_sep_in(win, b"C:\\")));
    assert!(!(needs_path_sep_in(win, b"C:/")));
    assert!(!(needs_path_sep_in(win, b"C:\\dir\\")));
    assert!(needs_path_sep_in(win, b"C:\\dir"));
    assert!((t_msp_in((".").as_bytes(), RootPrefix::StripDot, posix) == ""));
    assert!((t_msp_in((".").as_bytes(), RootPrefix::Keep, posix) == "./"));
    assert!((t_msp_in(("/tmp/dir").as_bytes(), RootPrefix::Keep, posix) == "/tmp/dir/"));
    assert!((t_msp_in(("/tmp/dir/").as_bytes(), RootPrefix::Keep, posix) == "/tmp/dir/"));
    assert!((t_msp_in((".").as_bytes(), RootPrefix::StripDot, win) == ""));
    assert!((t_msp_in((".").as_bytes(), RootPrefix::Keep, win) == ".\\"));
    assert!((t_msp_in(("C:\\dir").as_bytes(), RootPrefix::Keep, win) == "C:\\dir\\"));
    assert!((t_msp_in(("C:\\dir\\").as_bytes(), RootPrefix::Keep, win) == "C:\\dir\\"));
    assert!((t_msp_in(("C:/dir/").as_bytes(), RootPrefix::Keep, win) == "C:/dir/"));
    assert!((t_msp_in(("C:").as_bytes(), RootPrefix::Keep, win) == "C:"));
    assert!((t_msp_in(("").as_bytes(), RootPrefix::Keep, win) == ""));
    assert!((join_rel_paths_in(posix, ("a").as_bytes(), ("b").as_bytes()) == "a/b"));
    assert!((join_rel_paths_in(posix, ("").as_bytes(), ("b").as_bytes()) == "b"));
    assert!((join_rel_paths_in(win, ("a").as_bytes(), ("b").as_bytes()) == "a\\b"));
    assert!((join_rel_paths_in(win, ("a\\b").as_bytes(), ("c").as_bytes()) == "a\\b\\c"));
    assert!((join_rel_paths_in(win, ("").as_bytes(), ("b").as_bytes()) == "b"));
    assert!(
        (join_root_rel_in(posix, ("/tmp/dir").as_bytes(), ("a/b").as_bytes()) == "/tmp/dir/a/b")
    );
    assert!(
        (join_root_rel_in(posix, ("/tmp/dir/").as_bytes(), ("a/b").as_bytes()) == "/tmp/dir/a/b")
    );
    assert!(
        (join_root_rel_in(win, ("C:\\dir").as_bytes(), ("a\\b").as_bytes()) == "C:\\dir\\a\\b")
    );
    assert!(
        (join_root_rel_in(win, ("C:\\dir\\").as_bytes(), ("a\\b").as_bytes()) == "C:\\dir\\a\\b")
    );
    assert!((join_root_rel_in(win, ("C:").as_bytes(), ("a\\b").as_bytes()) == "C:a\\b"));
    assert!(
        (t_fsl_in(
            ("/tmp/dir/").as_bytes(),
            ("a/b").as_bytes(),
            b"c.txt",
            true,
            posix
        ) == "/tmp/dir/a/b/c.txt")
    );
    assert!(
        (t_fsl_in(
            ("C:\\dir\\").as_bytes(),
            ("a\\b").as_bytes(),
            b"c.txt",
            true,
            win
        ) == "C:\\dir\\a\\b\\c.txt")
    );
    assert!(
        (t_fsl_in(("C:").as_bytes(), ("a\\b").as_bytes(), b"c.txt", true, win) == "C:a\\b\\c.txt")
    );
    assert!((t_fsl_in(("").as_bytes(), ("a\\b").as_bytes(), b"c.txt", true, win) == "a\\b\\c.txt"));
    assert!((t_fsl_in(("").as_bytes(), ("").as_bytes(), b"c.txt", true, win) == "c.txt"));
    assert!(
        (t_fsl_in(
            ("C:\\dir\\").as_bytes(),
            ("a\\b").as_bytes(),
            b"c.txt",
            false,
            win
        ) == "")
    );
    assert!((shown_path_in(posix, ("a/b\\c/d.txt").as_bytes(), Some(58u8)) == "a:b\\c:d.txt"));
    assert!((shown_path_in(win, ("C:\\dir\\a\\b.txt").as_bytes(), Some(47u8)) == "C:/dir/a/b.txt"));
    assert!(
        (shown_path_in(win, ("C:\\dir/a\\b.txt").as_bytes(), Some(92u8)) == "C:\\dir\\a\\b.txt")
    );
    assert!((shown_path_in(win, ("C:\\dir\\a\\b.txt").as_bytes(), None) == "C:\\dir\\a\\b.txt"));
    Ok(())
}

// apps/bgrep/walk_tests.blood:1603
/// Unicode paths: display join, Windows slashing, ascii-lower, and --path-separator keep UTF-8 whole
#[test]
fn test_walk_tests_1603() -> Result<(), TestError> {
    let mut posix: std_path_PathFlavor = std_path_PathFlavor::Posix;
    let mut win: std_path_PathFlavor = std_path_PathFlavor::Windows;
    let mut rel: String = "日本語/café".to_owned();
    let mut leaf: Vec<u8> = text("🔥.txt");
    assert!(
        (t_fsl_in(
            ("C:\\dir\\").as_bytes(),
            (rel).as_bytes(),
            &((leaf).as_slice()),
            true,
            win
        ) == "C:\\dir\\日本語\\café\\🔥.txt")
    );
    assert!(
        (t_fsl_in(
            ("").as_bytes(),
            (rel).as_bytes(),
            &((leaf).as_slice()),
            true,
            win
        ) == "日本語\\café\\🔥.txt")
    );
    assert!(
        (t_fsl_in(
            ("/tmp/dir/").as_bytes(),
            (rel).as_bytes(),
            &((leaf).as_slice()),
            true,
            posix
        ) == "/tmp/dir/日本語/café/🔥.txt")
    );
    assert!((t_msp_in(("C:\\日本語").as_bytes(), RootPrefix::Keep, win) == "C:\\日本語\\"));
    let mut wrel: String = "日本語\\café\\🔥\\sub\\file.txt".to_owned();
    assert!((win_rel_to_posix(&(wrel), 0, wrel.len()) == "日本語/café/🔥/sub/file.txt"));
    let mut wdup: String = "日本語\\\\café".to_owned();
    assert!((win_rel_to_posix(&(wdup), 0, wdup.len()) == "日本語/café"));
    let mut unc: String = "\\\\server\\日本語\\café".to_owned();
    assert!((win_slashed_prefix(&(unc), unc.len()) == "//server/日本語/café"));
    assert!(
        (glob_prefix_with_cwd_in(
            "C:\\日本語\\café\\src",
            "C:\\日本語\\café",
            std_path_PathFlavor::Windows
        ) == "src")
    );
    assert!(
        (shown_path_in(posix, ("日本語/café/🔥.txt").as_bytes(), Some(58u8))
            == "日本語:café:🔥.txt")
    );
    assert!(
        (shown_path_in(win, ("C:\\日本語\\café\\🔥.txt").as_bytes(), Some(47u8))
            == "C:/日本語/café/🔥.txt")
    );
    assert!(
        (shown_path_in(posix, ("日本語/café/🔥.txt").as_bytes(), Some(47u8))
            == "日本語/café/🔥.txt")
    );
    assert!(
        (shown_path_in(posix, ("日本語/café/🔥.txt").as_bytes(), None) == "日本語/café/🔥.txt")
    );
    assert!((std_text_ascii_lower_str("CAFÉ/Ünïcode/A-Bc.TXT") == "cafÉ/Ünïcode/a-bc.txt"));
    assert!((std_text_ascii_lower_str("日本語/🔥") == "日本語/🔥"));
    assert!(t_parse_fails(
        &(["-E".to_owned(), "UTF-8CAFÉ".to_owned(), "x".to_owned()])
    ));
    Ok(())
}

// apps/bgrep/walk_tests.blood:1640
/// Unicode directories: bgrep walks 日本語/café names and --path-separator / keeps them
#[test]
fn test_walk_tests_1640() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_unicode".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_os_mkdir_all(std_path_join(&(root), "日本語/café")))?;
            let mut p: String = (t_text(&(root), "日本語/café/hit.txt", "needle\n"))?;
            let (m, out) = (t_walk_hits(&(root), &(["-l".to_owned(), "needle".to_owned()])))?;
            assert!((m && (out).contains(&(p))));
            let (m_sep, out_sep) = (t_walk_hits(
                &(root),
                &([
                    "--path-separator".to_owned(),
                    "/".to_owned(),
                    "-l".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!(
                (m_sep
                    && (out_sep).contains(
                        &(shown_path_in(std_path_host_flavor(), (p).as_bytes(), Some(47u8)))
                    ))
            );
            let (m_files, out_files) = (t_walk_hits(&(root), &(["--files".to_owned()])))?;
            assert!((m_files && (out_files).contains(&(p))));
            (std_sys_write_text(&(std_path_join(&(root), ".ignore")), "日本語/\n"))?;
            let (_m_ig, out_ig) = (t_walk_hits(
                &(root),
                &([
                    "--ignore-file-case-insensitive".to_owned(),
                    "--files".to_owned(),
                ]),
            ))?;
            assert!(!((out_ig).contains(&(p))));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1663
/// top8 #1: --type-add, --type-clear, include:, negated globs, and built-in blood type
#[test]
fn test_walk_tests_1663() -> Result<(), TestError> {
    let mut tl_custom: String = format_type_list_for_argv(
        &([
            "--type-add".to_owned(),
            "myfoo:*.foo".to_owned(),
            "--type-add".to_owned(),
            "myfoo:*.bar".to_owned(),
            "--type-add".to_owned(),
            "combo:include:rust".to_owned(),
            "--type-add".to_owned(),
            "combo:*.blood".to_owned(),
            "--type-clear".to_owned(),
            "zig".to_owned(),
            "--type-list".to_owned(),
        ]),
    );
    assert!((tl_custom).contains("blood: *.blood"));
    assert!((tl_custom).contains("myfoo: *.bar, *.foo"));
    assert!((tl_custom).contains("combo: *.blood, *.rs"));
    assert!(!((tl_custom).contains("zig: *.zig")));
    let mut bad1: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(
                &([
                    "--type-add".to_owned(),
                    "missingcolon".to_owned(),
                    "pat".to_owned(),
                ]),
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help | Fault::Version | Fault::TypeList) => false,
        Err(e) => unreachable!("{e:?}"),
    };
    assert!(bad1);
    let mut bad2: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(
                &([
                    "--type-add".to_owned(),
                    ":*.foo".to_owned(),
                    "pat".to_owned(),
                ]),
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help | Fault::Version | Fault::TypeList) => false,
        Err(e) => unreachable!("{e:?}"),
    };
    assert!(bad2);
    let mut bad3: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(
                &([
                    "--type-add".to_owned(),
                    "myfoo:include:nonexistent_xyz".to_owned(),
                    "pat".to_owned(),
                ]),
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help | Fault::Version | Fault::TypeList) => false,
        Err(e) => unreachable!("{e:?}"),
    };
    assert!(bad3);
    let mut bad4: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(
                &([
                    "--type-clear".to_owned(),
                    "rust".to_owned(),
                    "-t".to_owned(),
                    "rust".to_owned(),
                    "pat".to_owned(),
                ]),
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help | Fault::Version | Fault::TypeList) => false,
        Err(e) => unreachable!("{e:?}"),
    };
    assert!(bad4);
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_top8_types".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_write(
                &(std_path_join(&(root), "a.blood")),
                &(("HIT blood\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "b.foo")),
                &(("HIT foo\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "c.bar")),
                &(("HIT bar\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "d.rs")),
                &(("HIT rs\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "skip.foo")),
                &(("HIT skip\n").as_bytes().to_vec()),
            ))?;
            let mut o_bl: Options = (argv_opts(
                &([
                    "-t".to_owned(),
                    "blood".to_owned(),
                    "HIT".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_bl),
                OutputEnv {
                    stdout_tty: false,
                    single_file: false,
                    sole_stdin: false,
                },
            );
            let mut tb: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sb: Bytes = Vec::<u8>::new();
            let mut cb: Ctx = Ctx_new(0, 0);
            let _ = (par_search_dir(
                (root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(o_bl),
                &((Engine_new(&(o_bl)))?),
                false,
                1,
                SinkMode::Buffer,
                &mut (tb),
                &mut (sb),
                &mut (cb),
            ))?;
            let mut out_bl: String = String::from_utf8_lossy(&((sb).as_slice())).into_owned();
            assert!(
                (((out_bl).contains("a.blood:HIT blood\n") && !((out_bl).contains("b.foo")))
                    && !((out_bl).contains("d.rs")))
            );
            let mut o_inc: Options = (argv_opts(
                &([
                    "-t".to_owned(),
                    "mycode".to_owned(),
                    "--type-add".to_owned(),
                    "mycode:include:rust".to_owned(),
                    "--type-add".to_owned(),
                    "mycode:*.bar".to_owned(),
                    "HIT".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_inc),
                OutputEnv {
                    stdout_tty: false,
                    single_file: false,
                    sole_stdin: false,
                },
            );
            let mut ti: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut si: Bytes = Vec::<u8>::new();
            let mut ci: Ctx = Ctx_new(0, 0);
            let _ = (par_search_dir(
                (root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(o_inc),
                &((Engine_new(&(o_inc)))?),
                false,
                1,
                SinkMode::Buffer,
                &mut (ti),
                &mut (si),
                &mut (ci),
            ))?;
            let mut out_inc: String = String::from_utf8_lossy(&((si).as_slice())).into_owned();
            assert!(
                (((out_inc).contains("c.bar:HIT bar\n") && (out_inc).contains("d.rs:HIT rs\n"))
                    && !((out_inc).contains("a.blood")))
            );
            let mut o_neg: Options = (argv_opts(
                &([
                    "--type-add".to_owned(),
                    "myf:*.foo".to_owned(),
                    "--type-add".to_owned(),
                    "myf:!skip.foo".to_owned(),
                    "-t".to_owned(),
                    "myf".to_owned(),
                    "HIT".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_neg),
                OutputEnv {
                    stdout_tty: false,
                    single_file: false,
                    sole_stdin: false,
                },
            );
            let mut tn: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sn: Bytes = Vec::<u8>::new();
            let mut cn: Ctx = Ctx_new(0, 0);
            let _ = (par_search_dir(
                (root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(o_neg),
                &((Engine_new(&(o_neg)))?),
                false,
                1,
                SinkMode::Buffer,
                &mut (tn),
                &mut (sn),
                &mut (cn),
            ))?;
            let mut out_neg: String = String::from_utf8_lossy(&((sn).as_slice())).into_owned();
            assert!(((out_neg).contains("b.foo:HIT foo\n") && !((out_neg).contains("skip.foo"))));
            let mut o_clr: Options = (argv_opts(
                &([
                    "--type-clear".to_owned(),
                    "rust".to_owned(),
                    "--type-add".to_owned(),
                    "rust:*.bar".to_owned(),
                    "-t".to_owned(),
                    "rust".to_owned(),
                    "HIT".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_clr),
                OutputEnv {
                    stdout_tty: false,
                    single_file: false,
                    sole_stdin: false,
                },
            );
            let mut tc: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sc: Bytes = Vec::<u8>::new();
            let mut cc: Ctx = Ctx_new(0, 0);
            let _ = (par_search_dir(
                (root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(o_clr),
                &((Engine_new(&(o_clr)))?),
                false,
                1,
                SinkMode::Buffer,
                &mut (tc),
                &mut (sc),
                &mut (cc),
            ))?;
            let mut out_clr: String = String::from_utf8_lossy(&((sc).as_slice())).into_owned();
            assert!(((out_clr).contains("c.bar:HIT bar\n") && !((out_clr).contains("d.rs"))));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1752
/// top8: hidden dotfiles re-included by .gitignore negations match rg under bgrep -l
#[test]
fn test_walk_tests_1752() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_top8_hidden_neg".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(format!("{}/.git", root))))?;
            (std_sys_Fs_write(
                &(format!("{}/.env", root)),
                &(("KEY ignored\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(format!("{}/.env.example", root)),
                &(("KEY example\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(format!("{}/.other_hidden", root)),
                &(("KEY other\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(format!("{}/visible.txt", root)),
                &(("KEY visible\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(format!("{}/.gitignore", root)),
                &(("KEY\n*.env\n!.env.example\n!.gitignore\n")
                    .as_bytes()
                    .to_vec()),
            ))?;
            let mut p_env: String = t_host_join(&(root), ".env");
            let mut p_env_ex: String = t_host_join(&(root), ".env.example");
            let mut p_gi: String = t_host_join(&(root), ".gitignore");
            let mut p_other: String = t_host_join(&(root), ".other_hidden");
            let mut p_vis: String = t_host_join(&(root), "visible.txt");
            let mut p_key: String = t_host_join(&(root), ".git/KEYFILE");
            let (hit_a, out_a) = (cli_dir_list(
                &(root),
                &(["-l".to_owned(), "KEY".to_owned(), (root).to_owned()]),
            ))?;
            assert!(hit_a);
            assert!((out_a).contains(&(format!("{}\n", p_env_ex))));
            assert!((out_a).contains(&(format!("{}\n", p_gi))));
            assert!(!((out_a).contains(&(format!("{}\n", p_env)))));
            assert!(!((out_a).contains(&(format!("{}\n", p_other)))));
            assert!((out_a).contains(&(format!("{}\n", p_vis))));
            (std_sys_Fs_write(
                &(format!("{}/.gitignore", root)),
                &(("KEY\n!.gitignore\n").as_bytes().to_vec()),
            ))?;
            let (hit_b, out_b) = (cli_dir_list(
                &(root),
                &(["-l".to_owned(), "KEY".to_owned(), (root).to_owned()]),
            ))?;
            assert!(hit_b);
            assert!((out_b).contains(&(format!("{}\n", p_gi))));
            assert!(!((out_b).contains(&(format!("{}\n", p_env_ex)))));
            (std_sys_Fs_write(
                &(format!("{}/.git/KEYFILE", root)),
                &(("KEY internal\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(format!("{}/.gitignore", root)),
                &(("KEY\n*.env\n!.env.example\n!.gitignore\n")
                    .as_bytes()
                    .to_vec()),
            ))?;
            let (_, out_plain) = (cli_dir_list(
                &(root),
                &(["-l".to_owned(), "KEY".to_owned(), (root).to_owned()]),
            ))?;
            assert!(!((out_plain).contains(&(format!("{}\n", p_key)))));
            let (_, out_hidden) = (cli_dir_list(
                &(root),
                &([
                    "-l".to_owned(),
                    "--hidden".to_owned(),
                    "KEY".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!((out_hidden).contains(&(format!("{}\n", p_key))));
            assert!((out_hidden).contains(&(format!("{}\n", p_other))));
            assert!(!((out_hidden).contains(&(format!("{}\n", p_env)))));
            let (_, out_noig) = (cli_dir_list(
                &(root),
                &([
                    "-l".to_owned(),
                    "--no-ignore".to_owned(),
                    "KEY".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!((out_noig).contains(&(format!("{}\n", p_vis))));
            assert!(!((out_noig).contains(&(format!("{}\n", p_env_ex)))));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1803
pub fn walk_link_symlink(mut target: &str, mut link: &str) -> bool {
    match (|| -> Result<_, IoError> {
        Ok({
            (std_test_make_dir_link(link.to_owned(), target.to_owned()))?;
            true
        })
    })() {
        Ok(value) => value,
        Err(IoError { .. }) => false,
    }
}

// apps/bgrep/walk_tests.blood:1808
pub fn walk_link_loop_fixture(mut root: &str) -> Result<bool, IoError> {
    Ok({
        (std_sys_Fs_make_dir_all(&(t_host_join(root, "par/pear"))))?;
        (std_sys_Fs_make_dir_all(&(t_host_join(root, "other"))))?;
        (std_sys_Fs_write(
            &(t_host_join(root, "par/sibling.txt")),
            &(text("SIBLINGHIT outside\n")),
        ))?;
        (std_sys_Fs_write(
            &(t_host_join(root, "par/pear/p.txt")),
            &(text("PEARHIT inside\n")),
        ))?;
        (std_sys_Fs_write(&(t_host_join(root, "other/o.txt")), &(text("OTHERHIT\n"))))?;
        walk_link_symlink("..", &(t_host_join(root, "par/pear/up")))
    })
}

// apps/bgrep/walk_tests.blood:1817
/// P0-2: -L reports an ancestor symlink above the root and searches nothing outside it
#[test]
fn test_walk_tests_1817() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,EmptyEnv,std.tasks.Tasks.Deterministic,std.sys.Stdio.Capture",
        );
        {
            let mut root: String = (t_fresh("b2_bgrep_p02"))?;
            defer!(t_cleanup(&(root)));
            assert!((walk_link_loop_fixture(&(root)))?);
            let mut sub: String = t_host_join(&(root), "par/pear");
            let mut up: String = t_host_join(&(sub), "up");
            let mut inside: String = t_host_join(&(sub), "p.txt");
            let mut outside: String = t_host_join(&(root), "par/sibling.txt");
            std_sys_Stdio_Capture_clear_stderr();
            let (m1, e1, o1): (bool, bool, String) = (t_parallel_walk(
                &((sub).to_owned()),
                &((argv_opts(&(["-L".to_owned(), "SIBLINGHIT".to_owned()])))?),
                1usize,
            ))?;
            let mut s1: String = (std_sys_Stdio_Capture_stderr_text())?;
            assert!(((!(m1) && e1) && (o1 == "")));
            assert!(
                ((s1).contains("File system loop found") && (s1).contains("points to an ancestor"))
            );
            assert!((s1).contains(&(up)));
            std_sys_Stdio_Capture_clear_stderr();
            let (m4, e4, o4): (bool, bool, String) = (t_parallel_walk(
                &((sub).to_owned()),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "-L".to_owned(),
                        "SIBLINGHIT".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            let mut s4: String = (std_sys_Stdio_Capture_stderr_text())?;
            assert!(((!(m4) && e4) && (o4 == "")));
            assert!(
                ((s4).contains("File system loop found") && (s4).contains("points to an ancestor"))
            );
            assert!((s4).contains(&(up)));
            std_sys_Stdio_Capture_clear_stderr();
            let (mu, eu, ou): (bool, bool, String) = (t_parallel_walk(
                &((sub).to_owned()),
                &((argv_opts(
                    &([
                        "--sort".to_owned(),
                        "none".to_owned(),
                        "-L".to_owned(),
                        "SIBLINGHIT".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            let mut su: String = (std_sys_Stdio_Capture_stderr_text())?;
            assert!(((!(mu) && eu) && (ou == "")));
            assert!(
                ((su).contains("File system loop found") && (su).contains("points to an ancestor"))
            );
            assert!((su).contains(&(up)));
            (std_sys_Fs_make_dir_all(&(t_host_join(&(root), "other"))))?;
            assert!(walk_link_symlink(
                &(t_host_join(&(root), "other")),
                &(t_host_join(&(sub), "link_other"))
            ));
            std_sys_Stdio_Capture_clear_stderr();
            let (fm1, fe1, fo1): (bool, bool, String) = (t_parallel_walk(
                &((sub).to_owned()),
                &((argv_opts(&(["--files".to_owned(), "-L".to_owned()])))?),
                1usize,
            ))?;
            assert!((fm1 && fe1));
            assert!(
                ((fo1).contains(&(inside))
                    && (fo1).contains(&(t_host_join(&(sub), "link_other/o.txt"))))
            );
            assert!((!((fo1).contains(&(outside))) && !((fo1).contains("sibling.txt"))));
            std_sys_Stdio_Capture_clear_stderr();
            let (fm4, fe4, fo4): (bool, bool, String) = (t_parallel_walk(
                &((sub).to_owned()),
                &((argv_opts(
                    &([
                        "--files".to_owned(),
                        "-L".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            assert!((fm4 && fe4));
            assert!(
                ((fo4).contains(&(inside))
                    && (fo4).contains(&(t_host_join(&(sub), "link_other/o.txt"))))
            );
            assert!((!((fo4).contains(&(outside))) && !((fo4).contains("sibling.txt"))));
            std_sys_Stdio_Capture_clear_stderr();
            let (fmu, feu, fou): (bool, bool, String) = (t_parallel_walk(
                &((sub).to_owned()),
                &((argv_opts(
                    &([
                        "--files".to_owned(),
                        "-L".to_owned(),
                        "--sort".to_owned(),
                        "none".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            assert!((fmu && feu));
            assert!(
                ((fou).contains(&(inside))
                    && (fou).contains(&(t_host_join(&(sub), "link_other/o.txt"))))
            );
            assert!((!((fou).contains(&(outside))) && !((fou).contains("sibling.txt"))));
            assert!(std_text_contains(
                &((std_sys_Stdio_Capture_stderr_text())?),
                "File system loop found".to_owned()
            ));
            std_sys_Stdio_Capture_clear_stderr();
            let (rm, re, ro): (bool, bool, String) = (t_parallel_walk(
                &((sub).to_owned()),
                &((argv_opts(&(["--files".to_owned(), "--sort=path".to_owned()])))?),
                4usize,
            ))?;
            assert!((rm && !(re)));
            assert!((ro).contains(&(inside)));
            assert!((!((ro).contains("sibling.txt")) && !((ro).contains("link_other"))));
            assert!(((std_sys_Stdio_Capture_stderr_text())? == ""));
            assert!(walk_link_symlink(".", &(t_host_join(&(sub), "self"))));
            assert!(walk_link_symlink("../..", &(t_host_join(&(sub), "deep"))));
            std_sys_Stdio_Capture_clear_stderr();
            let (lm, le, lo): (bool, bool, String) = (t_parallel_walk(
                &((sub).to_owned()),
                &((argv_opts(&(["-L".to_owned(), "SIBLINGHIT".to_owned()])))?),
                4usize,
            ))?;
            let mut ls: String = (std_sys_Stdio_Capture_stderr_text())?;
            assert!(((!(lm) && le) && (lo == "")));
            assert!((ls).contains(&(t_host_join(&(sub), "self"))));
            assert!((ls).contains(&(t_host_join(&(sub), "deep"))));
            assert!((ls).contains(&(up)));
            assert!((std_text_count(&(ls), "File system loop found".to_owned()) == 3usize));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1894
/// P0-3: POSIX bracket classes match in -g, --iglob and .gitignore
#[test]
fn test_walk_tests_1894() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,EmptyEnv,std.tasks.Tasks.Deterministic,std.sys.Stdio.Capture",
        );
        {
            let mut root: String = (t_fresh("b2_bgrep_p03"))?;
            defer!(t_cleanup(&(root)));
            let mut names: &[String] = &([
                "a.txt".to_owned(),
                "B.txt".to_owned(),
                "DEAD.txt".to_owned(),
                "abd.txt".to_owned(),
                "1.txt".to_owned(),
                "_x.txt".to_owned(),
                "x1.txt".to_owned(),
            ]);
            for n in (names).iter().cloned() {
                (std_sys_Fs_write(&(t_host_join(&(root), &(n))), &(text("HIT\n"))))?;
            }
            let mut one: String = format!("{}{}", t_host_join(&(root), "1.txt"), "\n".to_owned());
            let (m_a, e_a, out_a): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(
                    &([
                        "--files".to_owned(),
                        "-g".to_owned(),
                        "[[:alpha:]]*".to_owned(),
                    ]),
                ))?),
                1usize,
            ))?;
            assert!((m_a && !(e_a)));
            assert!((out_a).contains(&(t_host_join(&(root), "a.txt"))));
            assert!((out_a).contains(&(t_host_join(&(root), "B.txt"))));
            assert!((out_a).contains(&(t_host_join(&(root), "DEAD.txt"))));
            assert!((out_a).contains(&(t_host_join(&(root), "x1.txt"))));
            assert!(!((out_a).contains(&(t_host_join(&(root), "1.txt")))));
            assert!(!((out_a).contains(&(t_host_join(&(root), "_x.txt")))));
            let (m_u, e_u, out_u): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(
                    &([
                        "--files".to_owned(),
                        "-g".to_owned(),
                        "[[:upper:]]*".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            assert!((m_u && !(e_u)));
            assert!(
                ((out_u).contains(&(t_host_join(&(root), "B.txt")))
                    && (out_u).contains(&(t_host_join(&(root), "DEAD.txt"))))
            );
            assert!(!((out_u).contains(&(t_host_join(&(root), "a.txt")))));
            let (m_d, e_d, out_d): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(
                    &([
                        "--files".to_owned(),
                        "-g".to_owned(),
                        "[[:digit:]]*".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            assert!(((m_d && !(e_d)) && (out_d == one)));
            let (m_x, e_x, out_x): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(
                    &([
                        "--files".to_owned(),
                        "-g".to_owned(),
                        "[[:xdigit:]]*".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            assert!((m_x && !(e_x)));
            assert!(
                ((out_x).contains(&(t_host_join(&(root), "a.txt")))
                    && (out_x).contains(&(t_host_join(&(root), "B.txt"))))
            );
            assert!((out_x).contains(&(t_host_join(&(root), "1.txt"))));
            assert!(
                (!((out_x).contains(&(t_host_join(&(root), "_x.txt"))))
                    && !((out_x).contains(&(t_host_join(&(root), "x1.txt")))))
            );
            let (m_n, e_n, out_n): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(
                    &([
                        "--files".to_owned(),
                        "-g".to_owned(),
                        "[![:digit:]]*".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            assert!((m_n && !(e_n)));
            assert!(
                (!((out_n).contains(&(t_host_join(&(root), "1.txt"))))
                    && (out_n).contains(&(t_host_join(&(root), "_x.txt"))))
            );
            let (m_c, e_c, out_c): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(
                    &([
                        "--files".to_owned(),
                        "-g".to_owned(),
                        "[^[:alpha:]]*".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            assert!((m_c && !(e_c)));
            assert!(
                ((out_c).contains(&(t_host_join(&(root), "1.txt")))
                    && (out_c).contains(&(t_host_join(&(root), "_x.txt"))))
            );
            assert!(!((out_c).contains(&(t_host_join(&(root), "a.txt")))));
            let (m_p, e_p, out_p): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(
                    &([
                        "--files".to_owned(),
                        "-g".to_owned(),
                        "[[:word:]]*".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            assert!((m_p && !(e_p)));
            assert!(
                ((out_p).contains(&(t_host_join(&(root), "_x.txt")))
                    && (out_p).contains(&(t_host_join(&(root), "x1.txt"))))
            );
            let (m_i, e_i, out_i): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(
                    &([
                        "--files".to_owned(),
                        "--iglob".to_owned(),
                        "[[:upper:]]*".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            assert!((m_i && !(e_i)));
            assert!(
                ((out_i).contains(&(t_host_join(&(root), "a.txt")))
                    && (out_i).contains(&(t_host_join(&(root), "DEAD.txt"))))
            );
            assert!((out_i).contains(&(t_host_join(&(root), "x1.txt"))));
            assert!(!((out_i).contains(&(t_host_join(&(root), "1.txt")))));
            (std_sys_Fs_make_dir_all(&(t_host_join(&(root), ".git"))))?;
            (std_sys_Fs_write(
                &(t_host_join(&(root), ".gitignore")),
                &(text("[[:upper:]]*\n")),
            ))?;
            let (m_g, e_g, out_g): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(&(["--files".to_owned(), "--sort=path".to_owned()])))?),
                4usize,
            ))?;
            assert!((m_g && !(e_g)));
            assert!((!((out_g).contains("DEAD.txt")) && !((out_g).contains("B.txt"))));
            assert!(((out_g).contains("abd.txt") && (out_g).contains("a.txt")));
            assert!(
                (((out_g).contains("1.txt") && (out_g).contains("_x.txt"))
                    && (out_g).contains("x1.txt"))
            );
            (std_sys_Fs_write(
                &(t_host_join(&(root), ".gitignore")),
                &(text("[![:digit:]]*\n")),
            ))?;
            let (m_g2, e_g2, out_g2): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(&(["--files".to_owned(), "--sort=path".to_owned()])))?),
                1usize,
            ))?;
            assert!(((m_g2 && !(e_g2)) && (out_g2 == one)));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:1956
/// P1-6: directories named .ignore/.gitignore/.rgignore are walked quietly (rc 0)
#[test]
fn test_walk_tests_1956() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,EmptyEnv,std.tasks.Tasks.Deterministic,std.sys.Stdio.Capture",
        );
        {
            let mut root: String = (t_fresh("b2_bgrep_p16"))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(t_host_join(&(root), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(t_host_join(&(root), ".ignore"))))?;
            (std_sys_Fs_make_dir_all(&(t_host_join(&(root), ".gitignore"))))?;
            (std_sys_Fs_make_dir_all(&(t_host_join(&(root), ".rgignore"))))?;
            (std_sys_Fs_write(
                &(t_host_join(&(root), ".ignore/kept.txt")),
                &(text("HIT ignored-dir\n")),
            ))?;
            (std_sys_Fs_write(
                &(t_host_join(&(root), ".gitignore/gi.txt")),
                &(text("HIT gitignore-dir\n")),
            ))?;
            (std_sys_Fs_write(
                &(t_host_join(&(root), ".rgignore/rg.txt")),
                &(text("HIT rgignore-dir\n")),
            ))?;
            (std_sys_Fs_write(&(t_host_join(&(root), "ok.txt")), &(text("HIT plain\n"))))?;
            std_sys_Stdio_Capture_clear_stderr();
            let (m1, e1, o1): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(
                    &([
                        "--files".to_owned(),
                        "-.".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?),
                1usize,
            ))?;
            assert!((m1 && !(e1)));
            assert!(((o1).contains("ok.txt") && (o1).contains(&(t_host_path(".ignore/kept.txt")))));
            assert!(
                ((o1).contains(&(t_host_path(".gitignore/gi.txt")))
                    && (o1).contains(&(t_host_path(".rgignore/rg.txt"))))
            );
            assert!(((std_sys_Stdio_Capture_stderr_text())? == ""));
            std_sys_Stdio_Capture_clear_stderr();
            let (m4, e4, o4): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(
                    &([
                        "--files".to_owned(),
                        "-.".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            assert!(((m4 && !(e4)) && (o4).contains(&(t_host_path(".ignore/kept.txt")))));
            assert!(((std_sys_Stdio_Capture_stderr_text())? == ""));
            std_sys_Stdio_Capture_clear_stderr();
            let (mu, eu, ou): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(
                    &([
                        "--files".to_owned(),
                        "-.".to_owned(),
                        "--sort".to_owned(),
                        "none".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            assert!(((mu && !(eu)) && (ou).contains(&(t_host_path(".gitignore/gi.txt")))));
            assert!(((std_sys_Stdio_Capture_stderr_text())? == ""));
            std_sys_Stdio_Capture_clear_stderr();
            let (ms, es, os): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(&(["-.".to_owned(), "--sort=path".to_owned(), "HIT".to_owned()])))?),
                4usize,
            ))?;
            assert!((ms && !(es)));
            assert!(
                ((os).contains(&(t_host_path(".ignore/kept.txt")))
                    && (os).contains(&(t_host_path(".gitignore/gi.txt"))))
            );
            assert!(((std_sys_Stdio_Capture_stderr_text())? == ""));
            (std_sys_Fs_remove_tree(&(std_path_join(&(root), ".ignore"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".ignore")),
                &(text("hidden.txt\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "hidden.txt")),
                &(text("HIT hidden\n")),
            ))?;
            let (mf, ef, of): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(&(["--files".to_owned(), "--sort=path".to_owned()])))?),
                4usize,
            ))?;
            assert!((mf && !(ef)));
            assert!((!((of).contains("hidden.txt")) && (of).contains("ok.txt")));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2004
/// v0.1.5 R1: --path-separator rewrites every printed path
#[test]
fn test_walk_tests_2004() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_sep".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "a/b"))))?;
            let mut p: String = (t_text(&(root), "a/b/c.txt", "needle\n"))?;
            let mut shown: String = shown_path_in(
                std_path_host_flavor(),
                (p).as_bytes(),
                Some(("\\").as_bytes()[0]),
            );
            assert!((shown).contains("a\\b\\c.txt"));
            assert!(!((shown).contains("a/b")));
            let (h, out) = (t_search(
                &(p),
                &([
                    "--path-separator".to_owned(),
                    "\\".to_owned(),
                    "-H".to_owned(),
                    "-n".to_owned(),
                    "needle".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h.matched && (out.len() == (shown.len() + 10))));
            assert!((out).starts_with(&(shown)));
            assert!((out).contains(":1:needle\n"));
            let (h_l, out_l) = (t_search(
                &(p),
                &([
                    "--path-separator".to_owned(),
                    "\\".to_owned(),
                    "-l".to_owned(),
                    "needle".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_l.matched && (out_l).starts_with(&(shown))));
            let (h_v, out_v) = (t_search(
                &(p),
                &([
                    "--path-separator".to_owned(),
                    "\\".to_owned(),
                    "--vimgrep".to_owned(),
                    "needle".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_v.matched && (out_v).starts_with(&(shown))));
            assert!((out_v).contains(":1:1:needle\n"));
            let (h_j, out_j) = (t_search(
                &(p),
                &([
                    "--path-separator".to_owned(),
                    "\\".to_owned(),
                    "--json".to_owned(),
                    "needle".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(
                (h_j.matched && (out_j).contains(&(format!("\"path\":{{\"text\":\"{}\"}}", p))))
            );
            assert!(!((out_j).contains("a\\\\b\\\\c.txt")));
            let (m, out_dir) = (t_walk_hits(
                &(root),
                &([
                    "--path-separator".to_owned(),
                    "\\".to_owned(),
                    "-l".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((m && (out_dir).contains(&(shown))));
            let (m_f, out_files) = (t_walk_hits(
                &(root),
                &([
                    "--path-separator".to_owned(),
                    "\\".to_owned(),
                    "--files".to_owned(),
                ]),
            ))?;
            assert!((m_f && (out_files).contains(&(shown))));
            assert!(t_parse_fails(
                &([
                    "--path-separator".to_owned(),
                    "ab".to_owned(),
                    "needle".to_owned()
                ])
            ));
            let mut o_reset: Options = (t_opts(
                &([
                    "--path-separator".to_owned(),
                    "\\".to_owned(),
                    "--path-separator".to_owned(),
                    "".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            let mut reset_none: bool = match o_reset.path_separator {
                None => true,
                Some(_s) => false,
            };
            assert!(reset_none);
            let mut p_ml: String = (t_text(&(root), "a/b/ml.txt", "foo\nbar\n"))?;
            let mut shown_ml: String = shown_path_in(
                std_path_host_flavor(),
                (p_ml).as_bytes(),
                Some(("\\").as_bytes()[0]),
            );
            let (h_ml, out_ml) = (t_search(
                &(p_ml),
                &([
                    "-U".to_owned(),
                    "--path-separator".to_owned(),
                    "\\".to_owned(),
                    "-H".to_owned(),
                    "foo".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_ml.matched && (out_ml).starts_with(&(shown_ml))));
            let (h_pj, out_pj) = (t_search(
                &(p),
                &([
                    "--passthru".to_owned(),
                    "--json".to_owned(),
                    "--path-separator".to_owned(),
                    "\\".to_owned(),
                    "needle".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(
                (h_pj.matched && (out_pj).contains(&(format!("\"path\":{{\"text\":\"{}\"}}", p))))
            );
            assert!(!((out_pj).contains("a\\\\b\\\\c.txt")));
            let (h_d, out_d) = (t_search(
                &(p),
                &(["-H".to_owned(), "-n".to_owned(), "needle".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_d.matched && (out_d == format!("{}:1:needle\n", p))));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2060
/// v0.1.5 R1: --sort path composes with --path-separator
#[test]
fn test_walk_tests_2060() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_sepsort".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "z"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "a"))))?;
            let mut pb: String = (t_text(&(root), "z/b.txt", "needle\n"))?;
            let mut pa: String = (t_text(&(root), "a/a.txt", "needle\n"))?;
            let mut shown_a: String = shown_path_in(
                std_path_host_flavor(),
                (pa).as_bytes(),
                Some(("\\").as_bytes()[0]),
            );
            let mut shown_b: String = shown_path_in(
                std_path_host_flavor(),
                (pb).as_bytes(),
                Some(("\\").as_bytes()[0]),
            );
            let (m, out) = (t_walk_hits(
                &(root),
                &([
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "--path-separator".to_owned(),
                    "\\".to_owned(),
                    "-l".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((m && (out == format!("{}\n{}\n", shown_a, shown_b))));
            let (mf, out_f) = (t_walk_hits(
                &(root),
                &([
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "--path-separator".to_owned(),
                    "\\".to_owned(),
                    "--files".to_owned(),
                ]),
            ))?;
            assert!((mf && (out_f == format!("{}\n{}\n", shown_a, shown_b))));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2078
/// v0.1.5 R1: --sort/--sortr modified order files by mtime, ties broken by path
#[test]
fn test_walk_tests_2078() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_sort".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut pa: String = (t_text(&(root), "a.txt", "needle\n"))?;
            let mut pb: String = (t_text(&(root), "b.txt", "needle\n"))?;
            let mut pc: String = (t_text(&(root), "c.txt", "needle\n"))?;
            (flags_touch(&(pa), "202001010000"))?;
            (flags_touch(&(pb), "202101010000"))?;
            (flags_touch(&(pc), "202201010000"))?;
            let mut opts: Options = (t_opts(
                &([
                    "--sort".to_owned(),
                    "modified".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!(matches!(SortMode_key(opts.sort_mode), SortKey::Modified));
            assert!(
                ((!(SortMode_reverse(opts.sort_mode)) && Options_is_sorted(&(opts)))
                    && Options_sorts_by_time(&(opts)))
            );
            let mut opts_r: Options = (t_opts(
                &([
                    "--sortr".to_owned(),
                    "modified".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!(
                (if let SortKey::Modified = (SortMode_key(opts_r.sort_mode))
                    && SortMode_reverse(opts_r.sort_mode)
                {
                    true
                } else {
                    false
                })
            );
            let mut opts_a: Options = (t_opts(
                &([
                    "--sort".to_owned(),
                    "accessed".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!(matches!(SortMode_key(opts_a.sort_mode), SortKey::Accessed));
            let mut opts_c: Options = (t_opts(
                &([
                    "--sort=created".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!(matches!(SortMode_key(opts_c.sort_mode), SortKey::Created));
            assert!(t_parse_fails(
                &(["--sort".to_owned(), "size".to_owned(), "needle".to_owned()])
            ));
            let (m, out) = (flags_sorted(
                &(vec![
                    "--sort".to_owned(),
                    "modified".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!((m && (out == format!("{}:needle\n{}:needle\n{}:needle\n", pa, pb, pc))));
            let (mr, out_r) = (flags_sorted(
                &(vec![
                    "--sortr".to_owned(),
                    "modified".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!((mr && (out_r == format!("{}:needle\n{}:needle\n{}:needle\n", pc, pb, pa))));
            let (mf, out_f) = (flags_sorted(
                &(vec![
                    "--sort".to_owned(),
                    "modified".to_owned(),
                    "--files".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!((mf && (out_f == format!("{}\n{}\n{}\n", pa, pb, pc))));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2111
/// v0.1.5 R1: stat_time and --sort/--sortr accessed & created order by distinct non-lexical timestamps
#[test]
fn test_walk_tests_2111() -> Result<(), TestError> {
    let mut n: std_sys_StatLayout = std_sys_stat_layout();
    let mut st: std_sys_CStat = std_sys_zero_stat();
    (st.words)[n.atime_at] = 1_100i64;
    (st.words)[(n.atime_at + 1usize)] = 111i64;
    (st.words)[n.mtime_at] = 2_200i64;
    (st.words)[(n.mtime_at + 1usize)] = 222i64;
    (st.words)[n.ctime_at] = 3_300i64;
    (st.words)[(n.ctime_at + 1usize)] = 333i64;
    if std_os_macos() {
        (st.words)[(n.mtime_at + 4usize)] = 4_400i64;
        (st.words)[(n.mtime_at + 5usize)] = 444i64;
    };
    let (as_, an) = stat_time(st, SortKey::Accessed);
    let (ms, mn) = stat_time(st, SortKey::Modified);
    let (cs, cn) = stat_time(st, SortKey::Created);
    assert!(((as_ == 1_100i64) && (an == 111i64)));
    assert!(((ms == 2_200i64) && (mn == 222i64)));
    let mut want_cs: i64 = if std_os_macos() { 4_400i64 } else { 3_300i64 };
    let mut want_cn: i64 = if std_os_macos() { 444i64 } else { 333i64 };
    assert!(((cs == want_cs) && (cn == want_cn)));
    assert!((((as_ != ms) && (ms != cs)) && (as_ != cs)));
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_sort_ac".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut pa: String = (t_text(&(root), "a.txt", "needle\n"))?;
            let mut pb: String = (t_text(&(root), "b.txt", "needle\n"))?;
            let mut pc: String = (t_text(&(root), "c.txt", "needle\n"))?;
            (flags_stamp_times(&(pa), "202201010000", "202301010000", "202106010000"))?;
            (flags_stamp_times(&(pb), "202001010000", "202401010000", "202206010000"))?;
            (flags_stamp_times(&(pc), "202101010000", "202501010000", "202006010000"))?;
            let (ma, out_a) = (flags_sorted(
                &(vec![
                    "--sort".to_owned(),
                    "accessed".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!((ma && (out_a == format!("{}:needle\n{}:needle\n{}:needle\n", pc, pa, pb))));
            (flags_stamp_times(&(pa), "202201010000", "202301010000", "202106010000"))?;
            (flags_stamp_times(&(pb), "202001010000", "202401010000", "202206010000"))?;
            (flags_stamp_times(&(pc), "202101010000", "202501010000", "202006010000"))?;
            let (mar, out_ar) = (flags_sorted(
                &(vec![
                    "--sortr".to_owned(),
                    "accessed".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!((mar && (out_ar == format!("{}:needle\n{}:needle\n{}:needle\n", pb, pa, pc))));
            let mut created_ok: bool = if std_os_linux() {
                true
            } else {
                let (mc, out_c) = (flags_sorted(
                    &(vec![
                        "--sort".to_owned(),
                        "created".to_owned(),
                        "needle".to_owned(),
                        (root).to_owned(),
                    ]),
                ))?;
                let (mcr, out_cr) = (flags_sorted(
                    &(vec![
                        "--sortr".to_owned(),
                        "created".to_owned(),
                        "needle".to_owned(),
                        (root).to_owned(),
                    ]),
                ))?;
                (((mc && (out_c == format!("{}:needle\n{}:needle\n{}:needle\n", pb, pc, pa)))
                    && mcr)
                    && (out_cr == format!("{}:needle\n{}:needle\n{}:needle\n", pa, pc, pb)))
            };
            assert!(created_ok);
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2174
/// v0.1.5 R1: time sort compares (sec, nsec) and does not follow symlinks without -L
#[test]
fn test_walk_tests_2174() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_sort2".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut pa: String = (t_text(&(root), "a.txt", "needle\n"))?;
            let mut pb: String = (t_text(&(root), "b.txt", "needle\n"))?;
            let mut pl: String = t_host_join(&(root), "link.txt");
            let mut has_link: bool = (t_link_file(&(pa), &(pl)))?;
            (flags_touch(&(pa), "202001010000"))?;
            (flags_touch(&(pb), "202201010000"))?;
            let mut e1: SortEntry = SortEntry {
                path: path_bytes(b"a"),
                origin: PathOrigin::Walked,
                when_sec: 5,
                when_nsec: 900_000_000,
            };
            let mut e2: SortEntry = SortEntry {
                path: path_bytes(b"b"),
                origin: PathOrigin::Walked,
                when_sec: 6,
                when_nsec: 1,
            };
            let mut e3: SortEntry = SortEntry {
                path: path_bytes(b"c"),
                origin: PathOrigin::Walked,
                when_sec: 6,
                when_nsec: 0,
            };
            assert!(matches!(time_entry_cmp(&(e1), &(e2)), Ordering::Less));
            assert!(matches!(time_entry_cmp(&(e2), &(e3)), Ordering::Greater));
            let (m, out) = (flags_sorted(
                &(vec![
                    "--sort".to_owned(),
                    "modified".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!((m && (out == format!("{}:needle\n{}:needle\n", pa, pb))));
            assert!(!((out).contains("link.txt")));
            let mut link_ok: bool = if has_link {
                let (ml, out_l) = (flags_sorted(
                    &(vec![
                        "--sort".to_owned(),
                        "modified".to_owned(),
                        "-L".to_owned(),
                        "needle".to_owned(),
                        (root).to_owned(),
                    ]),
                ))?;
                ((ml && (out_l).contains(&(pl))) && (out_l).contains(&(pa)))
            } else {
                true
            };
            assert!(link_ok);
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2206
/// v0.1.5 R1: --no-glob-case-insensitive, --field-context-separator, and --hyperlink-format
#[test]
fn test_walk_tests_2206() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_glob".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut o_ci: Options = (t_opts(
                &([
                    "--glob-case-insensitive".to_owned(),
                    "-g".to_owned(),
                    "*.TXT".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!(((o_ci.globs)[0]).case_insensitive);
            let mut o_cs: Options = (t_opts(
                &([
                    "--glob-case-insensitive".to_owned(),
                    "--no-glob-case-insensitive".to_owned(),
                    "-g".to_owned(),
                    "*.TXT".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((!(((o_cs.globs)[0]).case_insensitive) && o_cs.no_glob_case_insensitive));
            let mut o_back: Options = (t_opts(
                &([
                    "--no-glob-case-insensitive".to_owned(),
                    "--glob-case-insensitive".to_owned(),
                    "-g".to_owned(),
                    "*.TXT".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!(((o_back.globs)[0]).case_insensitive);
            let mut p: String = (t_text(&(root), "fcs.txt", "one\ntwo needle\nthree\n"))?;
            let (h, out) = (t_search(
                &(p),
                &([
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-A1".to_owned(),
                    "--field-context-separator".to_owned(),
                    "|".to_owned(),
                    "needle".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h.matched && (out == "2:two needle\n3|three\n")));
            let (h_both, out_both) = (t_search(
                &(p),
                &([
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-A1".to_owned(),
                    "--field-context-separator".to_owned(),
                    "|".to_owned(),
                    "--field-match-separator".to_owned(),
                    "#".to_owned(),
                    "needle".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_both.matched && (out_both == "2#two needle\n3|three\n")));
            let (h_n, out_n) = (t_search(
                &(p),
                &([
                    "--color".to_owned(),
                    "always".to_owned(),
                    "--hyperlink-format".to_owned(),
                    "none".to_owned(),
                    "-l".to_owned(),
                    "needle".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_n.matched && !((out_n).contains("8;;"))));
            let (h_hl, out_hl) = (t_search(
                &(p),
                &([
                    "--color".to_owned(),
                    "always".to_owned(),
                    "--hyperlink-format".to_owned(),
                    "default".to_owned(),
                    "-l".to_owned(),
                    "needle".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_hl.matched && (out_hl).contains("file://")));
            assert!((out_hl).contains("8;;"));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2235
/// v0.1.5 R1: --stats prints nothing under --files and counts pre-inversion for --files-without-match
#[test]
fn test_walk_tests_2235() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_stats".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_hit: String = (t_text(&(root), "hit.txt", "needle\nneedle\n"))?;
            let mut p_miss: String = (t_text(&(root), "miss.txt", "nothing\n"))?;
            let mut o_files: Options = (t_opts(
                &([
                    "--files".to_owned(),
                    "--stats".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            let mut sink_files: Bytes = Vec::<u8>::new();
            push_run_summary(
                &mut (sink_files),
                &(o_files),
                Totals {
                    searches: 0,
                    matched_files: 0,
                    bytes: 0,
                    lines: 0,
                    matches: 0,
                    bytes_printed: 0,
                    elapsed_ns: 0,
                },
                1000usize,
            );
            assert!(((sink_files).len() == 0));
            let (h_hit, out_hit) = (t_search(
                &(p_hit),
                &([
                    "-I".to_owned(),
                    "--files-without-match".to_owned(),
                    "--stats".to_owned(),
                    "needle".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(((!(h_hit.matched) && (h_hit.matched_lines == 2)) && (out_hit.len() == 0)));
            let (h_miss, out_miss) = (t_search(
                &(p_miss),
                &([
                    "--files-without-match".to_owned(),
                    "--stats".to_owned(),
                    "needle".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_miss.matched && (out_miss.len() == (p_miss.len() + 1))));
            assert!((out_miss).starts_with(&(p_miss)));
            let mut totals: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let _ = record_hit(&mut (totals), h_hit);
            let _ = record_hit(&mut (totals), h_miss);
            assert!((totals.matched_files == 1));
            assert!((totals.lines == 2));
            assert!((totals.searches == 2));
            let mut o_wo: Options = (t_opts(
                &([
                    "--files-without-match".to_owned(),
                    "--stats".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            let mut sink: Bytes = Vec::<u8>::new();
            push_run_summary(&mut (sink), &(o_wo), totals, 1000usize);
            let mut stats: String = String::from_utf8_lossy(&((sink).as_slice())).into_owned();
            assert!((stats).contains("1 files contained matches"));
            assert!((stats).contains("2 files searched"));
            let (m, out) = (t_walk_hits(
                &(root),
                &(["--files-without-match".to_owned(), "needle".to_owned()]),
            ))?;
            assert!((m && (out.len() == (p_miss.len() + 1))));
            assert!((out).starts_with(&(p_miss)));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2274
/// v0.1.5 R1 r3: --sort modified keeps the walk's globs, same filters as a search
#[test]
fn test_walk_tests_2274() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_sortglob".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "sub"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "keep"))))?;
            let mut p_top: String = (t_text(&(root), "top.txt", "needle\n"))?;
            let mut p_sub: String = (t_text(&(root), "sub/inner.txt", "needle\n"))?;
            let mut p_keep: String = (t_text(&(root), "keep/inner.txt", "needle\n"))?;
            (flags_touch(&(p_top), "202001010000"))?;
            (flags_touch(&(p_sub), "202101010000"))?;
            (flags_touch(&(p_keep), "202201010000"))?;
            let (ms, out_s) = (flags_sorted(
                &(vec![
                    "--sort".to_owned(),
                    "modified".to_owned(),
                    "-g".to_owned(),
                    "!sub/".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!(((ms && (out_s).contains(&(p_top))) && (out_s).contains(&(p_keep))));
            assert!(!((out_s).contains(&(p_sub))));
            let (mw, out_w) = (flags_dir_filtered(
                &(root),
                &(vec!["-g".to_owned(), "!sub/".to_owned(), "needle".to_owned()]),
            ))?;
            assert!(((mw && (out_w).contains(&(p_top))) && (out_w).contains(&(p_keep))));
            assert!(!((out_w).contains(&(p_sub))));
            let (mf, out_f) = (flags_sorted(
                &(vec![
                    "--sort".to_owned(),
                    "modified".to_owned(),
                    "--files".to_owned(),
                    "-g".to_owned(),
                    "!sub/".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!(((mf && (out_f).contains(&(p_keep))) && !((out_f).contains(&(p_sub)))));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2300
/// v0.1.5 R1 r4: --sort modified keeps -t, positive -g, and --ignore-file
#[test]
fn test_walk_tests_2300() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_sortkeep".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_rs: String = (t_text(&(root), "a.rs", "needle\n"))?;
            let mut p_txt: String = (t_text(&(root), "b.txt", "needle\n"))?;
            let mut p_skip: String = (t_text(&(root), "skip.rs", "needle\n"))?;
            (flags_touch(&(p_rs), "202001010000"))?;
            (flags_touch(&(p_txt), "202101010000"))?;
            (flags_touch(&(p_skip), "202201010000"))?;
            let (m_t, out_t) = (flags_sorted(
                &(vec![
                    "--sort".to_owned(),
                    "modified".to_owned(),
                    "-t".to_owned(),
                    "rs".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!((m_t && (out_t == format!("{}:needle\n{}:needle\n", p_rs, p_skip))));
            let (m_g, out_g) = (flags_sorted(
                &(vec![
                    "--sort".to_owned(),
                    "modified".to_owned(),
                    "-g".to_owned(),
                    "*.rs".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!((m_g && (out_g == format!("{}:needle\n{}:needle\n", p_rs, p_skip))));
            let mut ig: String = (t_text(&(root), "ig", "skip.rs\n"))?;
            let (m_i, out_i) = (flags_sorted(
                &(vec![
                    "--sort".to_owned(),
                    "modified".to_owned(),
                    "--ignore-file".to_owned(),
                    (ig).to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!((m_i && (out_i == format!("{}:needle\n{}:needle\n", p_rs, p_txt))));
            let (m_w, out_w) = (flags_dir_filtered(
                &(root),
                &(vec![
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "--ignore-file".to_owned(),
                    ig.to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((m_w && (out_w == format!("{}:needle\n{}:needle\n", p_rs, p_txt))));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2329
/// P1: --no-ignore-dot/-exclude/-global/-files reach every walker
#[test]
fn test_walk_tests_2329() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemStdio,JFHome,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut home: String = "/tmp/b2_bgrep_jf_home".to_owned();
            let _ = match (|| -> Result<_, IoError> {
                Ok({
                    (std_sys_Fs_remove_tree(&(home)))?;
                    true
                })
            })() {
                Ok(value) => value,
                Err(IoError { .. }) => false,
            };
            defer!({
                let _ = match (|| -> Result<_, IoError> {
                    Ok({
                        (std_sys_Fs_remove_tree(&(home)))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => false,
                };
                ();
            });
            (std_sys_Fs_make_dir_all(&(t_host_join(&(home), ".config/git"))))?;
            (config_put(&(t_host_join(&(home), ".config/git/ignore")), "d.txt\n"))?;
            let mut root: String = (t_fresh("b2_bgrep_jf_ign"))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(t_host_join(&(root), ".git/info"))))?;
            (config_put(&(t_host_join(&(root), ".git/info/exclude")), "c.txt\n"))?;
            (config_put(&(t_host_join(&(root), ".ignore")), "b.txt\n"))?;
            let mut a: String = t_host_join(&(root), "a.txt");
            let mut b: String = t_host_join(&(root), "b.txt");
            let mut c: String = t_host_join(&(root), "c.txt");
            let mut d: String = t_host_join(&(root), "d.txt");
            (config_put(&(a), "x\n"))?;
            (config_put(&(b), "x\n"))?;
            (config_put(&(c), "x\n"))?;
            (config_put(&(d), "x\n"))?;
            let mut def: String = (config_files_par(&(root), &(vec!["--files".to_owned()]), 2))?;
            assert!((def).contains(&(a)));
            assert!(
                ((!((def).contains(&(b))) && !((def).contains(&(c)))) && !((def).contains(&(d))))
            );
            let mut nodot: String = (config_files_par(
                &(root),
                &(vec!["--files".to_owned(), "--no-ignore-dot".to_owned()]),
                2,
            ))?;
            assert!(
                (((nodot).contains(&(b)) && !((nodot).contains(&(c))))
                    && !((nodot).contains(&(d))))
            );
            let mut noexcl: String = (config_files_par(
                &(root),
                &(vec!["--files".to_owned(), "--no-ignore-exclude".to_owned()]),
                2,
            ))?;
            assert!(
                (((noexcl).contains(&(c)) && !((noexcl).contains(&(b))))
                    && !((noexcl).contains(&(d))))
            );
            let mut noglob: String = (config_files_par(
                &(root),
                &(vec!["--files".to_owned(), "--no-ignore-global".to_owned()]),
                2,
            ))?;
            assert!(
                (((noglob).contains(&(d)) && !((noglob).contains(&(b))))
                    && !((noglob).contains(&(c))))
            );
            let mut seq: String = (config_files_par(
                &(root),
                &(vec!["--files".to_owned(), "--no-ignore-dot".to_owned()]),
                1,
            ))?;
            assert!((((seq).contains(&(b)) && !((seq).contains(&(c)))) && !((seq).contains(&(d)))));
            let mut uns: String = (config_files_unsorted(
                &(root),
                &(vec!["--files".to_owned(), "--no-ignore-exclude".to_owned()]),
            ))?;
            assert!((((uns).contains(&(c)) && !((uns).contains(&(b)))) && !((uns).contains(&(d)))));
            let mut tmod: String = (config_files_time(
                &(root),
                &(vec![
                    "--files".to_owned(),
                    "--sort=modified".to_owned(),
                    "--no-ignore-global".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            assert!(
                (((tmod).contains(&(d)) && !((tmod).contains(&(b)))) && !((tmod).contains(&(c))))
            );
            let mut rules: String = t_host_join(&(root), "custom.ign");
            (config_put(&(rules), "a.txt\n"))?;
            let mut with_rules: String = (config_files_par(
                &(root),
                &(vec![
                    "--files".to_owned(),
                    "--no-ignore-dot".to_owned(),
                    "--no-ignore-exclude".to_owned(),
                    "--no-ignore-global".to_owned(),
                    "--ignore-file".to_owned(),
                    (rules).to_owned(),
                ]),
                2,
            ))?;
            assert!(((with_rules).contains(&(b)) && !((with_rules).contains(&(a)))));
            let mut no_rules: String = (config_files_par(
                &(root),
                &(vec![
                    "--files".to_owned(),
                    "--no-ignore-dot".to_owned(),
                    "--no-ignore-exclude".to_owned(),
                    "--no-ignore-global".to_owned(),
                    "--no-ignore-files".to_owned(),
                    "--ignore-file".to_owned(),
                    (rules).to_owned(),
                ]),
                2,
            ))?;
            assert!(((no_rules).contains(&(a)) && (no_rules).contains(&(b))));
            let mut np_on: String = (config_files_par(
                &(root),
                &(vec![
                    "--files".to_owned(),
                    "--no-ignore-dot".to_owned(),
                    "--no-ignore-exclude".to_owned(),
                    "--no-ignore-global".to_owned(),
                    "--no-ignore-parent".to_owned(),
                    "--ignore-file".to_owned(),
                    (rules).to_owned(),
                ]),
                2,
            ))?;
            assert!(((np_on).contains(&(b)) && !((np_on).contains(&(a)))));
            let mut np_off: String = (config_files_par(
                &(root),
                &(vec![
                    "--files".to_owned(),
                    "--no-ignore-dot".to_owned(),
                    "--no-ignore-exclude".to_owned(),
                    "--no-ignore-global".to_owned(),
                    "--no-ignore-parent".to_owned(),
                    "--no-ignore-files".to_owned(),
                    "--ignore-file".to_owned(),
                    (rules).to_owned(),
                ]),
                2,
            ))?;
            assert!(((np_off).contains(&(a)) && (np_off).contains(&(b))));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2393
/// P1: --no-ignore-files never opens a named --ignore-file
#[test]
fn test_walk_tests_2393() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,EmptyEnv,std.tasks.Tasks.Deterministic,std.sys.Stdio.Capture",
        );
        {
            let mut root: String = (t_fresh("b2_bgrep_jf_noigf"))?;
            defer!(t_cleanup(&(root)));
            let mut a: String = t_host_join(&(root), "a.txt");
            (config_put(&(a), "x\n"))?;
            let mut missing: String = t_host_join(&(root), "MISSING");
            std_sys_Stdio_Capture_clear_stderr();
            let mut quiet: String = (config_files_par(
                &(root),
                &(vec![
                    "--files".to_owned(),
                    "--no-ignore-files".to_owned(),
                    "--ignore-file".to_owned(),
                    (missing).to_owned(),
                ]),
                2,
            ))?;
            assert!((quiet).contains(&(a)));
            assert!(((std_sys_Stdio_Capture_stderr_text())? == ""));
            std_sys_Stdio_Capture_clear_stderr();
            let mut _loud: String = (config_files_par(
                &(root),
                &(vec![
                    "--files".to_owned(),
                    "--ignore-file".to_owned(),
                    (missing).to_owned(),
                ]),
                2,
            ))?;
            assert!(std_text_contains(
                &((std_sys_Stdio_Capture_stderr_text())?),
                "No such file or directory".to_owned()
            ));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2414
/// P2: plain-literal -f/-e sets take the wide Aho–Corasick path with identical semantics
#[test]
fn test_walk_tests_2414() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String = (t_fresh("b2_bgrep_jf_wide"))?;
            defer!(t_cleanup(&(root)));
            let mut h: String = t_host_join(&(root), "h.txt");
            (config_put(&(h), "abc abc\nABC abc\nword swords words\nfoo-bar foo\n"))?;
            let mut h_small: String = t_host_join(&(root), "h2.txt");
            (config_put(&(h_small), "abc abc\n"))?;
            let mut p_abc: String = t_host_join(&(root), "p_abc");
            let mut p_ab: String = t_host_join(&(root), "p_ab");
            let mut abc_text: String = "abc\nab\nword\nfoo-bar\n".to_owned();
            let mut ab_text: String = "ab\nabc\nword\nfoo-bar\n".to_owned();
            for i in 0..70 {
                let mut filler: String = "zf".to_owned();
                std_text_push_u64(&mut (filler), i);
                (abc_text).push_str(&(filler));
                (abc_text).push_str("\n");
                (ab_text).push_str(&(filler));
                (ab_text).push_str("\n");
            }
            (config_put(&(p_abc), &(abc_text)))?;
            (config_put(&(p_ab), &(ab_text)))?;
            let (h1, out1) = (config_search(
                &(h_small),
                &(vec![
                    "-o".to_owned(),
                    "-N".to_owned(),
                    "-I".to_owned(),
                    "-f".to_owned(),
                    (p_abc).to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h1.matched && (out1 == "abc\nabc\n")));
            let (h2, out2) = (config_search(
                &(h_small),
                &(vec![
                    "-o".to_owned(),
                    "-N".to_owned(),
                    "-I".to_owned(),
                    "-f".to_owned(),
                    (p_ab).to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h2.matched && (out2 == "ab\nab\n")));
            let (hn1, plain1) = (config_search(
                &(h),
                &(vec![
                    "-o".to_owned(),
                    "-N".to_owned(),
                    "-I".to_owned(),
                    "-f".to_owned(),
                    (p_abc).to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            let (hf1, fixed1) = (config_search(
                &(h),
                &(vec![
                    "-F".to_owned(),
                    "-o".to_owned(),
                    "-N".to_owned(),
                    "-I".to_owned(),
                    "-f".to_owned(),
                    (p_abc).to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(((hn1.matched == hf1.matched) && (plain1 == fixed1)));
            let (hn2, plain2) = (config_search(
                &(h),
                &(vec!["-c".to_owned(), "-f".to_owned(), (p_abc).to_owned()]),
                PathOrigin::Explicit,
            ))?;
            let (hf2, fixed2) = (config_search(
                &(h),
                &(vec![
                    "-F".to_owned(),
                    "-c".to_owned(),
                    "-f".to_owned(),
                    (p_abc).to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(((hn2.matched_lines == hf2.matched_lines) && (plain2 == fixed2)));
            let (hn3, plain3) = (config_search(
                &(h),
                &(vec![
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "-N".to_owned(),
                    "-I".to_owned(),
                    "-f".to_owned(),
                    (p_abc).to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            let (hf3, fixed3) = (config_search(
                &(h),
                &(vec![
                    "-F".to_owned(),
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "-N".to_owned(),
                    "-I".to_owned(),
                    "-f".to_owned(),
                    (p_abc).to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(((hn3.matched == hf3.matched) && (plain3 == fixed3)));
            let (hn4, plain4) = (config_search(
                &(h),
                &(vec![
                    "-i".to_owned(),
                    "-o".to_owned(),
                    "-N".to_owned(),
                    "-I".to_owned(),
                    "-f".to_owned(),
                    (p_abc).to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            let (hf4, fixed4) = (config_search(
                &(h),
                &(vec![
                    "-F".to_owned(),
                    "-i".to_owned(),
                    "-o".to_owned(),
                    "-N".to_owned(),
                    "-I".to_owned(),
                    "-f".to_owned(),
                    (p_abc).to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(((hn4.matched == hf4.matched) && (plain4 == fixed4)));
            let (hn5, plain5) = (config_search(
                &(h),
                &(vec![
                    "-i".to_owned(),
                    "-c".to_owned(),
                    "-f".to_owned(),
                    (p_abc).to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            let (hf5, fixed5) = (config_search(
                &(h),
                &(vec![
                    "-F".to_owned(),
                    "-i".to_owned(),
                    "-c".to_owned(),
                    "-f".to_owned(),
                    (p_abc).to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(((hn5.matched_lines == hf5.matched_lines) && (plain5 == fixed5)));
            let mut ev: Vec<String> = vec![
                "-o".to_owned(),
                "-N".to_owned(),
                "-I".to_owned(),
                "-e".to_owned(),
                "abc".to_owned(),
                "-e".to_owned(),
                "ab".to_owned(),
            ];
            for i in 0..70 {
                let mut filler: String = "ze".to_owned();
                std_text_push_u64(&mut (filler), i);
                (ev).push("-e".to_owned());
                (ev).push(filler.to_owned());
            }
            let (he, oute) = (config_search(&(h_small), &(ev), PathOrigin::Explicit))?;
            assert!((he.matched && (oute == "abc\nabc\n")));
            let (hj1, j1) = (config_search(
                &(h),
                &(vec!["--json".to_owned(), "-f".to_owned(), (p_abc).to_owned()]),
                PathOrigin::Explicit,
            ))?;
            let (hj2, j2) = (config_search(
                &(h),
                &(vec![
                    "--json".to_owned(),
                    "-F".to_owned(),
                    "-f".to_owned(),
                    (p_abc).to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(((hj1.matches == hj2.matches) && (hj1.matched_lines == hj2.matched_lines)));
            assert!((j1).contains("\"match\":{\"text\":\"abc\"}"));
            assert!((j2).contains("\"match\":{\"text\":\"abc\"}"));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2480
/// P4: --path-separator rewrites displayed paths, never --json path.text
#[test]
fn test_walk_tests_2480() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String = (t_fresh("b2_bgrep_jf_jsonpath"))?;
            defer!(t_cleanup(&(root)));
            let mut p: String = t_host_join(&(root), "a.txt");
            (config_put(&(p), "foo\n"))?;
            let (hj, outj) = (config_search(
                &(p),
                &(vec![
                    "--path-separator".to_owned(),
                    "|".to_owned(),
                    "--json".to_owned(),
                    "foo".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(hj.matched);
            assert!((outj).contains(&(format!("\"path\":{{\"text\":\"{}\"}}", p))));
            assert!(!((outj).contains("|")));
            let (hh, outh) = (config_search(
                &(p),
                &(vec![
                    "--path-separator".to_owned(),
                    "|".to_owned(),
                    "-H".to_owned(),
                    "foo".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((hh.matched && (outh).contains("|")));
            (config_put(&(p), "x\ny\n"))?;
            let (hc, outc) = (config_search(
                &(p),
                &(vec![
                    "--path-separator".to_owned(),
                    "|".to_owned(),
                    "--json".to_owned(),
                    "-A1".to_owned(),
                    "x".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(hc.matched);
            assert!((outc).contains(&(format!("\"path\":{{\"text\":\"{}\"}}", p))));
            assert!(!((outc).contains("|")));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2505
/// v0.1.5: --ignore-file root anchoring strips any absolute root, POSIX or Windows
#[test]
fn test_walk_tests_2505() -> Result<(), TestError> {
    let mut win: std_path_PathFlavor = std_path_PathFlavor::Windows;
    let mut px: std_path_PathFlavor = std_path_PathFlavor::Posix;
    assert!((glob_prefix_with_cwd_in("/work/repo/apps/bgrep/", "/work/repo", px) == "apps/bgrep"));
    assert!((glob_prefix_with_cwd_in("/work/repo/", "/work/repo", px) == ""));
    assert!((glob_prefix_with_cwd_in("/work/repo", "/work/repo", px) == ""));
    assert!(
        (glob_prefix_with_cwd_in("/other/dir/apps/bgrep/", "/work/repo", px)
            == "/other/dir/apps/bgrep")
    );
    assert!((glob_prefix_with_cwd_in("/repo/sub", "/", px) == "repo/sub"));
    assert!((glob_prefix_with_cwd_in("././apps/bgrep/", "", px) == "apps/bgrep"));
    assert!((glob_prefix_with_cwd_in("C:\\work\\repo\\sub\\", "C:\\work\\repo", win) == "sub"));
    assert!((glob_prefix_with_cwd_in("C:\\work\\repo", "C:\\work\\repo", win) == ""));
    assert!((glob_prefix_with_cwd_in("C:/work/repo/sub", "C:\\work\\repo", win) == "sub"));
    assert!((glob_prefix_with_cwd_in("C:\\work\\repo\\sub", "c:/work/repo", win) == "sub"));
    assert!((glob_prefix_with_cwd_in("C:\\work\\repo\\sub", "C:\\", win) == "work/repo/sub"));
    assert!((glob_prefix_with_cwd_in("C:\\other\\dir", "C:\\work\\repo", win) == "C:/other/dir"));
    assert!((glob_prefix_with_cwd_in("\\\\srv\\share\\sub", "\\\\srv\\share", win) == "sub"));
    assert!((glob_prefix_with_cwd_in("\\\\srv\\share", "\\\\srv\\share", win) == ""));
    assert!((glob_prefix_with_cwd_in(".\\sub\\", "", win) == "sub"));
    assert!((glob_prefix_with_cwd_in(".\\a\\b\\", "", win) == "a/b"));
    Ok(())
}

// apps/bgrep/walk_tests.blood:2532
/// v0.1.5: -L suppresses filtered dangling symlinks and diagnoses kept ones (rg 16)
#[test]
fn test_walk_tests_2532() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.sys.SystemProcess,EmptyEnv,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_dangling".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut d_dir: String = t_host_join(&(root), "d");
            (std_sys_Fs_make_dir_all(&(d_dir)))?;
            (std_sys_Fs_write(
                &(t_host_join(&(d_dir), ".ok")),
                &(("hidden\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(t_host_join(&(d_dir), "plain.txt")),
                &(("plain\n").as_bytes().to_vec()),
            ))?;
            let (o_nofollow, out_nofollow) =
                (t_walk_result(&(d_dir), &(["--sort=path".to_owned(), "plain".to_owned()])))?;
            assert!((!(o_nofollow.had_error) && o_nofollow.matched));
            assert!(!((out_nofollow).contains(".ok")));
            let mut has_sym: bool = (t_link_file("nowhere", &(t_host_join(&(d_dir), ".x"))))?;
            let mut sym_checks_ok: bool = if has_sym {
                let (o_dangle, out_dangle) = (t_walk_result(
                    &(d_dir),
                    &([
                        "-L".to_owned(),
                        "--sort=path".to_owned(),
                        "plain".to_owned(),
                    ]),
                ))?;
                let (o_raw, out_raw) = (t_walk_result(
                    &(d_dir),
                    &([
                        "--no-ignore".to_owned(),
                        "-L".to_owned(),
                        "--sort=path".to_owned(),
                        "plain".to_owned(),
                    ]),
                ))?;
                let (o_hidden, _out_hidden) = (t_walk_result(
                    &(d_dir),
                    &([
                        "-L".to_owned(),
                        "--hidden".to_owned(),
                        "--sort=path".to_owned(),
                        "plain".to_owned(),
                    ]),
                ))?;
                let (o_nf2, out_nf2) =
                    (t_walk_result(&(d_dir), &(["--sort=path".to_owned(), "plain".to_owned()])))?;
                let mut root_t: String =
                    (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_dangling_t".to_owned()))?;
                defer!({
                    let mut _ok: bool = match (|| -> Result<_, IoError> {
                        Ok({
                            (std_sys_Fs_remove_tree(&(root_t)))?;
                            true
                        })
                    })() {
                        Ok(value) => value,
                        Err(IoError { .. }) => false,
                    };
                    ();
                });
                let mut dt: String = t_host_join(&(root_t), "d");
                (std_sys_Fs_make_dir_all(&(dt)))?;
                let _ = (t_link_file("nowhere", &(t_host_join(&(dt), ".x"))))?;
                let _ = (t_link_file("nowhere", &(t_host_join(&(dt), "y"))))?;
                let (o_typed, _out_typed) = (t_walk_result(
                    &(dt),
                    &([
                        "-L".to_owned(),
                        "--sort=path".to_owned(),
                        "-t".to_owned(),
                        "py".to_owned(),
                        "plain".to_owned(),
                    ]),
                ))?;
                let (o_typed_neg, _out_typed_neg) = (t_walk_result(
                    &(dt),
                    &([
                        "-L".to_owned(),
                        "--sort=path".to_owned(),
                        "-T".to_owned(),
                        "py".to_owned(),
                        "plain".to_owned(),
                    ]),
                ))?;
                let mut dt_hid: String = t_host_join(&(root_t), "hid");
                (std_sys_Fs_make_dir_all(&(dt_hid)))?;
                let _ = (t_link_file("nowhere", &(t_host_join(&(dt_hid), ".hidden.py"))))?;
                let (o_typed_hid, _out_typed_hid) = (t_walk_result(
                    &(dt_hid),
                    &([
                        "-L".to_owned(),
                        "--sort=path".to_owned(),
                        "-t".to_owned(),
                        "py".to_owned(),
                        "plain".to_owned(),
                    ]),
                ))?;
                let mut dt_vis: String = t_host_join(&(root_t), "vis");
                (std_sys_Fs_make_dir_all(&(dt_vis)))?;
                let _ = (t_link_file("nowhere", &(t_host_join(&(dt_vis), "z.py"))))?;
                let (o_typed2, _out_typed2) = (t_walk_result(
                    &(dt_vis),
                    &([
                        "-L".to_owned(),
                        "--sort=path".to_owned(),
                        "-t".to_owned(),
                        "py".to_owned(),
                        "plain".to_owned(),
                    ]),
                ))?;
                let (o_typed_neg_supp, _out_typed_neg_supp) = (t_walk_result(
                    &(dt_vis),
                    &([
                        "-L".to_owned(),
                        "--sort=path".to_owned(),
                        "-T".to_owned(),
                        "py".to_owned(),
                        "plain".to_owned(),
                    ]),
                ))?;
                let mut dt_git: String = t_host_join(&(root_t), "git");
                (std_sys_Fs_make_dir_all(&(t_host_join(&(dt_git), ".git"))))?;
                (std_sys_Fs_write(
                    &(t_host_join(&(dt_git), ".gitignore")),
                    &(("ignored.py\n").as_bytes().to_vec()),
                ))?;
                let _ = (t_link_file("nowhere", &(t_host_join(&(dt_git), "ignored.py"))))?;
                let (o_ig, _out_ig) = (t_walk_result(
                    &(dt_git),
                    &([
                        "-L".to_owned(),
                        "--sort=path".to_owned(),
                        "plain".to_owned(),
                    ]),
                ))?;
                let (o_ig_typed, _out_ig_typed) = (t_walk_result(
                    &(dt_git),
                    &([
                        "-L".to_owned(),
                        "--sort=path".to_owned(),
                        "-t".to_owned(),
                        "py".to_owned(),
                        "plain".to_owned(),
                    ]),
                ))?;
                let (o_ig_raw, _out_ig_raw) = (t_walk_result(
                    &(dt_git),
                    &([
                        "-L".to_owned(),
                        "--no-ignore".to_owned(),
                        "--sort=path".to_owned(),
                        "plain".to_owned(),
                    ]),
                ))?;
                let (_m_ig_glob, e_ig_glob, _t_ig_glob, _out_ig_glob) = (run_par_dir(
                    &(dt_git),
                    &((argv_opts(
                        &([
                            "-L".to_owned(),
                            "--sort=path".to_owned(),
                            "-g".to_owned(),
                            "*.py".to_owned(),
                            "plain".to_owned(),
                        ]),
                    ))?),
                    false,
                    2,
                ))?;
                let (_m_ig_glob_neg, e_ig_glob_neg, _t_ig_glob_neg, _out_ig_glob_neg) =
                    (run_par_dir(
                        &(dt_git),
                        &((argv_opts(
                            &([
                                "-L".to_owned(),
                                "--no-ignore".to_owned(),
                                "--sort=path".to_owned(),
                                "-g".to_owned(),
                                "!ignored.py".to_owned(),
                                "plain".to_owned(),
                            ]),
                        ))?),
                        false,
                        2,
                    ))?;
                (((((((((((((((((((!(o_dangle.had_error) && o_dangle.matched)
                    && (out_dangle).contains("plain.txt:plain\n"))
                    && !((out_dangle).contains(".ok")))
                    && !(o_raw.had_error))
                    && !((out_raw).contains(".ok")))
                    && o_hidden.had_error)
                    && !(o_nf2.had_error))
                    && o_nf2.matched)
                    && !((out_nf2).contains(".ok")))
                    && !(o_typed.had_error))
                    && o_typed_hid.had_error)
                    && o_typed2.had_error)
                    && o_typed_neg.had_error)
                    && !(o_typed_neg_supp.had_error))
                    && !(o_ig.had_error))
                    && !(o_ig_typed.had_error))
                    && o_ig_raw.had_error)
                    && e_ig_glob)
                    && !(e_ig_glob_neg))
            } else {
                true
            };
            assert!(sym_checks_ok);
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2604
pub fn filtered_count(mut hay: &str, mut needle: &str) -> usize {
    if ((*needle).len() == 0) {
        return 0;
    };
    let mut n: usize = 0;
    let mut at: usize = 0;
    while ((at + (*needle).len()) <= (*hay).len()) {
        if ((&(hay)[at..(at + (*needle).len())]) == needle) {
            n += 1;
            at += (*needle).len();
        } else {
            at += 1;
        };
    }
    n
}

// apps/bgrep/walk_tests.blood:2614
/// v0.1.5: --files -L diagnoses a dangling link once on stderr and never lists it
#[test]
fn test_walk_tests_2614() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,EmptyEnv,std.os.Libc,std.tasks.Tasks.Deterministic,std.sys.Stdio.Capture",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_files_dangling".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut f: String = t_host_join(&(root), "f");
            let mut n: String = t_host_join(&(root), "n");
            (std_sys_Fs_make_dir_all(&(f)))?;
            (std_sys_Fs_make_dir_all(&(t_host_join(&(n), "sub"))))?;
            (std_sys_Fs_write(
                &(t_host_join(&(f), "plain.txt")),
                &(("plain\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(t_host_join(&(f), ".ok")),
                &(("hidden\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(t_host_join(&(n), "sub/plain.txt")),
                &(("plain\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(t_host_join(&(n), "sub/.ok")),
                &(("hidden\n").as_bytes().to_vec()),
            ))?;
            let mut has_sym: bool = (t_link_file("nowhere", &(t_host_join(&(f), "y"))))?;
            let mut files_checks_ok: bool = if has_sym {
                let _ = (t_link_file("nowhere", &(t_host_join(&(f), ".x"))))?;
                let _ = (t_link_file("nowhere", &(t_host_join(&(n), "y"))))?;
                let _ = (t_link_file("nowhere", &(t_host_join(&(n), ".x"))))?;
                let _ = (t_link_file("nowhere", &(t_host_join(&(n), "sub/y"))))?;
                let _ = (t_link_file("nowhere", &(t_host_join(&(n), "sub/.x"))))?;
                let mut fy: String = t_host_join(&(f), "y");
                let mut fx: String = t_host_join(&(f), ".x");
                let mut ny: String = t_host_join(&(n), "y");
                let mut nx: String = t_host_join(&(n), ".x");
                let mut nsy: String = t_host_join(&(n), "sub/y");
                let mut nsx: String = t_host_join(&(n), "sub/.x");
                let mut y_msg: String = format!("{}: No such file or directory", fy);
                let mut x_msg: String = format!("{}: No such file or directory", fx);
                let mut ny_msg: String = format!("{}: No such file or directory", ny);
                let mut nx_msg: String = format!("{}: No such file or directory", nx);
                let mut sy_msg: String = format!("{}: No such file or directory", nsy);
                let mut sx_msg: String = format!("{}: No such file or directory", nsx);
                std_sys_Stdio_Capture_clear_stderr();
                let (o_f, out_f) = (t_walk_result(
                    &(f),
                    &([
                        "-L".to_owned(),
                        "--files".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?;
                let mut err_f: String = (std_sys_Stdio_Capture_stderr_text())?;
                std_sys_Stdio_Capture_clear_stderr();
                let (o_fh, out_fh) = (t_walk_result(
                    &(f),
                    &([
                        "-L".to_owned(),
                        "--files".to_owned(),
                        "--hidden".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?;
                let mut err_fh: String = (std_sys_Stdio_Capture_stderr_text())?;
                std_sys_Stdio_Capture_clear_stderr();
                let (o_n, out_n) = (t_walk_result(
                    &(n),
                    &([
                        "-L".to_owned(),
                        "--files".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?;
                let mut err_n: String = (std_sys_Stdio_Capture_stderr_text())?;
                std_sys_Stdio_Capture_clear_stderr();
                let (o_nh, out_nh) = (t_walk_result(
                    &(n),
                    &([
                        "-L".to_owned(),
                        "--files".to_owned(),
                        "--hidden".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?;
                let mut err_nh: String = (std_sys_Stdio_Capture_stderr_text())?;
                std_sys_Stdio_Capture_clear_stderr();
                let (o_nu, out_nu) = (t_walk_result(
                    &(n),
                    &([
                        "-L".to_owned(),
                        "--files".to_owned(),
                        "--sort=none".to_owned(),
                    ]),
                ))?;
                let mut err_nu: String = (std_sys_Stdio_Capture_stderr_text())?;
                std_sys_Stdio_Capture_clear_stderr();
                let (o_nuh, out_nuh) = (t_walk_result(
                    &(n),
                    &([
                        "-L".to_owned(),
                        "--files".to_owned(),
                        "--hidden".to_owned(),
                        "--sort=none".to_owned(),
                    ]),
                ))?;
                let mut err_nuh: String = (std_sys_Stdio_Capture_stderr_text())?;
                ((((((((((((((((((((((((((((((((((((((((o_f
                    .had_error
                    && (out_f).contains(
                        &(t_host_path("/plain.txt\n")),
                    ))
                    && (filtered_count(&(out_f), "\n") == 1))
                    && (filtered_count(&(err_f), &(y_msg))
                        == 1))
                    && (filtered_count(&(err_f), &(x_msg))
                        == 0))
                    && o_fh.had_error)
                    && (out_fh)
                        .contains(&(t_host_path("/plain.txt\n"))))
                    && (out_fh).contains(&(t_host_path("/.ok\n"))))
                    && (filtered_count(&(out_fh), "\n") == 2))
                    && (filtered_count(&(err_fh), &(y_msg)) == 1))
                    && (filtered_count(&(err_fh), &(x_msg)) == 1))
                    && o_n.had_error)
                    && (out_n)
                        .contains(&(t_host_path("/sub/plain.txt\n"))))
                    && (filtered_count(&(out_n), "\n") == 1))
                    && (filtered_count(&(err_n), &(ny_msg)) == 1))
                    && (filtered_count(&(err_n), &(nx_msg)) == 0))
                    && (filtered_count(&(err_n), &(sy_msg)) == 1))
                    && (filtered_count(&(err_n), &(sx_msg)) == 0))
                    && o_nh.had_error)
                    && (out_nh).contains(&(t_host_path("/sub/plain.txt\n"))))
                    && (out_nh).contains(&(t_host_path("/sub/.ok\n"))))
                    && (filtered_count(&(out_nh), "\n") == 2))
                    && (filtered_count(&(err_nh), &(ny_msg)) == 1))
                    && (filtered_count(&(err_nh), &(nx_msg)) == 1))
                    && (filtered_count(&(err_nh), &(sy_msg)) == 1))
                    && (filtered_count(&(err_nh), &(sx_msg)) == 1))
                    && o_nu.had_error)
                    && (out_nu).contains(&(t_host_path("/sub/plain.txt\n"))))
                    && (filtered_count(&(out_nu), "\n") == 1))
                    && (filtered_count(&(err_nu), &(ny_msg)) == 1))
                    && (filtered_count(&(err_nu), &(nx_msg)) == 0))
                    && (filtered_count(&(err_nu), &(sy_msg)) == 1))
                    && (filtered_count(&(err_nu), &(sx_msg)) == 0))
                    && o_nuh.had_error)
                    && (out_nuh).contains(&(t_host_path("/sub/plain.txt\n"))))
                    && (out_nuh).contains(&(t_host_path("/sub/.ok\n"))))
                    && (filtered_count(&(out_nuh), "\n") == 2))
                    && (filtered_count(&(err_nuh), &(ny_msg)) == 1))
                    && (filtered_count(&(err_nuh), &(nx_msg)) == 1))
                    && (filtered_count(&(err_nuh), &(sy_msg)) == 1))
                    && (filtered_count(&(err_nuh), &(sx_msg)) == 1))
            } else {
                let (o_plain, out_plain) = (t_walk_result(
                    &(f),
                    &([
                        "-L".to_owned(),
                        "--files".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?;
                (!(o_plain.had_error) && (out_plain).contains(&(t_host_path("/plain.txt\n"))))
            };
            assert!(files_checks_ok);
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2699
/// v0.1.5: walked large-file -B3 and -A1 -B3 separators match a direct file byte-for-byte
#[test]
fn test_walk_tests_2699() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_ctx".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p: String = (flags_big_file(&(root)))?;
            let mut st = (std_sys_Fs_stat(&(p)))?;
            assert!((st.len > (400 * 1024)));
            let (done_b, walked_b, _tb) = (flags_walk(
                &(root),
                &(["-H".to_owned(), "-B3".to_owned(), "MATCH".to_owned()]),
            ))?;
            assert!(done_b);
            let (_hb, direct_b) = (t_search(
                &(p),
                &(["-H".to_owned(), "-B3".to_owned(), "MATCH".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((walked_b == direct_b));
            let (done_a, walked_a, _ta) = (flags_walk(
                &(root),
                &([
                    "-H".to_owned(),
                    "-A1".to_owned(),
                    "-B3".to_owned(),
                    "MATCH".to_owned(),
                ]),
            ))?;
            assert!(done_a);
            let (_ha, direct_a) = (t_search(
                &(p),
                &([
                    "-H".to_owned(),
                    "-A1".to_owned(),
                    "-B3".to_owned(),
                    "MATCH".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((walked_a == direct_a));
            assert!(
                (std_text_count(&(walked_b), "--\n".to_owned())
                    == std_text_count(&(direct_b), "--\n".to_owned()))
            );
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2721
/// v0.1.5 CLI 1-liners: hidden help, no bogus --debug hint, invert probe flags
#[test]
fn test_walk_tests_2721() -> Result<(), TestError> {
    assert!((HELP_TEXT).contains("-., --hidden"));
    assert!(!((HELP_TEXT).contains("-.  --hidden")));
    assert!(!((HELP_TEXT).contains("--debug")));
    let mut paint: Paint = Paint {
        path: path_bytes(b"p"),
        field_sep: ":".to_owned(),
        ctx_field_sep: "-".to_owned(),
        fmt: fmt_for(&(Options_new()), false),
        json: false,
        only_matching: false,
        heading: false,
        invert: true,
        query: "q".to_owned(),
        no_unicode: true,
        replace: None,
        raw_path: Vec::<u8>::new(),
        vimgrep: false,
        ctx_sep_on: true,
        ctx_sep: "--".to_owned(),
        with_filename: false,
        word: false,
        ignore_case: false,
        fixed: false,
        patterns: Vec::<String>::new(),
    };
    let mut probe: Options = make_inv_probe_opts(&(paint));
    assert!(probe.no_unicode);
    Ok(())
}

// apps/bgrep/walk_tests.blood:2746
pub fn traversal_dev(mut path: &str) -> Option<usize> {
    match (|| -> Result<_, Errno> {
        Ok({
            let mut st: std_sys_CStat = (std_os_lstat(path.to_owned()))?;
            Some(std_sys_stat_dev(st))
        })
    })() {
        Ok(value) => value,
        Err(Errno { .. }) => None,
    }
}

// apps/bgrep/walk_tests.blood:2753
/// one_file_system stops at a child directory whose st_dev differs from the root's
#[test]
fn test_walk_tests_2753() -> Result<(), TestError> {
    {
        let _layers = layer("walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc");
        {
            let mut boundary: bool = false;
            match traversal_dev("/dev") {
                Some(r) => match traversal_dev("/dev/pts") {
                    Some(c) => {
                        if (r != c) {
                            boundary = true;
                        }
                    }
                    None => (),
                },
                None => (),
            };
            let mut plain: walk_RawOptions = walk_RawOptions_from_strs(&(vec!["/dev".to_owned()]));
            plain.max_depth = Some(2usize);
            let mut crossed: walk_RawOptions =
                walk_RawOptions_from_strs(&(vec!["/dev".to_owned()]));
            crossed.one_file_system = true;
            crossed.max_depth = Some(2usize);
            if !(boundary) {
                assert!(
                    (traversal_crosses_pts(&mut (crossed)) == traversal_crosses_pts(&mut (plain)))
                );
                return Ok(());
            };
            assert!(!(traversal_crosses_pts(&mut (crossed))));
            assert!(traversal_crosses_pts(&mut (plain)));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2781
pub fn traversal_crosses_pts(mut opts: &mut walk_RawOptions) -> bool {
    let mut w: walk_RawWalk = walk_RawWalk_new(&(*opts));
    {
        loop {
            match walk_RawWalk_next(&mut (w)) {
                Some(e) => {
                    if (String::from_utf8_lossy(&((e.rel).as_slice())).into_owned())
                        .starts_with("pts/")
                    {
                        return true;
                    };
                }
                None => return false,
            };
        }
    }
}

// apps/bgrep/walk_tests.blood:2793
/// no_ignore_files drops --ignore-file rules; the default applies and folds them
#[test]
fn test_walk_tests_2793() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc");
        {
            let mut root: String = (t_fresh("b2_bgrep_no_ignore_files"))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "custom.txt")),
                &(traversal_bytes("x")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "CUSTOM.TXT")),
                &(traversal_bytes("x")),
            ))?;
            let mut croot: Bytes = walk_new_cstr(&(root));
            let mut dir: std_os_DirFd = (open_dir_cstr(&(croot), true))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            let mut dots: walk_DirMeta = walk_DirMeta {
                local_git: Some(std_sys_FileKind::Dir),
                has_gitignore: false,
                has_ignore: false,
                has_rgignore: false,
                has_fdignore: false,
            };
            let mut e1: Vec<String> = vec![];
            let mut keep: walk_RootIgnore = walk_build_root_ignore_options(
                &((croot).as_slice()),
                &(dir),
                dots,
                walk_GitIgnorePolicy::RepoOnly,
                &(None),
                walk_IgnoreOptions_default(),
                &mut (e1),
            );
            let mut rule_bytes: Vec<u8> = traversal_bytes("custom.txt\n");
            walk_RootIgnore_add_custom_ignore_bytes(&mut (keep), b"", &((rule_bytes).as_slice()));
            assert!(walk_Ignore_has_any_rules(&(keep.custom)));
            let mut folded_opts: walk_IgnoreOptions = walk_IgnoreOptions_default();
            folded_opts.ignore_file_case_insensitive = true;
            let mut e2: Vec<String> = vec![];
            let mut folded: walk_RootIgnore = walk_build_root_ignore_options(
                &((croot).as_slice()),
                &(dir),
                dots,
                walk_GitIgnorePolicy::RepoOnly,
                &(None),
                folded_opts,
                &mut (e2),
            );
            let mut rule_fold: Vec<u8> = traversal_bytes("custom.txt\n");
            walk_RootIgnore_add_custom_ignore_bytes(&mut (folded), b"", &((rule_fold).as_slice()));
            let mut s2: walk_EntryScratch = walk_EntryScratch_new();
            assert!(matches!(
                walk_RootIgnore_entry_verdict(
                    &(folded),
                    &(walk_DirIgnore_root(true)),
                    b"",
                    b"CUSTOM.TXT",
                    walk_EntryKind::File,
                    &mut (s2)
                ),
                Some(true)
            ));
            let mut off_opts: walk_IgnoreOptions = walk_IgnoreOptions_default();
            off_opts.no_ignore_files = true;
            let mut e3: Vec<String> = vec![];
            let mut off: walk_RootIgnore = walk_build_root_ignore_options(
                &((croot).as_slice()),
                &(dir),
                dots,
                walk_GitIgnorePolicy::RepoOnly,
                &(None),
                off_opts,
                &mut (e3),
            );
            let mut rule_off: Vec<u8> = traversal_bytes("custom.txt\n");
            walk_RootIgnore_add_custom_ignore_bytes(&mut (off), b"", &((rule_off).as_slice()));
            assert!(!(walk_Ignore_has_any_rules(&(off.custom))));
            let mut s3: walk_EntryScratch = walk_EntryScratch_new();
            assert!(matches!(
                walk_RootIgnore_entry_verdict(
                    &(off),
                    &(walk_DirIgnore_root(true)),
                    b"",
                    b"custom.txt",
                    walk_EntryKind::File,
                    &mut (s3)
                ),
                None
            ));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2835
/// the sorted walker's ignore snapshots come from the one walk.DigBank (nested .gitignore at -j 4)
#[test]
fn test_walk_tests_2835() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,W15Env,std.tasks.Tasks.Deterministic,std.sys.Stdio.Capture",
        );
        {
            let mut root: String = (t_fresh("b2_bgrep_digbank_share"))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "sub"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(traversal_bytes("*.log\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "sub/.gitignore")),
                &(traversal_bytes("!keep.log\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "a.log")),
                &(traversal_bytes("HIT a\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "sub/keep.log")),
                &(traversal_bytes("HIT keep\n")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "sub/b.log")),
                &(traversal_bytes("HIT b\n")),
            ))?;
            let (m, e, out): (bool, bool, String) = (t_parallel_walk(
                &((root).to_owned()),
                &((argv_opts(
                    &([
                        "--sort=path".to_owned(),
                        "-j".to_owned(),
                        "4".to_owned(),
                        "HIT".to_owned(),
                    ]),
                ))?),
                4usize,
            ))?;
            assert!((m && !(e)));
            assert!((out).contains(&(t_host_path("sub/keep.log"))));
            assert!((!((out).contains("a.log")) && !((out).contains(&(t_host_path("sub/b.log"))))));
            let mut bank: walk_DigBank = walk_DigBank_new();
            let mut ig: walk_DirIgnore = walk_DirIgnore_root(true);
            let mut id: usize =
                walk_DigBank_publish(&mut (bank), walk_DirIgnore_clone_state(&(ig)), 1usize);
            assert!((walk_DigBank_live_slots(&(bank)) == 1usize));
            let mut _taken: walk_DirIgnore = walk_DigBank_take(&mut (bank), id);
            assert!((walk_DigBank_live_slots(&(bank)) == 0usize));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2864
pub fn traversal_walk_prints(
    mut root: &str,
    mut argv: &Vec<String>,
    mut workers: usize,
    mut probe: &str,
) -> Result<bool, Many> {
    Ok({
        let mut opts: Options = (argv_opts(&(*argv)))?;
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
        let mut ctx: Ctx = Ctx_new(0, 0);
        let mut excludes: Vec<walk_Glob> = walk_excludes(&(opts.globs));
        let mut _out: ParDirOutcome = (par_search_dir(
            (root).as_bytes(),
            RootPrefix::Keep,
            &(None),
            &((excludes).as_slice()),
            &(opts),
            &((Engine_new(&(opts)))?),
            false,
            workers,
            SinkMode::Buffer,
            &mut (totals),
            &mut (sink),
            &mut (ctx),
        ))?;
        std_text_contains(&((utf8(&(sink)))?), probe.to_owned())
    })
}

// apps/bgrep/walk_tests.blood:2876
/// one_file_system skips a mount boundary in every search walker (seq, sorted, unsorted)
#[test]
fn test_walk_tests_2876() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut boundary: bool = false;
            if let Some(rd) = (traversal_dev("/dev")) {
                if let Some(cd) = (traversal_dev("/dev/shm")) {
                    boundary = (rd != cd);
                };
            };
            if !(boundary) {
                return Ok(());
            };
            let mut probe: String = format!(
                "/dev/shm/b2_bgrep_one_fs_probe_{}_{}",
                std_perf_thread_id(),
                std_perf_now_ns()
            );
            (std_sys_Fs_write(&(probe), &(("needle\n").as_bytes().to_vec())))?;
            defer!({
                let _ = std_sys_Fs_remove(&(probe));
            });
            assert!(
                (traversal_walk_prints("/dev", &(vec!["--files".to_owned()]), 1usize, &(probe)))?
            );
            assert!(
                !((traversal_walk_prints(
                    "/dev",
                    &(vec!["--files".to_owned(), "--one-file-system".to_owned()]),
                    1usize,
                    &(probe)
                ))?)
            );
            assert!(
                !((traversal_walk_prints(
                    "/dev",
                    &(vec![
                        "--files".to_owned(),
                        "--one-file-system".to_owned(),
                        "--sort=path".to_owned()
                    ]),
                    2usize,
                    &(probe)
                ))?)
            );
            assert!(
                !((traversal_walk_prints(
                    "/dev",
                    &(vec!["--files".to_owned(), "--one-file-system".to_owned()]),
                    2usize,
                    &(probe)
                ))?)
            );
            assert!(
                !((traversal_walk_prints(
                    "/dev",
                    &(vec![
                        "--files".to_owned(),
                        "--one-file-system".to_owned(),
                        "--no-ignore".to_owned()
                    ]),
                    2usize,
                    &(probe)
                ))?)
            );
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2900
pub fn bgrep_win_set_hidden(mut path: &str) -> bool {
    if (std_os_target_os() == 2u8) {
        let mut cmd: std_sys_Command = std_sys_command("attrib");
        std_sys_arg(&mut (cmd), "+h");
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
    } else {
        false
    }
}

// apps/bgrep/walk_tests.blood:2917
/// bgrep keep_dir_entry respects RawDirItem.hidden (hides by default, shows with --hidden)
#[test]
fn test_walk_tests_2917() -> Result<(), TestError> {
    let mut opts_def: Options = (argv_opts(&(["HIT".to_owned()])))?;
    let mut opts_hid: Options = (argv_opts(&(["--hidden".to_owned(), "HIT".to_owned()])))?;
    let mut rig: walk_RootIgnore = walk_RootIgnore_empty();
    let mut dig: walk_DirIgnore = walk_DirIgnore_root(false);
    let mut ig_s: walk_EntryScratch = walk_EntryScratch_new();
    let mut gl_s: walk_EntryScratch = walk_EntryScratch_new();
    let mut hidden_file: walk_RawDirItem = walk_RawDirItem {
        off: 0u32,
        len: 10u32,
        kind: std_sys_FileKind::File,
        hidden: true,
        ino: 0usize,
        meta: BulkMeta {
            present: false,
            size: 0,
            disk: 0,
            mtime_ns: 0,
            mode: 0,
        },
    };
    let mut plain_file: walk_RawDirItem = walk_RawDirItem {
        off: 0u32,
        len: 9u32,
        kind: std_sys_FileKind::File,
        hidden: false,
        ino: 0usize,
        meta: BulkMeta {
            present: false,
            size: 0,
            disk: 0,
            mtime_ns: 0,
            mode: 0,
        },
    };
    let mut hidden_dir: walk_RawDirItem = walk_RawDirItem {
        off: 0u32,
        len: 4u32,
        kind: std_sys_FileKind::Dir,
        hidden: true,
        ino: 0usize,
        meta: BulkMeta {
            present: false,
            size: 0,
            disk: 0,
            mtime_ns: 0,
            mode: 0,
        },
    };
    assert!(
        !(keep_dir_entry(
            &(opts_def),
            &([]),
            &(rig),
            &(dig),
            b"",
            b"",
            b"secret.txt",
            hidden_file,
            &mut (ig_s),
            &mut (gl_s)
        ))
    );
    assert!(
        !(keep_dir_entry(
            &(opts_def),
            &([]),
            &(rig),
            &(dig),
            b"",
            b"",
            b"hdir",
            hidden_dir,
            &mut (ig_s),
            &mut (gl_s)
        ))
    );
    assert!(keep_dir_entry(
        &(opts_def),
        &([]),
        &(rig),
        &(dig),
        b"",
        b"",
        b"plain.txt",
        plain_file,
        &mut (ig_s),
        &mut (gl_s)
    ));
    assert!(keep_dir_entry(
        &(opts_hid),
        &([]),
        &(rig),
        &(dig),
        b"",
        b"",
        b"secret.txt",
        hidden_file,
        &mut (ig_s),
        &mut (gl_s)
    ));
    assert!(keep_dir_entry(
        &(opts_hid),
        &([]),
        &(rig),
        &(dig),
        b"",
        b"",
        b"hdir",
        hidden_dir,
        &mut (ig_s),
        &mut (gl_s)
    ));
    Ok(())
}

// apps/bgrep/walk_tests.blood:2934
pub fn bgrep_only_plain_hit(mut s: &str) -> bool {
    ((((s).contains("NEEDLE plain") && !((s).contains("NEEDLE secret")))
        && !((s).contains("NEEDLE inside")))
        && !((s).contains("NEEDLE ignored")))
}

// apps/bgrep/walk_tests.blood:2941
/// Windows bgrep hides FILE_ATTRIBUTE_HIDDEN files and dirs by default, shows with -H while honoring .gitignore, and keeps explicit hidden roots
#[test]
fn test_walk_tests_2941() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,W15Env,std.tasks.Tasks.Deterministic,std.sys.Stdio.Capture",
        );
        {
            let mut win_ok: bool = if (std_os_target_os() == 2u8) {
                let mut root: String = (t_fresh("b2_bgrep_win_hidden"))?;
                defer!(t_cleanup(&(root)));
                let mut hdir_p: String = std_path_join(&(root), "hdir");
                let mut secret_p: String = std_path_join(&(root), "secret.txt");
                let mut ign_p: String = std_path_join(&(root), "ign_secret.log");
                let mut gi_p: String = std_path_join(&(root), ".gitignore");
                (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git"))))?;
                (std_sys_Fs_make_dir_all(&(hdir_p)))?;
                (std_sys_Fs_write(&(gi_p), &(traversal_bytes("*.log\n"))))?;
                (std_sys_Fs_write(
                    &(std_path_join(&(root), "plain.txt")),
                    &(traversal_bytes("NEEDLE plain\n")),
                ))?;
                (std_sys_Fs_write(&(secret_p), &(traversal_bytes("NEEDLE secret\n"))))?;
                (std_sys_Fs_write(&(ign_p), &(traversal_bytes("NEEDLE ignored\n"))))?;
                (std_sys_Fs_write(
                    &(std_path_join(&(hdir_p), "inside.txt")),
                    &(traversal_bytes("NEEDLE inside\n")),
                ))?;
                let (s1, s2, s3, s4): (bool, bool, bool, bool) = {
                    let _layers = layer("std.sys.SystemProcess,std.sys.SystemEnv");
                    {
                        (
                            bgrep_win_set_hidden(&(secret_p)),
                            bgrep_win_set_hidden(&(hdir_p)),
                            bgrep_win_set_hidden(&(ign_p)),
                            bgrep_win_set_hidden(&(gi_p)),
                        )
                    }
                };
                let (_m1, e1, out_seq): (bool, bool, String) = (t_parallel_walk(
                    &((root).to_owned()),
                    &((argv_opts(&(["-j".to_owned(), "1".to_owned(), "NEEDLE".to_owned()])))?),
                    1usize,
                ))?;
                let (_m2, e2, out_sort): (bool, bool, String) = (t_parallel_walk(
                    &((root).to_owned()),
                    &((argv_opts(
                        &([
                            "--sort=path".to_owned(),
                            "-j".to_owned(),
                            "2".to_owned(),
                            "NEEDLE".to_owned(),
                        ]),
                    ))?),
                    2usize,
                ))?;
                let (_m3, e3, out_uns): (bool, bool, String) = (t_parallel_walk(
                    &((root).to_owned()),
                    &((argv_opts(&(["-j".to_owned(), "2".to_owned(), "NEEDLE".to_owned()])))?),
                    2usize,
                ))?;
                let (_m4, e4, out_noig): (bool, bool, String) = (t_parallel_walk(
                    &((root).to_owned()),
                    &((argv_opts(
                        &([
                            "--no-ignore".to_owned(),
                            "-j".to_owned(),
                            "2".to_owned(),
                            "NEEDLE".to_owned(),
                        ]),
                    ))?),
                    2usize,
                ))?;
                let (_m5, e5, out_hid): (bool, bool, String) = (t_parallel_walk(
                    &((root).to_owned()),
                    &((argv_opts(
                        &([
                            "--hidden".to_owned(),
                            "--sort=path".to_owned(),
                            "-j".to_owned(),
                            "2".to_owned(),
                            "NEEDLE".to_owned(),
                        ]),
                    ))?),
                    2usize,
                ))?;
                let (_m6, e6, out_hi): (bool, bool, String) = (t_parallel_walk(
                    &((root).to_owned()),
                    &((argv_opts(
                        &([
                            "--hidden".to_owned(),
                            "--no-ignore".to_owned(),
                            "-j".to_owned(),
                            "2".to_owned(),
                            "NEEDLE".to_owned(),
                        ]),
                    ))?),
                    2usize,
                ))?;
                let (_m7, e7, out_root): (bool, bool, String) = (t_parallel_walk(
                    &((hdir_p).to_owned()),
                    &((argv_opts(&(["-j".to_owned(), "2".to_owned(), "NEEDLE".to_owned()])))?),
                    2usize,
                ))?;
                (((((((((((((((((((((((s1 && s2) && s3) && s4) && !(e1)) && !(e2))
                    && !(e3))
                    && !(e4))
                    && !(e5))
                    && !(e6))
                    && !(e7))
                    && bgrep_only_plain_hit(&(out_seq)))
                    && bgrep_only_plain_hit(&(out_sort)))
                    && bgrep_only_plain_hit(&(out_uns)))
                    && bgrep_only_plain_hit(&(out_noig)))
                    && (out_hid).contains("NEEDLE plain"))
                    && (out_hid).contains("NEEDLE secret"))
                    && (out_hid).contains("NEEDLE inside"))
                    && !((out_hid).contains("NEEDLE ignored")))
                    && (out_hi).contains("NEEDLE plain"))
                    && (out_hi).contains("NEEDLE secret"))
                    && (out_hi).contains("NEEDLE inside"))
                    && (out_hi).contains("NEEDLE ignored"))
                    && (out_root).contains("NEEDLE inside"))
            } else {
                true
            };
            assert!(win_ok);
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:2999
/// v0.1.6: --path-separator unescapes C escapes and measures unescaped bytes
#[test]
fn test_walk_tests_2999() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            assert!(
                (stream_sep(
                    &((t_opts(
                        &([
                            "--path-separator".to_owned(),
                            "\\t".to_owned(),
                            "x".to_owned()
                        ])
                    ))?)
                ) == "\t")
            );
            assert!(
                (stream_sep(
                    &((t_opts(
                        &([
                            "--path-separator".to_owned(),
                            "\\n".to_owned(),
                            "x".to_owned()
                        ])
                    ))?)
                ) == "\n")
            );
            assert!(
                (stream_sep(
                    &((t_opts(
                        &([
                            "--path-separator".to_owned(),
                            "\\r".to_owned(),
                            "x".to_owned()
                        ])
                    ))?)
                ) == "\r")
            );
            assert!(
                (stream_sep(
                    &((t_opts(
                        &([
                            "--path-separator".to_owned(),
                            "\\\\".to_owned(),
                            "x".to_owned()
                        ])
                    ))?)
                ) == "\\")
            );
            assert!(
                (stream_sep(
                    &((t_opts(
                        &([
                            "--path-separator".to_owned(),
                            "\\x41".to_owned(),
                            "x".to_owned()
                        ])
                    ))?)
                ) == "A")
            );
            assert!(
                (stream_sep(
                    &((t_opts(
                        &([
                            "--path-separator".to_owned(),
                            "?".to_owned(),
                            "x".to_owned()
                        ])
                    ))?)
                ) == "?")
            );
            let mut nul_sep: String = stream_sep(
                &((t_opts(
                    &([
                        "--path-separator".to_owned(),
                        "\\x00".to_owned(),
                        "x".to_owned(),
                    ]),
                ))?),
            );
            assert!(((nul_sep.len() == 1) && ((nul_sep).as_bytes()[0] == 0u8)));
            let mut o_none: Options =
                (t_opts(&(["--path-separator".to_owned(), "".to_owned(), "x".to_owned()])))?;
            assert!(matches!(o_none.path_separator, None));
            assert!(t_parse_fails(
                &([
                    "--path-separator".to_owned(),
                    "\\a".to_owned(),
                    "x".to_owned()
                ])
            ));
            assert!(t_parse_fails(
                &([
                    "--path-separator".to_owned(),
                    "\\xZZ".to_owned(),
                    "x".to_owned()
                ])
            ));
            assert!(t_parse_fails(
                &([
                    "--path-separator".to_owned(),
                    "ab".to_owned(),
                    "x".to_owned()
                ])
            ));
            assert!(t_parse_fails(
                &([
                    "--path-separator".to_owned(),
                    "é".to_owned(),
                    "x".to_owned()
                ])
            ));
            let mut tab: Options = (t_opts(
                &([
                    "--path-separator".to_owned(),
                    "\\t".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!((stream_sep(&(tab)) == "\t"));
            assert!(
                (shown_path_in(
                    std_path_host_flavor(),
                    ("d1/sub/f.txt").as_bytes(),
                    tab.path_separator
                ) == "d1\tsub\tf.txt")
            );
            assert!(t_parse_fails(
                &([
                    "--path-separator".to_owned(),
                    "\\x80".to_owned(),
                    "x".to_owned()
                ])
            ));
            assert!(t_parse_fails(
                &([
                    "--path-separator".to_owned(),
                    "\\xff".to_owned(),
                    "x".to_owned()
                ])
            ));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:3032
pub fn join_records(mut parts: &[String], mut term: u8) -> String {
    let mut b: Bytes = Vec::<u8>::with_capacity(64);
    for p in (parts).iter().cloned() {
        (b).extend_from_slice((p).as_bytes());
        (b).push(term);
    }
    String::from_utf8_lossy(&((b).as_slice())).into_owned()
}

// apps/bgrep/walk_tests.blood:3044
pub fn stream_null_fixture(mut root: &str, mut name: &str) -> Result<String, IoError> {
    Ok({
        let mut v: Vec<u8> = vec![65u8; 65530];
        (v).push(0u8);
        let mut big: Vec<u8> = vec![66u8; 70000];
        (v).extend_from_slice(&((big).as_slice()));
        (v).push(0u8);
        let mut tail: String = join_records(
            &([
                "alpha".to_owned(),
                "hit one".to_owned(),
                "beta".to_owned(),
                "hit two".to_owned(),
                "gamma\nwith newline".to_owned(),
                "hit three".to_owned(),
                "omega".to_owned(),
            ]),
            0u8,
        );
        let mut tb: Vec<u8> = (tail).as_bytes().to_vec();
        (v).extend_from_slice(&((tb).as_slice()));
        let mut p: String = t_host_join(root, name);
        (std_sys_Fs_write(&(p), &(v)))?;
        (p).to_owned()
    })
}

// apps/bgrep/walk_tests.blood:3059
pub fn stream_binary_miss(mut path: &str) -> Result<bool, Many> {
    Ok({
        let (h_c, o_c) = (t_search(
            path,
            &(["-C".to_owned(), "2".to_owned(), "match".to_owned()]),
            PathOrigin::Explicit,
        ))?;
        let (h_b, o_b) = (t_search(
            path,
            &(["-B".to_owned(), "2".to_owned(), "match".to_owned()]),
            PathOrigin::Explicit,
        ))?;
        let (h_p, o_p) = (t_search(
            path,
            &(["--passthru".to_owned(), "match".to_owned()]),
            PathOrigin::Explicit,
        ))?;
        (((((!(h_c.matched) && (o_c == "")) && !(h_b.matched)) && (o_b == "")) && !(h_p.matched))
            && (o_p == ""))
    })
}

// apps/bgrep/walk_tests.blood:3067
pub fn stream_binary_hit(mut path: &str) -> Result<bool, Many> {
    Ok({
        let (h_c, o_c) = (t_search(
            path,
            &(["-C".to_owned(), "2".to_owned(), "match".to_owned()]),
            PathOrigin::Explicit,
        ))?;
        let (h_b, o_b) = (t_search(
            path,
            &(["-B".to_owned(), "2".to_owned(), "match".to_owned()]),
            PathOrigin::Explicit,
        ))?;
        let (h_p, o_p) = (t_search(
            path,
            &(["--passthru".to_owned(), "match".to_owned()]),
            PathOrigin::Explicit,
        ))?;
        (((((h_c.matched && (o_c).contains("binary file matches")) && h_b.matched)
            && (o_b).contains("binary file matches"))
            && h_p.matched)
            && (o_p).contains("binary file matches"))
    })
}

// apps/bgrep/walk_tests.blood:3076
/// P0: -z refuses a FIFO root as not a regular file instead of blocking
#[test]
fn test_walk_tests_3076() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc");
        {
            let mut root: String = (t_fresh("b2_bgrep_v016_fifo"))?;
            defer!(t_cleanup(&(root)));
            if std_os_windows() {
                return Ok(());
            };
            let mut fifo: String = t_host_join(&(root), "p.gz");
            assert!(t_mkfifo(&(fifo)));
            let mut o: Options = (t_opts(&(["-z".to_owned(), "needle".to_owned()])))?;
            let mut e: Engine = (Engine_new(&(o)))?;
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut code: i32 = match (|| -> Result<_, Many> {
                Ok({
                    let _h = (search_compressed_path(
                        (fifo).as_bytes(),
                        &(o),
                        &(e),
                        false,
                        Shape::Plain,
                        &mut (sink),
                        &mut (ctx),
                        SinkMode::Buffer,
                    ))?;
                    -1
                })
            })() {
                Ok(value) => value,
                Err(Many::Errno(Errno { code: code })) => code,
                Err(Many::NotFound(NotFound {})) => -(2),
                Err(e) => unreachable!("{e:?}"),
            };
            assert!((code == ZIP_ERR_NOT_REGULAR));
            assert!((zip_err_message(code) == "not a regular file"));
            assert!(
                (fmt_errno_msg((fifo).as_bytes(), code)
                    == format!("bgrep: {}: not a regular file", fifo))
            );
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:3103
/// P1: a symlinked directory root walks at 1, 2, and 4 workers (unsorted, sorted, --files, -d 1)
#[test]
fn test_walk_tests_3103() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String = (t_fresh("b2_bgrep_v016_symroot"))?;
            defer!(t_cleanup(&(root)));
            let mut d: String = t_host_join(&(root), "d");
            (std_sys_Fs_make_dir_all(&(t_host_join(&(d), "sub"))))?;
            (std_sys_Fs_write(&(t_host_join(&(d), "a")), &(("hi\n").as_bytes().to_vec())))?;
            (std_sys_Fs_write(
                &(t_host_join(&(d), "sub/b")),
                &(("hi\n").as_bytes().to_vec()),
            ))?;
            if std_os_windows() {
                return Ok(());
            };
            let mut l: String = t_host_join(&(root), "l");
            assert!(walk_link_symlink(&(d), &(l)));
            let mut pa: String = t_host_join(&(l), "a");
            let mut pb: String = t_host_join(&(l), "sub/b");
            let (m1, e1, out1) =
                (t_parallel_walk(&(l), &((t_opts(&(["hi".to_owned()])))?), 1usize))?;
            assert!((((m1 && !(e1)) && (out1).contains(&(pa))) && (out1).contains(&(pb))));
            let (m2, e2, out2) =
                (t_parallel_walk(&(l), &((t_opts(&(["hi".to_owned()])))?), 2usize))?;
            assert!((((m2 && !(e2)) && (out2).contains(&(pa))) && (out2).contains(&(pb))));
            let (m4, e4, out4) =
                (t_parallel_walk(&(l), &((t_opts(&(["hi".to_owned()])))?), 4usize))?;
            assert!((((m4 && !(e4)) && (out4).contains(&(pa))) && (out4).contains(&(pb))));
            let (ms, es, outs) = (t_parallel_walk(
                &((l).to_owned()),
                &((t_opts(&(["--sort=path".to_owned(), "hi".to_owned()])))?),
                2usize,
            ))?;
            assert!((((ms && !(es)) && (outs).contains(&(pa))) && (outs).contains(&(pb))));
            let (mf, ef, outf) = (t_parallel_walk(
                &((l).to_owned()),
                &((t_opts(&(["--files".to_owned()])))?),
                2usize,
            ))?;
            assert!((((mf && !(ef)) && (outf).contains(&(pa))) && (outf).contains(&(pb))));
            let (md, ed, outd) = (t_parallel_walk(
                &(l),
                &((t_opts(&(["-d".to_owned(), "1".to_owned(), "hi".to_owned()])))?),
                2usize,
            ))?;
            assert!((md && !(ed)));
            assert!(((outd).contains(&(pa)) && !((outd).contains(&(pb)))));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:3138
/// P1: -U -m limits matches, not the single coalesced block
#[test]
fn test_walk_tests_3138() -> Result<(), TestError> {
    let mut o2: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-U".to_owned(),
            "-m".to_owned(),
            "2".to_owned(),
            ".*\\n.*".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("aa\naaaaaa\nb\naaa foo", &(o2)))? == "aa\naaaaaa\nb\n"));
    let mut o1: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-U".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            ".*\\n.*".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("aa\naaaaaa\nb\naaa foo", &(o1)))? == "aa\naaaaaa\n"));
    Ok(())
}

// apps/bgrep/walk_tests.blood:3145
/// P1: -S matches rg 16.0.0 across (?i), (?i:...), (?x) comments, and Lu-only uppercase
#[test]
fn test_walk_tests_3145() -> Result<(), TestError> {
    assert!(
        !(resolve_case(
            CaseMode::Smart,
            &(["(?i)İ".to_owned(), "a\\b".to_owned()]),
            false,
            RegexEngine::Default
        ))
    );
    assert!(
        !(resolve_case(
            CaseMode::Smart,
            &(["(?i:FOO)bar".to_owned()]),
            false,
            RegexEngine::Default
        ))
    );
    assert!(
        !(resolve_case(
            CaseMode::Smart,
            &(["(?i)(?m:BAR)".to_owned(), "baz".to_owned()]),
            false,
            RegexEngine::Default
        ))
    );
    assert!(resolve_case(
        CaseMode::Smart,
        &(["(?x)foo\n# TODO\nbar".to_owned()]),
        false,
        RegexEngine::Default
    ));
    assert!(
        ((whole_out(
            "A\n",
            &((argv_opts(
                &([
                    "-S".to_owned(),
                    "-e".to_owned(),
                    "(?i)İ".to_owned(),
                    "-e".to_owned(),
                    "a\\b".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned()
                ])
            ))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "BAR\n",
            &((argv_opts(
                &([
                    "-S".to_owned(),
                    "-e".to_owned(),
                    "(?i)FOO".to_owned(),
                    "-e".to_owned(),
                    "bar".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned()
                ])
            ))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "BAZ\n",
            &((argv_opts(
                &([
                    "-S".to_owned(),
                    "-e".to_owned(),
                    "(?i)(?m:BAR)".to_owned(),
                    "-e".to_owned(),
                    "baz".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned()
                ])
            ))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "fooBAR\n",
            &((argv_opts(
                &([
                    "-S".to_owned(),
                    "(?i:FOO)bar".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned()
                ])
            ))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "FOOBAR\n",
            &((argv_opts(
                &([
                    "-S".to_owned(),
                    "(?x)foo\n# TODO\nbar".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned()
                ])
            ))?)
        ))? == "FOOBAR\n")
    );
    assert!(
        ((whole_out(
            "foo\n",
            &((argv_opts(
                &([
                    "-S".to_owned(),
                    "(?i)FOO".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned()
                ])
            ))?)
        ))? == "foo\n")
    );
    assert!(
        ((whole_out(
            "BAR\n",
            &((argv_opts(
                &([
                    "-S".to_owned(),
                    "(?P<FOO>bar)".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned()
                ])
            ))?)
        ))? == "BAR\n")
    );
    assert!(
        ((whole_out(
            "FOO\n",
            &((argv_opts(
                &([
                    "-S".to_owned(),
                    "\\bfoo\\b".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned()
                ])
            ))?)
        ))? == "FOO\n")
    );
    assert!(
        ((whole_out(
            "A\n",
            &((argv_opts(
                &([
                    "-S".to_owned(),
                    "-e".to_owned(),
                    "(?i)ǅ".to_owned(),
                    "-e".to_owned(),
                    "a".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned()
                ])
            ))?)
        ))? == "A\n")
    );
    Ok(())
}

// apps/bgrep/walk_tests.blood:3163
/// P0: -z refuses a suffix-less FIFO through search_one_seq without blocking
#[test]
fn test_walk_tests_3163() -> Result<(), TestError> {
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemStdio,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String = (t_fresh("b2_bgrep_v016_fifo_nolit"))?;
            defer!(t_cleanup(&(root)));
            if std_os_windows() {
                return Ok(());
            };
            let mut fifo: String = t_host_join(&(root), "plain_pipe");
            assert!(t_mkfifo(&(fifo)));
            assert!(zip_file_is_compressed((fifo).as_bytes()));
            let mut opts: Options =
                (t_opts(&(["-z".to_owned(), "--no-messages".to_owned(), "x".to_owned()])))?;
            let mut e: Engine = (Engine_new(&(opts)))?;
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
                matched: false,
                had_error: false,
                quiet: false,
            };
            let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut hit: bool = (search_one_seq(
                (fifo).as_bytes(),
                &(opts),
                &(e),
                false,
                PathOrigin::Explicit,
                &mut (totals),
                &mut (status),
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(hit) && status.had_error));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:3183
/// P0: medium 600 KiB, walked -j 1, and >= 2 MiB --vimgrep -N match buffered output
#[test]
fn test_walk_tests_3183() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String = (t_fresh("b2_bgrep_v016_vim_paths"))?;
            defer!(t_cleanup(&(root)));
            let mut med: String = t_host_join(&(root), "med.txt");
            let mut filler: Vec<u8> = vec![98u8; 63];
            (filler).push(10u8);
            let mut med_buf: Vec<u8> = Vec::<u8>::with_capacity(620000);
            for _i in 0..9600 {
                (med_buf).extend_from_slice(&((filler).as_slice()));
            }
            let mut hit_line: Vec<u8> = ("xyz\n").as_bytes().to_vec();
            (med_buf).extend_from_slice(&((hit_line).as_slice()));
            (std_sys_Fs_write(&(med), &(med_buf)))?;
            let (hm, om) = (t_search(
                &(med),
                &([
                    "--vimgrep".to_owned(),
                    "-j".to_owned(),
                    "4".to_owned(),
                    "y".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((hm.matched && (hm.matched_lines == 1)));
            assert!((om == format!("{}:9601:2:xyz\n", med)));
            let mut wdir: String = t_host_join(&(root), "wdir");
            (std_sys_Fs_make_dir_all(&(wdir)))?;
            let mut wf: String = t_host_join(&(wdir), "small.txt");
            (std_sys_Fs_write(&(wf), &(("alpha\nabc\n").as_bytes().to_vec())))?;
            let (mw, ew, ow) = (t_parallel_walk(
                &(wdir),
                &((t_opts(&(["--vimgrep".to_owned(), "b".to_owned()])))?),
                1usize,
            ))?;
            assert!(((mw && !(ew)) && (ow == format!("{}:2:2:abc\n", wf))));
            let mut big: String = t_host_join(&(root), "big.txt");
            let mut big_buf: Vec<u8> = Vec::<u8>::with_capacity(2200000);
            for _i in 0..34000 {
                (big_buf).extend_from_slice(&((filler).as_slice()));
            }
            (big_buf).extend_from_slice(&((hit_line).as_slice()));
            (std_sys_Fs_write(&(big), &(big_buf)))?;
            let (hb, ob) = (t_search(
                &(big),
                &([
                    "--vimgrep".to_owned(),
                    "-N".to_owned(),
                    "-j".to_owned(),
                    "4".to_owned(),
                    "y".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((hb.matched && (hb.matched_lines == 1)));
            assert!((ob == format!("{}:2:xyz\n", big)));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:3222
pub fn raw_path_b(mut s: &[u8]) -> Bytes {
    path_bytes(s)
}

// apps/bgrep/walk_tests.blood:3225
pub fn raw_path_put(mut dir: &std_os_DirFd, mut name: &[u8], mut body: &[u8]) -> Result<(), Errno> {
    Ok({
        let mut fd: std_os_Fd = ((*dir).open_at_bytes(
            name,
            ((sys::O_WRONLY | sys::O_CREAT) | sys::O_TRUNC),
            420u32,
        ))?;
        defer!(std_os_close_quiet(fd.clone()));
        (std_os_write_all(fd.clone(), body))?;
    })
}

// apps/bgrep/walk_tests.blood:3232
pub fn raw_path_has(mut hay: &[u8], mut needle: &[u8]) -> bool {
    (std_bytes_find(hay, 0usize, hay.len(), needle) < hay.len())
}

// apps/bgrep/walk_tests.blood:3237
pub fn raw_path_b64(mut raw: &[u8]) -> String {
    let mut out: String = "".to_owned();
    std_enc_push_base64(&mut (out), raw, raw.len(), std_enc_Base64::Standard);
    out.to_owned()
}

// apps/bgrep/walk_tests.blood:3244
pub fn raw_path_join(mut parent: &[u8], mut leaf: &[u8]) -> Bytes {
    let mut out: Bytes = path_bytes(parent);
    (out).push(47u8);
    (out).extend_from_slice(leaf);
    out.clone()
}

// apps/bgrep/walk_tests.blood:3252
pub fn raw_path_diff(mut a: &[u8], mut b: &[u8]) -> usize {
    let mut n: usize = if (a.len() < b.len()) {
        a.len()
    } else {
        b.len()
    };
    let mut i: usize = 0;
    while (i < n) && ((a)[i] == (b)[i]) {
        i += 1;
    }
    i
}

// apps/bgrep/walk_tests.blood:3260
pub fn raw_path_search(mut path: &[u8], mut opts: &Options) -> Result<Bytes, Many> {
    Ok({
        let mut e: Engine = (Engine_new(&(*opts)))?;
        let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
        let mut sink: Bytes = Vec::<u8>::new();
        let mut ctx: Ctx = Ctx_new((*opts).before, (*opts).after);
        let mut _hit: FileHit = (search_file(
            path,
            &(*opts),
            &(e),
            false,
            PathOrigin::Explicit,
            &mut (scratch),
            &mut (sink),
            &mut (ctx),
            SinkMode::Buffer,
        ))?;
        sink.clone()
    })
}

// apps/bgrep/walk_tests.blood:3269
/// issue 118: an explicit non-UTF-8 PATH argument opens (argv) and prints its exact bytes
#[test]
fn test_walk_tests_3269() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc,std.tasks.Tasks.Deterministic,std.sys.Clock.Live",
        );
        {
            if !(std_os_linux()) {
                return Ok(());
            };
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_i118_argv".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            (raw_path_put(&(dir), b"caf\xe9.log", b"TARGET here\n"))?;
            let mut raw_path: Bytes = raw_path_join((root).as_bytes(), b"caf\xe9.log");
            let mut words: Vec<Bytes> = vec![
                raw_path_b(b"--no-config"),
                raw_path_b(b"-H"),
                raw_path_b(b"TARGET"),
                (raw_path).clone(),
            ];
            let mut r: RunResult = (run_with_args(
                &([
                    "--no-config".to_owned(),
                    "-H".to_owned(),
                    "TARGET".to_owned(),
                    path_lossy(&((raw_path).as_slice())),
                ]),
                &(words),
            ))?;
            let mut opened: bool = (r.matched && !(r.had_error));
            assert!(opened);
            let mut o: Options = Options_new();
            o.mode = Mode::Lines;
            o.with_filename = true;
            o.line_number = false;
            o.color = std_sys_ColorMode::Never;
            o.query = "TARGET".to_owned();
            o.patterns = vec!["TARGET".to_owned()];
            let mut got: Bytes = (raw_path_search(&((raw_path).as_slice()), &(o)))?;
            let mut want: Bytes = (raw_path).clone();
            (want).extend_from_slice(b":TARGET here\n");
            let mut gl: usize = (got).len();
            let mut wl: usize = (want).len();
            assert!((gl == wl));
            let mut at: usize = raw_path_diff(&((got).as_slice()), &((want).as_slice()));
            assert!((at == gl));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:3305
/// issue 118: walked non-UTF-8 names stay distinct in -l and --files -0
#[test]
fn test_walk_tests_3305() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            if !(std_os_linux()) {
                return Ok(());
            };
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_i118_walk".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            (raw_path_put(&(dir), b"a\xffb.txt", b"TARGET ff\n"))?;
            (raw_path_put(&(dir), b"a\xfeb.txt", b"TARGET fe\n"))?;
            (raw_path_put(&(dir), b"bad\xffname.txt", b"TARGET bad\n"))?;
            (raw_path_put(&(dir), b"caf\xe9.log", b"TARGET cafe\n"))?;
            (raw_path_put(&(dir), b"plain.txt", b"TARGET plain\n"))?;
            let mut root_b: Bytes = path_bytes((root).as_bytes());
            let mut o: Options = Options_new();
            o.mode = Mode::Files;
            o.null_sep = true;
            o.color = std_sys_ColorMode::Never;
            o.sort_mode = SortMode::None;
            let mut sink: Bytes = Vec::<u8>::new();
            let mut totals: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut e: Engine = (Engine_new(&(o)))?;
            let mut _out: ParDirOutcome = (par_search_dir(
                &((root_b).as_slice()),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(o),
                &(e),
                false,
                1usize,
                SinkMode::Buffer,
                &mut (totals),
                &mut (sink),
                &mut (ctx),
            ))?;
            let mut names: &[u8] = (sink).as_slice();
            let mut pair_names: bool =
                (raw_path_has(names, b"a\xffb.txt") && raw_path_has(names, b"a\xfeb.txt"));
            assert!(pair_names);
            let mut rest_names: bool =
                (raw_path_has(names, b"bad\xffname.txt") && raw_path_has(names, b"caf\xe9.log"));
            assert!(rest_names);
            let mut clean_names: bool = !(raw_path_has(names, b"\xef\xbf\xbd"));
            assert!(clean_names);
            let mut five_names: bool = (std_bytes_count_byte(&(names), 0u8) == 5usize);
            assert!(five_names);
            let mut l: Options = Options_new();
            l.mode = Mode::List;
            l.color = std_sys_ColorMode::Never;
            l.sort_mode = SortMode::None;
            l.query = "TARGET".to_owned();
            l.patterns = vec!["TARGET".to_owned()];
            let mut lsink: Bytes = Vec::<u8>::new();
            let mut ltotals: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut lctx: Ctx = Ctx_new(0, 0);
            let mut le: Engine = (Engine_new(&(l)))?;
            let mut _lout: ParDirOutcome = (par_search_dir(
                &((root_b).as_slice()),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(l),
                &(le),
                false,
                1usize,
                SinkMode::Buffer,
                &mut (ltotals),
                &mut (lsink),
                &mut (lctx),
            ))?;
            let mut listed: &[u8] = (lsink).as_slice();
            let mut pair_listed: bool =
                (raw_path_has(listed, b"a\xffb.txt") && raw_path_has(listed, b"a\xfeb.txt"));
            assert!(pair_listed);
            let mut rest_listed: bool =
                (raw_path_has(listed, b"bad\xffname.txt") && raw_path_has(listed, b"caf\xe9.log"));
            assert!(rest_listed);
            let mut clean_listed: bool = !(raw_path_has(listed, b"\xef\xbf\xbd"));
            assert!(clean_listed);
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:3363
/// issue 118: --json names a non-UTF-8 path with base64 bytes and a UTF-8 path with text
#[test]
fn test_walk_tests_3363() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            if !(std_os_linux()) {
                return Ok(());
            };
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_i118_json".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            (raw_path_put(&(dir), b"a\xffb.txt", b"TARGET bad\n"))?;
            let mut raw_path: Bytes = raw_path_join((root).as_bytes(), b"a\xffb.txt");
            let mut o: Options = Options_new();
            o.json = true;
            o.with_filename = true;
            o.color = std_sys_ColorMode::Never;
            o.query = "TARGET".to_owned();
            o.patterns = vec!["TARGET".to_owned()];
            let mut got: Bytes = (raw_path_search(&((raw_path).as_slice()), &(o)))?;
            let mut body: &[u8] = (got).as_slice();
            let mut jclean: bool = !(raw_path_has(body, b"\xef\xbf\xbd"));
            assert!(jclean);
            let mut obj: String = format!(
                "{{\"path\":{{\"bytes\":\"{}\"}}",
                raw_path_b64(&((raw_path).as_slice()))
            );
            let mut jbytes: bool = raw_path_has(body, (obj).as_bytes());
            assert!(jbytes);
            let mut jbegin: bool = raw_path_has(
                body,
                b"{\"type\":\"begin\",\"data\":{\"path\":{\"bytes\":\"",
            );
            assert!(jbegin);
            let mut jmatch: bool = raw_path_has(
                body,
                b"{\"type\":\"match\",\"data\":{\"path\":{\"bytes\":\"",
            );
            assert!(jmatch);
            let mut jend: bool =
                raw_path_has(body, b"{\"type\":\"end\",\"data\":{\"path\":{\"bytes\":\"");
            assert!(jend);
            (raw_path_put(&(dir), b"plain.txt", b"TARGET ok\n"))?;
            let mut ok_path: Bytes = raw_path_join((root).as_bytes(), b"plain.txt");
            let mut j: Options = Options_new();
            j.json = true;
            j.with_filename = true;
            j.color = std_sys_ColorMode::Never;
            j.query = "TARGET".to_owned();
            j.patterns = vec!["TARGET".to_owned()];
            let mut got_ok: Bytes = (raw_path_search(&((ok_path).as_slice()), &(j)))?;
            let mut ok_obj: String = format!(
                "{{\"path\":{{\"text\":\"{}\"}}",
                path_lossy(&((ok_path).as_slice()))
            );
            let mut jtext: bool = raw_path_has(&((got_ok).as_slice()), (ok_obj).as_bytes());
            assert!(jtext);
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:3410
/// issue 118: an implicit root searches . even with raw positional words
#[test]
fn test_walk_tests_3410() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc,std.tasks.Tasks.Deterministic,std.sys.Clock.Live",
        );
        {
            let mut words: Vec<Bytes> = vec![
                raw_path_b(b"--no-config"),
                raw_path_b(b"-q"),
                raw_path_b(b"namespace"),
            ];
            let mut r: RunResult = (run_with_args(
                &([
                    "--no-config".to_owned(),
                    "-q".to_owned(),
                    "namespace".to_owned(),
                ]),
                &(words),
            ))?;
            assert!(r.matched);
            assert!(!(r.had_error));
            assert!((exit_code_for(r) == 0u8));
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:3422
/// issue 118: --heading and -U print a non-UTF-8 path as raw bytes
#[test]
fn test_walk_tests_3422() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            if !(std_os_linux()) {
                return Ok(());
            };
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_i118_render".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            (raw_path_put(&(dir), b"a\xffb.txt", b"TARGET bad\n"))?;
            let mut raw_path: Bytes = raw_path_join((root).as_bytes(), b"a\xffb.txt");
            let mut h: Options = Options_new();
            h.heading = true;
            h.with_filename = true;
            h.line_number = false;
            h.color = std_sys_ColorMode::Never;
            h.query = "TARGET".to_owned();
            h.patterns = vec!["TARGET".to_owned()];
            let mut got_h: Bytes = (raw_path_search(&((raw_path).as_slice()), &(h)))?;
            let mut hb: &[u8] = (got_h).as_slice();
            assert!(raw_path_has(hb, b"a\xffb.txt"));
            let mut hclean: bool = !(raw_path_has(hb, b"\xef\xbf\xbd"));
            assert!(hclean);
            let mut m: Options = Options_new();
            m.multiline = true;
            m.with_filename = true;
            m.line_number = false;
            m.color = std_sys_ColorMode::Never;
            m.query = "TARGET".to_owned();
            m.patterns = vec!["TARGET".to_owned()];
            let mut got_m: Bytes = (raw_path_search(&((raw_path).as_slice()), &(m)))?;
            let mut mb: &[u8] = (got_m).as_slice();
            assert!(raw_path_has(mb, b"a\xffb.txt"));
            let mut mclean: bool = !(raw_path_has(mb, b"\xef\xbf\xbd"));
            assert!(mclean);
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:3462
/// issue 118: -L ancestor ids walk non-UTF-8 parent names by raw bytes
#[test]
fn test_walk_tests_3462() -> Result<(), TestError> {
    {
        let _layers =
            layer("walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            if !(std_os_linux()) {
                return Ok(());
            };
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_i118_anc".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            ((dir).mkdir_at_bytes(b"par\xff", 493u32))?;
            let mut child: Bytes = raw_path_join((root).as_bytes(), b"par\xff");
            let mut ids: Vec<DevIno> = follow_ancestor_ids(&((child).as_slice()));
            let mut self_ok: bool = match path_dev_ino_bytes(&((child).as_slice())) {
                Some(id) => ancestors_contain(&((ids).as_slice()), id),
                None => false,
            };
            assert!(self_ok);
            let mut root_ok: bool = match path_dev_ino_bytes((root).as_bytes()) {
                Some(id) => ancestors_contain(&((ids).as_slice()), id),
                None => false,
            };
            assert!(root_ok);
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:3489
/// issue 118: -L ancestor ids chain a relative non-UTF-8 root into cwd
#[test]
fn test_walk_tests_3489() -> Result<(), TestError> {
    {
        let _layers =
            layer("walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut ids: Vec<DevIno> = follow_ancestor_ids(b"pear\xff");
            let mut cwd: String = (std_sys_Fs_resolve("."))?;
            let mut cwd_ok: bool = match path_dev_ino_bytes((cwd).as_bytes()) {
                Some(id) => ancestors_contain(&((ids).as_slice()), id),
                None => false,
            };
            assert!(cwd_ok);
            let mut root_ok: bool = match path_dev_ino_bytes(b"/") {
                Some(id) => ancestors_contain(&((ids).as_slice()), id),
                None => false,
            };
            assert!(root_ok);
        }
    };
    Ok(())
}

// apps/bgrep/walk_tests.blood:3509
/// homebrew-tap #36: a FIFO or /dev/fd pipe keeps bgrep's own stream, never seeking or mapping it
#[test]
fn test_walk_tests_3509() -> Result<(), TestError> {
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut declined: bool = if (std_os_target_os() == 2u8) {
                true
            } else {
                let mut root: String =
                    (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_n36_fifo".to_owned()))?;
                defer!(t_cleanup(&(root)));
                let mut fifo: String = std_path_join(&(root), "late.fifo");
                let mut mk = std_sys_command("/usr/bin/env");
                std_sys_arg(&mut (mk), "mkfifo");
                std_sys_arg(&mut (mk), &(fifo));
                let _ = (std_sys_Process_run_status(mk))?;
                let mut fd: std_os_Fd =
                    (std_os_open(fifo.to_owned(), (sys::O_RDONLY | sys::O_NONBLOCK), 0))?;
                defer!(std_os_close_quiet(fd.clone()));
                let mut o: Options = named_opts(MmapMode::Always);
                let mut e: Engine = (Engine_new(&(o)))?;
                let mut paint: Paint = make_paint((fifo).as_bytes(), &(o), false, Shape::Plain);
                let mut st: StreamState = StreamState {
                    base: 0,
                    line_no: 1,
                    remaining: None,
                    matched_lines: 0,
                    matches: 0,
                    started: false,
                    stopped: None,
                    stop_line: 0,
                    done: false,
                    binary_offset: None,
                    bytes_printed: 0,
                    start_ns: 0,
                };
                let mut carry: Bytes = Vec::<u8>::new();
                let mut sink: Bytes = Vec::<u8>::new();
                let mut ctx: Ctx = Ctx_new(0, 0);
                let mut at: usize = 118898;
                let mut left: bool = matches!(
                    (finish_late_nul(
                        (fifo).as_bytes(),
                        &(o),
                        &(e),
                        at,
                        &mut (st),
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        Shape::Plain,
                        &(fd),
                        SinkMode::Buffer,
                        PathOrigin::Explicit
                    ))?,
                    None
                );
                ((left && ((sink).len() == 0)) && (st.base == 0))
            };
            assert!(declined);
        }
    };
    Ok(())
}
