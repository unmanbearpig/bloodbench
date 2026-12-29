// Ported from apps/bgrep/glob_not_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/glob_not_tests.blood:4
/// parse_argv supports -G, -GPAT, --glob-not, and --glob-not=
#[test]
fn test_glob_not_tests_4() -> Result<(), TestError> {
    let mut o: Options = (argv_opts(
        &([
            "-G".to_owned(),
            "*.tmp".to_owned(),
            "-G*.log".to_owned(),
            "--glob-not".to_owned(),
            "target/**".to_owned(),
            "--glob-not=!keep.tmp".to_owned(),
            "needle".to_owned(),
            "dir".to_owned(),
        ]),
    ))?;
    assert!(((o.globs).len() == 4));
    assert!(((((o.globs)[0]).pattern == "*.tmp") && ((o.globs)[0]).negated));
    assert!(((((o.globs)[1]).pattern == "*.log") && ((o.globs)[1]).negated));
    assert!(((((o.globs)[2]).pattern == "target/**") && ((o.globs)[2]).negated));
    assert!(((((o.globs)[3]).pattern == "keep.tmp") && !(((o.globs)[3]).negated)));
    assert!((o.query == "needle"));
    assert!((((o.roots).len() == 1) && root_is(&(o), 0, "dir")));
    let mut dbl: Options = (argv_opts(
        &([
            "-G".to_owned(),
            "!*.txt".to_owned(),
            "pat".to_owned(),
            "d".to_owned(),
        ]),
    ))?;
    assert!(
        ((((dbl.globs).len() == 1) && (((dbl.globs)[0]).pattern == "*.txt"))
            && !(((dbl.globs)[0]).negated))
    );
    let mut trp: Options = (argv_opts(
        &([
            "-G".to_owned(),
            "!!*.txt".to_owned(),
            "pat".to_owned(),
            "d".to_owned(),
        ]),
    ))?;
    assert!(
        ((((trp.globs).len() == 1) && (((trp.globs)[0]).pattern == "*.txt"))
            && ((trp.globs)[0]).negated)
    );
    let mut dash: Options =
        (argv_opts(&(["-G".to_owned(), "-dash.txt".to_owned(), "pat".to_owned()])))?;
    assert!(
        ((((dash.globs).len() == 1) && (((dash.globs)[0]).pattern == "-dash.txt"))
            && ((dash.globs)[0]).negated)
    );
    assert!((dash.query == "pat"));
    assert!(parse_fails(&(vec!["-G".to_owned()])));
    assert!(parse_fails(&(vec!["--glob-not".to_owned()])));
    assert!(parse_fails(
        &(vec!["-G".to_owned(), "[unclosed".to_owned()])
    ));
    let mut msg_ok: bool = match (|| -> Result<_, Fault> {
        Ok({
            let mut _o: Options =
                (argv_opts(&(["-G".to_owned(), "[unclosed".to_owned(), "pat".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { msg: msg }) => (msg).contains("![unclosed"),
        Err(other) => return Err(other.into()),
    };
    assert!(msg_ok);
    assert!((HELP_TEXT).contains("-G, --glob-not"));
    let mut spec: cli_Spec = cli_spec();
    assert!(long_flag_takes_value(&(spec), ("--glob-not").as_bytes()));
    assert!(short_flag_takes_value(&(spec), b'G'));
    assert!(long_flag_is_raw_or_glob("--glob-not"));
    assert!(short_flag_is_raw_or_glob(b'G'));
    let mut v: Options = (argv_opts(
        &([
            "--glob-not".to_owned(),
            "--files".to_owned(),
            "pat".to_owned(),
            "file".to_owned(),
        ]),
    ))?;
    assert!(
        ((((v.globs).len() == 1) && (((v.globs)[0]).pattern == "--files"))
            && ((v.globs)[0]).negated)
    );
    assert!((!(matches!(v.mode, Mode::Files)) && (matches!(v.mode, Mode::Lines))));
    assert!((v.query == "pat"));
    assert!((((v.roots).len() == 1) && root_is(&(v), 0, "file")));
    Ok(())
}

// apps/bgrep/glob_not_tests.blood:48
pub fn glob_not_names(mut root: &str, mut out: &str) -> String {
    let mut names: [String; 4] = [
        "!bang.txt".to_owned(),
        "a.txt".to_owned(),
        "b.TXT".to_owned(),
        "c.md".to_owned(),
    ];
    let mut hits: String = "".to_owned();
    for n in (names).iter().cloned() {
        if (out).contains(&(t_host_join(root, &(n)))) {
            (hits).push_str(&(n));
            (hits).push_str(" ");
        };
    }
    hits.to_owned()
}

// apps/bgrep/glob_not_tests.blood:60
/// -G/--glob-not matches ripgrep 16 filtering, double-negation, empty globs, order, and --glob-case-insensitive
#[test]
fn test_glob_not_tests_60() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,FakePipe,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_glob_not".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(root)))?;
            let mut names: [String; 4] = [
                "a.txt".to_owned(),
                "b.TXT".to_owned(),
                "c.md".to_owned(),
                "!bang.txt".to_owned(),
            ];
            for name in (names).iter().cloned() {
                (std_sys_Fs_write(
                    &(t_host_join(&(root), &(name))),
                    &(("hello\n").as_bytes().to_vec()),
                ))?;
            }
            let (_, _, _, o_plain) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--no-ignore".to_owned(),
                        "--sort=path".to_owned(),
                        "-l".to_owned(),
                        "-G".to_owned(),
                        "*.txt".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!((glob_not_names(&(root), &(o_plain)) == "b.TXT c.md "));
            let (_, _, _, o_bang) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--no-ignore".to_owned(),
                        "--sort=path".to_owned(),
                        "-l".to_owned(),
                        "-G".to_owned(),
                        "!*.txt".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!((glob_not_names(&(root), &(o_bang)) == "!bang.txt a.txt "));
            let (_, _, _, o_dbl) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--no-ignore".to_owned(),
                        "--sort=path".to_owned(),
                        "-l".to_owned(),
                        "-G".to_owned(),
                        "!!*.txt".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!((glob_not_names(&(root), &(o_dbl)) == "b.TXT c.md "));
            let (_, _, _, o_ci) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--no-ignore".to_owned(),
                        "--sort=path".to_owned(),
                        "-l".to_owned(),
                        "-G".to_owned(),
                        "*.txt".to_owned(),
                        "--glob-case-insensitive".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!((glob_not_names(&(root), &(o_ci)) == "c.md "));
            let (_, _, _, o_ci_pre) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--no-ignore".to_owned(),
                        "--sort=path".to_owned(),
                        "-l".to_owned(),
                        "--glob-case-insensitive".to_owned(),
                        "-G".to_owned(),
                        "*.txt".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!((glob_not_names(&(root), &(o_ci_pre)) == "c.md "));
            let (_, _, _, o_eq) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--no-ignore".to_owned(),
                        "--sort=path".to_owned(),
                        "-l".to_owned(),
                        "--glob-not=*.txt".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!((glob_not_names(&(root), &(o_eq)) == "b.TXT c.md "));
            let (_, _, _, o_att) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--no-ignore".to_owned(),
                        "--sort=path".to_owned(),
                        "-l".to_owned(),
                        "-G*.txt".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!((glob_not_names(&(root), &(o_att)) == "b.TXT c.md "));
            let (_, _, _, o_g_bang) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--no-ignore".to_owned(),
                        "--sort=path".to_owned(),
                        "-l".to_owned(),
                        "-g".to_owned(),
                        "*.txt".to_owned(),
                        "-G".to_owned(),
                        "a.txt".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!((glob_not_names(&(root), &(o_g_bang)) == "!bang.txt "));
            let (_, _, _, o_bang_g) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--no-ignore".to_owned(),
                        "--sort=path".to_owned(),
                        "-l".to_owned(),
                        "-G".to_owned(),
                        "*.txt".to_owned(),
                        "-g".to_owned(),
                        "a.txt".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!((glob_not_names(&(root), &(o_bang_g)) == "a.txt "));
            let (_, _, _, o_empty) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--no-ignore".to_owned(),
                        "--sort=path".to_owned(),
                        "-l".to_owned(),
                        "-G".to_owned(),
                        "".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!((glob_not_names(&(root), &(o_empty)) == "!bang.txt a.txt b.TXT c.md "));
            let (_, _, _, o_bare_bang) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--no-ignore".to_owned(),
                        "--sort=path".to_owned(),
                        "-l".to_owned(),
                        "-G".to_owned(),
                        "!".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!((glob_not_names(&(root), &(o_bare_bang)) == "!bang.txt a.txt b.TXT c.md "));
            let (_, _, _, o_escaped) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--no-ignore".to_owned(),
                        "--sort=path".to_owned(),
                        "-l".to_owned(),
                        "-G".to_owned(),
                        "\\!bang.txt".to_owned(),
                        "hello".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!((glob_not_names(&(root), &(o_escaped)) == "a.txt b.TXT c.md "));
        }
    };
    Ok(())
}
