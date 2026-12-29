// Ported from apps/bgrep/cli_path_fidelity_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/cli_path_fidelity_tests.blood:3
/// bgrep raw argv preserves non-UTF-8 -f/--ignore-file, refuses -0xff and --help -0xff with Utf8Error, and keeps subdirectory -g globs byte-exact
#[test]
fn test_cli_path_fidelity_tests_3() -> Result<(), TestError> {
    let mut f_attached: Bytes = cli_testing_raw_arg("-fpat-".to_owned(), [0xffu8]);
    let mut ig_eq: Bytes = cli_testing_raw_arg("--ignore-file=ig-".to_owned(), [0xfeu8]);
    (check_argv_utf8_cli(&([(f_attached).clone(), (ig_eq).clone()]), 0u8))?;
    let mut parsed_opts: Options = (parse_argv_bytes(&([f_attached.clone(), ig_eq.clone()])))?;
    assert!(
        (((parsed_opts.raw_pattern_files).len() == 1)
            && std_bytes_eq(
                &(((parsed_opts.raw_pattern_files)[0]).as_slice()),
                b"pat-\xff"
            ))
    );
    assert!(
        (((parsed_opts.raw_ignore_files).len() == 1)
            && std_bytes_eq(
                &(((parsed_opts.raw_ignore_files)[0]).as_slice()),
                b"ig-\xfe"
            ))
    );
    let mut hyphen_raw: Bytes = cli_testing_raw_arg("-".to_owned(), [0xffu8]);
    let mut bare_hyphen_err: String = match (|| -> Result<_, Fault> {
        Ok({
            (check_argv_utf8_cli(&([(hyphen_raw).clone()]), 0u8))?;
            "<ok>".to_owned()
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { msg: msg }) => msg.to_owned(),
        Err(e) => return Err(e.clone().into()),
    };
    assert!(
        (bare_hyphen_err
            == cli_testing_bad_utf8_prefixed("bgrep".to_owned(), 1usize, 1usize, 0xffu8))
    );
    let mut dd_hyphen_err: String = match (|| -> Result<_, Fault> {
        Ok({
            (check_argv_utf8_cli(
                &([
                    cli_testing_raw_arg("--".to_owned(), []),
                    (hyphen_raw).clone(),
                ]),
                0u8,
            ))?;
            "<ok>".to_owned()
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { msg: msg }) => msg.to_owned(),
        Err(e) => return Err(e.clone().into()),
    };
    assert!((dd_hyphen_err == "bgrep: pattern given is not valid UTF-8"));
    let mut hyphen_err: String = match (|| -> Result<_, Fault> {
        Ok({
            (check_argv_utf8_cli(
                &([
                    cli_testing_raw_arg("-e".to_owned(), []),
                    cli_testing_raw_arg("alpha".to_owned(), []),
                    (hyphen_raw).clone(),
                    cli_testing_raw_arg(".".to_owned(), []),
                ]),
                0u8,
            ))?;
            "<ok>".to_owned()
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { msg: msg }) => msg.to_owned(),
        Err(e) => return Err(e.clone().into()),
    };
    assert!(
        (hyphen_err == cli_testing_bad_utf8_prefixed("bgrep".to_owned(), 3usize, 1usize, 0xffu8))
    );
    let mut help_hyphen_err: String = match (|| -> Result<_, Fault> {
        Ok({
            (check_argv_utf8_cli(
                &([
                    cli_testing_raw_arg("--help".to_owned(), []),
                    hyphen_raw.clone(),
                ]),
                0u8,
            ))?;
            "<ok>".to_owned()
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { msg: msg }) => msg.to_owned(),
        Err(e) => return Err(e.clone().into()),
    };
    assert!(
        (help_hyphen_err
            == cli_testing_bad_utf8_prefixed("bgrep".to_owned(), 2usize, 1usize, 0xffu8))
    );
    let mut bad_m: Bytes = cli_testing_raw_arg("-m".to_owned(), [0xffu8]);
    let mut bad_err: String = match (|| -> Result<_, Fault> {
        Ok({
            (check_argv_utf8_cli(&([bad_m.clone()]), 0u8))?;
            "<ok>".to_owned()
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { msg: msg }) => msg.to_owned(),
        Err(e) => return Err(e.clone().into()),
    };
    cli_testing_assert_bad_utf8_named(bad_err.to_owned(), 1usize);
    let mut bad_g_err: String = match (|| -> Result<_, Fault> {
        Ok({
            (check_argv_utf8_cli(
                &([
                    cli_testing_raw_arg("-g".to_owned(), []),
                    cli_testing_raw_arg("sub-".to_owned(), [0xffu8]),
                    cli_testing_raw_arg("alpha".to_owned(), []),
                ]),
                0u8,
            ))?;
            "<ok>".to_owned()
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { msg: msg }) => msg.to_owned(),
        Err(e) => return Err(e.clone().into()),
    };
    assert!(
        (bad_g_err == cli_testing_bad_utf8_prefixed("bgrep".to_owned(), 2usize, 4usize, 0xffu8))
    );
    let mut win_f_err: String = match (|| -> Result<_, Fault> {
        Ok({
            (check_argv_utf8_cli(
                &([
                    cli_testing_raw_arg("-f".to_owned(), []),
                    cli_testing_raw_arg("pat-".to_owned(), [0xffu8]),
                ]),
                2u8,
            ))?;
            "<ok>".to_owned()
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { msg: msg }) => msg.to_owned(),
        Err(e) => return Err(e.clone().into()),
    };
    assert!(
        (win_f_err == cli_testing_bad_utf8_prefixed("bgrep".to_owned(), 2usize, 4usize, 0xffu8))
    );
    let mut gp_raw: Bytes = make_glob_parent_bytes(b"", b"sub-\xff");
    let mut gp_fffd: Bytes = make_glob_parent_bytes(b"", &(("sub-\u{FFFD}").as_bytes().to_vec()));
    let mut pos_glob: Vec<walk_Glob> = vec![walk_Glob_parse("**/sub-\u{FFFD}/**")];
    let mut neg_glob: Vec<walk_Glob> = vec![walk_Glob_parse("!**/sub-\u{FFFD}/**")];
    let mut gs: walk_EntryScratch = walk_EntryScratch_new();
    assert!(walk_allowed_entry(
        &((pos_glob).as_slice()),
        &((gp_fffd).as_slice()),
        b"a.txt",
        walk_EntryKind::File,
        &mut (gs)
    ));
    walk_EntryScratch_reset(&mut (gs));
    assert!(
        !(walk_allowed_entry(
            &((pos_glob).as_slice()),
            &((gp_raw).as_slice()),
            b"a.txt",
            walk_EntryKind::File,
            &mut (gs)
        ))
    );
    walk_EntryScratch_reset(&mut (gs));
    assert!(matches!(
        walk_exclude_verdict_entry(
            &((pos_glob).as_slice()),
            &((gp_fffd).as_slice()),
            b"a.txt",
            walk_EntryKind::File,
            &mut (gs)
        ),
        Some(true)
    ));
    walk_EntryScratch_reset(&mut (gs));
    assert!(matches!(
        walk_exclude_verdict_entry(
            &((pos_glob).as_slice()),
            &((gp_raw).as_slice()),
            b"a.txt",
            walk_EntryKind::File,
            &mut (gs)
        ),
        None
    ));
    walk_EntryScratch_reset(&mut (gs));
    assert!(matches!(
        walk_exclude_verdict_entry(
            &((neg_glob).as_slice()),
            &((gp_fffd).as_slice()),
            b"a.txt",
            walk_EntryKind::File,
            &mut (gs)
        ),
        Some(false)
    ));
    walk_EntryScratch_reset(&mut (gs));
    assert!(matches!(
        walk_exclude_verdict_entry(
            &((neg_glob).as_slice()),
            &((gp_raw).as_slice()),
            b"a.txt",
            walk_EntryKind::File,
            &mut (gs)
        ),
        None
    ));
    if !(std_os_linux()) {
        return Ok(());
    };
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemProcess,std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc,std.tasks.Tasks=std.tasks.Tasks.Deterministic,std.sys.Stdio.Capture,std.sys.Clock.Live",
        );
        {
            let mut td = (std_test_TempDir_with_prefix("bgrep-raw-pf".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(td.clone()));
            let mut dir: String = std_test_TempDir_path(td.clone());
            let mut raw_pf: Bytes = cli_testing_raw_arg(format!("{}/pat-", dir), [0xffu8]);
            let mut fffd_pf: String = format!("{}/pat-\u{FFFD}", dir);
            let mut target_raw: String = format!("{}/only_raw.txt", dir);
            let mut target_fffd: String = format!("{}/only_fffd.txt", dir);
            (std_sys_Fs_write_atomic_os(
                std_path_OsPath_from_bytes((raw_pf).as_slice()),
                b"NEEDLE_RAW\n",
            ))?;
            (std_sys_write_text(&(fffd_pf), "WRONG_FFFD\n"))?;
            (std_sys_write_text(&(target_raw), "NEEDLE_RAW\n"))?;
            (std_sys_write_text(&(target_fffd), "WRONG_FFFD\n"))?;
            let mut no_cfg: Bytes = cli_testing_raw_arg("--no-config".to_owned(), []);
            let mut q_flag: Bytes = cli_testing_raw_arg("-q".to_owned(), []);
            let mut f_flag: Bytes = cli_testing_raw_arg("-f".to_owned(), []);
            let mut t1_raw: Bytes = cli_testing_raw_arg(target_raw.to_owned(), []);
            let mut res1: RunResult = (run_with_raw_args(
                &(vec![
                    (no_cfg).clone(),
                    (q_flag).clone(),
                    (f_flag).clone(),
                    (raw_pf).clone(),
                    t1_raw.clone(),
                ]),
            ))?;
            assert!((res1.matched && !(res1.had_error)));
            let mut t2_raw: Bytes = cli_testing_raw_arg(target_fffd.to_owned(), []);
            let mut res2: RunResult = (run_with_raw_args(
                &(vec![
                    (no_cfg).clone(),
                    q_flag.clone(),
                    f_flag.clone(),
                    raw_pf.clone(),
                    t2_raw.clone(),
                ]),
            ))?;
            assert!((!(res2.matched) && !(res2.had_error)));
            let mut walk_dir: String = format!("{}/walk", dir);
            let mut sub_raw: Bytes = cli_testing_raw_arg(format!("{}/sub-", walk_dir), [0xffu8]);
            let mut sub_fffd: String = format!("{}/sub-\u{FFFD}", walk_dir);
            (std_sys_Fs_make_dir_all(&(walk_dir)))?;
            (std_sys_Fs_create_dir_mode_os(
                std_path_OsPath_from_bytes((sub_raw).as_slice()),
                493u32,
            ))?;
            (std_sys_Fs_make_dir_all(&(sub_fffd)))?;
            let mut file_raw: Bytes = cli_testing_raw_arg(
                format!("{}/sub-", walk_dir),
                [0xffu8, 47u8, 97u8, 46u8, 116u8, 120u8, 116u8],
            );
            (std_sys_Fs_write_atomic_os(
                std_path_OsPath_from_bytes((file_raw).as_slice()),
                b"ONLY_IN_RAW_SUB\n",
            ))?;
            (std_sys_write_text(&(format!("{}/a.txt", sub_fffd)), "ONLY_IN_FFFD_SUB\n"))?;
            let mut pos_g: RunResult = (run_with_raw_args(
                &(vec![
                    (no_cfg).clone(),
                    cli_testing_raw_arg("-q".to_owned(), []),
                    cli_testing_raw_arg("-g".to_owned(), []),
                    cli_testing_raw_arg("**/sub-\u{FFFD}/**".to_owned(), []),
                    cli_testing_raw_arg("ONLY_IN_RAW_SUB".to_owned(), []),
                    cli_testing_raw_arg(walk_dir.to_owned(), []),
                ]),
            ))?;
            assert!((!(pos_g.matched) && !(pos_g.had_error)));
            let mut neg_g: RunResult = (run_with_raw_args(
                &(vec![
                    no_cfg.clone(),
                    cli_testing_raw_arg("-q".to_owned(), []),
                    cli_testing_raw_arg("-g".to_owned(), []),
                    cli_testing_raw_arg("!**/sub-\u{FFFD}/**".to_owned(), []),
                    cli_testing_raw_arg("ONLY_IN_RAW_SUB".to_owned(), []),
                    cli_testing_raw_arg(walk_dir.to_owned(), []),
                ]),
            ))?;
            assert!((neg_g.matched && !(neg_g.had_error)));
        }
    };
    Ok(())
}

// apps/bgrep/cli_path_fidelity_tests.blood:139
pub fn is_bgrep_flag_byte(mut b: u8) -> bool {
    (((((b >= b'a') && (b <= b'z')) || ((b >= b'A') && (b <= b'Z')))
        || ((b >= b'0') && (b <= b'9')))
        || (b == b'-'))
}

// apps/bgrep/cli_path_fidelity_tests.blood:143
pub fn raw_word_from_slice(mut s: &[u8]) -> Bytes {
    let mut b: Bytes = Vec::<u8>::with_capacity(s.len());
    (b).extend_from_slice(s);
    b.clone()
}

// apps/bgrep/cli_path_fidelity_tests.blood:149
pub fn has_no_config_after(mut first: &[u8]) -> bool {
    argv_has_no_config_bytes(
        &([
            raw_word_from_slice(first),
            raw_word_from_slice(b"--no-config"),
            raw_word_from_slice(b"pat"),
        ]),
    )
}

// apps/bgrep/cli_path_fidelity_tests.blood:153
/// derived CLI value-flag arity matches BgrepCli across every long and short flag
#[test]
fn test_cli_path_fidelity_tests_153() -> Result<(), TestError> {
    let mut spec: cli_Spec = cli_spec();
    let mut long_vals: usize = 0usize;
    let mut long_flags: usize = 0usize;
    for i in 0..FLAGS.len() {
        let mut f: String = FLAGS[i].0.to_owned();
        if (f == "positionals") {
            continue;
        };
        let mut long_name: String = if (f == "null_sep") {
            "null".to_owned()
        } else if (f == "want_type") {
            "type".to_owned()
        } else {
            cli_internal_kebab_name(f.to_owned())
        };
        let mut tok: String = format!("--{}", long_name);
        let mut takes: bool = (cli_next_value_words_bytes(spec.clone(), tok.to_owned()) > 0usize);
        assert!((long_flag_takes_value(&(spec), (tok).as_bytes()) == takes));
        if takes {
            long_vals += 1usize;
            let mut consumed: Vec<Bytes> =
                roots_from_text(&([(tok).to_owned(), "--no-config".to_owned(), "pat".to_owned()]));
            assert!(!(argv_has_no_config_bytes(&((consumed).as_slice()))));
            let mut inline_val: Vec<Bytes> = roots_from_text(
                &([
                    format!("{}=x", tok),
                    "--no-config".to_owned(),
                    "pat".to_owned(),
                ]),
            );
            assert!(argv_has_no_config_bytes(&((inline_val).as_slice())));
        } else {
            long_flags += 1usize;
            if (tok != "--no-config") {
                let mut kept: Vec<Bytes> = roots_from_text(
                    &([(tok).to_owned(), "--no-config".to_owned(), "pat".to_owned()]),
                );
                assert!(argv_has_no_config_bytes(&((kept).as_slice())));
            };
        };
    }
    assert!(((long_vals == 31usize) && (long_flags == 84usize)));
    let mut rendered: String = cli_help(spec.clone());
    let mut rb: &[u8] = (rendered).as_bytes();
    let mut k: usize = 0usize;
    let mut help_longs: usize = 0usize;
    while ((k + 2usize) < rb.len()) {
        let mut boundary: bool =
            (((k == 0usize) || ((rb)[(k - 1usize)] == b' ')) || ((rb)[(k - 1usize)] == b'\n'));
        if boundary
            && ((rb)[k] == b'-')
            && ((rb)[(k + 1usize)] == b'-')
            && is_bgrep_flag_byte((rb)[(k + 2usize)])
        {
            let mut end: usize = (k + 2usize);
            while (end < rb.len()) && is_bgrep_flag_byte((rb)[end]) {
                end += 1usize;
            }
            let mut tok: &[u8] = (&(rb)[k..end]);
            assert!(
                (long_flag_takes_value(&(spec), tok)
                    == (cli_next_value_words_bytes(spec.clone(), tok) > 0usize))
            );
            help_longs += 1usize;
            k = end;
        } else {
            k += 1usize;
        };
    }
    assert!((help_longs >= (long_vals + long_flags)));
    let mut short_vals: usize = 0usize;
    for code in 33usize..127usize {
        let mut ch: u8 = (code as u8);
        let mut bare: [u8; 2] = [b'-', ch];
        let mut takes: bool = (cli_next_value_words_bytes(spec.clone(), bare) > 0usize);
        assert!((short_flag_takes_value(&(spec), ch) == takes));
        let mut eq_tok: [u8; 6] = [b'-', ch, b'=', b'v', b'a', b'l'];
        let mut norm: Vec<Bytes> = normalize_short_eq_bytes(&([raw_word_from_slice(&(eq_tok))]));
        if takes {
            short_vals += 1usize;
            assert!(!(has_no_config_after(&(bare))));
            let mut bundled: [u8; 3] = [b'-', b'i', ch];
            assert!(!(has_no_config_after(&(bundled))));
            let mut attached: [u8; 3] = [b'-', ch, b'v'];
            assert!(has_no_config_after(&(attached)));
            assert!(
                ((((norm).len() == 2) && std_bytes_eq(&(((norm)[0]).as_slice()), &(bare)))
                    && std_bytes_eq(&(((norm)[1]).as_slice()), b"val"))
            );
        } else {
            if (ch != b'-') {
                assert!(has_no_config_after(&(bare)));
            };
            assert!((((norm).len() == 1) && std_bytes_eq(&(((norm)[0]).as_slice()), &(eq_tok))));
        };
    }
    assert!((short_vals == 15usize));
    assert!(!(long_flag_takes_value(&(spec), b"--no-such-flag")));
    assert!(!(short_flag_takes_value(&(spec), b'-')));
    assert!(long_flag_takes_value(&(spec), b"--completions"));
    assert!(!(has_no_config_after(b"--completions")));
    Ok(())
}
