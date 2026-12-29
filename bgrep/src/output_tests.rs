// Ported from apps/bgrep/output_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/output_tests.blood:4
/// a leading literal drops the byte a following ? * or {0 makes optional
#[test]
fn test_output_tests_4() -> Result<(), TestError> {
    let mut https: Vec<String> = (literal_hints("https?://"))?;
    assert!((((https).len() == 1) && ((https)[0] == "http")));
    let mut ab: Vec<String> = (literal_hints("ab?c"))?;
    assert!((((ab).len() == 1) && ((ab)[0] == "a")));
    assert!((((literal_hints("a*b"))?).len() == 0));
    let mut brace: Vec<String> = (literal_hints("ab{0,3}c"))?;
    assert!((((brace).len() == 1) && ((brace)[0] == "a")));
    let mut got: Scan = (regex_scan("http://a\nhttps://b\n", "https?://"))?;
    assert!(((got.lines).len() == 2));
    assert!((((((got.lines)[0]).matches)[0]).start == 0));
    assert!((((((got.lines)[0]).matches)[0]).end == 7));
    let mut ac: Scan = (regex_scan("ac\nabc\n", "ab?c"))?;
    assert!(((ac.lines).len() == 2));
    let mut b: Scan = (regex_scan("b\n", "a*b"))?;
    assert!(((b.lines).len() == 1));
    Ok(())
}

// apps/bgrep/output_tests.blood:22
/// human and JSON renderers carry the line text and offsets
#[test]
fn test_output_tests_22() -> Result<(), TestError> {
    let mut data: Vec<u8> = text("x\nfoo foo\n");
    let mut needle_foo: Vec<u8> = text("foo");
    let mut got: Scan = lit_scan(&((data).as_slice()), &((needle_foo).as_slice()), false);
    let mut human: Bytes = human_of(&((data).as_slice()), &(got), ":");
    assert!(((utf8(&(human)))? == "a.txt:2:foo foo\n"));
    let mut sink: Bytes = json_of(&((data).as_slice()), &(got));
    let mut json: String = (utf8(&(sink)))?;
    assert!((json).contains("\"type\":\"begin\""));
    assert!((json).contains("\"lines\":{\"text\":\"foo foo\\n\"}"));
    assert!((json).contains("\"line_number\":2"));
    assert!((json).contains("\"absolute_offset\":2"));
    assert!(
        (json).contains("\"submatches\":[{\"match\":{\"text\":\"foo\"},\"start\":0,\"end\":3}")
    );
    assert!((json).contains("\"type\":\"end\""));
    for line in ((json).split("\n").map(str::to_owned).collect::<Vec<_>>())
        .iter()
        .cloned()
    {
        if (line.len() > 0) {
            let _: std_json_Value = (std_json_decode(line))?;
        };
    }
    Ok(())
}

// apps/bgrep/output_tests.blood:43
/// context windows merge overlapping and adjacent groups and separate the rest
#[test]
fn test_output_tests_43() -> Result<(), TestError> {
    let mut data: Vec<u8> =
        text("l1\nl2\nfoo l3\nl4\nl5\nl6\nl7\nfoo l8\nl9\nl10\nl11\nl12\nfoo l13\n");
    let mut needle: Vec<u8> = text("foo");
    let mut got: Scan = lit_scan(&((data).as_slice()), &((needle).as_slice()), false);
    let mut all: Bytes = (context_of(&((data).as_slice()), &(got), 2, 2, 13))?;
    assert!(
        ((utf8(&(all)))?
            == "a.txt-1-l1\na.txt-2-l2\na.txt:3:foo l3\na.txt-4-l4\na.txt-5-l5\na.txt-6-l6\na.txt-7-l7\na.txt:8:foo l8\na.txt-9-l9\na.txt-10-l10\na.txt-11-l11\na.txt-12-l12\na.txt:13:foo l13\n")
    );
    let mut after: Bytes = (context_of(&((data).as_slice()), &(got), 0, 2, 13))?;
    assert!(
        ((utf8(&(after)))?
            == "a.txt:3:foo l3\na.txt-4-l4\na.txt-5-l5\n--\na.txt:8:foo l8\na.txt-9-l9\na.txt-10-l10\n--\na.txt:13:foo l13\n")
    );
    let mut before: Bytes = (context_of(&((data).as_slice()), &(got), 2, 0, 13))?;
    assert!(
        ((utf8(&(before)))?
            == "a.txt-1-l1\na.txt-2-l2\na.txt:3:foo l3\n--\na.txt-6-l6\na.txt-7-l7\na.txt:8:foo l8\n--\na.txt-11-l11\na.txt-12-l12\na.txt:13:foo l13\n")
    );
    Ok(())
}

// apps/bgrep/output_tests.blood:55
/// context stops after the last match a budget still needs
#[test]
fn test_output_tests_55() -> Result<(), TestError> {
    let mut data: Vec<u8> = text("a\nb\nfoo c\nd\ne\nf\ng\n");
    let mut needle: Vec<u8> = text("foo");
    let mut got: Scan = lit_scan(&((data).as_slice()), &((needle).as_slice()), false);
    let mut out: Bytes = (context_of(&((data).as_slice()), &(got), 0, 2, 5))?;
    assert!(((utf8(&(out)))? == "a.txt:3:foo c\na.txt-4-d\na.txt-5-e\n"));
    Ok(())
}

// apps/bgrep/output_tests.blood:63
/// a max-count budget with after context labels matches inside window as : without extending
#[test]
fn test_output_tests_63() -> Result<(), TestError> {
    let mut o: Options = fixed_query("a");
    o.limit = Some(2);
    o.after = 2;
    assert!(
        ((whole_out("a\na\na\na\na\na\n", &(o)))?
            == "a.txt:1:a\na.txt:2:a\na.txt:3:a\na.txt:4:a\n")
    );
    o.limit = Some(1);
    o.after = 2;
    assert!(((whole_out("1\na A\na B\n4\n5\n", &(o)))? == "a.txt:2:a A\na.txt:3:a B\na.txt-4-4\n"));
    o.after = 0;
    assert!(((whole_out("a\na\na\n", &(o)))? == "a.txt:1:a\n"));
    Ok(())
}

// apps/bgrep/output_tests.blood:75
/// count and file-list modes never print context
#[test]
fn test_output_tests_75() -> Result<(), TestError> {
    let mut o: Options = fixed_query("a");
    o.after = 2;
    o.mode = Mode::Count;
    assert!(
        ((whole_out("a\nb\na\n", &(o)))?
            == "a.txt:2
")
    );
    o.mode = Mode::List;
    assert!(
        ((whole_out("a\nb\na\n", &(o)))?
            == "a.txt
")
    );
    o.mode = Mode::Count;
    o.before = 1;
    o.after = 0;
    assert!(
        ((whole_out("a\nb\na\n", &(o)))?
            == "a.txt:2
")
    );
    Ok(())
}

// apps/bgrep/output_tests.blood:91
/// a count argument past u64 fails cleanly and accepts optional leading +
#[test]
fn test_output_tests_91() -> Result<(), TestError> {
    let mut ovf1: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (count_value("999999999999999999999", "-m"))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help) => false,
        Err(Fault::Version) => false,
        Err(Fault::TypeList) => false,
    };
    let mut ovf2: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (count_value("18446744073709551616", "-m"))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help) => false,
        Err(Fault::Version) => false,
        Err(Fault::TypeList) => false,
    };
    let mut bad_plus: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (count_value("+", "-m"))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help) => false,
        Err(Fault::Version) => false,
        Err(Fault::TypeList) => false,
    };
    let mut bad_pp: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (count_value("++1", "-m"))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help) => false,
        Err(Fault::Version) => false,
        Err(Fault::TypeList) => false,
    };
    assert!((((ovf1 && ovf2) && bad_plus) && bad_pp));
    assert!((((count_value("18446744073709551615", "-m"))?) == usize::MAX));
    assert!((((count_value("+1", "-m"))?) == 1));
    assert!((((count_value("+0", "-m"))?) == 0));
    assert!((((count_value("0", "-m"))?) == 0));
    assert!((((count_value("18", "-m"))?) == 18));
    Ok(())
}

// apps/bgrep/output_tests.blood:104
/// a {,n} bound is refused and {0,n} makes the byte before it optional in a hint
#[test]
fn test_output_tests_104() -> Result<(), TestError> {
    let mut o_bad_bnd: Options = (argv_opts(&(["ab{,3}c".to_owned()])))?;
    assert!(
        (match (|| -> Result<_, rx_Refused> {
            Ok({
                let _ = (Engine_new(&(o_bad_bnd)))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(rx_Refused { .. }) => {
                true
            }
        })
    );
    let mut h: Vec<String> = (literal_hints("ab{0,3}c"))?;
    assert!((((h).len() == 1) && ((h)[0] == "a")));
    let mut got: Scan = (regex_scan("ac\nabc\nabbbc\nabbbbc\n", "ab{0,3}c"))?;
    assert!(((got.lines).len() == 3));
    assert!((((got.lines)[0]).number == 1));
    Ok(())
}

// apps/bgrep/output_tests.blood:114
/// a streamed budget keeps its trailing context across a read boundary
#[test]
fn test_output_tests_114() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_ctx".to_owned()))?;
            let mut path: String = std_path_join(&(root), "big.log");
            let mut line: Vec<u8> = vec![97u8; 63];
            (line).push(10u8);
            let mut hit_line: Vec<u8> = text("hit here");
            for _i in 0..55 {
                (hit_line).push(32u8);
            }
            (hit_line).push(10u8);
            let mut body: Vec<u8> = Vec::<u8>::with_capacity(5400000);
            for _i in 0..65663 {
                (body).extend_from_slice(&((line).as_slice()));
            }
            assert!(((body).len() == 4202432));
            (body).extend_from_slice(&((hit_line).as_slice()));
            assert!(((body).len() == 4202496));
            let mut ctx_lines: Vec<u8> = text("c1\nc2\nc3\n");
            (body).extend_from_slice(&((ctx_lines).as_slice()));
            while ((body).len() < 4500000) {
                (body).extend_from_slice(&((line).as_slice()));
            }
            (std_sys_Fs_write(&(path), &(body)))?;
            let mut opts: Options = Options_new();
            opts.query = "hit here".to_owned();
            opts.fixed = true;
            opts.limit = Some(1);
            opts.after = 2;
            let mut e: Engine = (Engine_new(&(opts)))?;
            let mut scratch: Bytes = Vec::<u8>::with_capacity(65536);
            let mut sink: Bytes = Vec::<u8>::with_capacity(65536);
            let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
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
            assert!((streamed).contains("hit here"));
            assert!((streamed).contains("c1"));
            assert!((streamed).contains("c2"));
            assert!(!((streamed).contains("c3")));
            let mut data: Vec<u8> = (std_sys_Fs_read(path.to_owned()))?;
            let mut want_scratch: Bytes = Vec::<u8>::with_capacity(((data).len() + 1));
            (want_scratch).extend_from_slice(&((data).as_slice()));
            let mut want: Bytes = Vec::<u8>::with_capacity(65536);
            let mut want_ctx: Ctx = Ctx_new(opts.before, opts.after);
            let mut paint: Paint = t_paint(&(path), ":", false, false, false, true, true);
            let mut whole: FileHit = (search_whole(
                &(path),
                &(opts),
                &(e),
                false,
                &(want_scratch),
                &mut (want),
                &mut (want_ctx),
                &(paint),
                file_shape(&(opts)),
            ))?;
            assert!((streamed == (utf8(&(want)))?));
            assert!((hit.matched_lines == whole.matched_lines));
            (std_os_remove_all(root.to_owned()))?;
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:160
/// u64.MAX context and max-count values saturate instead of overflow-trapping
#[test]
fn test_output_tests_160() -> Result<(), TestError> {
    let mut max: usize = usize::MAX;
    let mut o: Options = fixed_query("a");
    o.after = max;
    o.limit = Some(1);
    assert!(((whole_out("a\na\nb\n", &(o)))? == "a.txt:1:a\na.txt:2:a\na.txt-3-b\n"));
    o.before = max;
    o.limit = Some(max);
    assert!(((whole_out("x\na\ny\n", &(o)))? == "a.txt-1-x\na.txt:2:a\na.txt-3-y\n"));
    let mut emp: Options = fixed_query("");
    emp.after = max;
    emp.limit = Some(1);
    assert!(((whole_out("one\ntwo\n", &(emp)))? == "a.txt:1:one\na.txt:2:two\n"));
    let mut inv: Options = fixed_query("z");
    inv.invert = true;
    inv.after = max;
    inv.limit = Some(1);
    assert!(((whole_out("one\ntwo\n", &(inv)))? == "a.txt:1:one\na.txt:2:two\n"));
    let mut rp: Options = Options_new();
    rp.query = "fn [a-z]+".to_owned();
    rp.after = max;
    rp.limit = Some(1);
    assert!(((whole_out("fn a\nfn b\n", &(rp)))? == "a.txt:1:fn a\na.txt:2:fn b\n"));
    let mut alt: Options = Options_new();
    alt.query = "ERR|WARN".to_owned();
    alt.after = max;
    alt.limit = Some(1);
    assert!(((whole_out("ERR 1\nWARN 2\n", &(alt)))? == "a.txt:1:ERR 1\na.txt:2:WARN 2\n"));
    let mut raw: Options = Options_new();
    raw.query = "[a-z]+".to_owned();
    raw.after = max;
    raw.limit = Some(1);
    assert!(((whole_out("aa\nbb\n", &(raw)))? == "a.txt:1:aa\na.txt:2:bb\n"));
    let mut data: Vec<u8> = text("a\nb\n");
    let mut na: Vec<u8> = text("a");
    let mut scan: Scan = lit_scan(&((data).as_slice()), &((na).as_slice()), false);
    assert!((window_end(&(scan), Some(1), max) == max));
    assert!((window_end(&(scan), None, max) == max));
    let mut so: Options = fixed_query("a");
    so.after = max;
    so.limit = Some(1);
    let mut eng: Engine = (Engine_new(&(so)))?;
    let mut st: StreamState = StreamState {
        base: 500,
        line_no: 100,
        remaining: so.limit,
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
    let mut sink: Bytes = Vec::<u8>::with_capacity(128);
    let mut ctx: Ctx = Ctx_new(0, max);
    let mut paint: Paint = t_paint("a.txt", ":", false, false, false, true, true);
    (stream_part(
        ("a.txt").as_bytes(),
        &(so),
        &(eng),
        &mut (st),
        &mut (sink),
        &mut (ctx),
        &(paint),
        Shape::Context,
        &((data).as_slice()),
    ))?;
    assert!((st.stop_line == max));
    assert!(!(st.done));
    (Ctx_finish_with(&mut (ctx), &mut (sink), &(paint), &(t_empty_engine())))?;
    assert!(((utf8(&(sink)))? == "a.txt:100:a\na.txt-101-b\n"));
    Ok(())
}

// apps/bgrep/output_tests.blood:217
/// count mode with -m and -A counts matches inside the after-context window (rg parity)
#[test]
fn test_output_tests_217() -> Result<(), TestError> {
    let mut o: Options = fixed_query("a");
    o.mode = Mode::Count;
    o.limit = Some(1);
    o.after = 2;
    assert!(((whole_out("a\na\na\na\n", &(o)))? == "a.txt:3\n"));
    o.limit = Some(2);
    assert!(((whole_out("a\na\na\na\n", &(o)))? == "a.txt:4\n"));
    let mut alt: Options = Options_new();
    alt.query = "ERR|WARN".to_owned();
    alt.mode = Mode::Count;
    alt.limit = Some(1);
    alt.after = 3;
    assert!(((whole_out("ERR 1\nWARN 2\nERR 3\n", &(alt)))? == "a.txt:3\n"));
    Ok(())
}

// apps/bgrep/output_tests.blood:233
/// color_on queries std.sys.Stdio.is_tty(1) only for ColorMode.Auto
#[test]
fn test_output_tests_233() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let mut o: Options = Options_new();
            o.color = std_sys_ColorMode::Auto;
            assert!({
                let _layers = layer("XtermEnv,FakeTty");
                { color_on(&(o)) }
            });
            assert!(
                !({
                    let _layers = layer("XtermEnv,FakePipe");
                    { color_on(&(o)) }
                })
            );
            o.color = std_sys_ColorMode::Always;
            assert!({
                let _layers = layer("EmptyEnv,FakePipe");
                { color_on(&(o)) }
            });
            o.color = std_sys_ColorMode::Never;
            assert!(
                !({
                    let _layers = layer("XtermEnv,FakeTty");
                    { color_on(&(o)) }
                })
            );
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:246
/// color_on matches rg --color=auto: NO_COLOR, CLICOLOR=0, TERM, and a pipe beats CLICOLOR_FORCE
#[test]
fn test_output_tests_246() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let mut o: Options = Options_new();
            o.color = std_sys_ColorMode::Auto;
            assert!(
                !({
                    let _layers = layer("EnvNoColor,FakeTty");
                    { color_on(&(o)) }
                })
            );
            assert!(
                !({
                    let _layers = layer("EnvNoColorEmpty,FakeTty");
                    { color_on(&(o)) }
                })
            );
            assert!(
                !({
                    let _layers = layer("EnvCliColorZero,FakeTty");
                    { color_on(&(o)) }
                })
            );
            assert!(
                !({
                    let _layers = layer("EnvCliColorForce,FakePipe");
                    { color_on(&(o)) }
                })
            );
            assert!({
                let _layers = layer("EnvCliColorForce,FakeTty");
                { color_on(&(o)) }
            });
            let mut unset_term_color: bool = {
                let _layers = layer("EmptyEnv,FakeTty");
                { color_on(&(o)) }
            };
            assert!((unset_term_color == (std_os_target_os() == 2u8)));
            assert!(
                !({
                    let _layers = layer("EnvTermDumb,FakeTty");
                    { color_on(&(o)) }
                })
            );
            o.color = std_sys_ColorMode::Always;
            assert!({
                let _layers = layer("EnvNoColor,FakePipe");
                { color_on(&(o)) }
            });
            o.color = std_sys_ColorMode::Never;
            assert!(
                !({
                    let _layers = layer("XtermEnv,FakeTty");
                    { color_on(&(o)) }
                })
            );
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:269
/// smart-case folds lowercase patterns, keeps uppercase sensitive, and lets the last flag win
#[test]
fn test_output_tests_269() -> Result<(), TestError> {
    assert!(((argv_opts(&(["-S".to_owned(), "foo".to_owned()])))?).ignore_case);
    assert!(!(((argv_opts(&(["-S".to_owned(), "Foo".to_owned()])))?).ignore_case));
    assert!(((argv_opts(&(["--smart-case".to_owned(), "foo\\s+".to_owned()])))?).ignore_case);
    assert!(((argv_opts(&(["-S".to_owned(), "foo\\D".to_owned()])))?).ignore_case);
    assert!(!(((argv_opts(&(["-S".to_owned(), "foo\\p{Lu}".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "Foo\\p{Lu}".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "foo\\\\D".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "foo[A-Z]".to_owned()])))?).ignore_case));
    assert!(
        !(((argv_opts(&(["-S".to_owned(), "-F".to_owned(), "foo\\D".to_owned()])))?).ignore_case)
    );
    assert!(((argv_opts(&(["-S".to_owned(), "-i".to_owned(), "Foo".to_owned()])))?).ignore_case);
    assert!(!(((argv_opts(&(["-i".to_owned(), "-S".to_owned(), "Foo".to_owned()])))?).ignore_case));
    assert!(((argv_opts(&(["-i".to_owned(), "-S".to_owned(), "foo".to_owned()])))?).ignore_case);
    assert!(!(((argv_opts(&(["-i".to_owned(), "-s".to_owned(), "foo".to_owned()])))?).ignore_case));
    assert!(
        !(((argv_opts(
            &([
                "-S".to_owned(),
                "--case-sensitive".to_owned(),
                "foo".to_owned()
            ])
        ))?)
        .ignore_case)
    );
    assert!(((argv_opts(&(["-s".to_owned(), "-S".to_owned(), "foo".to_owned()])))?).ignore_case);
    assert!(
        ((argv_opts(
            &([
                "-S".to_owned(),
                "-e".to_owned(),
                "foo".to_owned(),
                "-e".to_owned(),
                "bar".to_owned()
            ])
        ))?)
        .ignore_case
    );
    assert!(
        !(((argv_opts(
            &([
                "-S".to_owned(),
                "-e".to_owned(),
                "foo".to_owned(),
                "-e".to_owned(),
                "Bar".to_owned()
            ])
        ))?)
        .ignore_case)
    );
    Ok(())
}

// apps/bgrep/output_tests.blood:289
/// -o emits each match span on its own line and matches rg across flags
#[test]
fn test_output_tests_289() -> Result<(), TestError> {
    let mut sample: String = "foo bar foo\nFOO baz\nhello world\nfoobar barfoo\nfoo".to_owned();
    let mut basic: Options = (argv_opts(&(["-o".to_owned(), "foo".to_owned()])))?;
    assert!(
        ((whole_out(&(sample), &(basic)))?
            == "a.txt:1:foo\na.txt:1:foo\na.txt:4:foo\na.txt:4:foo\na.txt:5:foo\n")
    );
    let mut folded: Options = (argv_opts(
        &([
            "--only-matching".to_owned(),
            "-i".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("foo FOO\n", &(folded)))? == "a.txt:1:foo\na.txt:1:FOO\n"));
    let mut worded: Options = (argv_opts(&(["-o".to_owned(), "-w".to_owned(), "foo".to_owned()])))?;
    assert!(((whole_out(&(sample), &(worded)))? == "a.txt:1:foo\na.txt:1:foo\na.txt:5:foo\n"));
    let mut fixed: Options = (argv_opts(
        &([
            "-o".to_owned(),
            "-F".to_owned(),
            "-e".to_owned(),
            "a+b".to_owned(),
            "-e".to_owned(),
            "c*d".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("x a+b y c*d z\n", &(fixed)))? == "a.txt:1:a+b\na.txt:1:c*d\n"));
    let mut lim: Options = (argv_opts(
        &([
            "-o".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(((whole_out(&(sample), &(lim)))? == "a.txt:1:foo\na.txt:1:foo\n"));
    let mut cnt: Options = (argv_opts(&(["-o".to_owned(), "-c".to_owned(), "foo".to_owned()])))?;
    assert!(((whole_out(&(sample), &(cnt)))? == "a.txt:5\n"));
    let mut cnt_lim: Options = (argv_opts(
        &([
            "-o".to_owned(),
            "-c".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(((whole_out(&(sample), &(cnt_lim)))? == "a.txt:2\n"));
    let mut inv: Options = (argv_opts(&(["-v".to_owned(), "-o".to_owned(), "foo".to_owned()])))?;
    assert!(
        ((whole_out("foo bar\nFOO baz\nhello\n", &(inv)))? == "a.txt:2:FOO baz\na.txt:3:hello\n")
    );
    let mut inv_cnt: Options = (argv_opts(
        &([
            "-v".to_owned(),
            "-o".to_owned(),
            "-c".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("foo\nbar\n", &(inv_cnt)))? == "a.txt:1\n"));
    assert!(((whole_out("a\nfoo\nb\n", &(inv_cnt)))? == "a.txt:2\n"));
    assert!(((whole_out("foo\n", &(inv_cnt)))? == ""));
    let mut colored: String = (whole_out_color("foo\n", &(basic), true))?;
    assert!(
        (colored
            == format!(
                "{}a.txt{}:{}1{}:{}foo{}\n",
                ANSI_PATH, ANSI_RESET, ANSI_NUMBER, ANSI_RESET, ANSI_MATCH, ANSI_RESET
            ))
    );
    let mut zopts: Options = (argv_opts(&(["-o".to_owned(), "^".to_owned()])))?;
    let mut zcol: String = (whole_out_color("ab\n", &(zopts), true))?;
    assert!(
        (zcol
            == format!(
                "{}a.txt{}:{}1{}:\n",
                ANSI_PATH, ANSI_RESET, ANSI_NUMBER, ANSI_RESET
            ))
    );
    let mut jo: Options = (argv_opts(&(["--json".to_owned(), "-o".to_owned(), "foo".to_owned()])))?;
    let mut jplain: Options = (argv_opts(&(["--json".to_owned(), "foo".to_owned()])))?;
    assert!(
        ((strip_json_elapsed(&((whole_out("foo bar foo\n", &(jo)))?)))?
            == (strip_json_elapsed(&((whole_out("foo bar foo\n", &(jplain)))?)))?)
    );
    let mut ctx_o: Options = (argv_opts(
        &([
            "-o".to_owned(),
            "-C".to_owned(),
            "1".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(
        ((whole_out("c1\nfoo bar foo\nc2\nskip\nc3\nfoo\n", &(ctx_o)))?
            == "a.txt-1-c1\na.txt:2:foo\na.txt:2:foo\na.txt-3-c2\n--\na.txt-5-c3\na.txt:6:foo\n")
    );
    let mut sep_o: Options = (argv_opts(
        &([
            "-o".to_owned(),
            "--field-match-separator=|".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("foo x foo\n", &(sep_o)))? == "a.txt|1|foo\na.txt|1|foo\n"));
    let mut so: Options = (argv_opts(&(["-o".to_owned(), "foo".to_owned()])))?;
    let mut eng: Engine = (Engine_new(&(so)))?;
    let mut st: StreamState = StreamState {
        base: 0,
        line_no: 10,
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
    let mut sink: Bytes = Vec::<u8>::with_capacity(128);
    let mut ctx: Ctx = Ctx_new(0, 0);
    let mut paint: Paint = t_paint("a.txt", ":", false, false, true, true, true);
    let mut sdata: Vec<u8> = text("foo bar foo\n");
    (stream_part(
        ("a.txt").as_bytes(),
        &(so),
        &(eng),
        &mut (st),
        &mut (sink),
        &mut (ctx),
        &(paint),
        Shape::Plain,
        &((sdata).as_slice()),
    ))?;
    assert!(((utf8(&(sink)))? == "a.txt:10:foo\na.txt:10:foo\n"));
    assert!((st.matches == 2));
    Ok(())
}

// apps/bgrep/output_tests.blood:352
/// MatchFlags word=true with spans=false never silently drops word boundaries
#[test]
fn test_output_tests_352() -> Result<(), TestError> {
    let mut none: Option<usize> = None;
    let mut wf: MatchFlags = MatchFlags {
        fold: false,
        word: true,
        spans: false,
        pike_spans: false,
        crlf: false,
        ascii_fold: false,
        anchor_hit: usize::MAX,
    };
    let mut d: Vec<u8> = text("foobar\nfoo bar\n");
    let mut lit_n: Vec<u8> = text("foo");
    let mut r_lit: Scan = scan_literal(&((d).as_slice()), &((lit_n).as_slice()), wf, none);
    assert!(
        ((((r_lit.lines).len() == 1) && (((r_lit.lines)[0]).number == 2))
            && ((((r_lit.lines)[0]).matches).len() == 0))
    );
    let mut small: AltPlan = AltPlan_build(&(vec![text("foo"), text("foo-")]), false);
    let mut d_alt: Vec<u8> = text("xfoo-bar\nfoo-bar\n");
    let mut r_sm: Scan = scan_alternation_plan(&((d_alt).as_slice()), &(small), wf, none);
    assert!(
        ((((r_sm.lines).len() == 1) && (((r_sm.lines)[0]).number == 2))
            && ((((r_sm.lines)[0]).matches).len() == 0))
    );
    let mut big: AltPlan = AltPlan_build(
        &(vec![text("foo"), text("foo-"), text("qux"), text("quux")]),
        false,
    );
    let mut r_bg: Scan = scan_alternation_plan(&((d_alt).as_slice()), &(big), wf, none);
    assert!(
        ((((r_bg.lines).len() == 1) && (((r_bg.lines)[0]).number == 2))
            && ((((r_bg.lines)[0]).matches).len() == 0))
    );
    let mut m_pre: rx_Matcher = (rx_Matcher_compile_with_unicode(
        "foo[0-9]*",
        &(rx_ascii()),
        rx_CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut r_pre: Scan = scan_regex_prefix(
        &((d).as_slice()),
        &(m_pre),
        &(None),
        &((lit_n).as_slice()),
        false,
        wf,
        none,
    );
    assert!(
        ((((r_pre.lines).len() == 1) && (((r_pre.lines)[0]).number == 2))
            && ((((r_pre.lines)[0]).matches).len() == 0))
    );
    let mut m_pf: rx_Matcher = (rx_Matcher_compile_with_unicode(
        "[0-9]{4}-[0-9]{2}-[0-9]{2}",
        &(rx_ascii()),
        rx_CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut d_pf: Vec<u8> = text("x2026-01-01y\n 2026-01-02 \n");
    let mut r_pf: Scan = scan_regex_prefilter(
        &((d_pf).as_slice()),
        &(m_pf),
        &(None),
        m_pf.prefilter,
        wf,
        none,
    );
    assert!(
        ((((r_pf.lines).len() == 1) && (((r_pf.lines)[0]).number == 2))
            && ((((r_pf.lines)[0]).matches).len() == 0))
    );
    let mut m_ln: rx_Matcher = (rx_Matcher_compile_with_unicode(
        "foo[0-9]*|baz[0-9]*",
        &(rx_ascii()),
        rx_CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut r_ln: Scan = scan_regex_lines(
        &((d).as_slice()),
        &(m_ln),
        &(None),
        &(vec![text("foo"), text("baz")]),
        &(None),
        false,
        wf,
        none,
    );
    assert!(
        ((((r_ln.lines).len() == 1) && (((r_ln.lines)[0]).number == 2))
            && ((((r_ln.lines)[0]).matches).len() == 0))
    );
    let mut r_all: Scan = scan_regex_all(&((d).as_slice()), &(m_pre), &(None), wf, none);
    assert!(
        ((((r_all.lines).len() == 1) && (((r_all.lines)[0]).number == 2))
            && ((((r_all.lines)[0]).matches).len() == 0))
    );
    Ok(())
}

// apps/bgrep/output_tests.blood:383
/// --colors consumes its argument and rejects unknown --colors* prefixes
#[test]
fn test_output_tests_383() -> Result<(), TestError> {
    let mut eq_argv: Vec<String> = vec![
        "--colors=match:fg:red".to_owned(),
        "needle".to_owned(),
        "a.txt".to_owned(),
    ];
    let mut eq_opts: Options = (parse_argv(&((eq_argv).as_slice())))?;
    assert!((((eq_opts.patterns).len() == 1) && ((eq_opts.patterns)[0] == "needle")));
    assert!((((eq_opts.roots).len() == 1) && root_is(&(eq_opts), 0, "a.txt")));
    let mut sp_argv: Vec<String> = vec![
        "--colors".to_owned(),
        "match:fg:red".to_owned(),
        "needle".to_owned(),
        "a.txt".to_owned(),
    ];
    let mut sp_opts: Options = (parse_argv(&((sp_argv).as_slice())))?;
    assert!((((sp_opts.patterns).len() == 1) && ((sp_opts.patterns)[0] == "needle")));
    assert!((((sp_opts.roots).len() == 1) && root_is(&(sp_opts), 0, "a.txt")));
    let mut bp_argv: Vec<String> = vec!["--colorsfoo".to_owned(), "needle".to_owned()];
    let mut bm_argv: Vec<String> = vec!["--colors".to_owned()];
    let mut bad_prefix: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (parse_argv(&((bp_argv).as_slice())))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help | Fault::Version | Fault::TypeList) => false,
        Err(e) => unreachable!("{e:?}"),
    };
    let mut bad_missing: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (parse_argv(&((bm_argv).as_slice())))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help | Fault::Version | Fault::TypeList) => false,
        Err(e) => unreachable!("{e:?}"),
    };
    assert!((bad_prefix && bad_missing));
    Ok(())
}

// apps/bgrep/output_tests.blood:401
/// Ctx with before == 0 emits matches and -A context without buffering lines
#[test]
fn test_output_tests_401() -> Result<(), TestError> {
    let mut ctx: Ctx = Ctx_new(0, 1);
    let mut out: Bytes = Vec::<u8>::new();
    let mut paint: Paint = t_paint("f.txt", ":", false, false, false, true, true);
    let mut sub: Vec<Submatch> = Vec::<Submatch>::new();
    (sub).push(Submatch { start: 0, end: 3 });
    let mut l1: Vec<u8> = ("skip\n").as_bytes().to_vec();
    let mut l2: Vec<u8> = ("hit\n").as_bytes().to_vec();
    let mut l3: Vec<u8> = ("after\n").as_bytes().to_vec();
    let mut l4: Vec<u8> = ("later\n").as_bytes().to_vec();
    (Ctx_push_with(
        &mut (ctx),
        &mut (out),
        &(paint),
        &(t_empty_engine()),
        1,
        0,
        &((l1).as_slice()),
        false,
        &(Vec::<Submatch>::new()),
    ))?;
    (Ctx_push_with(
        &mut (ctx),
        &mut (out),
        &(paint),
        &(t_empty_engine()),
        2,
        5,
        &((l2).as_slice()),
        true,
        &(sub),
    ))?;
    (Ctx_push_with(
        &mut (ctx),
        &mut (out),
        &(paint),
        &(t_empty_engine()),
        3,
        9,
        &((l3).as_slice()),
        false,
        &(Vec::<Submatch>::new()),
    ))?;
    (Ctx_push_with(
        &mut (ctx),
        &mut (out),
        &(paint),
        &(t_empty_engine()),
        4,
        15,
        &((l4).as_slice()),
        false,
        &(Vec::<Submatch>::new()),
    ))?;
    assert!((((ctx.ring).len() == 0) && (ctx.count == 0)));
    (Ctx_finish_with(&mut (ctx), &mut (out), &(paint), &(t_empty_engine())))?;
    assert!(((utf8(&(out)))? == "f.txt:2:hit\nf.txt-3-after\n"));
    Ok(())
}

// apps/bgrep/output_tests.blood:420
/// clustered short flags, -h/--help, -V/--version, -I/--no-filename, -N/--no-line-number, -a, --line-buffered
#[test]
fn test_output_tests_420() -> Result<(), TestError> {
    let mut fi: Options = (argv_opts(&(["-Fi".to_owned(), "foo[0]".to_owned()])))?;
    assert!(((fi.fixed && fi.ignore_case) && fi.implicit_root));
    let mut inc: Options = (argv_opts(&(["-ci".to_owned(), "foo".to_owned(), "dir".to_owned()])))?;
    assert!((((matches!(inc.mode, Mode::Count)) && inc.ignore_case) && !(inc.implicit_root)));
    let mut rn: Options = (argv_opts(&(["-rn".to_owned(), "foo".to_owned()])))?;
    assert!(match rn.replace.clone() {
        Some(v) => {
            (v == "n")
        }
        None => {
            false
        }
    });
    let mut in_o: Options = (argv_opts(&(["-in".to_owned(), "foo".to_owned()])))?;
    assert!(((in_o.ignore_case && in_o.line_number) && in_o.explicit_line_number));
    let mut af: Options = (argv_opts(&(["-aFIN.".to_owned(), "foo".to_owned()])))?;
    assert!(((((af.text && af.fixed) && !(af.with_filename)) && !(af.line_number)) && af.hidden));
    let mut trail: Options = (argv_opts(&(["-Fiefoo".to_owned(), "bar".to_owned()])))?;
    assert!(
        (((((trail.fixed && trail.ignore_case) && ((trail.patterns).len() == 1))
            && ((trail.patterns)[0] == "foo"))
            && ((trail.roots).len() == 1))
            && root_is(&(trail), 0, "bar"))
    );
    let mut trail_sp: Options = (argv_opts(
        &([
            "-inm".to_owned(),
            "3".to_owned(),
            "pat".to_owned(),
            "-".to_owned(),
        ]),
    ))?;
    assert!(((trail_sp.ignore_case && trail_sp.line_number) && root_is(&(trail_sp), 0, "-")));
    assert!(match trail_sp.limit {
        Some(v) => {
            (v == 3)
        }
        None => {
            false
        }
    });
    let mut lb: Options = (argv_opts(&(["--line-buffered".to_owned(), "pat".to_owned()])))?;
    assert!(matches!(lb.buffer, BufferMode::Line));
    let mut bb: Options = (argv_opts(
        &([
            "--line-buffered".to_owned(),
            "--block-buffered".to_owned(),
            "pat".to_owned(),
        ]),
    ))?;
    assert!(matches!(bb.buffer, BufferMode::Block));
    let mut long_flags: Options = (argv_opts(
        &([
            "--text".to_owned(),
            "--no-filename".to_owned(),
            "--no-line-number".to_owned(),
            "pat".to_owned(),
        ]),
    ))?;
    assert!(((long_flags.text && !(long_flags.with_filename)) && !(long_flags.line_number)));
    let mut dash_last: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-H".to_owned(),
            "-N".to_owned(),
            "-n".to_owned(),
            "pat".to_owned(),
        ]),
    ))?;
    assert!((dash_last.with_filename && dash_last.line_number));
    let mut h_short: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["-h".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Help) => true,
        Err(Fault::Usage { .. } | Fault::Version | Fault::TypeList) => false,
    };
    let mut h_long: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["--help".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Help) => true,
        Err(Fault::Usage { .. } | Fault::Version | Fault::TypeList) => false,
    };
    let mut v_short: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["-V".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Version) => true,
        Err(Fault::Usage { .. } | Fault::Help | Fault::TypeList) => false,
    };
    let mut v_long: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["--version".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Version) => true,
        Err(Fault::Usage { .. } | Fault::Help | Fault::TypeList) => false,
    };
    assert!((((h_short && h_long) && v_short) && v_long));
    assert!((t_dp(("./src/a.blood").as_bytes(), true) == "src/a.blood"));
    assert!((t_dp(("./src/a.blood").as_bytes(), false) == "./src/a.blood"));
    assert!((t_dp(("plain.blood").as_bytes(), true) == "plain.blood"));
    assert!(
        ((whole_out(
            "alpha\nbeta\n",
            &((argv_opts(&(["-I".to_owned(), "beta".to_owned()])))?)
        ))? == "2:beta\n")
    );
    assert!(
        ((whole_out(
            "alpha\nbeta\n",
            &((argv_opts(&(["-N".to_owned(), "beta".to_owned()])))?)
        ))? == "a.txt:beta\n")
    );
    assert!(
        ((whole_out(
            "alpha\nbeta\n",
            &((argv_opts(&(["-IN".to_owned(), "beta".to_owned()])))?)
        ))? == "beta\n")
    );
    assert!(
        ((whole_out(
            "alpha\nbeta\n",
            &((argv_opts(&(["-Ic".to_owned(), "beta".to_owned()])))?)
        ))? == "1\n")
    );
    Ok(())
}

// apps/bgrep/output_tests.blood:458
/// json_line_record emits RFC 4648 base64 bytes object for invalid UTF-8
#[test]
fn test_output_tests_458() -> Result<(), TestError> {
    let mut raw: Vec<u8> = vec![255u8, 32u8, 32u8, 32u8, 102u8, 111u8, 111u8, 10u8];
    let mut subs: Vec<Submatch> = vec![Submatch { start: 4, end: 7 }];
    let mut out: Bytes = Vec::<u8>::new();
    json_line_record(
        &mut (out),
        ("bad.txt").as_bytes(),
        true,
        1,
        0,
        &((raw).as_slice()),
        &((subs).as_slice()),
        LineKind::Match,
        &(None),
        &(t_empty_engine()),
    );
    let mut js: String = (utf8(&(out)))?;
    assert!((js).contains("\"lines\":{\"bytes\":\"/yAgIGZvbwo=\"}"));
    assert!((js).contains("\"match\":{\"text\":\"foo\"}"));
    assert!((js).contains("\"start\":4,\"end\":7"));
    assert!(!((js).contains("<non-utf8>")));
    Ok(())
}

// apps/bgrep/output_tests.blood:470
/// has_empty with non-empty literal preserves non-empty spans under -o, --color, and --json
#[test]
fn test_output_tests_470() -> Result<(), TestError> {
    let mut o_only: Options = (argv_opts(
        &([
            "-o".to_owned(),
            "-F".to_owned(),
            "-e".to_owned(),
            "foo".to_owned(),
            "-e".to_owned(),
            "".to_owned(),
        ]),
    ))?;
    assert!(
        ((whole_out("foo\nbar\nafoob\n", &(o_only)))?
            == "a.txt:1:foo\na.txt:2:\na.txt:2:\na.txt:2:\na.txt:2:\na.txt:3:\na.txt:3:foo\na.txt:3:\n")
    );
    let mut o_emp_first: Options = (argv_opts(
        &([
            "-o".to_owned(),
            "-F".to_owned(),
            "-e".to_owned(),
            "".to_owned(),
            "-e".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("foo\n", &(o_emp_first)))? == "a.txt:1:\na.txt:1:\na.txt:1:\na.txt:1:\n"));
    let mut o_col: Options = (argv_opts(
        &([
            "-F".to_owned(),
            "-e".to_owned(),
            "foo".to_owned(),
            "-e".to_owned(),
            "".to_owned(),
        ]),
    ))?;
    let mut colored: String = (whole_out_color("foo\nbar\n", &(o_col), true))?;
    assert!((colored).contains(&(format!("{}foo{}", ANSI_MATCH, ANSI_RESET))));
    let mut o_js: Options = (argv_opts(
        &([
            "--json".to_owned(),
            "-F".to_owned(),
            "-e".to_owned(),
            "foo".to_owned(),
            "-e".to_owned(),
            "".to_owned(),
        ]),
    ))?;
    let mut js: String = (whole_out("foo\nbar\n", &(o_js)))?;
    assert!((js).contains("\"match\":{\"text\":\"foo\"},\"start\":0,\"end\":3"));
    Ok(())
}

// apps/bgrep/output_tests.blood:483
/// regex matches valid UTF-8 spans on lines with invalid UTF-8 across default, -o, -c, -w, -v, and --json
#[test]
fn test_output_tests_483() -> Result<(), TestError> {
    let mut raw: Bytes = Vec::<u8>::new();
    (raw).push(0xffu8);
    (raw).extend_from_slice((" caf\u{e9} ").as_bytes());
    (raw).push(0xfeu8);
    (raw).extend_from_slice((" caf\u{e9}s\n").as_bytes());
    (raw).extend_from_slice(("plain ").as_bytes());
    (raw).push(0x80u8);
    (raw).extend_from_slice(("\n").as_bytes());
    (raw).extend_from_slice(("2026-12-07 ").as_bytes());
    (raw).push(0xffu8);
    (raw).push(10u8);
    let mut d: &[u8] = (raw).as_slice();
    let mut o_only: Options = (argv_opts(&(["-o".to_owned(), "caf\\w+".to_owned()])))?;
    let mut e_caf: Engine = (Engine_new(&(o_only)))?;
    let mut out_o: Bytes = Vec::<u8>::new();
    let mut ctx: Ctx = Ctx_new(0, 0);
    let _ = (search_slice(
        ("bad.txt").as_bytes(),
        &(o_only),
        &(e_caf),
        false,
        d,
        BinaryCheck::Checked,
        &mut (out_o),
        &mut (ctx),
        &(make_paint(
            ("bad.txt").as_bytes(),
            &(o_only),
            false,
            file_shape(&(o_only)),
        )),
        file_shape(&(o_only)),
    ))?;
    assert!(((utf8(&(out_o)))? == "bad.txt:1:caf\u{e9}\nbad.txt:1:caf\u{e9}s\n"));
    let mut o_cnt: Options = (argv_opts(&(["-c".to_owned(), "caf\\w+".to_owned()])))?;
    assert!(((count_block(d, &(o_cnt), &(e_caf), None))? == 1));
    let mut o_inv: Options =
        (argv_opts(&(["-c".to_owned(), "-v".to_owned(), "caf\\w+".to_owned()])))?;
    assert!(((count_block(d, &(o_inv), &(e_caf), None))? == 2));
    let mut o_word: Options =
        (argv_opts(&(["-w".to_owned(), "-o".to_owned(), "caf\\w+".to_owned()])))?;
    let mut e_word: Engine = (Engine_new(&(o_word)))?;
    let mut s_word: Scan = (scan_block(d, &(o_word), &(e_word), None, true))?;
    assert!((((s_word.lines).len() == 1) && ((((s_word.lines)[0]).matches).len() == 2)));
    let mut o_json: Options = (argv_opts(&(["--json".to_owned(), "2026-12-\\d+".to_owned()])))?;
    let mut e_date: Engine = (Engine_new(&(o_json)))?;
    let mut out_j: Bytes = Vec::<u8>::new();
    let _ = (search_slice(
        ("bad.txt").as_bytes(),
        &(o_json),
        &(e_date),
        false,
        d,
        BinaryCheck::Checked,
        &mut (out_j),
        &mut (ctx),
        &(make_paint(
            ("bad.txt").as_bytes(),
            &(o_json),
            false,
            file_shape(&(o_json)),
        )),
        file_shape(&(o_json)),
    ))?;
    let mut js: String = (utf8(&(out_j)))?;
    assert!((js).contains("\"bytes\":\"MjAyNi0xMi0wNyD/Cg==\""));
    assert!((js).contains("\"match\":{\"text\":\"2026-12-07\"}"));
    assert!((js).contains("\"start\":0,\"end\":10"));
    Ok(())
}

// apps/bgrep/output_tests.blood:528
/// regex -w covers Unicode words, non-word edges, invalid UTF-8, -o, -c, and --json
#[test]
fn test_output_tests_528() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "xx café! yy\ncaféx\nécafé\n",
            &((argv_opts(&(["-w".to_owned(), "caf[éè]".to_owned()])))?)
        ))? == "a.txt:1:xx café! yy\n")
    );
    assert!(
        ((whole_out(
            "éfoo\nfooé\n—foo—\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "fo[o0]".to_owned()])))?)
        ))? == "a.txt:3:foo\n")
    );
    assert!(
        ((whole_out(
            "foo- bar\nfoo-bar\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "fo[o]-".to_owned()])))?)
        ))? == "a.txt:1:foo-\n")
    );
    assert!(
        ((whole_out(
            "xx café!\ncafé!\ncaféx\n",
            &((argv_opts(&(["-w".to_owned(), "-c".to_owned(), "caf[éè]".to_owned()])))?)
        ))? == "a.txt:2\n")
    );
    let mut j: String = (whole_out(
        "éfoo foo- bar\n",
        &((argv_opts(&(["-w".to_owned(), "--json".to_owned(), "fo[o]-?".to_owned()])))?),
    ))?;
    assert!((j).contains("\"text\":\"foo-\""));
    assert!((j).contains("\"start\":6,\"end\":10"));
    let mut bad: Vec<u8> = Vec::<u8>::new();
    (bad).push(0xffu8);
    for b in (("foo").as_bytes().to_vec()).iter().cloned() {
        (bad).push(b);
    }
    (bad).push(0xffu8);
    (bad).push(10u8);
    (bad).push(97u8);
    (bad).push(0xffu8);
    for b in (("foo").as_bytes().to_vec()).iter().cloned() {
        (bad).push(b);
    }
    (bad).push(10u8);
    (bad).push(97u8);
    for b in (("foo").as_bytes().to_vec()).iter().cloned() {
        (bad).push(b);
    }
    (bad).push(10u8);
    (bad).push(97u8);
    (bad).push(0xffu8);
    (bad).push(32u8);
    for b in (("foo").as_bytes().to_vec()).iter().cloned() {
        (bad).push(b);
    }
    (bad).push(10u8);
    let mut o_w: Options = (argv_opts(&(["-w".to_owned(), "-o".to_owned(), "fo[o]".to_owned()])))?;
    let mut e_w: Engine = (Engine_new(&(o_w)))?;
    let mut sc: Scan = (scan_block(&((bad).as_slice()), &(o_w), &(e_w), None, true))?;
    assert!(((sc.lines).len() == 1));
    assert!(
        (((((sc.lines)[0]).number == 4) && (((((sc.lines)[0]).matches)[0]).start == 3))
            && (((((sc.lines)[0]).matches)[0]).end == 6))
    );
    let mut o_pw: Options = (argv_opts(
        &([
            "-P".to_owned(),
            "-w".to_owned(),
            "-o".to_owned(),
            "fo[o]".to_owned(),
        ]),
    ))?;
    let mut sc_pw: Scan = (scan_block(
        &((bad).as_slice()),
        &(o_pw),
        &((Engine_new(&(o_pw)))?),
        None,
        true,
    ))?;
    assert!(((sc_pw.lines).len() == 3));
    Ok(())
}

// apps/bgrep/output_tests.blood:553
/// apply_output_defaults matches rg TTY, pipe, single-file, --heading, and --column rules
#[test]
fn test_output_tests_553() -> Result<(), TestError> {
    let mut pm: Options = (argv_opts(&(["pat".to_owned(), "dir".to_owned()])))?;
    apply_output_defaults(
        &mut (pm),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(((pm.with_filename && !(pm.line_number)) && !(pm.heading)));
    let mut ps: Options = (argv_opts(&(["pat".to_owned(), "one.txt".to_owned()])))?;
    apply_output_defaults(
        &mut (ps),
        OutputEnv {
            stdout_tty: false,
            single_file: true,
            sole_stdin: false,
        },
    );
    assert!(((!(ps.with_filename) && !(ps.line_number)) && !(ps.heading)));
    let mut tm: Options = (argv_opts(&(["pat".to_owned(), "dir".to_owned()])))?;
    apply_output_defaults(
        &mut (tm),
        OutputEnv {
            stdout_tty: true,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(((tm.with_filename && tm.line_number) && tm.heading));
    let mut ts: Options = (argv_opts(&(["pat".to_owned(), "one.txt".to_owned()])))?;
    apply_output_defaults(
        &mut (ts),
        OutputEnv {
            stdout_tty: true,
            single_file: true,
            sole_stdin: false,
        },
    );
    assert!(((!(ts.with_filename) && ts.line_number) && !(ts.heading)));
    let mut ov: Options = (argv_opts(
        &([
            "-H".to_owned(),
            "-n".to_owned(),
            "--no-heading".to_owned(),
            "pat".to_owned(),
            "one.txt".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (ov),
        OutputEnv {
            stdout_tty: false,
            single_file: true,
            sole_stdin: false,
        },
    );
    assert!(((ov.with_filename && ov.line_number) && !(ov.heading)));
    let mut hd: Options =
        (argv_opts(&(["--heading".to_owned(), "pat".to_owned(), "dir".to_owned()])))?;
    apply_output_defaults(
        &mut (hd),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(((hd.with_filename && !(hd.line_number)) && hd.heading));
    let mut col: Options = (argv_opts(
        &([
            "--column".to_owned(),
            "pat".to_owned(),
            "one.txt".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (col),
        OutputEnv {
            stdout_tty: false,
            single_file: true,
            sole_stdin: false,
        },
    );
    assert!(col.line_number);
    let mut col_n1: Options = (argv_opts(
        &([
            "--column".to_owned(),
            "-N".to_owned(),
            "pat".to_owned(),
            "one.txt".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (col_n1),
        OutputEnv {
            stdout_tty: false,
            single_file: true,
            sole_stdin: false,
        },
    );
    assert!(!(col_n1.line_number));
    let mut col_n2: Options = (argv_opts(
        &([
            "-N".to_owned(),
            "--column".to_owned(),
            "pat".to_owned(),
            "one.txt".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (col_n2),
        OutputEnv {
            stdout_tty: false,
            single_file: true,
            sole_stdin: false,
        },
    );
    assert!(!(col_n2.line_number));
    Ok(())
}

// apps/bgrep/output_tests.blood:595
/// unknown flags and missing/invalid values name the exact flag
#[test]
fn test_output_tests_595() -> Result<(), TestError> {
    assert!(
        (usage_msg(&(vec!["--no-such-flag".to_owned(), "pat".to_owned()]))
            == "bgrep: unrecognized flag '--no-such-flag'")
    );
    assert!(
        (usage_msg(&(vec!["--bogus=123".to_owned(), "pat".to_owned()]))
            == "bgrep: unrecognized flag '--bogus'")
    );
    assert!(
        (usage_msg(&(vec!["-Z".to_owned(), "pat".to_owned()])) == "bgrep: unrecognized flag '-Z'")
    );
    assert!(
        (usage_msg(&(vec!["-iZ".to_owned(), "pat".to_owned()])) == "bgrep: unrecognized flag '-Z'")
    );
    assert!((usage_msg(&(vec!["-r".to_owned()])) == "bgrep: flag '-r' requires a value"));
    assert!(
        (usage_msg(&(vec!["--replace".to_owned()])) == "bgrep: flag '--replace' requires a value")
    );
    assert!(
        (usage_msg(&(vec!["--after-context".to_owned()]))
            == "bgrep: flag '--after-context' requires a value")
    );
    assert!(
        (usage_msg(&(vec!["-m".to_owned(), "abc".to_owned(), "pat".to_owned()]))).contains("'-m'")
    );
    assert!(
        (usage_msg(&(vec!["--color".to_owned(), "purple".to_owned(), "pat".to_owned()])))
            .contains("purple")
    );
    Ok(())
}

// apps/bgrep/output_tests.blood:607
/// -r and --replace expand literal, $0, $$$$, captures, -o, -C, color, and --json
#[test]
fn test_output_tests_607() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "alpha\nfoo bar foo\nbaz\n",
            &((argv_opts(&(["-r".to_owned(), "[$0]".to_owned(), "foo".to_owned()])))?)
        ))? == "a.txt:2:[foo] bar [foo]\n")
    );
    assert!(
        ((whole_out(
            "foo bar foo\n",
            &((argv_opts(&(["--replace=[${0}]".to_owned(), "foo".to_owned()])))?)
        ))? == "a.txt:1:[foo] bar [foo]\n")
    );
    assert!(
        ((whole_out(
            "foo bar\n",
            &((argv_opts(&(["-r".to_owned(), "$$".to_owned(), "foo".to_owned()])))?)
        ))? == "a.txt:1:$ bar\n")
    );
    assert!(
        ((whole_out(
            "foo bar\n",
            &((argv_opts(&(["-r".to_owned(), "".to_owned(), "foo".to_owned()])))?)
        ))? == "a.txt:1: bar\n")
    );
    assert!(
        ((whole_out(
            "foo bar\n",
            &((argv_opts(&(["-r".to_owned(), "[$1][$9]".to_owned(), "foo".to_owned()])))?)
        ))? == "a.txt:1:[][] bar\n")
    );
    assert!(
        ((whole_out(
            "foo bar\n",
            &((argv_opts(&(["-r".to_owned(), "[$1]".to_owned(), "f(oo)".to_owned()])))?)
        ))? == "a.txt:1:[oo] bar\n")
    );
    assert!(
        ((whole_out(
            "2026-12\n",
            &((argv_opts(
                &([
                    "-r".to_owned(),
                    "${m}/${y}".to_owned(),
                    "(?P<y>[0-9]{4})-(?P<m>[0-9]{2})".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:12/2026\n")
    );
    assert!(
        ((whole_out(
            "foo bar foo\n",
            &((argv_opts(
                &([
                    "-o".to_owned(),
                    "-r".to_owned(),
                    "[$0]".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:[foo]\na.txt:1:[foo]\n")
    );
    assert!(
        ((whole_out(
            "foo\nbaz\n",
            &((argv_opts(
                &([
                    "-r".to_owned(),
                    "X".to_owned(),
                    "-A1".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:X\na.txt-2-baz\n")
    );
    let mut col_out: String = (whole_out_color(
        "foo\n",
        &((argv_opts(
            &([
                "-I".to_owned(),
                "-N".to_owned(),
                "-r".to_owned(),
                "[$0]".to_owned(),
                "foo".to_owned(),
            ]),
        ))?),
        true,
    ))?;
    assert!((col_out == "\x1b[0m\x1b[1m\x1b[31m[foo]\x1b[0m\n"));
    let mut js_out: String = (whole_out(
        "foo\n",
        &((argv_opts(
            &([
                "--json".to_owned(),
                "-r".to_owned(),
                "[$0]".to_owned(),
                "foo".to_owned(),
            ]),
        ))?),
    ))?;
    assert!((js_out).contains("\"replacement\":{\"text\":\"[foo]\"}"));
    Ok(())
}

// apps/bgrep/output_tests.blood:623
/// -r leftmost-first regex replacement and non-UTF-8 capture preservation match rg 15.2.0
#[test]
fn test_output_tests_623() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "aba\n",
            &((argv_opts(&(["-r".to_owned(), "[$1]".to_owned(), "(a*|b)".to_owned()])))?)
        ))? == "a.txt:1:[a]b[a]\n")
    );
    assert!(
        ((whole_out(
            "ab\n",
            &((argv_opts(&(["-r".to_owned(), "[$1]".to_owned(), "(a|ab)".to_owned()])))?)
        ))? == "a.txt:1:[a]b\n")
    );
    assert!(
        ((whole_out(
            "abab\n",
            &((argv_opts(&(["-r".to_owned(), "[$1]".to_owned(), "(a|ab)".to_owned()])))?)
        ))? == "a.txt:1:[a]b[a]b\n")
    );
    assert!(
        ((whole_out(
            "ab\n",
            &((argv_opts(&(["-r".to_owned(), "[$0]".to_owned(), "a|ab".to_owned()])))?)
        ))? == "a.txt:1:[a]b\n")
    );
    assert!(
        ((whole_out(
            "ab\n",
            &((argv_opts(
                &([
                    "-r".to_owned(),
                    "[$0]".to_owned(),
                    "-e".to_owned(),
                    "a".to_owned(),
                    "-e".to_owned(),
                    "ab".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:[a]b\n")
    );
    assert!(
        ((whole_out(
            "a.bc\n",
            &((argv_opts(
                &([
                    "-F".to_owned(),
                    "-r".to_owned(),
                    "[$0]".to_owned(),
                    "-e".to_owned(),
                    "a.b".to_owned(),
                    "-e".to_owned(),
                    "a.bc".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:[a.b]c\n")
    );
    assert!(
        ((whole_out(
            "ab\n",
            &((argv_opts(
                &([
                    "-F".to_owned(),
                    "-r".to_owned(),
                    "X".to_owned(),
                    "-e".to_owned(),
                    "".to_owned(),
                    "-e".to_owned(),
                    "a".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:XaXbX\n")
    );
    assert!(
        ((whole_out(
            "xx fooab yy\n",
            &((argv_opts(&(["-r".to_owned(), "[$1]".to_owned(), "foo(a|ab)".to_owned()])))?)
        ))? == "a.txt:1:xx [a]b yy\n")
    );
    assert!(
        ((whole_out(
            "aba\n",
            &((argv_opts(
                &([
                    "-o".to_owned(),
                    "-r".to_owned(),
                    "[$1]".to_owned(),
                    "(a*|b)".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:[a]\na.txt:1:[a]\n")
    );
    assert!(
        ((whole_out(
            "ab\n",
            &((argv_opts(
                &([
                    "-o".to_owned(),
                    "-r".to_owned(),
                    "[$1]".to_owned(),
                    "(a|ab)".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:[a]\n")
    );
    let mut js_ab: String = (whole_out(
        "ab\n",
        &((argv_opts(
            &([
                "--json".to_owned(),
                "-r".to_owned(),
                "[$1]".to_owned(),
                "(a|ab)".to_owned(),
            ]),
        ))?),
    ))?;
    assert!((js_ab).contains(
        "\"match\":{\"text\":\"a\"},\"replacement\":{\"text\":\"[a]\"},\"start\":0,\"end\":1"
    ));
    assert!((js_ab).contains("\"matches\":1"));
    let mut raw: Bytes = Vec::<u8>::new();
    (raw).push(b'a');
    (raw).push(0xffu8);
    (raw).push(b'b');
    (raw).push(NL);
    let mut d: &[u8] = (raw).as_slice();
    let mut o_num: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-r".to_owned(),
            "[$1]".to_owned(),
            "(a|b)".to_owned(),
        ]),
    ))?;
    let mut e_num: Engine = (Engine_new(&(o_num)))?;
    let mut out_num: Bytes = Vec::<u8>::new();
    let mut ctx: Ctx = Ctx_new(0, 0);
    let _ = (search_slice(
        ("bad.txt").as_bytes(),
        &(o_num),
        &(e_num),
        false,
        d,
        BinaryCheck::Checked,
        &mut (out_num),
        &mut (ctx),
        &(make_paint(
            ("bad.txt").as_bytes(),
            &(o_num),
            false,
            file_shape(&(o_num)),
        )),
        file_shape(&(o_num)),
    ))?;
    let mut v_num: &[u8] = (out_num).as_slice();
    assert!(
        (((((((((v_num.len() == 8) && ((v_num)[0] == b'[')) && ((v_num)[1] == b'a'))
            && ((v_num)[2] == b']'))
            && ((v_num)[3] == 0xffu8))
            && ((v_num)[4] == b'['))
            && ((v_num)[5] == b'b'))
            && ((v_num)[6] == b']'))
            && ((v_num)[7] == NL))
    );
    let mut o_nam: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-o".to_owned(),
            "-r".to_owned(),
            "[${x}]".to_owned(),
            "(?P<x>a|b)".to_owned(),
        ]),
    ))?;
    let mut e_nam: Engine = (Engine_new(&(o_nam)))?;
    let mut out_nam: Bytes = Vec::<u8>::new();
    let _ = (search_slice(
        ("bad.txt").as_bytes(),
        &(o_nam),
        &(e_nam),
        false,
        d,
        BinaryCheck::Checked,
        &mut (out_nam),
        &mut (ctx),
        &(make_paint(
            ("bad.txt").as_bytes(),
            &(o_nam),
            false,
            file_shape(&(o_nam)),
        )),
        file_shape(&(o_nam)),
    ))?;
    assert!(((utf8(&(out_nam)))? == "[a]\n[b]\n"));
    let mut o_js: Options = (argv_opts(
        &([
            "--json".to_owned(),
            "-r".to_owned(),
            "[$1]".to_owned(),
            "(a|b)".to_owned(),
        ]),
    ))?;
    let mut e_js: Engine = (Engine_new(&(o_js)))?;
    let mut out_js: Bytes = Vec::<u8>::new();
    let _ = (search_slice(
        ("bad.txt").as_bytes(),
        &(o_js),
        &(e_js),
        false,
        d,
        BinaryCheck::Checked,
        &mut (out_js),
        &mut (ctx),
        &(make_paint(("bad.txt").as_bytes(), &(o_js), false, file_shape(&(o_js)))),
        file_shape(&(o_js)),
    ))?;
    let mut js_bad: String = (utf8(&(out_js)))?;
    assert!((js_bad).contains("\"bytes\":\"Yf9iCg==\""));
    assert!((js_bad).contains("\"replacement\":{\"text\":\"[a]\"}"));
    assert!((js_bad).contains("\"replacement\":{\"text\":\"[b]\"}"));
    Ok(())
}

// apps/bgrep/output_tests.blood:671
/// rg 15.2.0 parity: -c -v -o, empty pattern spans, -0 --heading, -M -o, $00/${00}, and \\Z/\\y/\\Y refusal
#[test]
fn test_output_tests_671() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "a\nfoo\nb\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "-v".to_owned(),
                    "-o".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "2\n")
    );
    assert!(
        ((whole_out(
            "a\nfoo foo\nb\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "--count-matches".to_owned(),
                    "-v".to_owned(),
                    "-o".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "2\n")
    );
    assert!(
        ((whole_out(
            "abc\n",
            &((argv_opts(&(["-I".to_owned(), "--count-matches".to_owned(), "".to_owned()])))?)
        ))? == "4\n")
    );
    assert!(
        ((whole_out(
            "abc\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-F".to_owned(),
                    "--count-matches".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "4\n")
    );
    assert!(
        ((whole_out(
            "abc\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "-o".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "4\n")
    );
    assert!(
        ((whole_out(
            "abc\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-r".to_owned(),
                    "X".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "XaXbXcX\n")
    );
    assert!(
        ((whole_out(
            "abc\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-r".to_owned(),
                    "X".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "XaXbXcX\n")
    );
    assert!(
        ((whole_out(
            "aé\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "-b".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "0:\n1:\n2:\n3:\n")
    );
    assert!(
        ((whole_out(
            "aé\n",
            &((argv_opts(&(["-I".to_owned(), "--count-matches".to_owned(), "".to_owned()])))?)
        ))? == "4\n")
    );
    assert!(
        ((whole_out(
            "\n",
            &((argv_opts(&(["-I".to_owned(), "--count-matches".to_owned(), "".to_owned()])))?)
        ))? == "1\n")
    );
    assert!(
        ((whole_out(
            "\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-r".to_owned(),
                    "X".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "X\n")
    );
    assert!(
        ((whole_out(
            "abc\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "--column".to_owned(),
                    "-b".to_owned(),
                    "-o".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "1:1:0:\n1:2:1:\n1:3:2:\n1:4:3:\n")
    );
    let mut o_nh: Options = (argv_opts(
        &([
            "-0".to_owned(),
            "--heading".to_owned(),
            "-n".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    let mut e_nh: Engine = (Engine_new(&(o_nh)))?;
    let mut s_nh: Shape = file_shape(&(o_nh));
    let mut sink_nh: Bytes = Vec::<u8>::new();
    let mut ctx_nh: Ctx = Ctx_new(0, 0);
    let mut f1: Vec<u8> = text("foo 1\nbar\nfoo 2\n");
    let mut f2: Vec<u8> = text("foo 3\n");
    let _ = (search_slice(
        ("a.txt").as_bytes(),
        &(o_nh),
        &(e_nh),
        false,
        &((f1).as_slice()),
        BinaryCheck::Checked,
        &mut (sink_nh),
        &mut (ctx_nh),
        &(make_paint(("a.txt").as_bytes(), &(o_nh), false, s_nh)),
        s_nh,
    ))?;
    let _ = (search_slice(
        ("b.txt").as_bytes(),
        &(o_nh),
        &(e_nh),
        false,
        &((f2).as_slice()),
        BinaryCheck::Checked,
        &mut (sink_nh),
        &mut (ctx_nh),
        &(make_paint(("b.txt").as_bytes(), &(o_nh), false, s_nh)),
        s_nh,
    ))?;
    let mut want_nh: Bytes = Vec::<u8>::new();
    (want_nh).extend_from_slice(("a.txt").as_bytes());
    (want_nh).push(0u8);
    (want_nh).extend_from_slice(("1:foo 1\n3:foo 2\n\nb.txt").as_bytes());
    (want_nh).push(0u8);
    (want_nh).extend_from_slice(("1:foo 3\n").as_bytes());
    assert!(((sink_nh).as_slice()).eq((want_nh).as_slice()));
    assert!(
        ((whole_out(
            "foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "2".to_owned(),
                    "-o".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "[Omitted long matching line]\n")
    );
    assert!(
        ((whole_out(
            "foo bar foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "5".to_owned(),
                    "-o".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "foo\nfoo\n")
    );
    assert!(
        ((whole_out(
            "foo bar foobar\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-M".to_owned(),
                    "5".to_owned(),
                    "-n".to_owned(),
                    "--column".to_owned(),
                    "-b".to_owned(),
                    "-o".to_owned(),
                    "foo\\w*".to_owned()
                ])
            ))?)
        ))? == "1:1:0:foo\n1:9:8:[Omitted long matching line]\n")
    );
    assert!(
        ((whole_out(
            "foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "4".to_owned(),
                    "-o".to_owned(),
                    "-r".to_owned(),
                    "12345".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "[Omitted long matching line]\n")
    );
    assert!(
        ((whole_out(
            "foobar\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "4".to_owned(),
                    "-o".to_owned(),
                    "-r".to_owned(),
                    "x".to_owned(),
                    "foobar".to_owned()
                ])
            ))?)
        ))? == "x\n")
    );
    assert!(
        ((whole_out(
            "foobar\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "4".to_owned(),
                    "-r".to_owned(),
                    "x".to_owned(),
                    "foobar".to_owned()
                ])
            ))?)
        ))? == "x\n")
    );
    assert!(
        ((whole_out(
            "foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-r".to_owned(),
                    "$00".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "foo\n")
    );
    assert!(
        ((whole_out(
            "foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-r".to_owned(),
                    "${00}".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "foo\n")
    );
    assert!(
        ((whole_out(
            "foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-r".to_owned(),
                    "$00".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "foo\n")
    );
    assert!(
        ((whole_out(
            "foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-r".to_owned(),
                    "${00}".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "foo\n")
    );
    assert!(
        ((whole_out(
            "foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-r".to_owned(),
                    "$0a".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "\n")
    );
    assert!(
        ((whole_out(
            "foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-r".to_owned(),
                    "${}".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "${}\n")
    );
    assert!(
        ((whole_out(
            "foo\nbar\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "\\Afoo\\z".to_owned()])))?)
        ))? == "foo\n")
    );
    let mut o_bad_z: Options = (argv_opts(&(["foo\\Z".to_owned()])))?;
    let mut o_bad_y: Options = (argv_opts(&(["\\yfoo".to_owned()])))?;
    let mut o_bad_yy: Options = (argv_opts(&(["\\Yfoo".to_owned()])))?;
    assert!(match (|| -> Result<_, rx_Refused> {
        Ok({
            let _ = (Engine_new(&(o_bad_z)))?;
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
            let _ = (Engine_new(&(o_bad_y)))?;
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
            let _ = (Engine_new(&(o_bad_yy)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(rx_Refused { .. }) => {
            true
        }
    });
    Ok(())
}

// apps/bgrep/output_tests.blood:733
/// torture-test fixes: UTF-8 escape_regex, leftmost-first, empty alt, -M terminator, color merge, EOF empty-step, CLI validation
#[test]
fn test_output_tests_733() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "café\nfoo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-x".to_owned(),
                    "café".to_owned()
                ])
            ))?)
        ))? == "café\n")
    );
    assert!(
        ((whole_out(
            "café.1\ncaféX1\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-x".to_owned(),
                    "café.1".to_owned()
                ])
            ))?)
        ))? == "café.1\n")
    );
    assert!(
        ((whole_out(
            "café\nbar\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-e".to_owned(),
                    "café".to_owned(),
                    "-e".to_owned(),
                    "bar".to_owned(),
                    "-r".to_owned(),
                    "X".to_owned()
                ])
            ))?)
        ))? == "X\nX\n")
    );
    assert!(
        ((whole_out(
            "foo bar foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "foo|foo bar".to_owned()
                ])
            ))?)
        ))? == "foo\nfoo\n")
    );
    assert!(
        ((whole_out(
            "foo bar foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "foo bar|foo".to_owned()
                ])
            ))?)
        ))? == "foo bar\nfoo\n")
    );
    assert!(
        ((whole_out(
            "foo bar baz\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "foo|foo bar|baz|qux|quux|zap".to_owned()
                ])
            ))?)
        ))? == "foo\nbaz\n")
    );
    assert!(
        ((whole_out(
            "foo bar foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-o".to_owned(),
                    "-e".to_owned(),
                    "foo".to_owned(),
                    "-e".to_owned(),
                    "foo bar".to_owned()
                ])
            ))?)
        ))? == "foo\nfoo\n")
    );
    assert!(
        ((whole_out(
            "afoob\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-o".to_owned(),
                    "-e".to_owned(),
                    "foo".to_owned(),
                    "-e".to_owned(),
                    "".to_owned(),
                    "-e".to_owned(),
                    "b".to_owned()
                ])
            ))?)
        ))? == "\nfoo\n\n")
    );
    assert!(
        ((whole_out(
            "afoob\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-o".to_owned(),
                    "-e".to_owned(),
                    "b".to_owned(),
                    "-e".to_owned(),
                    "".to_owned(),
                    "-e".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "\n\n\n\nb\n")
    );
    assert!(
        ((whole_out(
            "afoob",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-o".to_owned(),
                    "-e".to_owned(),
                    "foo".to_owned(),
                    "-e".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "\nfoo\n")
    );
    assert!(
        ((whole_out(
            "foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-o".to_owned(),
                    "-w".to_owned(),
                    "-e".to_owned(),
                    "".to_owned(),
                    "-e".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "foo\n")
    );
    assert!(
        ((whole_out(
            "12345\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "5".to_owned(),
                    "1".to_owned()
                ])
            ))?)
        ))? == "[Omitted long matching line]\n")
    );
    assert!(
        ((whole_out(
            "12345\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "6".to_owned(),
                    "1".to_owned()
                ])
            ))?)
        ))? == "12345\n")
    );
    assert!(
        ((whole_out(
            "12345",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "5".to_owned(),
                    "1".to_owned()
                ])
            ))?)
        ))? == "12345\n")
    );
    assert!(
        ((whole_out(
            "12345\r\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "6".to_owned(),
                    "1".to_owned()
                ])
            ))?)
        ))? == "[Omitted long matching line]\n")
    );
    assert!(
        ((whole_out(
            "12345\r\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "7".to_owned(),
                    "1".to_owned()
                ])
            ))?)
        ))? == "12345\r\n")
    );
    assert!(
        ((whole_out(
            "12345\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "5".to_owned(),
                    "-r".to_owned(),
                    "12345".to_owned(),
                    "12345".to_owned()
                ])
            ))?)
        ))? == "[Omitted long line with 1 matches]\n")
    );
    assert!(
        ((whole_out(
            "12345\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "6".to_owned(),
                    "-r".to_owned(),
                    "12345".to_owned(),
                    "12345".to_owned()
                ])
            ))?)
        ))? == "12345\n")
    );
    let mut big_line: Bytes = Vec::<u8>::with_capacity(4200);
    for _i in 0..4000 {
        (big_line).push(97u8);
    }
    (big_line).extend_from_slice(("FOO_123NEEDLEbarXNEEDLENEEDLEz\n").as_bytes());
    let mut big_str: String = (utf8(&(big_line)))?;
    assert!(
        ((whole_out(
            &(big_str),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "[A-Z0-9_]+NEEDLE".to_owned()
                ])
            ))?)
        ))? == "FOO_123NEEDLE\nXNEEDLENEEDLE\n")
    );
    assert!(
        ((whole_out_color(
            "quxqux\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "qux".to_owned()])))?),
            true
        ))? == format!("{}quxqux{}\n", ANSI_MATCH, ANSI_RESET))
    );
    assert!(
        ((whole_out_color(
            "quxqux\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-r".to_owned(),
                    "XY".to_owned(),
                    "qux".to_owned()
                ])
            ))?),
            true
        ))? == format!("{}XYXY{}\n", ANSI_MATCH, ANSI_RESET))
    );
    assert!(
        ((whole_out(
            "abc",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "\n\n\n")
    );
    assert!(
        ((whole_out(
            "abc\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "\n\n\n\n")
    );
    assert!(
        ((whole_out(
            "abc",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "a*".to_owned()
                ])
            ))?)
        ))? == "a\n\n")
    );
    assert!(
        ((whole_out(
            "abc",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "$".to_owned()
                ])
            ))?)
        ))? == "abc\n")
    );
    assert!(
        ((whole_out(
            "abc\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "$".to_owned()
                ])
            ))?)
        ))? == "\n")
    );
    assert!(
        ((whole_out(
            "abc",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "--count-matches".to_owned(),
                    "$".to_owned()
                ])
            ))?)
        ))? == "1\n")
    );
    assert!(
        ((whole_out(
            "abc",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-r".to_owned(),
                    "X".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "XaXbXc\n")
    );
    assert!(match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(
                &([
                    "-j".to_owned(),
                    "99999999999999999999".to_owned(),
                    "a".to_owned(),
                ]),
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => {
            true
        }
        Err(Fault::Help) => {
            false
        }
        Err(Fault::Version) => {
            false
        }
        Err(Fault::TypeList) => {
            false
        }
    });
    assert!(match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["--colors=".to_owned(), "a".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => {
            true
        }
        Err(Fault::Help) => {
            false
        }
        Err(Fault::Version) => {
            false
        }
        Err(Fault::TypeList) => {
            false
        }
    });
    assert!(match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["--colors".to_owned(), "".to_owned(), "a".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => {
            true
        }
        Err(Fault::Help) => {
            false
        }
        Err(Fault::Version) => {
            false
        }
        Err(Fault::TypeList) => {
            false
        }
    });
    assert!(match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["-g".to_owned(), "[z-a]".to_owned(), "a".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => {
            true
        }
        Err(Fault::Help) => {
            false
        }
        Err(Fault::Version) => {
            false
        }
        Err(Fault::TypeList) => {
            false
        }
    });
    assert!(match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["-g".to_owned(), "[unclosed".to_owned(), "a".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => {
            true
        }
        Err(Fault::Help) => {
            false
        }
        Err(Fault::Version) => {
            false
        }
        Err(Fault::TypeList) => {
            false
        }
    });
    assert!(match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["-g".to_owned(), "{a,b".to_owned(), "a".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => {
            true
        }
        Err(Fault::Help) => {
            false
        }
        Err(Fault::Version) => {
            false
        }
        Err(Fault::TypeList) => {
            false
        }
    });
    assert!(match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["-g".to_owned(), "a,b}".to_owned(), "a".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => {
            true
        }
        Err(Fault::Help) => {
            false
        }
        Err(Fault::Version) => {
            false
        }
        Err(Fault::TypeList) => {
            false
        }
    });
    assert!(match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["-g".to_owned(), "foo\\".to_owned(), "a".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => {
            true
        }
        Err(Fault::Help) => {
            false
        }
        Err(Fault::Version) => {
            false
        }
        Err(Fault::TypeList) => {
            false
        }
    });
    assert!(
        ((((argv_opts(
            &([
                "-g".to_owned(),
                "[]a]".to_owned(),
                "-g".to_owned(),
                "[a-]".to_owned(),
                "-g".to_owned(),
                "[-a]".to_owned(),
                "-g".to_owned(),
                "".to_owned(),
                "a".to_owned()
            ])
        ))?)
        .globs)
            .len()
            == 4)
    );
    assert!((fmt_errno_msg(("/x").as_bytes(), sys::EACCES)).starts_with("bgrep: /x: "));
    assert!(!((fmt_errno_msg(("/x").as_bytes(), sys::EACCES)).contains("errno ")));
    assert!((HELP_TEXT).contains("never, always, auto, or ansi"));
    assert!((HELP_TEXT).contains("-uuu binary"));
    Ok(())
}

// apps/bgrep/output_tests.blood:794
/// regression: -t/--type, -T/--type-not, --type-list, and streaming -v invert parity
#[test]
fn test_output_tests_794() -> Result<(), TestError> {
    let mut tl_err: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["--type-list".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::TypeList) => true,
        Err(Fault::Help) => false,
        Err(Fault::Version) => false,
        Err(Fault::Usage { .. }) => false,
    };
    assert!(tl_err);
    let mut tl: String = format_type_list();
    assert!(
        (((tl).contains("blood: *.blood") && (tl).contains("rust: *.rs"))
            && (tl).contains("ts: *.cts, *.mts, *.ts, *.tsx"))
    );
    let mut bad_t: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(
                &([
                    "-t".to_owned(),
                    "not_a_real_type_xyz".to_owned(),
                    "foo".to_owned(),
                ]),
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help) => false,
        Err(Fault::Version) => false,
        Err(Fault::TypeList) => false,
    };
    assert!(bad_t);
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_types".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_write(
                &(std_path_join(&(root), "a.rs")),
                &(("HIT\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "b.blood")),
                &(("HIT\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "c.py")),
                &(("HIT\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "d.h")),
                &(("HIT\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "e.c")),
                &(("HIT\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "Dockerfile.dev")),
                &(("HIT\n").as_bytes().to_vec()),
            ))?;
            let (m1, _, _, o1) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "-t".to_owned(),
                        "rs".to_owned(),
                        "-tblood".to_owned(),
                        "HIT".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!(
                (((m1 && (o1).contains("a.rs")) && (o1).contains("b.blood"))
                    && !((o1).contains("c.py")))
            );
            let (m2, _, _, o2) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "--type=c".to_owned(),
                        "--type-not=h".to_owned(),
                        "HIT".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!(((m2 && (o2).contains("e.c")) && !((o2).contains("d.h"))));
            let (m3, _, _, o3) = (run_par_dir(
                &(root),
                &((argv_opts(
                    &([
                        "-tdocker".to_owned(),
                        "--sort=none".to_owned(),
                        "HIT".to_owned(),
                    ]),
                ))?),
                false,
                2,
            ))?;
            assert!(((m3 && (o3).contains("Dockerfile.dev")) && !((o3).contains("a.rs"))));
        }
    };
    let mut big_v: Bytes = Vec::<u8>::new();
    for i in 0..40 {
        if ((i % 5) == 0) {
            (big_v).extend_from_slice(("plain_row_without_mark_").as_bytes());
            (big_v).push_u64(i);
            (big_v).push(10u8);
        } else if ((i % 5) == 1) {
            (big_v).extend_from_slice(("UPPER_E_ROW_").as_bytes());
            (big_v).push_u64(i);
            (big_v).push(10u8);
        } else {
            (big_v).extend_from_slice(("contains_e_here_padding_0123456789_").as_bytes());
            (big_v).push_u64(i);
            (big_v).push(10u8);
        };
    }
    (big_v).extend_from_slice(("tail_no_nl").as_bytes());
    let mut bv: &[u8] = (big_v).as_slice();
    let mut ov1: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-v".to_owned(),
            "e".to_owned(),
        ]),
    ))?;
    assert!(((count_block(bv, &(ov1), &((Engine_new(&(ov1)))?), None))? == 17));
    let (hh1, out1) = (scan_human_block(
        bv,
        ("x").as_bytes(),
        1,
        &(ov1),
        &((Engine_new(&(ov1)))?),
        None,
        Vec::<u8>::new(),
    ))?;
    assert!(
        ((hh1.matched_lines == 17)
            && std_text_contains(&((utf8(&(out1)))?), "tail_no_nl\n".to_owned()))
    );
    let mut ovi: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-n".to_owned(),
            "-i".to_owned(),
            "-v".to_owned(),
            "-m3".to_owned(),
            "e".to_owned(),
        ]),
    ))?;
    let (hhi, outi) = (scan_human_block(
        bv,
        ("x").as_bytes(),
        1,
        &(ovi),
        &((Engine_new(&(ovi)))?),
        Some(3),
        Vec::<u8>::new(),
    ))?;
    assert!(
        ((hhi.matched_lines == 3)
            && ((utf8(&(outi)))?
                == "1:plain_row_without_mark_0\n6:plain_row_without_mark_5\n11:plain_row_without_mark_10\n"))
    );
    let mut ovm: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "contains_e".to_owned(),
        ]),
    ))?;
    let (hhm, _) = (scan_human_block(
        bv,
        ("x").as_bytes(),
        1,
        &(ovm),
        &((Engine_new(&(ovm)))?),
        None,
        Vec::<u8>::new(),
    ))?;
    assert!((hhm.matched_lines == 17));
    Ok(())
}

// apps/bgrep/output_tests.blood:865
/// final crush parity: (?i) literal fold, -A/-B vs -C, -m 0 --json, --json -N, -x ^foo, -w empty, -M count, -v ctx, -I --heading
#[test]
fn test_output_tests_865() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "FOO\nbar\nfoo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-v".to_owned(),
                    "(?i)foo".to_owned()
                ])
            ))?)
        ))? == "bar\n")
    );
    assert!(
        ((whole_out(
            "FOO\nbar\nfoo\n",
            &((argv_opts(&(["-I".to_owned(), "-c".to_owned(), "(?i)foo".to_owned()])))?)
        ))? == "2\n")
    );
    let mut o_ci: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-v".to_owned(),
            "(?i)foo".to_owned(),
        ]),
    ))?;
    let mut d_ci: Vec<u8> = text("FOO\nbar\nfoo\n");
    assert!(
        ((count_block(
            &((d_ci).as_slice()),
            &(o_ci),
            &((Engine_new(&(o_ci)))?),
            None
        ))? == 1)
    );
    let mut c_before: Options = (argv_opts(
        &([
            "-C".to_owned(),
            "3".to_owned(),
            "-A".to_owned(),
            "1".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(((c_before.before == 3) && (c_before.after == 1)));
    let mut c_after: Options = (argv_opts(
        &([
            "-A".to_owned(),
            "1".to_owned(),
            "-C".to_owned(),
            "3".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(((c_after.before == 3) && (c_after.after == 1)));
    let mut b_after: Options = (argv_opts(
        &([
            "-B".to_owned(),
            "0".to_owned(),
            "-C".to_owned(),
            "2".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(((b_after.before == 0) && (b_after.after == 2)));
    let mut j_def: String = (whole_out(
        "foo\n",
        &((argv_opts(&(["--json".to_owned(), "foo".to_owned()])))?),
    ))?;
    assert!((j_def).contains("\"line_number\":1"));
    let mut j_no_ln: String = (whole_out(
        "foo\n",
        &((argv_opts(&(["--json".to_owned(), "-N".to_owned(), "foo".to_owned()])))?),
    ))?;
    assert!((j_no_ln).contains("\"line_number\":null"));
    assert!(
        ((whole_out(
            "foo\nfoobar\nbar\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-x".to_owned(),
                    "^foo".to_owned()
                ])
            ))?)
        ))? == "foo\n")
    );
    assert!(
        ((whole_out(
            "foo\nfoobar\nbar\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-x".to_owned(),
                    "-e".to_owned(),
                    "^foo$".to_owned(),
                    "-e".to_owned(),
                    "bar$".to_owned()
                ])
            ))?)
        ))? == "foo\nbar\n")
    );
    let mut o_we: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-c".to_owned(),
            "-w".to_owned(),
            "".to_owned(),
        ]),
    ))?;
    let mut e_we: Engine = (Engine_new(&(o_we)))?;
    let mut d_we0: Vec<u8> = text("a b\n");
    let mut d_we1: Vec<u8> = text("a  b\n");
    assert!(((count_block(&((d_we0).as_slice()), &(o_we), &(e_we), None))? == 0));
    assert!(((count_block(&((d_we1).as_slice()), &(o_we), &(e_we), None))? == 1));
    assert!(
        ((whole_out(
            "foo foo foo foo foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "10".to_owned(),
                    "--column".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "1:[Omitted long line with 5 matches]\n")
    );
    assert!(
        ((whole_out(
            "foo foo foo foo foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "10".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "[Omitted long matching line]\n")
    );
    assert!(
        ((whole_out(
            "hello world\nfoo bar baz bar\nline3\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-v".to_owned(),
                    "-o".to_owned(),
                    "-C".to_owned(),
                    "1".to_owned(),
                    "bar".to_owned()
                ])
            ))?)
        ))? == "hello world\nbar\nbar\nline3\n")
    );
    assert!(
        ((whole_out(
            "hello world\nfoo bar baz\nline3\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-v".to_owned(),
                    "-r".to_owned(),
                    "[$0]".to_owned(),
                    "-C".to_owned(),
                    "1".to_owned(),
                    "bar".to_owned()
                ])
            ))?)
        ))? == "hello world\nfoo [bar] baz\nline3\n")
    );
    assert!(
        ((whole_out(
            "hello world\nfoo bar baz\nline3\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-v".to_owned(),
                    "--column".to_owned(),
                    "-C".to_owned(),
                    "1".to_owned(),
                    "bar".to_owned()
                ])
            ))?)
        ))? == "1:hello world\n2-5-foo bar baz\n3:line3\n")
    );
    let mut j_vc: String = (whole_out(
        "hello world\nfoo bar baz\nline3\n",
        &((argv_opts(
            &([
                "--json".to_owned(),
                "-v".to_owned(),
                "-C".to_owned(),
                "1".to_owned(),
                "bar".to_owned(),
            ]),
        ))?),
    ))?;
    assert!(((j_vc).contains("\"type\":\"context\"") && (j_vc).contains("\"text\":\"bar\"")));
    let mut o_ih: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "--heading".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    let mut e_ih: Engine = (Engine_new(&(o_ih)))?;
    let mut s_ih: Shape = file_shape(&(o_ih));
    let mut sink_ih: Bytes = Vec::<u8>::new();
    let mut ctx_ih: Ctx = Ctx_new(0, 0);
    let mut f1: Vec<u8> = text("foo 1\n");
    let mut f2: Vec<u8> = text("foo 2\n");
    let _ = (search_slice(
        ("a.txt").as_bytes(),
        &(o_ih),
        &(e_ih),
        false,
        &((f1).as_slice()),
        BinaryCheck::Checked,
        &mut (sink_ih),
        &mut (ctx_ih),
        &(make_paint(("a.txt").as_bytes(), &(o_ih), false, s_ih)),
        s_ih,
    ))?;
    let _ = (search_slice(
        ("b.txt").as_bytes(),
        &(o_ih),
        &(e_ih),
        false,
        &((f2).as_slice()),
        BinaryCheck::Checked,
        &mut (sink_ih),
        &mut (ctx_ih),
        &(make_paint(("b.txt").as_bytes(), &(o_ih), false, s_ih)),
        s_ih,
    ))?;
    assert!(((utf8(&(sink_ih)))? == "foo 1\n\nfoo 2\n"));
    Ok(())
}

// apps/bgrep/output_tests.blood:923
/// drop-in parity: --vimgrep, --passthru, --crlf, --stats, and --max-filesize CLI
#[test]
fn test_output_tests_923() -> Result<(), TestError> {
    let mut o_vg: Options = (argv_opts(&(["--vimgrep".to_owned(), "foo".to_owned()])))?;
    apply_output_defaults(
        &mut (o_vg),
        OutputEnv {
            stdout_tty: true,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(
        ((((o_vg.vimgrep && o_vg.line_number) && o_vg.column) && !(o_vg.heading))
            && o_vg.with_filename)
    );
    assert!(
        ((whole_out("foo bar foo\nno match\nfoo\n", &(o_vg)))?
            == "a.txt:1:1:foo bar foo\na.txt:1:9:foo bar foo\na.txt:3:1:foo\n")
    );
    let mut o_vg_r: Options = (argv_opts(
        &([
            "--vimgrep".to_owned(),
            "-r".to_owned(),
            "XX".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (o_vg_r),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(
        ((whole_out("foo bar foo\n", &(o_vg_r)))? == "a.txt:1:1:XX bar XX\na.txt:1:8:XX bar XX\n")
    );
    let mut o_vg_c: Options = (argv_opts(
        &([
            "--vimgrep".to_owned(),
            "-C".to_owned(),
            "1".to_owned(),
            "baz".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (o_vg_c),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(
        ((whole_out("one\nbaz\ntwo\n", &(o_vg_c)))? == "a.txt-1-one\na.txt:2:1:baz\na.txt-3-two\n")
    );
    let mut o_pt: Options =
        (argv_opts(&(["--passthru".to_owned(), "-n".to_owned(), "foo".to_owned()])))?;
    assert!(
        ((whole_out("a\nfoo\nb\nfoo\nc\n", &(o_pt)))?
            == "a.txt-1-a\na.txt:2:foo\na.txt-3-b\na.txt:4:foo\na.txt-5-c\n")
    );
    let mut o_pt_m: Options = (argv_opts(
        &([
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(
        ((whole_out("a\nfoo\nb\nfoo\n", &(o_pt_m)))?
            == "a.txt-1-a\na.txt:2:foo\na.txt-3-b\na.txt-4-foo\n")
    );
    let mut o_pt_v: Options = (argv_opts(
        &([
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("a\nfoo\nb\n", &(o_pt_v)))? == "a.txt:1:a\na.txt-2-foo\na.txt:3:b\n"));
    let mut crlf_data: String = "alpha\r\nbeta\r\ngamma\r\n".to_owned();
    let mut o_no_crlf: Options =
        (argv_opts(&(["-I".to_owned(), "-N".to_owned(), "beta$".to_owned()])))?;
    assert!(((whole_out(&(crlf_data), &(o_no_crlf)))? == ""));
    let mut o_crlf: Options = (argv_opts(
        &([
            "--crlf".to_owned(),
            "-I".to_owned(),
            "-N".to_owned(),
            "beta$".to_owned(),
        ]),
    ))?;
    assert!(((whole_out(&(crlf_data), &(o_crlf)))? == "beta\r\n"));
    let mut o_crlf_x: Options = (argv_opts(
        &([
            "--crlf".to_owned(),
            "-I".to_owned(),
            "-N".to_owned(),
            "-x".to_owned(),
            "-F".to_owned(),
            "beta".to_owned(),
        ]),
    ))?;
    assert!(((whole_out(&(crlf_data), &(o_crlf_x)))? == "beta\r\n"));
    let mut o_crlf_c: Options = (argv_opts(
        &([
            "--crlf".to_owned(),
            "-I".to_owned(),
            "-c".to_owned(),
            "a$".to_owned(),
        ]),
    ))?;
    assert!(((whole_out(&(crlf_data), &(o_crlf_c)))? == "3\r\n"));
    let mut o_crlf_o: Options = (argv_opts(
        &([
            "--crlf".to_owned(),
            "-I".to_owned(),
            "-N".to_owned(),
            "-o".to_owned(),
            "beta$".to_owned(),
        ]),
    ))?;
    assert!(((whole_out(&(crlf_data), &(o_crlf_o)))? == "beta\r\n"));
    let mut o_crlf_v: Options = (argv_opts(
        &([
            "--crlf".to_owned(),
            "-I".to_owned(),
            "-N".to_owned(),
            "-v".to_owned(),
            "beta$".to_owned(),
        ]),
    ))?;
    assert!(((whole_out(&(crlf_data), &(o_crlf_v)))? == "alpha\r\ngamma\r\n"));
    let mut o_crlf_pt: Options = (argv_opts(
        &([
            "--crlf".to_owned(),
            "-I".to_owned(),
            "-N".to_owned(),
            "--passthru".to_owned(),
            "beta$".to_owned(),
        ]),
    ))?;
    assert!(((whole_out(&(crlf_data), &(o_crlf_pt)))? == "alpha\r\nbeta\r\ngamma\r\n"));
    let mut s_out: Bytes = Vec::<u8>::new();
    push_human_stats(
        &mut (s_out),
        Totals {
            searches: 2,
            matched_files: 1,
            bytes: 120,
            lines: 3,
            matches: 5,
            bytes_printed: 42,
            elapsed_ns: 1_234_567,
        },
        2_000_000,
    );
    let mut stxt: String = (utf8(&(s_out)))?;
    assert!(
        (stxt
            == "\n5 matches\n3 matched lines\n1 files contained matches\n2 files searched\n42 bytes printed\n120 bytes searched\n0.001235 seconds spent searching\n0.002000 seconds total\n")
    );
    let mut o_mf1: Options = (argv_opts(
        &([
            "--max-filesize".to_owned(),
            "512".to_owned(),
            "x".to_owned(),
        ]),
    ))?;
    assert!(matches!(o_mf1.max_filesize, Some(512usize)));
    let mut o_mfk: Options = (argv_opts(&(["--max-filesize=2k".to_owned(), "x".to_owned()])))?;
    assert!(matches!(o_mfk.max_filesize, Some(2048usize)));
    let mut o_mfm: Options =
        (argv_opts(&(["--max-filesize".to_owned(), "1M".to_owned(), "x".to_owned()])))?;
    assert!(matches!(o_mfm.max_filesize, Some(1048576usize)));
    let mut o_mfg: Options =
        (argv_opts(&(["--max-filesize".to_owned(), "1g".to_owned(), "x".to_owned()])))?;
    assert!(matches!(o_mfg.max_filesize, Some(1073741824usize)));
    assert!(
        (matches!(
            (parse_argv(
                &([
                    "--max-filesize".to_owned(),
                    "bad".to_owned(),
                    "x".to_owned()
                ])
            )),
            Err(_)
        ))
    );
    assert!(
        (matches!(
            (parse_argv(&(["-d".to_owned(), "nope".to_owned(), "x".to_owned()]))),
            Err(_)
        ))
    );
    Ok(())
}

// apps/bgrep/output_tests.blood:979
/// P1-1, P1-3, P1-6, P1-8, and Torture #8: CRLF preservation, PWD -g prefix, vimgrep -b -r, -v ctx, and --color always
#[test]
fn test_output_tests_979() -> Result<(), TestError> {
    let mut d: String = "alpha\r\nbeta\r\ngamma\r\n".to_owned();
    assert!(
        ((whole_out(
            &(d),
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-r".to_owned(),
                    "XX".to_owned(),
                    "beta$".to_owned()
                ])
            ))?)
        ))? == "XX\r\n")
    );
    assert!(
        ((whole_out(
            &(d),
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "-r".to_owned(),
                    "XX".to_owned(),
                    "beta$".to_owned()
                ])
            ))?)
        ))? == "XX\r\n")
    );
    assert!(
        ((whole_out_color(
            &(d),
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "--color".to_owned(),
                    "always".to_owned(),
                    "beta$".to_owned()
                ])
            ))?),
            true
        ))? == "\x1b[0m\x1b[1m\x1b[31mbeta\x1b[0m\r\n")
    );
    assert!(
        ((whole_out_color(
            &(d),
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "--color".to_owned(),
                    "always".to_owned(),
                    "-r".to_owned(),
                    "XX".to_owned(),
                    "beta$".to_owned()
                ])
            ))?),
            true
        ))? == "\x1b[0m\x1b[1m\x1b[31mXX\x1b[0m\r\n")
    );
    assert!(
        ((whole_out(
            &(d),
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-C".to_owned(),
                    "1".to_owned(),
                    "beta$".to_owned()
                ])
            ))?)
        ))? == "alpha\r\nbeta\r\ngamma\r\n")
    );
    assert!(
        ((whole_out(
            "hit\r\na\r\nb\r\nc\r\nhit\r\n",
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-C".to_owned(),
                    "1".to_owned(),
                    "hit$".to_owned()
                ])
            ))?)
        ))? == "hit\r\na\r\n--\r\nc\r\nhit\r\n")
    );
    assert!(
        ((whole_out(
            "beta",
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "beta$".to_owned()
                ])
            ))?)
        ))? == "beta\r\n")
    );
    assert!(
        ((whole_out(
            "beta\r\n",
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "5".to_owned(),
                    "beta".to_owned()
                ])
            ))?)
        ))? == "[Omitted long matching line]\r\n")
    );
    assert!(
        ((whole_out(
            "beta\r\n",
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-M".to_owned(),
                    "6".to_owned(),
                    "beta".to_owned()
                ])
            ))?)
        ))? == "beta\r\n")
    );
    let mut o_vcrlf: Options = (argv_opts(
        &([
            "--crlf".to_owned(),
            "--vimgrep".to_owned(),
            "-r".to_owned(),
            "XX".to_owned(),
            "beta$".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (o_vcrlf),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(((whole_out(&(d), &(o_vcrlf)))? == "a.txt:2:1:XX\r\n"));
    assert!((glob_prefix_with_cwd("/work/repo/apps/bgrep/", "/work/repo") == "apps/bgrep"));
    assert!((glob_prefix_with_cwd("/work/repo/", "/work/repo") == ""));
    assert!(
        (glob_prefix_with_cwd("/other/dir/apps/bgrep/", "/work/repo") == "/other/dir/apps/bgrep")
    );
    assert!((glob_prefix_with_cwd("././apps/bgrep/", "") == "apps/bgrep"));
    let mut gp_under: String = make_glob_parent(
        &(glob_prefix_with_cwd("/work/repo/apps/bgrep/", "/work/repo")),
        ("").as_bytes(),
    );
    let mut gs1: walk_EntryScratch = walk_EntryScratch_new();
    let mut o_g1: Options = (argv_opts(
        &([
            "-g".to_owned(),
            "apps/bgrep/cli.blood".to_owned(),
            "x".to_owned(),
        ]),
    ))?;
    assert!(walk_allowed_entry(
        &((o_g1.globs).as_slice()),
        (gp_under).as_bytes(),
        ("cli.blood").as_bytes(),
        walk_EntryKind::File,
        &mut (gs1)
    ));
    let mut o_g2: Options =
        (argv_opts(&(["-g".to_owned(), "/cli.blood".to_owned(), "x".to_owned()])))?;
    walk_EntryScratch_reset(&mut (gs1));
    assert!(
        !(walk_allowed_entry(
            &((o_g2.globs).as_slice()),
            (gp_under).as_bytes(),
            ("cli.blood").as_bytes(),
            walk_EntryKind::File,
            &mut (gs1)
        ))
    );
    let mut o_vbr: Options = (argv_opts(
        &([
            "--vimgrep".to_owned(),
            "-b".to_owned(),
            "-r".to_owned(),
            "X".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (o_vbr),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(
        ((whole_out("ééfoo bar foo\n", &(o_vbr)))?
            == "a.txt:1:5:4:ééX bar X\na.txt:1:11:10:ééX bar X\n")
    );
    let mut o_vpike: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-v".to_owned(),
            "-C".to_owned(),
            "1".to_owned(),
            "-r".to_owned(),
            "XXX".to_owned(),
            "-e".to_owned(),
            "foo".to_owned(),
            "-e".to_owned(),
            "foobar".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("keep1\nfoobar\nkeep2\n", &(o_vpike)))? == "keep1\nXXXbar\nkeep2\n"));
    let mut o_vc: Options = (argv_opts(
        &([
            "--crlf".to_owned(),
            "-I".to_owned(),
            "-N".to_owned(),
            "-v".to_owned(),
            "-C".to_owned(),
            "1".to_owned(),
            "-r".to_owned(),
            "XXX".to_owned(),
            "bar$".to_owned(),
        ]),
    ))?;
    assert!(
        ((whole_out("keep1\r\nfoo bar\r\nkeep2\r\n", &(o_vc)))? == "keep1\r\nfoo XXX\r\nkeep2\r\n")
    );
    let mut mp: String = "\x1b[0m\x1b[35ma.txt\x1b[0m".to_owned();
    assert!(
        ((whole_out_color(
            "foo bar foo\n",
            &((argv_opts(
                &([
                    "--color".to_owned(),
                    "always".to_owned(),
                    "-H".to_owned(),
                    "-c".to_owned(),
                    "foo".to_owned()
                ])
            ))?),
            true
        ))? == format!("{}:1\n", mp))
    );
    assert!(
        ((whole_out_color(
            "foo bar foo\n",
            &((argv_opts(
                &([
                    "--color".to_owned(),
                    "always".to_owned(),
                    "-H".to_owned(),
                    "--count-matches".to_owned(),
                    "foo".to_owned()
                ])
            ))?),
            true
        ))? == format!("{}:2\n", mp))
    );
    assert!(
        ((whole_out_color(
            "foo bar foo\n",
            &((argv_opts(
                &([
                    "--color".to_owned(),
                    "always".to_owned(),
                    "-l".to_owned(),
                    "foo".to_owned()
                ])
            ))?),
            true
        ))? == format!("{}\n", mp))
    );
    assert!(
        ((whole_out_color(
            "baz\n",
            &((argv_opts(
                &([
                    "--color".to_owned(),
                    "always".to_owned(),
                    "--files-without-match".to_owned(),
                    "foo".to_owned()
                ])
            ))?),
            true
        ))? == format!("{}\n", mp))
    );
    let mut fp_out: Bytes = Vec::<u8>::new();
    push_path(
        &mut (fp_out),
        ("a.txt").as_bytes(),
        &((argv_opts(&(["--files".to_owned()])))?),
        true,
    );
    assert!(((utf8(&(fp_out)))? == format!("{}\n", mp)));
    let mut o_vc1: Options = (argv_opts(
        &([
            "--color".to_owned(),
            "always".to_owned(),
            "--vimgrep".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (o_vc1),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(
        ((whole_out_color("foo bar foo\n", &(o_vc1), true))?
            == format!(
                "{}:\x1b[0m\x1b[32m1\x1b[0m:\x1b[0m1\x1b[0m:\x1b[0m\x1b[1m\x1b[31mfoo\x1b[0m bar foo\n{}:\x1b[0m\x1b[32m1\x1b[0m:\x1b[0m9\x1b[0m:foo bar \x1b[0m\x1b[1m\x1b[31mfoo\x1b[0m\n",
                mp, mp
            ))
    );
    let mut o_vcr: Options = (argv_opts(
        &([
            "--color".to_owned(),
            "always".to_owned(),
            "--vimgrep".to_owned(),
            "-r".to_owned(),
            "XX".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (o_vcr),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(
        ((whole_out_color("foo bar foo\n", &(o_vcr), true))?
            == format!(
                "{}:\x1b[0m\x1b[32m1\x1b[0m:\x1b[0m1\x1b[0m:\x1b[0m\x1b[1m\x1b[31mXX\x1b[0m bar XX\n{}:\x1b[0m\x1b[32m1\x1b[0m:\x1b[0m8\x1b[0m:XX bar \x1b[0m\x1b[1m\x1b[31mXX\x1b[0m\n",
                mp, mp
            ))
    );
    Ok(())
}

// apps/bgrep/output_tests.blood:1039
/// help advertises -., short-flag parsing accepts -. alone, and --help heads with 0.1.6
#[test]
fn test_output_tests_1039() -> Result<(), TestError> {
    assert!((VERSION_TEXT == format!("bgrep {}", VERSION_TRIPLE)));
    assert!((help_text()).starts_with(&(format!("{}\n", VERSION_TEXT))));
    assert!((HELP_TEXT).contains("\n  -., --hidden"));
    assert!(!((HELP_TEXT).contains("-.  --hidden")));
    assert!(((argv_opts(&(["-.".to_owned(), "pat".to_owned()])))?).hidden);
    assert!(
        (((argv_opts(&(["-a.".to_owned(), "pat".to_owned()])))?).text
            && ((argv_opts(&(["-a.".to_owned(), "pat".to_owned()])))?).hidden)
    );
    assert!(
        (usage_msg(&(vec!["-.,".to_owned(), "pat".to_owned()])))
            .starts_with("bgrep: unrecognized flag")
    );
    Ok(())
}

// apps/bgrep/output_tests.blood:1049
/// --trim trims leading ASCII whitespace on match, context, -o, and passthru lines
#[test]
fn test_output_tests_1049() -> Result<(), TestError> {
    let mut o: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "--trim".to_owned(),
            "alpha".to_owned(),
        ]),
    ))?;
    assert!(o.trim);
    assert!(
        ((whole_out("   alpha one\n\t beta two\nno indent alpha\n", &(o)))?
            == "alpha one\nno indent alpha\n")
    );
    let mut ctx: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "--trim".to_owned(),
            "-A1".to_owned(),
            "a".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("  a\n\t ctx\n  a\n", &(ctx)))? == "a\nctx\na\n"));
    let mut om: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "--trim".to_owned(),
            "-o".to_owned(),
            " alpha".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("   alpha beta\n", &(om)))? == "alpha\n"));
    let mut pass: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "--trim".to_owned(),
            "--passthru".to_owned(),
            "a".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("  a\n  other\n", &(pass)))? == "a\nother\n"));
    let mut col: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-n".to_owned(),
            "--column".to_owned(),
            "--trim".to_owned(),
            "alpha".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("   alpha\n", &(col)))? == "1:4:alpha\n"));
    Ok(())
}

// apps/bgrep/output_tests.blood:1064
/// --context-separator and --no-context-separator control only the group separator
#[test]
fn test_output_tests_1064() -> Result<(), TestError> {
    let mut def: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-A1".to_owned(),
            "a|b".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("a\nx\ny\nb\n", &(def)))? == "a\nx\n--\nb\n"));
    let mut custom: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-A1".to_owned(),
            "--context-separator=~~".to_owned(),
            "a|b".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("a\nx\ny\nb\n", &(custom)))? == "a\nx\n~~\nb\n"));
    let mut empty: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-A1".to_owned(),
            "--context-separator=".to_owned(),
            "a|b".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("a\nx\ny\nb\n", &(empty)))? == "a\nx\n\nb\n"));
    let mut none: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-A1".to_owned(),
            "--no-context-separator".to_owned(),
            "a|b".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("a\nx\ny\nb\n", &(none)))? == "a\nx\nb\n"));
    let mut back: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-A1".to_owned(),
            "--no-context-separator".to_owned(),
            "--context-separator=%%".to_owned(),
            "a|b".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("a\nx\ny\nb\n", &(back)))? == "a\nx\n%%\nb\n"));
    let mut off: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-A1".to_owned(),
            "--context-separator=%%".to_owned(),
            "--no-context-separator".to_owned(),
            "a|b".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("a\nx\ny\nb\n", &(off)))? == "a\nx\nb\n"));
    Ok(())
}

// apps/bgrep/output_tests.blood:1080
/// --trim with -r replaces against the original body, then trims the replacement output
#[test]
fn test_output_tests_1080() -> Result<(), TestError> {
    let mut caps: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "--trim".to_owned(),
            "-r".to_owned(),
            "$1".to_owned(),
            "^\\s+(\\w+)".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("   alpha beta\n", &(caps)))? == "alpha beta\n"));
    let mut lead: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "--trim".to_owned(),
            "-r".to_owned(),
            "   X".to_owned(),
            "alpha".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("   alpha one\n", &(lead)))? == "X one\n"));
    let mut maxed: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "--trim".to_owned(),
            "-r".to_owned(),
            "abcdef".to_owned(),
            "-M".to_owned(),
            "7".to_owned(),
            "alpha".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("   alpha\n", &(maxed)))? == "abcdef\n"));
    Ok(())
}

// apps/bgrep/output_tests.blood:1092
/// --trim shortens --vimgrep bodies before --max-columns and its preview
#[test]
fn test_output_tests_1092() -> Result<(), TestError> {
    let mut o_plain: Options = (argv_opts(
        &([
            "--trim".to_owned(),
            "--vimgrep".to_owned(),
            "abcdef".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (o_plain),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(((whole_out("   abcdef\n", &(o_plain)))? == "a.txt:1:4:abcdef\n"));
    let mut o_omit: Options = (argv_opts(
        &([
            "--trim".to_owned(),
            "--vimgrep".to_owned(),
            "-M".to_owned(),
            "7".to_owned(),
            "abcdef".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (o_omit),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(((whole_out("   abcdef\n", &(o_omit)))? == "a.txt:1:4:abcdef\n"));
    let mut o_prev: Options = (argv_opts(
        &([
            "--trim".to_owned(),
            "--vimgrep".to_owned(),
            "-M".to_owned(),
            "5".to_owned(),
            "--max-columns-preview".to_owned(),
            "abcdef".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (o_prev),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(((whole_out("   abcdef\n", &(o_prev)))? == "a.txt:1:4:abcde [... 0 more matches]\n"));
    Ok(())
}

// apps/bgrep/output_tests.blood:1106
/// -U -o --trim trims each multi-line segment before --max-columns
#[test]
fn test_output_tests_1106() -> Result<(), TestError> {
    let mut o: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-U".to_owned(),
            "-o".to_owned(),
            "--trim".to_owned(),
            "alpha\n +beta".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("   alpha\n   beta\n", &(o)))? == "alpha\nbeta\n"));
    let mut maxed: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-U".to_owned(),
            "-o".to_owned(),
            "--trim".to_owned(),
            "-M".to_owned(),
            "5".to_owned(),
            "alpha\n +beta".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("   alpha\n   beta\n", &(maxed)))? == "alpha\nbeta\n"));
    Ok(())
}

// apps/bgrep/output_tests.blood:1113
/// --context-separator consumes a following --no-config as its value (config scan)
#[test]
fn test_output_tests_1113() -> Result<(), TestError> {
    assert!(long_flag_takes_value(
        &(cli_spec()),
        ("--context-separator").as_bytes()
    ));
    assert!(
        !(argv_has_no_config(
            &([
                "bgrep".to_owned(),
                "--context-separator".to_owned(),
                "--no-config".to_owned(),
                "pat".to_owned()
            ])
        ))
    );
    assert!(argv_has_no_config(
        &([
            "bgrep".to_owned(),
            "--no-config".to_owned(),
            "pat".to_owned()
        ])
    ));
    let mut o: Options = (argv_opts(
        &([
            "--context-separator".to_owned(),
            "--no-config".to_owned(),
            "pat".to_owned(),
        ]),
    ))?;
    assert!(match o.context_separator.clone() {
        Some(s) => {
            (s == "--no-config")
        }
        None => {
            false
        }
    });
    Ok(())
}

// apps/bgrep/output_tests.blood:1121
/// -Uo --trim emits whitespace-only segments instead of dropping them
#[test]
fn test_output_tests_1121() -> Result<(), TestError> {
    let mut o: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-Uo".to_owned(),
            "--trim".to_owned(),
            "   ".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("   foo\n", &(o)))? == "\n"));
    assert!(((whole_out("foo\n   \nbar\n", &(o)))? == "\n"));
    let mut n: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-Uo".to_owned(),
            "--trim".to_owned(),
            "-n".to_owned(),
            "   ".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("foo\n   \nbar\n", &(n)))? == "2:\n"));
    let mut nl: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-Uo".to_owned(),
            "--trim".to_owned(),
            "\\n".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("foo\nbar\n", &(nl)))? == ""));
    Ok(())
}

// apps/bgrep/output_tests.blood:1132
/// color_on Windows TERM policy allows unset TERM on Windows TTY while still honoring TERM=dumb
#[test]
fn test_output_tests_1132() -> Result<(), TestError> {
    assert!(!(term_disables_color(&(None), 2u8)));
    assert!(term_disables_color(&(Some("dumb".to_owned())), 2u8));
    assert!(!(term_disables_color(&(Some("xterm-256color".to_owned())), 2u8)));
    assert!(term_disables_color(&(None), 0u8));
    assert!(term_disables_color(&(None), 1u8));
    assert!(term_disables_color(&(Some("dumb".to_owned())), 0u8));
    assert!(!(term_disables_color(&(Some("xterm-256color".to_owned())), 1u8)));
    assert!((t_dp_for(("./a/b.txt").as_bytes(), true, 0u8) == "a/b.txt"));
    assert!((t_dp_for((".\\a\\b.txt").as_bytes(), true, 0u8) == ".\\a\\b.txt"));
    assert!((t_dp_for((".\\a\\b.txt").as_bytes(), true, 2u8) == "a\\b.txt"));
    assert!((t_dp_for((".\\a\\b.txt").as_bytes(), false, 2u8) == ".\\a\\b.txt"));
    if (std_os_target_os() != 2u8) {
        assert!({
            let _layers = layer("std.os.Libc");
            { std_sys_enable_vt_out() }
        });
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:1153
/// regression: --crlf terminates -c, --count-matches, and -l records with CRLF
#[test]
fn test_output_tests_1153() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,EmptyEnv,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_crlf".to_owned()))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            let mut f: String = t_host_join(&(root), "c.txt");
            (std_sys_Fs_write(&(f), &(text("x\r\nneedle\r\n"))))?;
            let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut o_c: Options = (argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-c".to_owned(),
                    "--no-filename".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            let mut _hc: FileHit = (search_file(
                ((f).to_owned()).as_bytes(),
                &(o_c),
                &((Engine_new(&(o_c)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(((utf8(&(sink)))? == "1\r\n"));
            (sink).clear();
            let mut o_m: Options = (argv_opts(
                &([
                    "--crlf".to_owned(),
                    "--count-matches".to_owned(),
                    "--no-filename".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            let mut _hm: FileHit = (search_file(
                ((f).to_owned()).as_bytes(),
                &(o_m),
                &((Engine_new(&(o_m)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(((utf8(&(sink)))? == "1\r\n"));
            let (m_l, err_l, _t, out_l): (bool, bool, Totals, String) = (run_par_dir(
                &((root).to_owned()),
                &((argv_opts(&(["--crlf".to_owned(), "-l".to_owned(), "needle".to_owned()])))?),
                false,
                1,
            ))?;
            assert!(((m_l && !(err_l)) && (out_l == format!("{}\r\n", f))));
            let (m_f, err_f, _tf, out_f): (bool, bool, Totals, String) = (run_par_dir(
                &(root),
                &((argv_opts(&(["--crlf".to_owned(), "--files".to_owned()])))?),
                false,
                1,
            ))?;
            assert!(((m_f && !(err_f)) && (out_f == format!("{}\n", f))));
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:1179
/// short attached -X=VALUE strips one leading = so every rg spelled flag parses
#[test]
fn test_output_tests_1179() -> Result<(), TestError> {
    let mut o: Options = (argv_opts(
        &([
            "-e=alpha".to_owned(),
            "-g=*.txt".to_owned(),
            "-t=txt".to_owned(),
            "-T=rs".to_owned(),
            "-E=utf-8".to_owned(),
            "-r=REPL".to_owned(),
            "-f=pat.txt".to_owned(),
            "dir".to_owned(),
        ]),
    ))?;
    assert!((((o.patterns).len() == 1) && ((o.patterns)[0] == "alpha")));
    assert!((((o.globs).len() == 1) && (((o.globs)[0]).pattern == "*.txt")));
    assert!((((o.pattern_files).len() == 1) && ((o.pattern_files)[0] == "pat.txt")));
    assert!((((o.roots).len() == 1) && root_is(&(o), 0, "dir")));
    assert!(matches!(o.encoding, Encoding::Utf8));
    assert!(match o.replace.clone() {
        Some(v) => {
            (v == "REPL")
        }
        None => {
            false
        }
    });
    assert!(
        (type_filter_allows_bytes(&(o.types), ("a.txt").as_bytes())
            && !(type_filter_allows_bytes(&(o.types), ("a.rs").as_bytes())))
    );
    let mut a: Options = (argv_opts(&(["-A=1".to_owned(), "x".to_owned()])))?;
    assert!(((a.after == 1) && (a.before == 0)));
    let mut b: Options = (argv_opts(&(["-B=1".to_owned(), "x".to_owned()])))?;
    assert!(((b.before == 1) && (b.after == 0)));
    let mut c: Options = (argv_opts(&(["-C=1".to_owned(), "x".to_owned()])))?;
    assert!(((c.before == 1) && (c.after == 1)));
    let mut m: Options = (argv_opts(&(["-m=1".to_owned(), "x".to_owned()])))?;
    assert!(match m.limit {
        Some(v) => {
            (v == 1)
        }
        None => {
            false
        }
    });
    assert!((((argv_opts(&(["-j=1".to_owned(), "x".to_owned()])))?).threads == 1));
    let mut d: Options = (argv_opts(&(["-d=1".to_owned(), "x".to_owned()])))?;
    assert!(match d.max_depth {
        Some(v) => {
            (v == 1)
        }
        None => {
            false
        }
    });
    let mut cols: Options = (argv_opts(&(["-M=10".to_owned(), "x".to_owned()])))?;
    assert!(match cols.max_columns {
        Some(v) => {
            (v == 10)
        }
        None => {
            false
        }
    });
    assert!(((((argv_opts(&(["-e==lit".to_owned()])))?).patterns)[0] == "=lit"));
    assert!(((((argv_opts(&(["-e===-x".to_owned()])))?).patterns)[0] == "==-x"));
    assert!(((((argv_opts(&(["-e".to_owned(), "=lit".to_owned()])))?).patterns)[0] == "=lit"));
    let mut empty: Options = (argv_opts(&(["-e=".to_owned(), "dir".to_owned()])))?;
    assert!(
        ((((empty.patterns).len() == 1) && (((empty.patterns)[0]).len() == 0))
            && root_is(&(empty), 0, "dir"))
    );
    assert!(parse_fails(&(vec!["-m=".to_owned(), "x".to_owned()])));
    let mut dd_pat: Options =
        (argv_opts(&(["--".to_owned(), "-e=alpha".to_owned(), "file".to_owned()])))?;
    assert!(
        (((dd_pat.query == "-e=alpha") && ((dd_pat.patterns).len() == 1))
            && ((dd_pat.patterns)[0] == "-e=alpha"))
    );
    assert!((((dd_pat.roots).len() == 1) && root_is(&(dd_pat), 0, "file")));
    let mut dd_path: Options =
        (argv_opts(&(["pat".to_owned(), "--".to_owned(), "-e=alpha".to_owned()])))?;
    assert!(
        (((dd_path.query == "pat") && ((dd_path.roots).len() == 1))
            && root_is(&(dd_path), 0, "-e=alpha"))
    );
    let mut sep_pat: Options =
        (argv_opts(&(["-e".to_owned(), "-e=alpha".to_owned(), "file".to_owned()])))?;
    assert!((((sep_pat.patterns).len() == 1) && ((sep_pat.patterns)[0] == "-e=alpha")));
    assert!((((sep_pat.roots).len() == 1) && root_is(&(sep_pat), 0, "file")));
    let mut sep_glob: Options = (argv_opts(
        &([
            "-g".to_owned(),
            "-e=alpha".to_owned(),
            "pat".to_owned(),
            "file".to_owned(),
        ]),
    ))?;
    assert!((((sep_glob.globs).len() == 1) && (((sep_glob.globs)[0]).pattern == "-e=alpha")));
    assert!(
        (((sep_glob.query == "pat") && ((sep_glob.roots).len() == 1))
            && root_is(&(sep_glob), 0, "file"))
    );
    let mut long_glob: Options = (argv_opts(
        &([
            "--glob".to_owned(),
            "-e=alpha".to_owned(),
            "pat".to_owned(),
            "file".to_owned(),
        ]),
    ))?;
    assert!((((long_glob.globs).len() == 1) && (((long_glob.globs)[0]).pattern == "-e=alpha")));
    assert!((long_glob.query == "pat"));
    let mut cluster: Options = (argv_opts(&(["-ie=alpha".to_owned(), "file".to_owned()])))?;
    assert!(
        ((cluster.ignore_case && ((cluster.patterns).len() == 1))
            && ((cluster.patterns)[0] == "alpha"))
    );
    assert!((((cluster.roots).len() == 1) && root_is(&(cluster), 0, "file")));
    Ok(())
}

// apps/bgrep/output_tests.blood:1237
/// invalid UTF-8 argv in -e, positional patterns, and -r fails closed instead of lossy U+FFFD
#[test]
fn test_output_tests_1237() -> Result<(), TestError> {
    let mut e_bad: Vec<Bytes> = vec![];
    (e_bad).push(raw_str("-e"));
    (e_bad).push(raw_token("", 0xFFu8));
    assert!((argv_utf8_msg(&(e_bad))).contains("pattern given is not valid UTF-8"));
    let mut pos_bad: Vec<Bytes> = vec![];
    (pos_bad).push(raw_token("", 0xFEu8));
    assert!((argv_utf8_msg(&(pos_bad))).contains("pattern given is not valid UTF-8"));
    let mut r_bad: Vec<Bytes> = vec![];
    (r_bad).push(raw_str("-r"));
    (r_bad).push(raw_token("", 0xFDu8));
    assert!((argv_utf8_msg(&(r_bad))).contains("replacement value is not valid UTF-8"));
    let mut eq_bad: Vec<Bytes> = vec![];
    (eq_bad).push(raw_token("-e=", 0xFFu8));
    assert!((argv_utf8_msg(&(eq_bad))).contains("pattern given is not valid UTF-8"));
    let mut lr_bad: Vec<Bytes> = vec![];
    (lr_bad).push(raw_token("--regexp=", 0xFEu8));
    assert!((argv_utf8_msg(&(lr_bad))).contains("pattern given is not valid UTF-8"));
    let mut lrep_bad: Vec<Bytes> = vec![];
    (lrep_bad).push(raw_token("--replace=", 0xFDu8));
    assert!((argv_utf8_msg(&(lrep_bad))).contains("replacement value is not valid UTF-8"));
    let mut dd_bad: Vec<Bytes> = vec![];
    (dd_bad).push(raw_str("--"));
    (dd_bad).push(raw_token("", 0xFFu8));
    assert!((argv_utf8_msg(&(dd_bad))).contains("pattern given is not valid UTF-8"));
    let mut path_bad: Vec<Bytes> = vec![];
    (path_bad).push(raw_str("-e"));
    (path_bad).push(raw_str("x"));
    (path_bad).push(raw_token("dir", 0xFFu8));
    assert!((argv_utf8_msg(&(path_bad)) == "<ok>"));
    let mut f_bad: Vec<Bytes> = vec![];
    (f_bad).push(raw_str("-f"));
    (f_bad).push(raw_token("pat", 0xFFu8));
    assert!((argv_utf8_msg(&(f_bad)) == "<ok>"));
    let mut files_bad: Vec<Bytes> = vec![];
    (files_bad).push(raw_str("--files"));
    (files_bad).push(raw_token("dir", 0xFEu8));
    assert!((argv_utf8_msg(&(files_bad)) == "<ok>"));
    let mut lead_bad: Vec<Bytes> = vec![];
    let mut t_eq: Bytes = raw_str("-");
    (t_eq).push(0xFFu8);
    (t_eq).extend_from_slice(("e=").as_bytes());
    (lead_bad).push(t_eq.clone());
    assert!((argv_utf8_msg(&(lead_bad))).contains("pattern given is not valid UTF-8"));
    let mut lead_fe: Vec<Bytes> = vec![];
    let mut t_fe: Bytes = raw_str("-");
    (t_fe).push(0xFFu8);
    (t_fe).extend_from_slice(("e").as_bytes());
    (t_fe).push(0xFEu8);
    (lead_fe).push(t_fe.clone());
    assert!((argv_utf8_msg(&(lead_fe))).contains("pattern given is not valid UTF-8"));
    let mut g_then_e: Vec<Bytes> = vec![];
    (g_then_e).push(raw_str("-g"));
    (g_then_e).push(raw_str("-e"));
    (g_then_e).push(raw_token("", 0xFFu8));
    assert!((argv_utf8_msg(&(g_then_e))).contains("pattern given is not valid UTF-8"));
    let mut glob_then_files: Vec<Bytes> = vec![];
    (glob_then_files).push(raw_str("--glob"));
    (glob_then_files).push(raw_str("--files"));
    (glob_then_files).push(raw_token("", 0xFFu8));
    assert!((argv_utf8_msg(&(glob_then_files))).contains("pattern given is not valid UTF-8"));
    let mut glob_bad_value: Vec<Bytes> = vec![];
    (glob_bad_value).push(raw_str("-g"));
    (glob_bad_value).push(raw_token("", 0xFFu8));
    (glob_bad_value).push(raw_str("pat"));
    assert!((argv_utf8_msg(&(glob_bad_value)) == "<ok>"));
    Ok(())
}

// apps/bgrep/output_tests.blood:1326
pub fn cli_run_slice(
    mut args: &[String],
    mut input: &str,
    mut path: &str,
    mut single_file: bool,
) -> Result<(FileHit, String), Many> {
    Ok({
        let mut opts: Options = (argv_opts(&(args)))?;
        apply_output_defaults(
            &mut (opts),
            OutputEnv {
                stdout_tty: false,
                single_file: single_file,
                sole_stdin: false,
            },
        );
        let mut e: Engine = (Engine_new(&(opts)))?;
        let mut color: bool = matches!(opts.color, std_sys_ColorMode::Always);
        let mut shape: Shape = file_shape(&(opts));
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
        if let Shape::Context = (shape) {
            Ctx_begin_file(&mut (ctx));
        };
        let mut paint: Paint = make_paint((path).as_bytes(), &(opts), color, shape);
        let mut sink: Bytes = Vec::<u8>::new();
        let mut data: Vec<u8> = (input).as_bytes().to_vec();
        let mut hit: FileHit = (search_slice(
            (path).as_bytes(),
            &(opts),
            &(e),
            color,
            &((data).as_slice()),
            BinaryCheck::Needed,
            &mut (sink),
            &mut (ctx),
            &(paint),
            shape,
        ))?;
        (
            hit,
            String::from_utf8_lossy(&((sink).as_slice())).into_owned(),
        )
    })
}

// apps/bgrep/output_tests.blood:1343
pub fn cli_dir_list(mut root: &str, mut args: &[String]) -> Result<(bool, String), Many> {
    Ok({
        let mut opts: Options = (argv_opts(&(args)))?;
        apply_output_defaults(
            &mut (opts),
            OutputEnv {
                stdout_tty: false,
                single_file: false,
                sole_stdin: false,
            },
        );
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
            res.matched,
            String::from_utf8_lossy(&((sink).as_slice())).into_owned(),
        )
    })
}

// apps/bgrep/output_tests.blood:1353
/// top8 #2: -U / --multiline and --multiline-dotall across plain, -n, -o, -c, --count-matches, -l, -C, --json, --vimgrep, -r, -v
#[test]
fn test_output_tests_1353() -> Result<(), TestError> {
    let (h1, o1) = (cli_run_slice(
        &(["-U".to_owned(), "-n".to_owned(), "alpha\\nbeta".to_owned()]),
        "alpha\nbeta\ngamma\ndelta\n",
        "f.txt",
        true,
    ))?;
    assert!((h1.matched && (o1 == "1:alpha\n2:beta\n")));
    let (h_nodot, _) = (cli_run_slice(
        &(["-U".to_owned(), "alpha.beta".to_owned()]),
        "alpha\nbeta\n",
        "f.txt",
        true,
    ))?;
    assert!(!(h_nodot.matched));
    let (h_dot, o_dot) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--multiline-dotall".to_owned(),
            "alpha.beta".to_owned(),
        ]),
        "alpha\nbeta\n",
        "f.txt",
        true,
    ))?;
    assert!((h_dot.matched && (o_dot == "alpha\nbeta\n")));
    let (h_dot_only, _) = (cli_run_slice(
        &(["--multiline-dotall".to_owned(), "alpha.beta".to_owned()]),
        "alpha\nbeta\n",
        "f.txt",
        true,
    ))?;
    assert!(!(h_dot_only.matched));
    let (_, o_only) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-n".to_owned(),
            "-o".to_owned(),
            "bar\\nbaz".to_owned(),
        ]),
        "foo bar\nbaz qux\n",
        "f.txt",
        true,
    ))?;
    assert!((o_only == "1:bar\n2:baz\n"));
    let (_, o_cnt) = (cli_run_slice(
        &(["-U".to_owned(), "-c".to_owned(), "a.\\nb.".to_owned()]),
        "a1\nb1\na2\nb2\nc3\n",
        "f.txt",
        true,
    ))?;
    assert!((o_cnt == "2\n"));
    let (_, o_cm) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--count-matches".to_owned(),
            "a.\\nb.".to_owned(),
        ]),
        "a1\nb1\na2\nb2\nc3\n",
        "f.txt",
        true,
    ))?;
    assert!((o_cm == "2\n"));
    let (_, o_cnt3) = (cli_run_slice(
        &(["-U".to_owned(), "-c".to_owned(), "a1\\nb1\\nc1".to_owned()]),
        "a1\nb1\nc1\n",
        "f.txt",
        true,
    ))?;
    assert!((o_cnt3 == "1\n"));
    let (hl_yes, ol_yes) = (cli_run_slice(
        &(["-U".to_owned(), "-l".to_owned(), "alpha\\nbeta".to_owned()]),
        "alpha\nbeta\n",
        "f.txt",
        true,
    ))?;
    assert!((hl_yes.matched && (ol_yes == "f.txt\n")));
    let (hl_no, ol_no) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--files-without-match".to_owned(),
            "zzz\\nyyy".to_owned(),
        ]),
        "alpha\nbeta\n",
        "f.txt",
        true,
    ))?;
    assert!((hl_no.matched && (ol_no == "f.txt\n")));
    let (_, o_ctx) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-n".to_owned(),
            "-C".to_owned(),
            "1".to_owned(),
            "beta\\ngamma".to_owned(),
        ]),
        "alpha\nbeta\ngamma\ndelta\n",
        "f.txt",
        true,
    ))?;
    assert!((o_ctx == "1-alpha\n2:beta\n3:gamma\n4-delta\n"));
    let (_, o_sep) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-n".to_owned(),
            "-C".to_owned(),
            "1".to_owned(),
            "a.\\nb.".to_owned(),
        ]),
        "l1\na1\nb1\nl2\nl3\nl4\na2\nb2\nl5\n",
        "f.txt",
        true,
    ))?;
    assert!((o_sep == "1-l1\n2:a1\n3:b1\n4-l2\n--\n6-l4\n7:a2\n8:b2\n9-l5\n"));
    let (_, o_json) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--json".to_owned(),
            "alpha\\nbeta".to_owned(),
        ]),
        "alpha\nbeta\ngamma\n",
        "f.txt",
        true,
    ))?;
    assert!((o_json).contains("\"lines\":{\"text\":\"alpha\\nbeta\\n\"}"));
    assert!((o_json).contains("\"line_number\":1,\"absolute_offset\":0"));
    assert!((o_json).contains("\"match\":{\"text\":\"alpha\\nbeta\"},\"start\":0,\"end\":10"));
    assert!((o_json).contains("\"matched_lines\":2,\"matches\":1"));
    let (_, o_vg) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--vimgrep".to_owned(),
            "alpha\\nbeta".to_owned(),
        ]),
        "alpha\nbeta\ngamma\n",
        "f.txt",
        true,
    ))?;
    assert!((o_vg == "f.txt:1:1:alpha\n"));
    let (_, o_rep) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-n".to_owned(),
            "-r".to_owned(),
            "X".to_owned(),
            "bar\\nbaz".to_owned(),
        ]),
        "foo bar\nbaz qux\n",
        "f.txt",
        true,
    ))?;
    assert!((o_rep == "1:foo X qux\n"));
    let (_, o_cap) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-r".to_owned(),
            "$2-$1".to_owned(),
            "(alpha)\\n(beta)".to_owned(),
        ]),
        "alpha\nbeta\n",
        "f.txt",
        true,
    ))?;
    assert!((o_cap == "beta-alpha\n"));
    let (_, o_inv) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-v".to_owned(),
            "-n".to_owned(),
            "alpha\\nbeta".to_owned(),
        ]),
        "alpha\nbeta\ngamma\n",
        "f.txt",
        true,
    ))?;
    assert!((o_inv == "3:gamma\n"));
    let (_, o_fix) = (cli_run_slice(
        &(["-U".to_owned(), "-F".to_owned(), "alpha\nbeta".to_owned()]),
        "alpha\nbeta\ngamma\n",
        "f.txt",
        true,
    ))?;
    assert!((o_fix == "alpha\nbeta\n"));
    Ok(())
}

// apps/bgrep/output_tests.blood:1416
/// multiline output keeps shown and JSON paths across match, context, replace, and JSON
#[test]
fn test_output_tests_1416() -> Result<(), TestError> {
    let mut input: String = "head\nfoo\nbar\ntail\n".to_owned();
    let mut pat: String = "foo\\nbar".to_owned();
    let (_, o_m1) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-H".to_owned(),
            "-n".to_owned(),
            (pat).to_owned(),
        ]),
        &(input),
        "dir/f.txt",
        true,
    ))?;
    assert!((o_m1 == "dir/f.txt:2:foo\ndir/f.txt:3:bar\n"));
    let (_, o_m2) = (cli_run_slice(
        &(["-U".to_owned(), "-n".to_owned(), (pat).to_owned()]),
        &(input),
        "dir/f.txt",
        true,
    ))?;
    assert!((o_m2 == "2:foo\n3:bar\n"));
    let (_, o_m3) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-H".to_owned(),
            "-n".to_owned(),
            "--path-separator".to_owned(),
            "|".to_owned(),
            (pat).to_owned(),
        ]),
        &(input),
        "dir/f.txt",
        true,
    ))?;
    assert!((o_m3 == "dir|f.txt:2:foo\ndir|f.txt:3:bar\n"));
    let (_, o_c1) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-H".to_owned(),
            "-n".to_owned(),
            "-C".to_owned(),
            "1".to_owned(),
            (pat).to_owned(),
        ]),
        &(input),
        "dir/f.txt",
        true,
    ))?;
    assert!((o_c1 == "dir/f.txt-1-head\ndir/f.txt:2:foo\ndir/f.txt:3:bar\ndir/f.txt-4-tail\n"));
    let (_, o_c2) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-n".to_owned(),
            "-C".to_owned(),
            "1".to_owned(),
            (pat).to_owned(),
        ]),
        &(input),
        "dir/f.txt",
        true,
    ))?;
    assert!((o_c2 == "1-head\n2:foo\n3:bar\n4-tail\n"));
    let (_, o_c3) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-H".to_owned(),
            "-n".to_owned(),
            "-C".to_owned(),
            "1".to_owned(),
            "--path-separator".to_owned(),
            "|".to_owned(),
            (pat).to_owned(),
        ]),
        &(input),
        "dir/f.txt",
        true,
    ))?;
    assert!((o_c3 == "dir|f.txt-1-head\ndir|f.txt:2:foo\ndir|f.txt:3:bar\ndir|f.txt-4-tail\n"));
    let (_, o_r1) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-H".to_owned(),
            "-n".to_owned(),
            "-r".to_owned(),
            "X".to_owned(),
            (pat).to_owned(),
        ]),
        &(input),
        "dir/f.txt",
        true,
    ))?;
    assert!((o_r1 == "dir/f.txt:2:X\n"));
    let (_, o_r2) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-n".to_owned(),
            "-r".to_owned(),
            "X".to_owned(),
            (pat).to_owned(),
        ]),
        &(input),
        "dir/f.txt",
        true,
    ))?;
    assert!((o_r2 == "2:X\n"));
    let (_, o_r3) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-H".to_owned(),
            "-n".to_owned(),
            "-r".to_owned(),
            "X".to_owned(),
            "--path-separator".to_owned(),
            "|".to_owned(),
            (pat).to_owned(),
        ]),
        &(input),
        "dir/f.txt",
        true,
    ))?;
    assert!((o_r3 == "dir|f.txt:2:X\n"));
    let (_, o_j1) = (cli_run_slice(
        &(["-U".to_owned(), "--json".to_owned(), (pat).to_owned()]),
        &(input),
        "dir/f.txt",
        true,
    ))?;
    assert!((o_j1).contains("\"path\":{\"text\":\"dir/f.txt\"}"));
    let (_, o_j2) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-H".to_owned(),
            "--json".to_owned(),
            "--path-separator".to_owned(),
            "|".to_owned(),
            (pat).to_owned(),
        ]),
        &(input),
        "dir/f.txt",
        true,
    ))?;
    assert!(
        ((o_j2).contains("\"path\":{\"text\":\"dir/f.txt\"}") && !((o_j2).contains("dir|f.txt")))
    );
    let (_, o_j3) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--json".to_owned(),
            "-C".to_owned(),
            "1".to_owned(),
            "--path-separator".to_owned(),
            "|".to_owned(),
            (pat).to_owned(),
        ]),
        &(input),
        "dir/f.txt",
        true,
    ))?;
    let mut ctx_prefix: String =
        "{\"type\":\"context\",\"data\":{\"path\":{\"text\":\"dir/f.txt\"}".to_owned();
    assert!(((o_j3).contains(&(ctx_prefix)) && !((o_j3).contains("dir|f.txt"))));
    let mut ctx_seen: usize = 0usize;
    for line in ((o_j3).split("\n").map(str::to_owned).collect::<Vec<_>>())
        .iter()
        .cloned()
    {
        if (line).contains("\"type\":\"context\"") {
            assert!((line).starts_with(&ctx_prefix));
            assert!((line).contains("\"path\":{\"text\":\"dir/f.txt\"}"));
            ctx_seen += 1usize;
        };
    }
    assert!((ctx_seen == 2usize));
    Ok(())
}

// apps/bgrep/output_tests.blood:1458
/// top8 #3 & #4: -P / --pcre2, --auto-hybrid-regex, --engine, and --no-config
#[test]
fn test_output_tests_1458() -> Result<(), TestError> {
    let mut e_pcre: Engine =
        (Engine_new(&((argv_opts(&(["-P".to_owned(), "foo(?=\\d+)".to_owned()])))?)))?;
    assert!(matches!(e_pcre, Engine::Pcre { .. }));
    let mut e_fast_lit: Engine =
        (Engine_new(&((argv_opts(&(["-P".to_owned(), "hello".to_owned()])))?)))?;
    assert!(matches!(e_fast_lit, Engine::Literal { .. }));
    let mut e_fast_dfa: Engine =
        (Engine_new(&((argv_opts(&(["-P".to_owned(), "[a-z]+[0-9]+".to_owned()])))?)))?;
    assert!(matches!(e_fast_dfa, Engine::Regex { .. }));
    let (_, o_la) = (cli_run_slice(
        &(["-P".to_owned(), "-o".to_owned(), "foo(?=\\d+)".to_owned()]),
        "foo123 fooabc\n",
        "f.txt",
        true,
    ))?;
    assert!((o_la == "foo\n"));
    let (_, o_nla) = (cli_run_slice(
        &(["-P".to_owned(), "-o".to_owned(), "foo(?!\\d+)".to_owned()]),
        "foo123 fooabc\n",
        "f.txt",
        true,
    ))?;
    assert!((o_nla == "foo\n"));
    let (_, o_lb) = (cli_run_slice(
        &(["-P".to_owned(), "-o".to_owned(), "(?<=foo)\\d+".to_owned()]),
        "foo123 bar456\n",
        "f.txt",
        true,
    ))?;
    assert!((o_lb == "123\n"));
    let (_, o_nlb) = (cli_run_slice(
        &(["-P".to_owned(), "-o".to_owned(), "(?<!foo)\\d+".to_owned()]),
        "foo123 bar456\n",
        "f.txt",
        true,
    ))?;
    assert!((o_nlb == "23\n456\n"));
    let (_, o_br) = (cli_run_slice(
        &(["-P".to_owned(), "-o".to_owned(), "(\\w+) \\1".to_owned()]),
        "hello hello world world!\n",
        "f.txt",
        true,
    ))?;
    assert!((o_br == "hello hello\nworld world\n"));
    let (_, o_ci) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-i".to_owned(),
            "-o".to_owned(),
            "(\\w+) \\1".to_owned(),
        ]),
        "Hello hello\n",
        "f.txt",
        true,
    ))?;
    assert!((o_ci == "Hello hello\n"));
    let (_, o_sc) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-S".to_owned(),
            "-o".to_owned(),
            "foo(?=\\d+)".to_owned(),
        ]),
        "FOO123\n",
        "f.txt",
        true,
    ))?;
    assert!((o_sc == "FOO\n"));
    let (_, o_rep) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-r".to_owned(),
            "$1=$2".to_owned(),
            "([a-z]+)(\\d+)(?=\\s|$)".to_owned(),
        ]),
        "foo123 bar456\n",
        "f.txt",
        true,
    ))?;
    assert!((o_rep == "foo=123 bar=456\n"));
    let (_, o_mu) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-U".to_owned(),
            "-n".to_owned(),
            "foo(?=\\nbar)".to_owned(),
        ]),
        "foo\nbar\nbaz\n",
        "f.txt",
        true,
    ))?;
    assert!((o_mu == "1:foo\n"));
    let (_, o_mui) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-i".to_owned(),
            "-U".to_owned(),
            "-n".to_owned(),
            "foo(?=\\nbar)".to_owned(),
        ]),
        "FOO\nbar\n",
        "f.txt",
        true,
    ))?;
    assert!((o_mui == "1:FOO\n"));
    let (h_nc, o_nc) = (cli_run_slice(
        &([
            "--no-config".to_owned(),
            "--auto-hybrid-regex".to_owned(),
            "-o".to_owned(),
            "foo(?=\\d+)".to_owned(),
        ]),
        "foo123\n",
        "f.txt",
        true,
    ))?;
    assert!((h_nc.matched && (o_nc == "foo\n")));
    let (h_ea, o_ea) = (cli_run_slice(
        &([
            "--engine".to_owned(),
            "auto".to_owned(),
            "-o".to_owned(),
            "(?<=foo)\\d+".to_owned(),
        ]),
        "foo99\n",
        "f.txt",
        true,
    ))?;
    assert!((h_ea.matched && (o_ea == "99\n")));
    let mut bad_eng: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["--engine".to_owned(), "bogus".to_owned(), "foo".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help | Fault::Version | Fault::TypeList) => false,
        Err(e) => unreachable!("{e:?}"),
    };
    assert!(bad_eng);
    Ok(())
}

// apps/bgrep/output_tests.blood:1503
/// top8 #6: --include-zero under -c and --count-matches across single, multi-file, and multiline
#[test]
fn test_output_tests_1503() -> Result<(), TestError> {
    let (h0, o0) = (cli_run_slice(
        &([
            "-c".to_owned(),
            "--include-zero".to_owned(),
            "zzzz".to_owned(),
        ]),
        "hello\nworld\n",
        "a.txt",
        true,
    ))?;
    assert!((!(h0.matched) && (o0 == "0\n")));
    let (h0m, o0m) = (cli_run_slice(
        &([
            "-c".to_owned(),
            "--include-zero".to_owned(),
            "zzzz".to_owned(),
        ]),
        "hello\n",
        "a.txt",
        false,
    ))?;
    assert!((!(h0m.matched) && (o0m == "a.txt:0\n")));
    let (hcm0, ocm0) = (cli_run_slice(
        &([
            "--count-matches".to_owned(),
            "--include-zero".to_owned(),
            "zzzz".to_owned(),
        ]),
        "hello\n",
        "a.txt",
        false,
    ))?;
    assert!((!(hcm0.matched) && (ocm0 == "a.txt:0\n")));
    let (hcm2, ocm2) = (cli_run_slice(
        &([
            "--count-matches".to_owned(),
            "--include-zero".to_owned(),
            "hi".to_owned(),
        ]),
        "hi hi\n",
        "a.txt",
        false,
    ))?;
    assert!((hcm2.matched && (ocm2 == "a.txt:2\n")));
    let (hu0, ou0) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-c".to_owned(),
            "--include-zero".to_owned(),
            "foo\\nbar".to_owned(),
        ]),
        "hello\nworld\n",
        "a.txt",
        false,
    ))?;
    assert!((!(hu0.matched) && (ou0 == "a.txt:0\n")));
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_top8_iz".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_write(
                &(std_path_join(&(root), "a.txt")),
                &(("hello\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "b.txt")),
                &(("world\n").as_bytes().to_vec()),
            ))?;
            let mut bin: Vec<u8> = vec![97u8, 0u8, 98u8, 10u8];
            (std_sys_Fs_write(&(std_path_join(&(root), "bin.dat")), &(bin)))?;
            let mut opts: Options = (argv_opts(
                &([
                    "-c".to_owned(),
                    "--include-zero".to_owned(),
                    "hello".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (opts),
                OutputEnv {
                    stdout_tty: false,
                    single_file: false,
                    sole_stdin: false,
                },
            );
            let mut tot: Totals = Totals {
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
                1,
                SinkMode::Buffer,
                &mut (tot),
                &mut (sink),
                &mut (ctx),
            ))?;
            let mut out: String = String::from_utf8_lossy(&((sink).as_slice())).into_owned();
            assert!(res.matched);
            assert!(
                (((out).contains("a.txt:1\n") && (out).contains("b.txt:0\n"))
                    && !((out).contains("bin.dat")))
            );
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:1543
/// top8 #7: --max-columns-preview exact ripgrep suffix, color clipping, UTF-8 boundaries, -r, -C, -o, --vimgrep, --crlf
#[test]
fn test_output_tests_1543() -> Result<(), TestError> {
    let mut long_line: String = "0123456789abcdefghijKLMNOabcPQabcVWXYZ\n".to_owned();
    let (_, o_plain) = (cli_run_slice(
        &([
            "--max-columns".to_owned(),
            "20".to_owned(),
            "--max-columns-preview".to_owned(),
            "abc".to_owned(),
        ]),
        &(long_line),
        "f.txt",
        true,
    ))?;
    assert!((o_plain == "0123456789abcdefghij [... omitted end of long line]\n"));
    let (_, o_c0) = (cli_run_slice(
        &([
            "--max-columns".to_owned(),
            "20".to_owned(),
            "--max-columns-preview".to_owned(),
            "--color".to_owned(),
            "always".to_owned(),
            "abc".to_owned(),
        ]),
        "0123456789abcdefghijKLMNOPQRSTUVWXYZ\n",
        "f.txt",
        true,
    ))?;
    assert!((o_c0 == "0123456789\x1b[0m\x1b[1m\x1b[31mabc\x1b[0mdefghij [... 0 more matches]\n"));
    let (_, o_c1) = (cli_run_slice(
        &([
            "--max-columns".to_owned(),
            "20".to_owned(),
            "--max-columns-preview".to_owned(),
            "--color".to_owned(),
            "always".to_owned(),
            "abc".to_owned(),
        ]),
        "0123456789abcdefghijKLMNOabcPQRSTUVWXYZ\n",
        "f.txt",
        true,
    ))?;
    assert!((o_c1 == "0123456789\x1b[0m\x1b[1m\x1b[31mabc\x1b[0mdefghij [... 1 more match]\n"));
    let (_, o_c2) = (cli_run_slice(
        &([
            "--max-columns".to_owned(),
            "20".to_owned(),
            "--max-columns-preview".to_owned(),
            "--color".to_owned(),
            "always".to_owned(),
            "abc".to_owned(),
        ]),
        &(long_line),
        "f.txt",
        true,
    ))?;
    assert!((o_c2 == "0123456789\x1b[0m\x1b[1m\x1b[31mabc\x1b[0mdefghij [... 2 more matches]\n"));
    let (_, o_split) = (cli_run_slice(
        &([
            "--max-columns".to_owned(),
            "20".to_owned(),
            "--max-columns-preview".to_owned(),
            "--color".to_owned(),
            "always".to_owned(),
            "ABC".to_owned(),
        ]),
        "0123456789abcdefghiABC_SPLIT_XYZ\n",
        "f.txt",
        true,
    ))?;
    assert!(
        (o_split == "0123456789abcdefghi\x1b[0m\x1b[1m\x1b[31mA\x1b[0m [... 0 more matches]\n")
    );
    let (_, o_rep) = (cli_run_slice(
        &([
            "--max-columns".to_owned(),
            "20".to_owned(),
            "--max-columns-preview".to_owned(),
            "-r".to_owned(),
            "REP".to_owned(),
            "abc".to_owned(),
        ]),
        &(long_line),
        "f.txt",
        true,
    ))?;
    assert!((o_rep == "0123456789REPdefghij [... 2 more matches]\n"));
    let (_, o_col) = (cli_run_slice(
        &([
            "--max-columns".to_owned(),
            "20".to_owned(),
            "--max-columns-preview".to_owned(),
            "--column".to_owned(),
            "abc".to_owned(),
        ]),
        &(long_line),
        "f.txt",
        true,
    ))?;
    assert!((o_col == "1:11:0123456789abcdefghij [... 2 more matches]\n"));
    let (_, o_u2) = (cli_run_slice(
        &([
            "--max-columns".to_owned(),
            "17".to_owned(),
            "--max-columns-preview".to_owned(),
            "abc".to_owned(),
        ]),
        "0123456789abcdefééééé\n",
        "f.txt",
        true,
    ))?;
    assert!((o_u2 == "0123456789abcdefé [... omitted end of long line]\n"));
    let (_, o_u3) = (cli_run_slice(
        &([
            "--max-columns".to_owned(),
            "18".to_owned(),
            "--max-columns-preview".to_owned(),
            "abc".to_owned(),
        ]),
        "0123456789abcdef€€€\n",
        "f.txt",
        true,
    ))?;
    assert!((o_u3 == "0123456789abcdef€€ [... omitted end of long line]\n"));
    let (_, o_ctx) = (cli_run_slice(
        &([
            "--max-columns".to_owned(),
            "20".to_owned(),
            "--max-columns-preview".to_owned(),
            "-C".to_owned(),
            "1".to_owned(),
            "line2".to_owned(),
        ]),
        "0123456789abcdefghijKLMNOPQRSTUVWXYZ\nline2_short\n",
        "f.txt",
        true,
    ))?;
    assert!((o_ctx == "0123456789abcdefghij [... omitted end of long line]\nline2_short\n"));
    let (_, o_only) = (cli_run_slice(
        &([
            "--max-columns".to_owned(),
            "20".to_owned(),
            "--max-columns-preview".to_owned(),
            "-o".to_owned(),
            "0123456789abcdefghijKLMNO".to_owned(),
        ]),
        "0123456789abcdefghijKLMNOPQRSTUVWXYZ\n",
        "f.txt",
        true,
    ))?;
    assert!((o_only == "0123456789abcdefghij [... 0 more matches]\n"));
    let (_, o_crlf) = (cli_run_slice(
        &([
            "--crlf".to_owned(),
            "--max-columns".to_owned(),
            "20".to_owned(),
            "--max-columns-preview".to_owned(),
            "abc".to_owned(),
        ]),
        "0123456789abcdefghijKLMNOPQRSTUVWXYZ\r\n",
        "f.txt",
        true,
    ))?;
    assert!((o_crlf == "0123456789abcdefghij [... omitted end of long line]\r\n"));
    Ok(())
}

// apps/bgrep/output_tests.blood:1583
/// top8 #8: -p / --pretty shorthand, flag overrides, and --help documentation
#[test]
fn test_output_tests_1583() -> Result<(), TestError> {
    let mut o_p: Options = (argv_opts(
        &([
            "-p".to_owned(),
            "hello".to_owned(),
            "a.txt".to_owned(),
            "b.txt".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (o_p),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!((((matches!(o_p.color, std_sys_ColorMode::Always)) && o_p.heading) && o_p.line_number));
    let mut o_long: Options = (argv_opts(
        &([
            "--pretty".to_owned(),
            "hello".to_owned(),
            "a.txt".to_owned(),
            "b.txt".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (o_long),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(
        (((matches!(o_long.color, std_sys_ColorMode::Always)) && o_long.heading)
            && o_long.line_number)
    );
    let mut o_nh: Options = (argv_opts(
        &([
            "-p".to_owned(),
            "--no-heading".to_owned(),
            "--color".to_owned(),
            "never".to_owned(),
            "-N".to_owned(),
            "hello".to_owned(),
            "a.txt".to_owned(),
            "b.txt".to_owned(),
        ]),
    ))?;
    apply_output_defaults(
        &mut (o_nh),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
    assert!(
        (((matches!(o_nh.color, std_sys_ColorMode::Never)) && !(o_nh.heading))
            && !(o_nh.line_number))
    );
    let (_, rendered) = (cli_run_slice(
        &(["-p".to_owned(), "hello".to_owned()]),
        "hello\n",
        "a.txt",
        false,
    ))?;
    assert!(
        (rendered
            == "\x1b[0m\x1b[35ma.txt\x1b[0m\n\x1b[0m\x1b[32m1\x1b[0m:\x1b[0m\x1b[1m\x1b[31mhello\x1b[0m\n")
    );
    assert!((HELP_TEXT).contains("--type-add"));
    assert!((HELP_TEXT).contains("--multiline"));
    assert!((HELP_TEXT).contains("--multiline-dotall"));
    assert!((HELP_TEXT).contains("--pcre2"));
    assert!((HELP_TEXT).contains("--no-config"));
    assert!((HELP_TEXT).contains("--encoding"));
    assert!((HELP_TEXT).contains("--include-zero"));
    assert!((HELP_TEXT).contains("--max-columns-preview"));
    assert!((HELP_TEXT).contains("--pretty"));
    Ok(())
}

// apps/bgrep/output_tests.blood:1613
/// pass2 fixes (P0 + P1 + P2 + Audit #12): -U blocks/crlf/bin/col, -P named/syntax, -t all/include, -x ^?, -p --stats, -E, (?!\\s)
#[test]
fn test_output_tests_1613() -> Result<(), TestError> {
    let mut adj: String = "a1\nb1\na2\nb2\na3\nb3\nc4\n".to_owned();
    let (_, o_m1) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "a[0-9]\\nb[0-9]".to_owned(),
        ]),
        &(adj),
        "ml_adj.txt",
        true,
    ))?;
    assert!((o_m1 == "a1\nb1\n"));
    let (_, o_m2) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-m".to_owned(),
            "2".to_owned(),
            "a[0-9]\\nb[0-9]".to_owned(),
        ]),
        &(adj),
        "ml_adj.txt",
        true,
    ))?;
    assert!((o_m2 == "a1\nb1\na2\nb2\n"));
    let (_, o_jadj) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--json".to_owned(),
            "a[0-9]\\nb[0-9]".to_owned(),
        ]),
        &(adj),
        "ml_adj.txt",
        true,
    ))?;
    assert!((o_jadj).contains("\"line_number\":1"));
    assert!((o_jadj).contains("\"line_number\":3"));
    assert!((o_jadj).contains("\"line_number\":5"));
    let mut crlf_ml: String = "foo\r\nbar\r\nbaz\rqux\r\n".to_owned();
    let (_, o_c1) = (cli_run_slice(
        &(["-U".to_owned(), "--crlf".to_owned(), "^foo$".to_owned()]),
        &(crlf_ml),
        "c.txt",
        true,
    ))?;
    assert!((o_c1 == "foo\r\n"));
    let (_, o_c2) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--crlf".to_owned(),
            "^foo$\\r?\\n^bar$".to_owned(),
        ]),
        &(crlf_ml),
        "c.txt",
        true,
    ))?;
    assert!((o_c2 == "foo\r\nbar\r\n"));
    let (h_cdot, _) = (cli_run_slice(
        &(["-U".to_owned(), "--crlf".to_owned(), "foo.".to_owned()]),
        &(crlf_ml),
        "c.txt",
        true,
    ))?;
    assert!(!(h_cdot.matched));
    let (_, o_cp) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--crlf".to_owned(),
            "-P".to_owned(),
            "^foo$".to_owned(),
        ]),
        &(crlf_ml),
        "c.txt",
        true,
    ))?;
    assert!((o_cp == "foo\r\n"));
    let (_, o_cx) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--crlf".to_owned(),
            "-x".to_owned(),
            "foo".to_owned(),
        ]),
        &(crlf_ml),
        "c.txt",
        true,
    ))?;
    assert!((o_cx == "foo\r\n"));
    let mut pcre_in: String = "<b>hi</b> <i>yo</i>\nhello hello\nabcdef\n".to_owned();
    let (_, o_tag) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-o".to_owned(),
            "-r".to_owned(),
            "${tag}".to_owned(),
            "<(?<tag>[a-z]+)>.*?</\\k<tag>>".to_owned(),
        ]),
        &(pcre_in),
        "p.txt",
        true,
    ))?;
    assert!((o_tag == "b\ni\n"));
    let (_, o_k) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-o".to_owned(),
            "-r".to_owned(),
            "$k".to_owned(),
            "(?P<k>\\w+) \\k<k>".to_owned(),
        ]),
        &(pcre_in),
        "p.txt",
        true,
    ))?;
    assert!((o_k == "hello\n"));
    let (_, o_kr) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-o".to_owned(),
            "-r".to_owned(),
            "$1".to_owned(),
            "(abc)\\K(def)".to_owned(),
        ]),
        &(pcre_in),
        "p.txt",
        true,
    ))?;
    assert!((o_kr == "abc\n"));
    let mut basic: String = "alpha 10\nbeta 20\n".to_owned();
    let (_, o_xq) = (cli_run_slice(
        &(["-x".to_owned(), "^?alpha 10".to_owned()]),
        &(basic),
        "b.txt",
        true,
    ))?;
    assert!((o_xq == "alpha 10\n"));
    let (_, o_xp) = (cli_run_slice(
        &(["-x".to_owned(), "^+alpha 10".to_owned()]),
        &(basic),
        "b.txt",
        true,
    ))?;
    assert!((o_xp == "alpha 10\n"));
    let (_, o_xs) = (cli_run_slice(
        &(["-x".to_owned(), "^*alpha 10".to_owned()]),
        &(basic),
        "b.txt",
        true,
    ))?;
    assert!((o_xs == "alpha 10\n"));
    let (_, o_xb) = (cli_run_slice(
        &(["-x".to_owned(), "^{0,1}alpha 10".to_owned()]),
        &(basic),
        "b.txt",
        true,
    ))?;
    assert!((o_xb == "alpha 10\n"));
    let (h_ps, _) = (cli_run_slice(
        &(["-p".to_owned(), "--stats".to_owned(), "hit".to_owned()]),
        "hit one\nmiss\nhit two\n",
        "h.txt",
        true,
    ))?;
    assert!((h_ps.bytes_printed == 20));
    let (h_ph, _) = (cli_run_slice(
        &([
            "--color".to_owned(),
            "always".to_owned(),
            "--stats".to_owned(),
            "-H".to_owned(),
            "--heading".to_owned(),
            "-n".to_owned(),
            "hit".to_owned(),
        ]),
        "hit one\nmiss\nhit two\n",
        "h.txt",
        false,
    ))?;
    assert!((h_ph.bytes_printed == 26));
    let (h_pm, _) = (cli_run_slice(
        &([
            "-p".to_owned(),
            "--stats".to_owned(),
            "-U".to_owned(),
            "hit one\\nmiss".to_owned(),
        ]),
        "hit one\nmiss\nhit two\n",
        "h.txt",
        true,
    ))?;
    assert!((h_pm.bytes_printed == 17));
    let (_, o_py) = (cli_run_slice(
        &(["-P".to_owned(), "(?P<w>\\w+) (?P=w)".to_owned()]),
        "foo foo\nbar baz\n",
        "p2.txt",
        true,
    ))?;
    assert!((o_py == "foo foo\n"));
    let (_, o_sq) = (cli_run_slice(
        &(["-P".to_owned(), "(?<w>\\w+) \\k'w'".to_owned()]),
        "foo foo\nbar baz\n",
        "p2.txt",
        true,
    ))?;
    assert!((o_sq == "foo foo\n"));
    let (h_at, _) = (cli_run_slice(
        &(["-P".to_owned(), "(?>a+)ab".to_owned()]),
        "aaab\n",
        "p2.txt",
        true,
    ))?;
    assert!(!(h_at.matched));
    let (_, o_kk) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-o".to_owned(),
            "-b".to_owned(),
            "abc\\Kdef".to_owned(),
        ]),
        "abcdef\n",
        "p2.txt",
        true,
    ))?;
    assert!((o_kk == "3:def\n"));
    let mut ml_c: String = "123456alpha\nline2 beta\n".to_owned();
    let (_, o_obc) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-o".to_owned(),
            "-n".to_owned(),
            "-b".to_owned(),
            "--column".to_owned(),
            "alpha\\nline2 beta".to_owned(),
        ]),
        &(ml_c),
        "mc.txt",
        true,
    ))?;
    assert!((o_obc == "1:7:6:alpha\n2:7:6:line2 beta\n"));
    let (_, o_nc) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-n".to_owned(),
            "--column".to_owned(),
            "alpha\\nline2 beta".to_owned(),
        ]),
        &(ml_c),
        "mc.txt",
        true,
    ))?;
    assert!((o_nc == "1:7:123456alpha\n2:7:line2 beta\n"));
    let (_, o_nb) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-n".to_owned(),
            "-b".to_owned(),
            "alpha\\nline2 beta".to_owned(),
        ]),
        &(ml_c),
        "mc.txt",
        true,
    ))?;
    assert!((o_nb == "1:0:123456alpha\n2:12:line2 beta\n"));
    let (_, o_eol) = (cli_run_slice(
        &(["[0-9](?!\\s)".to_owned()]),
        "x1\ny2 \nz3\n",
        "eol.txt",
        true,
    ))?;
    assert!((o_eol == "x1\nz3\n"));
    assert!(matches!(rx_pcre_literal_nl_at("[[a-z]--[x]]"), None));
    assert!(matches!(rx_pcre_literal_nl_at("[^a[b]\n]"), Some(6)));
    assert!(matches!(rx_pcre_literal_nl_at("[^a[b\n]"), None));
    assert!(matches!(
        rx_pcre_literal_nl_at("(?x) foo # comment\n bar"),
        None
    ));
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_pass2".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_bin: String = std_path_join(&(root), "ml_bin.bin");
            let mut bin_bytes: Vec<u8> = ("pre1\npre2\nfoo\nbar\n").as_bytes().to_vec();
            (bin_bytes).push(0u8);
            for b in (("after_nul\nfoo\nbar\n").as_bytes().to_vec())
                .iter()
                .cloned()
            {
                (bin_bytes).push(b);
            }
            (std_sys_Fs_write(&(p_bin), &(bin_bytes)))?;
            let mut o_bj: Options = (argv_opts(
                &([
                    "-U".to_owned(),
                    "--json".to_owned(),
                    "foo\\nbar".to_owned(),
                    (p_bin).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_bj),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut h_bj: FileHit = (search_file(
                (p_bin).as_bytes(),
                &(o_bj),
                &((Engine_new(&(o_bj)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut js_out: String = String::from_utf8_lossy(&((sink).as_slice())).into_owned();
            assert!((h_bj.matched && (h_bj.searched == 18)));
            assert!((js_out).contains("\"line_number\":3"));
            assert!((js_out).contains("\"line_number\":6"));
            assert!((js_out).contains("\"binary_offset\":18"));
            assert!((js_out).contains("\"bytes_searched\":18"));
            let mut tdir: String = std_path_join(&(root), "tdir");
            (std_sys_Fs_create_dir(tdir.to_owned()))?;
            (std_sys_Fs_write(
                &(std_path_join(&(tdir), "a.html")),
                &(("needle\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(tdir), "b.css")),
                &(("needle\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(tdir), "c.rs")),
                &(("needle\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(tdir), "d.unknownext")),
                &(("needle\n").as_bytes().to_vec()),
            ))?;
            let mut o_web2: Options = (argv_opts(
                &([
                    "--type-add".to_owned(),
                    "web2:include:html,css".to_owned(),
                    "-t".to_owned(),
                    "web2".to_owned(),
                    "needle".to_owned(),
                    (tdir).to_owned(),
                ]),
            ))?;
            assert!(type_filter_allows_bytes(
                &(o_web2.types),
                ("a.html").as_bytes()
            ));
            assert!(type_filter_allows_bytes(
                &(o_web2.types),
                ("b.css").as_bytes()
            ));
            assert!(!(type_filter_allows_bytes(&(o_web2.types), ("c.rs").as_bytes())));
            let mut o_tall: Options = (argv_opts(
                &([
                    "-t".to_owned(),
                    "all".to_owned(),
                    "--files".to_owned(),
                    (tdir).to_owned(),
                ]),
            ))?;
            assert!(type_filter_allows_bytes(
                &(o_tall.types),
                ("a.html").as_bytes()
            ));
            assert!(type_filter_allows_bytes(
                &(o_tall.types),
                ("b.css").as_bytes()
            ));
            assert!(type_filter_allows_bytes(
                &(o_tall.types),
                ("c.rs").as_bytes()
            ));
            assert!(!(type_filter_allows_bytes(&(o_tall.types), ("d.unknownext").as_bytes())));
            let mut o_notall: Options = (argv_opts(
                &([
                    "-T".to_owned(),
                    "all".to_owned(),
                    "--files".to_owned(),
                    (tdir).to_owned(),
                ]),
            ))?;
            assert!(!(type_filter_allows_bytes(&(o_notall.types), ("a.html").as_bytes())));
            assert!(type_filter_allows_bytes(
                &(o_notall.types),
                ("d.unknownext").as_bytes()
            ));
            let mut p_l1: String = std_path_join(&(root), "l1.txt");
            let mut l1_raw: Vec<u8> = vec![0x80u8, 10u8];
            (std_sys_Fs_write(&(p_l1), &(l1_raw)))?;
            (sink).clear();
            let mut o_l1: Options = (argv_opts(
                &([
                    "-E".to_owned(),
                    "latin1".to_owned(),
                    "€".to_owned(),
                    (p_l1).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_l1),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut h_l1: FileHit = (search_file(
                ((p_l1).to_owned()).as_bytes(),
                &(o_l1),
                &((Engine_new(&(o_l1)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                (h_l1.matched
                    && (String::from_utf8_lossy(&((sink).as_slice())).into_owned() == "€\n"))
            );
            (sink).clear();
            let mut o_asc: Options = (argv_opts(
                &([
                    "-E".to_owned(),
                    "ascii".to_owned(),
                    "€".to_owned(),
                    (p_l1).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_asc),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut h_asc: FileHit = (search_file(
                (p_l1).as_bytes(),
                &(o_asc),
                &((Engine_new(&(o_asc)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                (h_asc.matched
                    && (String::from_utf8_lossy(&((sink).as_slice())).into_owned() == "€\n"))
            );
            let mut p_badu8: String = std_path_join(&(root), "bad_u8.txt");
            let mut bad_raw: Vec<u8> =
                vec![111u8, 107u8, 0xFFu8, 0x80u8, 104u8, 105u8, 116u8, 10u8];
            (std_sys_Fs_write(&(p_badu8), &(bad_raw)))?;
            (sink).clear();
            let mut o_u8: Options = (argv_opts(
                &([
                    "-E".to_owned(),
                    "utf-8".to_owned(),
                    "hit".to_owned(),
                    (p_badu8).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_u8),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut h_u8: FileHit = (search_file(
                (p_badu8).as_bytes(),
                &(o_u8),
                &((Engine_new(&(o_u8)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                (h_u8.matched
                    && (String::from_utf8_lossy(&((sink).as_slice())).into_owned()
                        == "ok\u{FFFD}\u{FFFD}hit\n"))
            );
            let mut p_be: String = std_path_join(&(root), "bom_be.txt");
            let mut be_raw: Vec<u8> = vec![0xFEu8, 0xFFu8, 0u8, 104u8, 0u8, 105u8, 0u8, 10u8];
            (std_sys_Fs_write(&(p_be), &(be_raw)))?;
            (sink).clear();
            let mut o_be: Options = (argv_opts(
                &([
                    "-E".to_owned(),
                    "utf-16le".to_owned(),
                    "hi".to_owned(),
                    (p_be).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_be),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut h_be: FileHit = (search_file(
                (p_be).as_bytes(),
                &(o_be),
                &((Engine_new(&(o_be)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                (h_be.matched
                    && (String::from_utf8_lossy(&((sink).as_slice())).into_owned() == "hi\n"))
            );
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:1780
/// top8 #9: -P SIMD prefilter soundness across lookbehind, -i long-s/Kelvin, -o, -v, -c, -m, -e, --crlf
#[test]
fn test_output_tests_1780() -> Result<(), TestError> {
    let mut sample: String = "fn alpha()\nmut fn beta_new()\nfn gamma_new()\nſtruct PcreUni\nSTRUCT PcreAsc\nthe the word\nαβ αβ uni\nlet x = VeryLongCamelCaseIdent;\nfoo\n".to_owned();
    let (h1, o1) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-o".to_owned(),
            "(?<=fn )[a-z_]+(?=\\()".to_owned(),
        ]),
        &(sample),
        "s.blood",
        true,
    ))?;
    assert!((h1.matched && (o1 == "alpha\nbeta_new\ngamma_new\n")));
    let (h2, o2) = (cli_run_slice(
        &(["-P".to_owned(), "(?<!mut )\\bfn [a-z_]+_new\\b".to_owned()]),
        &(sample),
        "s.blood",
        true,
    ))?;
    assert!((h2.matched && (o2 == "fn gamma_new()\n")));
    let (h3, o3) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-i".to_owned(),
            "(?<=struct )pcre[a-z]+".to_owned(),
        ]),
        &(sample),
        "s.blood",
        true,
    ))?;
    assert!((h3.matched && (o3 == "ſtruct PcreUni\nSTRUCT PcreAsc\n")));
    let (h4, o4) = (cli_run_slice(
        &(["-P".to_owned(), "\\b(\\w+)\\s+\\1\\b".to_owned()]),
        &(sample),
        "s.blood",
        true,
    ))?;
    assert!((h4.matched && (o4 == "the the word\nαβ αβ uni\n")));
    let (h5, o5) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "(?=[A-Z][a-z]+[A-Z])[A-Za-z]{20,}".to_owned(),
        ]),
        &(sample),
        "s.blood",
        true,
    ))?;
    assert!((h5.matched && (o5 == "let x = VeryLongCamelCaseIdent;\n")));
    let (h6, o6) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-c".to_owned(),
            "(?<=fn )[a-z_]+".to_owned(),
        ]),
        &(sample),
        "s.blood",
        true,
    ))?;
    assert!((h6.matched && (o6 == "3\n")));
    let (h7, o7) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "(?<=fn )[a-z_]+".to_owned(),
        ]),
        &(sample),
        "s.blood",
        true,
    ))?;
    assert!((h7.matched && (o7 == "fn alpha()\n")));
    let (h8, o8) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-e".to_owned(),
            "(?<=fn )alpha".to_owned(),
            "-e".to_owned(),
            "(?<=STRUCT )PcreAsc".to_owned(),
        ]),
        &(sample),
        "s.blood",
        true,
    ))?;
    assert!((h8.matched && (o8 == "fn alpha()\nSTRUCT PcreAsc\n")));
    let (h9, o9) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-v".to_owned(),
            "-c".to_owned(),
            "(?<=fn )[a-z_]+".to_owned(),
        ]),
        &(sample),
        "s.blood",
        true,
    ))?;
    assert!((h9.matched && (o9 == "6\n")));
    let (h10, o10) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "--crlf".to_owned(),
            "(?<=fn )[a-z]+$".to_owned(),
        ]),
        "fn one\r\nfn two\r\nother\r\n",
        "crlf.txt",
        true,
    ))?;
    assert!((h10.matched && (o10 == "fn one\r\nfn two\r\n")));
    Ok(())
}

// apps/bgrep/output_tests.blood:1821
/// top8 #10: Skeptical Pass #3 all 8 regressions (P3-P0-1..5 & P3-P2-1..3)
#[test]
fn test_output_tests_1821() -> Result<(), TestError> {
    let mut o_k1: Options =
        (argv_opts(&(["-P".to_owned(), "-o".to_owned(), "ab(?=cd\\K)c".to_owned()])))?;
    assert!(
        (match (|| -> Result<_, rx_Refused> {
            Ok({
                let _ = (Engine_new(&(o_k1)))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(rx_Refused { .. }) => {
                true
            }
        })
    );
    let mut o_k2: Options =
        (argv_opts(&(["-P".to_owned(), "-o".to_owned(), "(?=a\\K)".to_owned()])))?;
    assert!(
        (match (|| -> Result<_, rx_Refused> {
            Ok({
                let _ = (Engine_new(&(o_k2)))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(rx_Refused { .. }) => {
                true
            }
        })
    );
    let (h_p02, o_p02) = (cli_run_slice(
        &(["-P".to_owned(), "x_{20}y(?=z)".to_owned()]),
        "x____________________yz\n",
        "p02.txt",
        true,
    ))?;
    assert!((h_p02.matched && (o_p02 == "x____________________yz\n")));
    let (h_p03a, o_p03a) = (cli_run_slice(
        &(["-P".to_owned(), "((?=[0-9]))0[a-z]+\\1[a-z]".to_owned()]),
        "0abc\n",
        "p03.txt",
        true,
    ))?;
    assert!((h_p03a.matched && (o_p03a == "0abc\n")));
    let (h_p03b, o_p03b) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "((?=[0-9])[a-z]*)0[a-z]+\\1[a-z]".to_owned(),
        ]),
        "0abc\n",
        "p03.txt",
        true,
    ))?;
    assert!((h_p03b.matched && (o_p03b == "0abc\n")));
    let (h_p04a, o_p04a) = (cli_run_slice(
        &(["-P".to_owned(), "((?=foobar))foobar".to_owned()]),
        "xxxxxxxxxxfoobar\n",
        "p04.txt",
        true,
    ))?;
    assert!((h_p04a.matched && (o_p04a == "xxxxxxxxxxfoobar\n")));
    let (h_p04b, o_p04b) = (cli_run_slice(
        &(["-P".to_owned(), "(?:(?=foobar)^)foobar".to_owned()]),
        "foobar\n",
        "p04.txt",
        true,
    ))?;
    assert!((h_p04b.matched && (o_p04b == "foobar\n")));
    let (h_p04c, o_p04c) = (cli_run_slice(
        &(["-P".to_owned(), "((?=foobar))foobar\\1".to_owned()]),
        "foobar\n",
        "p04.txt",
        true,
    ))?;
    assert!((h_p04c.matched && (o_p04c == "foobar\n")));
    let (h_p05a, o_p05a) = (cli_run_slice(
        &(["-P".to_owned(), "((?=ab))ab_+".to_owned()]),
        "ab________\n",
        "p05.txt",
        true,
    ))?;
    assert!((h_p05a.matched && (o_p05a == "ab________\n")));
    let (h_p05b, o_p05b) = (cli_run_slice(
        &(["-P".to_owned(), "(?>(?=ab))ab_+".to_owned()]),
        "ab________\n",
        "p05.txt",
        true,
    ))?;
    assert!((h_p05b.matched && (o_p05b == "ab________\n")));
    let (h_p05c, o_p05c) = (cli_run_slice(
        &(["-P".to_owned(), "(?:(?=ab)^)ab_+".to_owned()]),
        "ab________\n",
        "p05.txt",
        true,
    ))?;
    assert!((h_p05c.matched && (o_p05c == "ab________\n")));
    let (h_p21a, o_p21a) = (cli_run_slice(
        &(["-P".to_owned(), "(?:alpha|beta)(?=[0-9])".to_owned()]),
        "                beta1\n",
        "a.txt",
        true,
    ))?;
    assert!((h_p21a.matched && (o_p21a == "                beta1\n")));
    let (h_p21b, o_p21b) = (cli_run_slice(
        &(["-P".to_owned(), "(?:alpha|beta)(?=[0-9])".to_owned()]),
        "  alpha2             \n",
        "b.txt",
        true,
    ))?;
    assert!((h_p21b.matched && (o_p21b == "  alpha2             \n")));
    let (h_p22a, o_p22a) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-r".to_owned(),
            "[$1]".to_owned(),
            "(a)?a\\K".to_owned(),
        ]),
        "aaaa\n",
        "p22.txt",
        true,
    ))?;
    assert!((h_p22a.matched && (o_p22a == "aa[a]aa[]\n")));
    let (h_p22b, o_p22b) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-r".to_owned(),
            "[$1]".to_owned(),
            "(?:(a)b\\K|(b)?(?=a))".to_owned(),
        ]),
        "aba\n",
        "p22.txt",
        true,
    ))?;
    assert!((h_p22b.matched && (o_p22b == "ab[a]a\n")));
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_pass3".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_nul: String = std_path_join(&(root), "nul_ml.dat");
            let mut raw_nul: Vec<u8> = ("foo").as_bytes().to_vec();
            (raw_nul).push(0u8);
            for b in (("bar\nbaz\n").as_bytes().to_vec()).iter().cloned() {
                (raw_nul).push(b);
            }
            (std_sys_Fs_write(&(p_nul), &(raw_nul)))?;
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut o_miss: Options =
                (argv_opts(&(["-U".to_owned(), "^bar\\nbaz".to_owned(), (p_nul).to_owned()])))?;
            apply_output_defaults(
                &mut (o_miss),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut h_miss: FileHit = (search_file(
                ((p_nul).to_owned()).as_bytes(),
                &(o_miss),
                &((Engine_new(&(o_miss)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(h_miss.matched) && ((sink).len() == 0)));
            (sink).clear();
            let mut o_mc: Options = (argv_opts(
                &([
                    "-U".to_owned(),
                    "-c".to_owned(),
                    "^bar\\nbaz".to_owned(),
                    (p_nul).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_mc),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut h_mc: FileHit = (search_file(
                ((p_nul).to_owned()).as_bytes(),
                &(o_mc),
                &((Engine_new(&(o_mc)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(h_mc.matched) && ((sink).len() == 0)));
            (sink).clear();
            let mut o_ma: Options = (argv_opts(
                &([
                    "-U".to_owned(),
                    "-a".to_owned(),
                    "^bar\\nbaz".to_owned(),
                    (p_nul).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_ma),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut h_ma: FileHit = (search_file(
                ((p_nul).to_owned()).as_bytes(),
                &(o_ma),
                &((Engine_new(&(o_ma)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(h_ma.matched) && ((sink).len() == 0)));
            (sink).clear();
            let mut o_hit: Options =
                (argv_opts(&(["-U".to_owned(), "bar\\nbaz".to_owned(), (p_nul).to_owned()])))?;
            apply_output_defaults(
                &mut (o_hit),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut h_hit: FileHit = (search_file(
                ((p_nul).to_owned()).as_bytes(),
                &(o_hit),
                &((Engine_new(&(o_hit)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(h_hit.matched);
            assert!(std_text_contains(
                &(String::from_utf8_lossy(&((sink).as_slice())).into_owned()),
                "binary file matches".to_owned()
            ));
            (sink).clear();
            let mut o_ha: Options = (argv_opts(
                &([
                    "-U".to_owned(),
                    "-a".to_owned(),
                    "bar\\nbaz".to_owned(),
                    (p_nul).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_ha),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut h_ha: FileHit = (search_file(
                (p_nul).as_bytes(),
                &(o_ha),
                &((Engine_new(&(o_ha)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h_ha.matched && ((sink).len() == 12)));
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:1916
/// top8: rg 16 built-in file types resolve (csharp, zsh, fish, elm, julia, gleam, typst, svg, jsonl, verilog, vhdl, d, fortran, blood)
#[test]
fn test_output_tests_1916() -> Result<(), TestError> {
    let mut names: Vec<String> = vec![
        "csharp".to_owned(),
        "zsh".to_owned(),
        "fish".to_owned(),
        "elm".to_owned(),
        "julia".to_owned(),
        "gleam".to_owned(),
        "typst".to_owned(),
        "svg".to_owned(),
        "jsonl".to_owned(),
        "verilog".to_owned(),
        "vhdl".to_owned(),
        "d".to_owned(),
        "fortran".to_owned(),
        "blood".to_owned(),
    ];
    let mut tl: String = format_type_list();
    let mut listed: Vec<String> = Vec::<String>::new();
    for line in ((tl).split("\n").map(str::to_owned).collect::<Vec<_>>())
        .iter()
        .cloned()
    {
        let mut colon: usize = std_bytes_find_byte(&(line), 0, line.len(), 58);
        if (colon > 0) {
            (listed).push(line[..colon].to_owned());
        };
    }
    assert!(((listed).len() == 249));
    for name in (names).iter().cloned() {
        assert!((listed).contains(&(name)));
        let _ = (argv_opts(&(["-t".to_owned(), (name).to_owned(), "needle".to_owned()])))?;
    }
    assert!((tl).contains("jsonl: *.jsonl"));
    assert!((tl).contains("svg: *.svg"));
    assert!((tl).contains("verilog: *.sv, *.svh, *.v, *.vh"));
    assert!((tl).contains("fortran: *.F, *.F77, *.F90, *.F95, *.f, *.f77, *.f90, *.f95, *.pfo"));
    assert!((tl).contains("blood: *.blood"));
    Ok(())
}

// apps/bgrep/output_tests.blood:1941
/// v016 parity: pcre_buf_tag P0, -P nesting/backref/class, -U empty line, -P -o \\Z, byte-step, \\b invalid UTF-8
#[test]
fn test_output_tests_1941() -> Result<(), TestError> {
    let (h1a, o1a) = (cli_run_slice(
        &(["-P".to_owned(), "(?=x)|(?=y)".to_owned()]),
        "qqq\nqqq\n",
        "p0.txt",
        true,
    ))?;
    assert!((!(h1a.matched) && (o1a == "")));
    let (h1b, o1b) = (cli_run_slice(
        &(["-P".to_owned(), "(?|e|o)".to_owned()]),
        "hello world\n",
        "p0.txt",
        true,
    ))?;
    assert!((h1b.matched && (o1b == "hello world\n")));
    let (h1c, o1c) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-e".to_owned(),
            "a(?!b)".to_owned(),
            "-e".to_owned(),
            "line".to_owned(),
        ]),
        "zzz\nqqq\n",
        "p0.txt",
        true,
    ))?;
    assert!((!(h1c.matched) && (o1c == "")));
    let (h1d, o1d) = (cli_run_slice(
        &(["--auto-hybrid-regex".to_owned(), "(?=x)|(?=y)".to_owned()]),
        "qqq\nqqq\n",
        "p0.txt",
        true,
    ))?;
    assert!((!(h1d.matched) && (o1d == "")));
    let (h3a, o3a) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\10".to_owned(),
        ]),
        "abcdefghijj\n",
        "p3.txt",
        true,
    ))?;
    assert!((h3a.matched && (o3a == "abcdefghijj\n")));
    let (h3af, _) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\10".to_owned(),
        ]),
        "abcdefghija0\n",
        "p3.txt",
        true,
    ))?;
    assert!(!(h3af.matched));
    let (h3b, o3b) = (cli_run_slice(
        &(["-P".to_owned(), "[a&&b]".to_owned()]),
        "ab\n",
        "p3.txt",
        true,
    ))?;
    assert!((h3b.matched && (o3b == "ab\n")));
    let (h3bt, o3bt) = (cli_run_slice(
        &(["-P".to_owned(), "[a~~b]".to_owned()]),
        "~\n",
        "p3.txt",
        true,
    ))?;
    assert!((h3bt.matched && (o3bt == "~\n")));
    let (h4a, o4a) = (cli_run_slice(
        &(["-U".to_owned(), "\\w*\\s*$".to_owned()]),
        "x\n\ny\n",
        "u.txt",
        true,
    ))?;
    assert!((h4a.matched && (o4a == "x\n\ny\n")));
    let (_, o4a_n) = (cli_run_slice(
        &(["-U".to_owned(), "-n".to_owned(), "\\w*\\s*$".to_owned()]),
        "x\n\ny\n",
        "u.txt",
        true,
    ))?;
    assert!((o4a_n == "1:x\n2:\n3:y\n"));
    let (_, o4a_c) = (cli_run_slice(
        &(["-U".to_owned(), "-c".to_owned(), "\\w*\\s*$".to_owned()]),
        "x\n\ny\n",
        "u.txt",
        true,
    ))?;
    assert!((o4a_c == "2\n"));
    let (_, o4a_o) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-o".to_owned(),
            "-b".to_owned(),
            "\\w*\\s*$".to_owned(),
        ]),
        "x\n\ny\n",
        "u.txt",
        true,
    ))?;
    assert!((o4a_o == "0:x\n3:y\n"));
    let (h4ap, o4ap) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-U".to_owned(),
            "-n".to_owned(),
            "\\w*\\s*$".to_owned(),
        ]),
        "x\n\ny\n",
        "u.txt",
        true,
    ))?;
    assert!((h4ap.matched && (o4ap == "1:x\n2:\n3:y\n")));
    let (_, o4ap_c) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-U".to_owned(),
            "-c".to_owned(),
            "\\w*\\s*$".to_owned(),
        ]),
        "x\n\ny\n",
        "u.txt",
        true,
    ))?;
    assert!((o4ap_c == "2\n"));
    let (_, o4a_neg) = (cli_run_slice(
        &(["-U".to_owned(), "-n".to_owned(), "x\\n".to_owned()]),
        "x\n\ny\n",
        "u.txt",
        true,
    ))?;
    assert!((o4a_neg == "1:x\n"));
    let (_, o4a_pos) = (cli_run_slice(
        &(["-U".to_owned(), "-n".to_owned(), "x\\n|q*".to_owned()]),
        "x\nyz\n",
        "u.txt",
        true,
    ))?;
    assert!((o4a_pos == "1:x\n2:yz\n"));
    let (_, o4u_c) = (cli_run_slice(
        &(["-U".to_owned(), "-c".to_owned(), "\\w*\\s*$".to_owned()]),
        "x\n!",
        "u.txt",
        true,
    ))?;
    assert!((o4u_c == "1\n"));
    let (_, o4u_cm) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--count-matches".to_owned(),
            "\\w*\\s*$".to_owned(),
        ]),
        "x\n!",
        "u.txt",
        true,
    ))?;
    assert!((o4u_cm == "1\n"));
    let (_, o4u_o) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-o".to_owned(),
            "-b".to_owned(),
            "\\w*\\s*$".to_owned(),
        ]),
        "x\n!",
        "u.txt",
        true,
    ))?;
    assert!((o4u_o == "0:x\n"));
    let (_, o4pu_c) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-U".to_owned(),
            "-c".to_owned(),
            "\\w*\\s*$".to_owned(),
        ]),
        "x\n!",
        "u.txt",
        true,
    ))?;
    assert!((o4pu_c == "1\n"));
    let (_, o4pu_o) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-U".to_owned(),
            "-o".to_owned(),
            "-b".to_owned(),
            "\\w*\\s*$".to_owned(),
        ]),
        "x\n!",
        "u.txt",
        true,
    ))?;
    assert!((o4pu_o == "0:x\n"));
    let (_, o4m1) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "\\w*\\s*$".to_owned(),
        ]),
        "x\n\ny\n",
        "u.txt",
        true,
    ))?;
    assert!((o4m1 == "x\n"));
    let (_, o4m2) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-m".to_owned(),
            "2".to_owned(),
            "\\w*\\s*$".to_owned(),
        ]),
        "x\n\ny\n",
        "u.txt",
        true,
    ))?;
    assert!((o4m2 == "x\n\n"));
    let (_, o4pm1) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-U".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "\\w*\\s*$".to_owned(),
        ]),
        "x\n\ny\n",
        "u.txt",
        true,
    ))?;
    assert!((o4pm1 == "x\n"));
    let (_, o4pm2) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-U".to_owned(),
            "-m".to_owned(),
            "2".to_owned(),
            "\\w*\\s*$".to_owned(),
        ]),
        "x\n\ny\n",
        "u.txt",
        true,
    ))?;
    assert!((o4pm2 == "x\n\n"));
    let (_, o4cm2) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "-c".to_owned(),
            "-m".to_owned(),
            "2".to_owned(),
            "\\w*\\s*$".to_owned(),
        ]),
        "x\n\ny\n",
        "u.txt",
        true,
    ))?;
    assert!((o4cm2 == "1\n"));
    let (h4b, o4b) = (cli_run_slice(
        &(["-P".to_owned(), "-o".to_owned(), "\\Z".to_owned()]),
        "abc",
        "z.txt",
        true,
    ))?;
    assert!((h4b.matched && (o4b == "abc\n")));
    let (h4bb, o4bb) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-o".to_owned(),
            "-b".to_owned(),
            "\\Z".to_owned(),
        ]),
        "abc",
        "z.txt",
        true,
    ))?;
    assert!((h4bb.matched && (o4bb == "0:abc\n")));
    let (_, o4bc) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "--count-matches".to_owned(),
            "\\Z".to_owned(),
        ]),
        "abc",
        "z.txt",
        true,
    ))?;
    assert!((o4bc == "1\n"));
    let (_, o4c1) = (cli_run_slice(
        &([
            "-o".to_owned(),
            "-b".to_owned(),
            "-e".to_owned(),
            "".to_owned(),
        ]),
        "xßy\n",
        "z.txt",
        true,
    ))?;
    assert!((o4c1 == "0:\n1:\n2:\n3:\n4:\n"));
    let (_, o4c2) = (cli_run_slice(
        &(["--count-matches".to_owned(), "a|".to_owned()]),
        "xßy\n",
        "z.txt",
        true,
    ))?;
    assert!((o4c2 == "5\n"));
    let (_, o4c3) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "-o".to_owned(),
            "-b".to_owned(),
            "a|".to_owned(),
        ]),
        "xßy\n",
        "z.txt",
        true,
    ))?;
    assert!((o4c3 == "0:\n1:\n2:\n3:\n4:\n"));
    let (_, o4c4) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "--count-matches".to_owned(),
            "a|".to_owned(),
        ]),
        "xßy\n",
        "z.txt",
        true,
    ))?;
    assert!((o4c4 == "5\n"));
    let (h_nd, o_nd) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "--null-data".to_owned(),
            "-o".to_owned(),
            "-b".to_owned(),
            "\\z".to_owned(),
        ]),
        "ab\n\0",
        "z.txt",
        true,
    ))?;
    assert!((h_nd.matched && (o_nd == "3:\0")));
    let (h_stcm, o_stcm) = (cli_run_slice(
        &([
            "-P".to_owned(),
            "--stats".to_owned(),
            "--count-matches".to_owned(),
            "\\Z".to_owned(),
        ]),
        "abc",
        "z.txt",
        true,
    ))?;
    assert!(((h_stcm.matched && (o_stcm == "1\n")) && (h_stcm.matches == 1)));
    Ok(())
}

// apps/bgrep/output_tests.blood:2027
/// p1: a refused stdout write is the documented I/O status 2, EPIPE included
#[test]
fn test_output_tests_2027() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.Stdio.BrokenPipe,std.os.Libc");
        {
            assert!((errno_exit(sys::EPIPE) == 2u8));
        }
    };
    {
        let _layers = layer("std.sys.Stdio.Full,std.os.Libc");
        {
            assert!((errno_exit(sys::ENOSPC) == 2u8));
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:2040
pub fn flags_repeat(mut ch: &str, mut n: usize) -> String {
    let mut out: String = String::with_capacity(n);
    for _i in 0..n {
        (out).push_str(ch);
    }
    out.to_owned()
}

// apps/bgrep/output_tests.blood:2047
pub fn flags_sorted(mut args: &Vec<String>) -> Result<(bool, String), Many> {
    Ok({
        let mut opts: Options = (t_opts(&(*args)))?;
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
        let mut status: RunResult = RunResult {
            quiet: false,
            matched: false,
            had_error: false,
        };
        let mut out: TimeSortOutcome = (search_time_sorted(
            &(opts),
            &((Engine_new(&(opts)))?),
            false,
            &mut (totals),
            &mut (sink),
            &mut (ctx),
            SinkMode::Buffer,
            &mut (status),
        ))?;
        (
            out.matched,
            String::from_utf8_lossy(&((sink).as_slice())).into_owned(),
        )
    })
}

// apps/bgrep/output_tests.blood:2058
pub fn flags_touch(mut path: &str, mut stamp: &str) -> Result<(), IoError> {
    Ok({
        if (std_os_target_os() == 2u8) {
            let mut cmd: std_sys_Command = std_sys_command("powershell");
            std_sys_arg(&mut (cmd), "-NoProfile");
            std_sys_arg(&mut (cmd), "-NonInteractive");
            std_sys_arg(&mut (cmd), "-Command");
            std_sys_arg(
                &mut (cmd),
                &(format!(
                    "(Get-Item -LiteralPath '{}').LastWriteTimeUtc = [datetime]::ParseExact('{}', 'yyyyMMddHHmm', $null)",
                    path, stamp
                )),
            );
            let mut outs: Vec<std_sys_Output> = (std_sys_run_batch([cmd.clone()], 1))?;
            if (((outs).len() != 1)
                || !(matches!(((outs)[0]).status, std_sys_Exit::Code { code: 0u8 })))
            {
                return Err(IoError {
                    kind: std_sys_IoKind::Other,
                    path: (path).to_owned(),
                });
            };
            return Ok(());
        };
        let mut cmd: std_sys_Command = std_sys_command("touch");
        std_sys_arg(&mut (cmd), "-t");
        std_sys_arg(&mut (cmd), stamp);
        std_sys_arg(&mut (cmd), path);
        let mut outs: Vec<std_sys_Output> = (std_sys_run_batch([cmd.clone()], 1))?;
        if (((outs).len() != 1)
            || !(matches!(((outs)[0]).status, std_sys_Exit::Code { code: 0u8 })))
        {
            return Err(IoError {
                kind: std_sys_IoKind::Other,
                path: (path).to_owned(),
            });
        };
    })
}

// apps/bgrep/output_tests.blood:2084
pub fn flags_stamp_times(
    mut path: &str,
    mut created: &str,
    mut modified: &str,
    mut accessed: &str,
) -> Result<(), IoError> {
    Ok({
        if (std_os_target_os() == 2u8) {
            let mut cmd: std_sys_Command = std_sys_command("powershell");
            std_sys_arg(&mut (cmd), "-NoProfile");
            std_sys_arg(&mut (cmd), "-NonInteractive");
            std_sys_arg(&mut (cmd), "-Command");
            std_sys_arg(
                &mut (cmd),
                &(format!(
                    "$it = Get-Item -LiteralPath '{}'; $it.CreationTimeUtc = [datetime]::ParseExact('{}', 'yyyyMMddHHmm', $null); $it.LastWriteTimeUtc = [datetime]::ParseExact('{}', 'yyyyMMddHHmm', $null); $it.LastAccessTimeUtc = [datetime]::ParseExact('{}', 'yyyyMMddHHmm', $null)",
                    path, created, modified, accessed
                )),
            );
            let mut outs: Vec<std_sys_Output> = (std_sys_run_batch([cmd.clone()], 1))?;
            if (((outs).len() != 1)
                || !(matches!(((outs)[0]).status, std_sys_Exit::Code { code: 0u8 })))
            {
                return Err(IoError {
                    kind: std_sys_IoKind::Other,
                    path: (path).to_owned(),
                });
            };
            return Ok(());
        };
        let mut c1: std_sys_Command = std_sys_command("touch");
        std_sys_arg(&mut (c1), "-t");
        std_sys_arg(&mut (c1), created);
        std_sys_arg(&mut (c1), path);
        let mut outs1: Vec<std_sys_Output> = (std_sys_run_batch([c1.clone()], 1))?;
        if (((outs1).len() != 1)
            || !(matches!(((outs1)[0]).status, std_sys_Exit::Code { code: 0u8 })))
        {
            return Err(IoError {
                kind: std_sys_IoKind::Other,
                path: (path).to_owned(),
            });
        };
        let mut c2: std_sys_Command = std_sys_command("touch");
        std_sys_arg(&mut (c2), "-m");
        std_sys_arg(&mut (c2), "-t");
        std_sys_arg(&mut (c2), modified);
        std_sys_arg(&mut (c2), path);
        let mut outs2: Vec<std_sys_Output> = (std_sys_run_batch([c2.clone()], 1))?;
        if (((outs2).len() != 1)
            || !(matches!(((outs2)[0]).status, std_sys_Exit::Code { code: 0u8 })))
        {
            return Err(IoError {
                kind: std_sys_IoKind::Other,
                path: (path).to_owned(),
            });
        };
        let mut c3: std_sys_Command = std_sys_command("touch");
        std_sys_arg(&mut (c3), "-a");
        std_sys_arg(&mut (c3), "-t");
        std_sys_arg(&mut (c3), accessed);
        std_sys_arg(&mut (c3), path);
        let mut outs3: Vec<std_sys_Output> = (std_sys_run_batch([c3.clone()], 1))?;
        if (((outs3).len() != 1)
            || !(matches!(((outs3)[0]).status, std_sys_Exit::Code { code: 0u8 })))
        {
            return Err(IoError {
                kind: std_sys_IoKind::Other,
                path: (path).to_owned(),
            });
        };
    })
}

// apps/bgrep/output_tests.blood:2129
/// v0.1.5 R1: --no-unicode makes \\w ASCII-only
#[test]
fn test_output_tests_2129() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_uni".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p: String = (t_text(&(root), "u.txt", "café word\n"))?;
            let (h_def, out_def) = (t_search(
                &(p),
                &(["-I".to_owned(), "-o".to_owned(), "\\w+".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_def.matched && (out_def == "café\nword\n")));
            let (h_asc, out_asc) = (t_search(
                &(p),
                &([
                    "-I".to_owned(),
                    "-o".to_owned(),
                    "--no-unicode".to_owned(),
                    "\\w+".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_asc.matched && (out_asc == "caf\nword\n")));
            let mut o_np: Options = (t_opts(&(["--no-pcre2-unicode".to_owned(), "x".to_owned()])))?;
            assert!(o_np.no_unicode);
            let mut p_pw: String = (t_text(&(root), "p.txt", "café\n"))?;
            let (h_p, out_p) = (t_search(
                &(p_pw),
                &([
                    "-I".to_owned(),
                    "-P".to_owned(),
                    "-o".to_owned(),
                    "\\w+".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_p.matched && (out_p == "café\n")));
            let (h_pn, out_pn) = (t_search(
                &(p_pw),
                &([
                    "-I".to_owned(),
                    "-P".to_owned(),
                    "--no-pcre2-unicode".to_owned(),
                    "-o".to_owned(),
                    "\\w+".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_pn.matched && (out_pn == "caf\n")));
            let mut p_w2: String = (t_text(&(root), "w2.txt", "aé\n"))?;
            let (h_wu, out_wu) = (t_search(
                &(p_w2),
                &(["-I".to_owned(), "-w".to_owned(), "a".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((!(h_wu.matched) && (out_wu.len() == 0)));
            let (h_wa, out_wa) = (t_search(
                &(p_w2),
                &([
                    "-I".to_owned(),
                    "--no-unicode".to_owned(),
                    "-w".to_owned(),
                    "a".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_wa.matched && (out_wa == "aé\n")));
            let mut p_sk: String = (t_text(&(root), "sk.txt", "ſſ\nss\n"))?;
            let (h_sk, out_sk) = (t_search(
                &(p_sk),
                &(["-I".to_owned(), "-i".to_owned(), "ss".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_sk.matched && (out_sk == "ſſ\nss\n")));
            let (h_skn, out_skn) = (t_search(
                &(p_sk),
                &([
                    "-I".to_owned(),
                    "--no-unicode".to_owned(),
                    "-i".to_owned(),
                    "ss".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_skn.matched && (out_skn == "ss\n")));
            let (h_fix, out_fix) = (t_search(
                &(p),
                &([
                    "-I".to_owned(),
                    "-F".to_owned(),
                    "--no-unicode".to_owned(),
                    "café".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_fix.matched && (out_fix).contains("café")));
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:2162
/// v0.1.5 R1: -g accepts a POSIX class inside a character class and rejects an unclosed one
#[test]
fn test_output_tests_2162() -> Result<(), TestError> {
    assert!(
        !(t_parse_fails(
            &([
                "-g".to_owned(),
                "[[:alpha:]}]*".to_owned(),
                "needle".to_owned()
            ])
        ))
    );
    assert!(
        !(t_parse_fails(
            &([
                "-g".to_owned(),
                "[[:alpha:]]*".to_owned(),
                "needle".to_owned()
            ])
        ))
    );
    assert!(
        !(t_parse_fails(
            &([
                "-g".to_owned(),
                "[[:alpha:]]".to_owned(),
                "needle".to_owned()
            ])
        ))
    );
    assert!(t_parse_fails(
        &([
            "-g".to_owned(),
            "[[:alpha:]".to_owned(),
            "needle".to_owned()
        ])
    ));
    assert!(t_parse_fails(
        &([
            "-g".to_owned(),
            "[[:alpha:]}".to_owned(),
            "needle".to_owned()
        ])
    ));
    Ok(())
}

// apps/bgrep/output_tests.blood:2171
pub fn flags_search_seq(
    mut paths: &Vec<String>,
    mut args: &Vec<String>,
) -> Result<(bool, String), Many> {
    Ok({
        let mut opts: Options = (t_opts(&(*args)))?;
        let mut e: Engine = (Engine_new(&(opts)))?;
        let mut color: bool = matches!(opts.color, std_sys_ColorMode::Always);
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
        let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
        let mut sink: Bytes = Vec::<u8>::new();
        let mut matched: bool = false;
        for i in 0..(*paths).len() {
            let mut hit: FileHit = (search_file(
                ((*paths)[i]).as_bytes(),
                &(opts),
                &(e),
                color,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            if hit.matched {
                matched = true;
            };
        }
        (
            matched,
            String::from_utf8_lossy(&((sink).as_slice())).into_owned(),
        )
    })
}

// apps/bgrep/output_tests.blood:2187
pub fn flags_dir_filtered(mut root: &str, mut args: &Vec<String>) -> Result<(bool, String), Many> {
    Ok({
        let mut opts: Options = (t_opts(&(*args)))?;
        let mut wo: walk_Options = walk_opts(
            &(vec![(root).to_owned()]),
            &(opts),
            gitignore_policy(&(opts)),
        );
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
            &(wo.global_ignore),
            &((wo.excludes).as_slice()),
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
            res.matched,
            String::from_utf8_lossy(&((sink).as_slice())).into_owned(),
        )
    })
}

// apps/bgrep/output_tests.blood:2197
/// v0.1.5 R1 r4: -P --no-pcre2-unicode folds ASCII only, never rebuilding a Unicode needle
#[test]
fn test_output_tests_2197() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_pcrefold".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p: String = (t_text(&(root), "sk.txt", "ſſ\n"))?;
            let (h_np, out_np) = (t_search(
                &(p),
                &([
                    "-I".to_owned(),
                    "-P".to_owned(),
                    "--no-pcre2-unicode".to_owned(),
                    "-i".to_owned(),
                    "ss".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((!(h_np.matched) && (out_np.len() == 0)));
            let (h_nu, out_nu) = (t_search(
                &(p),
                &([
                    "-I".to_owned(),
                    "-P".to_owned(),
                    "--no-unicode".to_owned(),
                    "-i".to_owned(),
                    "ss".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((!(h_nu.matched) && (out_nu.len() == 0)));
            let (h_u, out_u) = (t_search(
                &(p),
                &([
                    "-I".to_owned(),
                    "-P".to_owned(),
                    "-i".to_owned(),
                    "ss".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_u.matched && (out_u == "ſſ\n")));
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:2215
pub fn bgrep_env_map_jfhome() -> std_sys_EnvMap {
    bgrep_env_map(&([("HOME".to_owned(), "/tmp/b2_bgrep_jf_home".to_owned())]))
}

// apps/bgrep/output_tests.blood:2230
pub fn config_opts(mut argv: &Vec<String>) -> Result<Options, Fault> {
    Ok({ (parse_argv(&((*argv).as_slice())))? })
}

// apps/bgrep/output_tests.blood:2235
pub fn config_output_defaults(mut opts: &mut Options) -> () {
    apply_output_defaults(
        &mut (*opts),
        OutputEnv {
            stdout_tty: false,
            single_file: false,
            sole_stdin: false,
        },
    );
}

// apps/bgrep/output_tests.blood:2239
pub fn config_put(mut path: &str, mut text: &str) -> Result<(), IoError> {
    Ok({
        (std_sys_Fs_write(path, &((text).as_bytes().to_vec())))?;
    })
}

// apps/bgrep/output_tests.blood:2244
pub fn config_files_par(
    mut root: &str,
    mut args: &Vec<String>,
    mut workers: usize,
) -> Result<String, Many> {
    Ok({
        let mut opts: Options = (config_opts(&(*args)))?;
        let mut e: Engine = (Engine_new(&(opts)))?;
        normalize_multiline(&mut (opts));
        config_output_defaults(&mut (opts));
        let mut wo: walk_Options = walk_opts(
            &(vec![(root).to_owned()]),
            &(opts),
            gitignore_policy(&(opts)),
        );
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
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
        let mut _out: ParDirOutcome = (par_search_dir(
            (root).as_bytes(),
            RootPrefix::Keep,
            &(wo.global_ignore),
            &((wo.excludes).as_slice()),
            &(opts),
            &(e),
            false,
            workers,
            SinkMode::Buffer,
            &mut (totals),
            &mut (sink),
            &mut (ctx),
        ))?;
        String::from_utf8_lossy(&((sink).as_slice())).into_owned()
    })
}

// apps/bgrep/output_tests.blood:2258
pub fn config_files_unsorted(mut root: &str, mut args: &Vec<String>) -> Result<String, Many> {
    Ok({
        let mut opts: Options = (config_opts(&(*args)))?;
        let mut e: Engine = (Engine_new(&(opts)))?;
        normalize_multiline(&mut (opts));
        config_output_defaults(&mut (opts));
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
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
        let mut _out: ParDirOutcome = (par_search_dirs_unsorted(
            &([path_bytes((root).as_bytes())]),
            RootPrefix::Keep,
            &(opts),
            &(e),
            false,
            2,
            SinkMode::Buffer,
            &mut (totals),
            &mut (sink),
            &mut (ctx),
        ))?;
        String::from_utf8_lossy(&((sink).as_slice())).into_owned()
    })
}

// apps/bgrep/output_tests.blood:2271
pub fn config_files_time(mut root: &str, mut args: &Vec<String>) -> Result<String, Many> {
    Ok({
        let mut opts: Options = (config_opts(&(*args)))?;
        let mut e: Engine = (Engine_new(&(opts)))?;
        normalize_multiline(&mut (opts));
        config_output_defaults(&mut (opts));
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
        let mut status: RunResult = RunResult {
            matched: false,
            had_error: false,
            quiet: false,
        };
        let mut _out: TimeSortOutcome = (search_time_sorted(
            &(opts),
            &(e),
            false,
            &mut (totals),
            &mut (sink),
            &mut (ctx),
            SinkMode::Buffer,
            &mut (status),
        ))?;
        String::from_utf8_lossy(&((sink).as_slice())).into_owned()
    })
}

// apps/bgrep/output_tests.blood:2285
pub fn config_search(
    mut path: &str,
    mut args: &Vec<String>,
    mut origin: PathOrigin,
) -> Result<(FileHit, String), Many> {
    Ok({
        let mut opts: Options = (config_opts(&(*args)))?;
        if ((opts.pattern_files).len() > 0) {
            let _ = (load_pattern_files(&mut (opts)))?;
        };
        let mut e: Engine = (Engine_new(&(opts)))?;
        normalize_multiline(&mut (opts));
        config_output_defaults(&mut (opts));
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

// apps/bgrep/output_tests.blood:2301
/// v0.1.5: Windows roots format with backslash separators and POSIX roots keep slashes
#[test]
fn test_output_tests_2301() -> Result<(), TestError> {
    let mut win: std_path_PathFlavor = std_path_PathFlavor::Windows;
    let mut px: std_path_PathFlavor = std_path_PathFlavor::Posix;
    assert!((t_msp_in(("C:\\dir").as_bytes(), RootPrefix::Keep, win) == "C:\\dir\\"));
    assert!((t_msp_in(("C:/dir").as_bytes(), RootPrefix::Keep, win) == "C:/dir\\"));
    assert!(
        (t_msp_in(("\\\\server\\share").as_bytes(), RootPrefix::Keep, win)
            == "\\\\server\\share\\")
    );
    assert!((t_msp_in(("C:\\dir\\").as_bytes(), RootPrefix::Keep, win) == "C:\\dir\\"));
    assert!((t_msp_in((".").as_bytes(), RootPrefix::StripDot, win) == ""));
    assert!((t_msp_in(("d").as_bytes(), RootPrefix::Keep, px) == "d/"));
    assert!((t_msp_in(("/abs/dir").as_bytes(), RootPrefix::Keep, px) == "/abs/dir/"));
    assert!(
        (t_fsl_in(
            ("C:\\dir\\").as_bytes(),
            ("sub").as_bytes(),
            b"file.txt",
            true,
            win
        ) == "C:\\dir\\sub\\file.txt")
    );
    assert!(
        (t_fsl_in(("d\\").as_bytes(), ("a/b").as_bytes(), b"c.txt", true, win) == "d\\a\\b\\c.txt")
    );
    assert!((t_fsl_in(("").as_bytes(), ("").as_bytes(), b"top.txt", true, win) == "top.txt"));
    assert!((t_fsl_in(("").as_bytes(), ("a/b").as_bytes(), b"c.txt", true, win) == "a\\b\\c.txt"));
    assert!(
        (t_fsl_in(
            ("C:\\dir\\").as_bytes(),
            ("sub").as_bytes(),
            b"file.txt",
            false,
            win
        ) == "")
    );
    assert!(
        (t_fsl_in(
            ("dir/").as_bytes(),
            ("sub").as_bytes(),
            b"file.txt",
            true,
            px
        ) == "dir/sub/file.txt")
    );
    assert!((t_fsl_in(("").as_bytes(), ("").as_bytes(), b"top.txt", true, px) == "top.txt"));
    Ok(())
}

// apps/bgrep/output_tests.blood:2325
pub fn stream_raw(mut root: &str, mut name: &str, mut xs: &[u8]) -> Result<String, IoError> {
    Ok({
        let mut p: String = t_host_join(root, name);
        let mut v: Vec<u8> = ("").as_bytes().to_vec();
        for i in 0..xs.len() {
            (v).push((xs)[i]);
        }
        (std_sys_Fs_write(&(p), &(v)))?;
        (p).to_owned()
    })
}

// apps/bgrep/output_tests.blood:2334
pub fn stream_utf16(
    mut root: &str,
    mut name: &str,
    mut parts: &[String],
    mut be: bool,
    mut bom: bool,
) -> Result<String, IoError> {
    Ok({
        let mut p: String = t_host_join(root, name);
        let mut v: Vec<u8> = ("").as_bytes().to_vec();
        if bom {
            if be {
                (v).push(0xFEu8);
                (v).push(0xFFu8);
            } else {
                (v).push(0xFFu8);
                (v).push(0xFEu8);
            };
        };
        for k in 0..parts.len() {
            let mut t: String = (parts)[k].clone();
            for i in 0..t.len() {
                let mut c: u8 = (t).as_bytes()[i];
                if be {
                    (v).push(0u8);
                    (v).push(c);
                } else {
                    (v).push(c);
                    (v).push(0u8);
                };
            }
            (v).push(0u8);
            (v).push(0u8);
        }
        (std_sys_Fs_write(&(p), &(v)))?;
        (p).to_owned()
    })
}

// apps/bgrep/output_tests.blood:2354
pub fn stream_nul_records(mut out: &str, mut n: usize) -> bool {
    if ((*out).len() != n) {
        return false;
    };
    for i in 0..(*out).len() {
        if ((out).as_bytes()[i] != 0u8) {
            return false;
        };
    }
    true
}

// apps/bgrep/output_tests.blood:2361
pub fn stream_engine_refuses(mut argv: &Vec<String>) -> Result<bool, Fault> {
    Ok({
        match (|| -> Result<_, Many> {
            Ok({
                let mut o: Options = (t_opts(&(*argv)))?;
                let mut _e: Engine = (Engine_new(&(o)))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(Many::rx_Refused(rx_Refused { .. })) => true,
            Err(Many::Fault(Fault::Usage { .. })) => false,
            Err(Many::Fault(Fault::Help | Fault::Version | Fault::TypeList)) => false,
            Err(e) => unreachable!("{e:?}"),
        }
    })
}

// apps/bgrep/output_tests.blood:2375
pub fn stream_sep(mut o: &Options) -> String {
    match (*o).path_separator {
        Some(b) => std_text_from_scalar((b as u32)),
        None => "".to_owned(),
    }
}

// apps/bgrep/output_tests.blood:2382
/// v0.1.6: --no-unicode matches raw bytes and (?u) restores Unicode
#[test]
fn test_output_tests_2382() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v016_nouni".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut ff: String = (stream_raw(&(root), "ff", b"\xff\n"))?;
            let mut cafe: String = (t_text(&(root), "cafe", "café\n"))?;
            let mut eacute: String = (t_text(&(root), "eacute", "é\n"))?;
            let (h_ff, out_ff) = (t_search(
                &(ff),
                &([
                    "--no-unicode".to_owned(),
                    "-a".to_owned(),
                    "-I".to_owned(),
                    "--count-matches".to_owned(),
                    "\\xff".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_ff.matched && (out_ff == "1\n")));
            let (h_ffu, out_ffu) = (t_search(
                &(ff),
                &(["-a".to_owned(), "-I".to_owned(), "\\xff".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((!(h_ffu.matched) && (out_ffu.len() == 0)));
            let (h_d, out_d) = (t_search(
                &(eacute),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "--count-matches".to_owned(),
                    ".".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_d.matched && (out_d == "2\n")));
            let (h_du, out_du) = (t_search(
                &(eacute),
                &([
                    "-I".to_owned(),
                    "--count-matches".to_owned(),
                    ".".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_du.matched && (out_du == "1\n")));
            let (h_n, out_n) = (t_search(
                &(eacute),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "--count-matches".to_owned(),
                    "[^a]".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_n.matched && (out_n == "2\n")));
            let (h_w, out_w) = (t_search(
                &(cafe),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "-o".to_owned(),
                    "\\w+".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_w.matched && (out_w == "caf\n")));
            let (h_u, out_u) = (t_search(
                &(cafe),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "-o".to_owned(),
                    "(?u)\\w+".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_u.matched && (out_u == "café\n")));
            let (h_us, out_us) = (t_search(
                &(cafe),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "-o".to_owned(),
                    "(?u:\\w+)".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_us.matched && (out_us == "café\n")));
            let (h_p, out_p) = (t_search(
                &(eacute),
                &([
                    "--no-unicode".to_owned(),
                    "--pcre2-unicode".to_owned(),
                    "-I".to_owned(),
                    "-o".to_owned(),
                    "\\w+".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_p.matched && (out_p == "é\n")));
            let (h_r, out_r) = (t_search(
                &(eacute),
                &([
                    "--pcre2-unicode".to_owned(),
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "-o".to_owned(),
                    "\\w+".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((!(h_r.matched) && (out_r.len() == 0)));
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:2420
/// v0.1.6 R3a: -F stays literal under byte-mode -w
#[test]
fn test_output_tests_2420() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v016_r3a".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut axb: String = (t_text(&(root), "axb", "axb\n"))?;
            let mut adotb: String = (t_text(&(root), "adotb", "a.b\n"))?;
            let mut abr: String = (t_text(&(root), "abr", "a[0\n"))?;
            let mut iflag: String = (t_text(&(root), "iflag", "(?i)ABC\n(?i)abc\n"))?;
            let (h_bad, out_bad) = (t_search(
                &(axb),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "-w".to_owned(),
                    "-F".to_owned(),
                    "--count-matches".to_owned(),
                    "a.b".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_bad.matched == false));
            assert!((out_bad.len() == 0));
            let (h_dot, out_dot) = (t_search(
                &(adotb),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "-w".to_owned(),
                    "-F".to_owned(),
                    "--count-matches".to_owned(),
                    "a.b".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_dot.matched && (out_dot == "1\n")));
            let (h_br, out_br) = (t_search(
                &(abr),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "-w".to_owned(),
                    "-F".to_owned(),
                    "--count-matches".to_owned(),
                    "a[0".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_br.matched && (out_br == "1\n")));
            let (h_cs, out_cs) = (t_search(
                &(iflag),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "-w".to_owned(),
                    "-F".to_owned(),
                    "-s".to_owned(),
                    "--count-matches".to_owned(),
                    "(?i)ABC".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_cs.matched && (out_cs == "1\n")));
            let (h_ci, out_ci) = (t_search(
                &(iflag),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "-w".to_owned(),
                    "-F".to_owned(),
                    "-i".to_owned(),
                    "--count-matches".to_owned(),
                    "(?i)ABC".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_ci.matched && (out_ci == "2\n")));
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:2445
/// v0.1.6 R3b: byte-mode -w accepts an ill-formed byte as a non-word neighbour
#[test]
fn test_output_tests_2445() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v016_r3b".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut ff1: String = (stream_raw(&(root), "ff1", b"\xfffoo\n"))?;
            let mut ff2: String = (stream_raw(&(root), "ff2", b"foo\xff\n"))?;
            let (h_ff1, out_ff1) = (t_search(
                &(ff1),
                &([
                    "--no-unicode".to_owned(),
                    "-a".to_owned(),
                    "-I".to_owned(),
                    "-w".to_owned(),
                    "--count-matches".to_owned(),
                    "foo".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_ff1.matched && (out_ff1 == "1\n")));
            let (h_ff2, out_ff2) = (t_search(
                &(ff2),
                &([
                    "--no-unicode".to_owned(),
                    "-a".to_owned(),
                    "-I".to_owned(),
                    "-w".to_owned(),
                    "--count-matches".to_owned(),
                    "foo".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_ff2.matched && (out_ff2 == "1\n")));
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:2461
/// v0.1.6 R3c: --crlf PCRE2 fallback validates the byte dialect
#[test]
fn test_output_tests_2461() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            assert!(
                (stream_engine_refuses(
                    &(vec![
                        "--crlf".to_owned(),
                        "-x".to_owned(),
                        "--no-unicode".to_owned(),
                        "[é]".to_owned()
                    ])
                ))?
            );
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:2469
/// v0.1.6 R3d: byte-mode empty matches step one byte, lazy or replaced
#[test]
fn test_output_tests_2469() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v016_r3d".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut eacute: String = (t_text(&(root), "eacute", "é\n"))?;
            let (h_lazy, out_lazy) = (t_search(
                &(eacute),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "--count-matches".to_owned(),
                    "a*?".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_lazy.matched && (out_lazy == "3\n")));
            let (h_rep, out_rep) = (t_search(
                &(eacute),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "-r".to_owned(),
                    "X".to_owned(),
                    "a*".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(
                (h_rep.matched
                    && (out_rep == String::from_utf8_lossy(b"X\xc3X\xa9X\n").into_owned()))
            );
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:2484
/// P0: --vimgrep emits one exact row per match on a 2048-match line (buffered and live)
#[test]
fn test_output_tests_2484() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let mut line: Vec<u8> = vec![65u8; 2048];
            (line).push(10u8);
            let mut data: &[u8] = (line).as_slice();
            let mut o: Options = (t_opts(&(["--vimgrep".to_owned(), ".".to_owned()])))?;
            let mut e: Engine = (Engine_new(&(o)))?;
            let mut found: Scan = (scan_block(data, &(o), &(e), None, true))?;
            assert!(((found.lines).len() == 1));
            assert!(((((found.lines)[0]).matches).len() == 2048));
            let mut buf: Bytes = Vec::<u8>::new();
            render_scan_block(
                &mut (buf),
                ("a.txt").as_bytes(),
                data,
                &(found),
                1,
                0,
                &(o),
                &(e),
                false,
            );
            let mut rendered: String = (utf8(&(buf)))?;
            assert!((std_text_count(&(rendered), "\n".to_owned()) == 2048));
            assert!((rendered).starts_with("a.txt:1:1:AAAA"));
            assert!((rendered).contains("a.txt:1:2048:"));
            let mut bshape: Shape = file_shape(&(o));
            let mut bsink: Bytes = Vec::<u8>::new();
            let mut bctx: Ctx = Ctx_new(0, 0);
            let mut _bh: FileHit = (search_slice_live(
                ("a.txt").as_bytes(),
                &(o),
                &(e),
                false,
                data,
                BinaryCheck::Checked,
                &mut (bsink),
                &mut (bctx),
                &(make_paint(("a.txt").as_bytes(), &(o), false, bshape)),
                bshape,
                SinkMode::Buffer,
            ))?;
            assert!(((utf8(&(bsink)))? == rendered));
            let mut small: Vec<u8> = vec![65u8; 200];
            (small).push(10u8);
            let mut sdata: &[u8] = (small).as_slice();
            let mut sfound: Scan = (scan_block(sdata, &(o), &(e), None, true))?;
            let mut sbuf: Bytes = Vec::<u8>::new();
            render_scan_block(
                &mut (sbuf),
                ("a.txt").as_bytes(),
                sdata,
                &(sfound),
                1,
                0,
                &(o),
                &(e),
                false,
            );
            let mut want: String = (utf8(&(sbuf)))?;
            let mut live: Bytes = Vec::<u8>::new();
            let mut emitted: usize = (render_scan_block_live(
                &mut (live),
                ("a.txt").as_bytes(),
                sdata,
                &(sfound),
                1,
                0,
                &(o),
                &(e),
                false,
                SinkMode::Flush,
            ))?;
            let mut got: String = (utf8(&(live)))?;
            assert!((emitted == got.len()));
            assert!((got == want));
            assert!((std_text_count(&(got), "\n".to_owned()) == 200));
            assert!((got).starts_with("a.txt:1:1:AAAA"));
            assert!((got).contains("a.txt:1:200:"));
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:2529
/// P1: --json base64s an invalid-UTF-8 giant line identically buffered and streamed
#[test]
fn test_output_tests_2529() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let mut pad: Vec<u8> = vec![128u8; 6000];
            let mut hitv: Vec<u8> = ("hit\n").as_bytes().to_vec();
            (pad).extend_from_slice(&((hitv).as_slice()));
            let mut data: &[u8] = (pad).as_slice();
            let mut o: Options =
                (t_opts(&(["-a".to_owned(), "--json".to_owned(), "hit".to_owned()])))?;
            let mut e: Engine = (Engine_new(&(o)))?;
            let mut b64: String = "".to_owned();
            std_enc_push_base64(&mut (b64), data, data.len(), std_enc_Base64::Standard);
            let mut want: String = format!(
                "{{\"type\":\"match\",\"data\":{{\"path\":{{\"text\":\"a.txt\"}},\"lines\":{{\"bytes\":\"{}\"}},\"line_number\":1,\"absolute_offset\":0,\"submatches\":[{{\"match\":{{\"text\":\"hit\"}},\"start\":6000,\"end\":6003}}]}}}}\n",
                b64
            );
            let mut found: Scan = (scan_block(data, &(o), &(e), None, true))?;
            assert!((((found.lines).len() == 1) && ((((found.lines)[0]).matches).len() == 1)));
            let mut buf: Bytes = Vec::<u8>::new();
            render_scan_block(
                &mut (buf),
                ("a.txt").as_bytes(),
                data,
                &(found),
                1,
                0,
                &(o),
                &(e),
                false,
            );
            assert!(((utf8(&(buf)))? == want));
            let mut live: Bytes = Vec::<u8>::new();
            let mut emitted: usize = (render_scan_block_live(
                &mut (live),
                ("a.txt").as_bytes(),
                data,
                &(found),
                1,
                0,
                &(o),
                &(e),
                false,
                SinkMode::Flush,
            ))?;
            assert!((emitted == want.len()));
            assert!(((utf8(&(live)))? == want));
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:2553
/// P1: -U -r keeps a replacement's newline and --json sees $0 across the block
#[test]
fn test_output_tests_2553() -> Result<(), TestError> {
    let mut o_a: Options = (argv_opts(
        &([
            "-U".to_owned(),
            "-F".to_owned(),
            "-e".to_owned(),
            "b\n".to_owned(),
            "-r".to_owned(),
            "[$0]".to_owned(),
            "-I".to_owned(),
            "-N".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("ab\ncb\n", &(o_a)))? == "a[b\n]c[b\n]\n"));
    let mut o_n: Options = (argv_opts(
        &([
            "-U".to_owned(),
            "-F".to_owned(),
            "-e".to_owned(),
            "b\n".to_owned(),
            "-r".to_owned(),
            "[$0]".to_owned(),
            "-N".to_owned(),
        ]),
    ))?;
    assert!(std_text_starts_with(
        &((whole_out("ab\ncb\n", &(o_n)))?),
        "a.txt:".to_owned()
    ));
    let mut o_x: Options = (argv_opts(
        &([
            "-U".to_owned(),
            "-F".to_owned(),
            "-e".to_owned(),
            "b\n".to_owned(),
            "-r".to_owned(),
            "X".to_owned(),
            "-I".to_owned(),
            "-N".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("ab\ncb\n", &(o_x)))? == "aXcX\n"));
    let mut o_na: Options = (argv_opts(
        &([
            "-U".to_owned(),
            "-n".to_owned(),
            "-F".to_owned(),
            "-e".to_owned(),
            "b\n".to_owned(),
            "-r".to_owned(),
            "[$0]".to_owned(),
            "-I".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("ab\ncb\n", &(o_na)))? == "1:a[b\n2:]c[b\n3:]\n"));
    let mut o_nb: Options = (argv_opts(
        &([
            "-U".to_owned(),
            "-n".to_owned(),
            "-F".to_owned(),
            "-e".to_owned(),
            "b\n".to_owned(),
            "-r".to_owned(),
            "[$0]".to_owned(),
            "-I".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("ab\ncd\ncb\n", &(o_nb)))? == "1:a[b\n2:]\n3:c[b\n4:]\n"));
    let mut o_j: Options = (argv_opts(
        &([
            "--json".to_owned(),
            "-U".to_owned(),
            "-F".to_owned(),
            "-e".to_owned(),
            "b\n".to_owned(),
            "-r".to_owned(),
            "[$0]".to_owned(),
        ]),
    ))?;
    assert!(std_text_contains(
        &((whole_out("ab\ncb\n", &(o_j)))?),
        "\"replacement\":{\"text\":\"[b\\n]\"}".to_owned()
    ));
    let mut o_ol: Options = (t_opts(
        &([
            "-U".to_owned(),
            "-F".to_owned(),
            "-N".to_owned(),
            "ab".to_owned(),
        ]),
    ))?;
    let mut e_ol: Engine = (Engine_new(&(o_ol)))?;
    let mut fmt_ol: Format = fmt_for(&(o_ol), false);
    assert!((fmt_ol.show_path && !(fmt_ol.show_line)));
    let mut data_ol: Vec<u8> = text("ab\ncd\n");
    let mut d_ol: &[u8] = (data_ol).as_slice();
    let mut blk_ol: MultiBlock = MultiBlock {
        start: 0,
        full_end: d_ol.len(),
        first_line: 1,
        line_count: 2,
        subs: vec![Submatch {
            start: 0,
            end: d_ol.len(),
        }],
    };
    let mut p_ol: &[u8] = b"dir/f.txt";
    let mut out_ol: Bytes = Vec::<u8>::new();
    let mut open_ol: bool = emit_multi_replace_block(
        &mut (out_ol),
        p_ol,
        d_ol,
        &(blk_ol),
        "X\nY\n",
        &(o_ol),
        fmt_ol,
        &(e_ol),
        true,
    );
    assert!((!(open_ol) && ((utf8(&(out_ol)))? == "X\ndir/f.txt:Y\n")));
    let mut empty_ol: Bytes = Vec::<u8>::new();
    let mut empty_open: bool = emit_multi_replace_block(
        &mut (empty_ol),
        p_ol,
        d_ol,
        &(blk_ol),
        "",
        &(o_ol),
        fmt_ol,
        &(e_ol),
        true,
    );
    assert!((empty_open && ((empty_ol).len() == 0)));
    let mut empty_stay: bool = emit_multi_replace_block(
        &mut (empty_ol),
        p_ol,
        d_ol,
        &(blk_ol),
        "",
        &(o_ol),
        fmt_ol,
        &(e_ol),
        false,
    );
    assert!((!(empty_stay) && ((empty_ol).len() == 0)));
    Ok(())
}

// apps/bgrep/output_tests.blood:2592
/// P1: --passthru -v keeps -o, -r, --json, and --vimgrep spans
#[test]
fn test_output_tests_2592() -> Result<(), TestError> {
    let mut base: String = "foobar\nbaz\n".to_owned();
    assert!(
        ((whole_out(
            &(base),
            &((argv_opts(
                &([
                    "--passthru".to_owned(),
                    "-v".to_owned(),
                    "-o".to_owned(),
                    "-I".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "1-foo\n2:baz\n")
    );
    assert!(
        ((whole_out(
            &(base),
            &((argv_opts(
                &([
                    "--passthru".to_owned(),
                    "-v".to_owned(),
                    "-r".to_owned(),
                    "X".to_owned(),
                    "-I".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "1-Xbar\n2:baz\n")
    );
    assert!(
        ((whole_out(
            &(base),
            &((argv_opts(
                &([
                    "--passthru".to_owned(),
                    "-v".to_owned(),
                    "-o".to_owned(),
                    "-r".to_owned(),
                    "X".to_owned(),
                    "-I".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "1-X\n2:baz\n")
    );
    assert!(
        ((whole_out(
            &(base),
            &((argv_opts(
                &([
                    "--passthru".to_owned(),
                    "-v".to_owned(),
                    "-n".to_owned(),
                    "-o".to_owned(),
                    "-I".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "1-foo\n2:baz\n")
    );
    let mut j: String = (whole_out(
        &(base),
        &((argv_opts(
            &([
                "--passthru".to_owned(),
                "-v".to_owned(),
                "--json".to_owned(),
                "foo".to_owned(),
            ]),
        ))?),
    ))?;
    assert!((std_text_count(&(j), "\"type\":\"context\"".to_owned()) == 1));
    assert!((std_text_count(&(j), "\"type\":\"match\"".to_owned()) == 1));
    assert!((j).contains("\"line_number\":1,\"absolute_offset\":0,\"submatches\":[{\"match\":{\"text\":\"foo\"},\"start\":0,\"end\":3}]"));
    assert!((j).contains("\"line_number\":2,\"absolute_offset\":7,\"submatches\":[]"));
    assert!(
        ((whole_out(
            &(base),
            &((t_opts(
                &([
                    "--passthru".to_owned(),
                    "-v".to_owned(),
                    "--vimgrep".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "a.txt-1-1-foobar\na.txt:2:baz\n")
    );
    assert!(
        ((whole_out(
            &(base),
            &((argv_opts(
                &([
                    "-U".to_owned(),
                    "-v".to_owned(),
                    "--passthru".to_owned(),
                    "-n".to_owned(),
                    "-I".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "1-foobar\n2:baz\n")
    );
    Ok(())
}

// apps/bgrep/output_tests.blood:2612
pub fn passthru_opt_eq(mut got: Option<usize>, mut want: usize) -> bool {
    match got {
        Some(v) => (v == want),
        None => false,
    }
}

// apps/bgrep/output_tests.blood:2619
pub fn passthru_stream_two(
    mut args: &[String],
    mut p1: &[u8],
    mut p2: &[u8],
) -> Result<(FileHit, StreamState, String), Many> {
    Ok({
        let mut opts: Options = (argv_opts(&(args)))?;
        let mut e: Engine = (Engine_new(&(opts)))?;
        let mut shape: Shape = file_shape(&(opts));
        let mut st: StreamState = StreamState {
            base: 0,
            line_no: 1,
            remaining: file_limit(&(opts)),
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
        let mut sink: Bytes = Vec::<u8>::with_capacity(256);
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
        let mut paint: Paint = make_paint(b"a.txt", &(opts), false, shape);
        (stream_part(
            b"a.txt",
            &(opts),
            &(e),
            &mut (st),
            &mut (sink),
            &mut (ctx),
            &(paint),
            shape,
            p1,
        ))?;
        (stream_part(
            b"a.txt",
            &(opts),
            &(e),
            &mut (st),
            &mut (sink),
            &mut (ctx),
            &(paint),
            shape,
            p2,
        ))?;
        let mut hit: FileHit = (finish_stream_ok(
            b"a.txt",
            &(opts),
            &(e),
            st,
            ((p1).len() + (p2).len()),
            &mut (sink),
            &mut (ctx),
            &(paint),
            shape,
            SinkMode::Buffer,
        ))?;
        (
            hit,
            st,
            String::from_utf8_lossy(&((sink).as_slice())).into_owned(),
        )
    })
}

// apps/bgrep/output_tests.blood:2637
/// passthru -v -m shares inverted-match budget across whole, null-data, and streamed output
#[test]
fn test_output_tests_2637() -> Result<(), TestError> {
    let mut doc: String = "a\nx\nb\nc\n".to_owned();
    let (hw, ow) = (cli_run_slice(
        &([
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "-I".to_owned(),
            "x".to_owned(),
        ]),
        &(doc),
        "a.txt",
        true,
    ))?;
    assert!(((hw.matched && (hw.matched_lines == 1)) && (hw.matches == 0)));
    assert!((ow == "1:a\n2-x\n3-b\n4-c\n"));
    let (hwp, owp) = (cli_run_slice(
        &([
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "x".to_owned(),
        ]),
        &(doc),
        "a.txt",
        false,
    ))?;
    assert!((hwp.matched && (hwp.matched_lines == 1)));
    assert!((owp == "a.txt:1:a\na.txt-2-x\na.txt-3-b\na.txt-4-c\n"));
    let (hw2, ow2) = (cli_run_slice(
        &([
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "-m".to_owned(),
            "2".to_owned(),
            "-I".to_owned(),
            "x".to_owned(),
        ]),
        &(doc),
        "a.txt",
        true,
    ))?;
    assert!((hw2.matched && (hw2.matched_lines == 2)));
    assert!((ow2 == "1:a\n2-x\n3:b\n4-c\n"));
    let (hw0, ow0) = (cli_run_slice(
        &([
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "-m".to_owned(),
            "0".to_owned(),
            "-I".to_owned(),
            "x".to_owned(),
        ]),
        &(doc),
        "a.txt",
        true,
    ))?;
    assert!(((!(hw0.matched) && (hw0.matched_lines == 0)) && (ow0 == "")));
    let (hall, oall) = (cli_run_slice(
        &([
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "-I".to_owned(),
            "x".to_owned(),
        ]),
        "x\nx\n",
        "a.txt",
        true,
    ))?;
    assert!(((!(hall.matched) && (hall.matched_lines == 0)) && (oall == "1-x\n2-x\n")));
    let (hq, oq) = (cli_run_slice(
        &([
            "--passthru".to_owned(),
            "-v".to_owned(),
            "-q".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "x".to_owned(),
        ]),
        &(doc),
        "a.txt",
        true,
    ))?;
    assert!(((hq.matched && (hq.matched_lines == 1)) && (oq == "")));
    let (hj, oj) = (cli_run_slice(
        &([
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "--json".to_owned(),
            "x".to_owned(),
        ]),
        &(doc),
        "a.txt",
        true,
    ))?;
    assert!(((hj.matched && (hj.matched_lines == 1)) && (hj.matches == 0)));
    assert!((std_text_count(&(oj), "\"type\":\"match\"".to_owned()) == 1));
    assert!((std_text_count(&(oj), "\"type\":\"context\"".to_owned()) == 3));
    assert!((oj).contains("\"matched_lines\":1,\"matches\":0"));
    let mut mdoc: String = "a\nx\ny\nb\nc\n".to_owned();
    let (hml, oml) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "-I".to_owned(),
            "x\\ny".to_owned(),
        ]),
        &(mdoc),
        "a.txt",
        true,
    ))?;
    assert!(((hml.matched && (hml.matched_lines == 3)) && (hml.matches == 0)));
    assert!((oml == "1:a\n2-x\n3-y\n4:b\n5:c\n"));
    let (hmlj, omlj) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "--json".to_owned(),
            "x\\ny".to_owned(),
        ]),
        &(mdoc),
        "a.txt",
        true,
    ))?;
    assert!(((hmlj.matched && (hmlj.matched_lines == 3)) && (hmlj.matches == 0)));
    assert!((std_text_count(&(omlj), "\"type\":\"match\"".to_owned()) == 3));
    assert!((std_text_count(&(omlj), "\"type\":\"context\"".to_owned()) == 2));
    assert!((omlj).contains("\"matched_lines\":3,\"matches\":0"));
    let (hml0, oml0) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "-m".to_owned(),
            "0".to_owned(),
            "-I".to_owned(),
            "x\\ny".to_owned(),
        ]),
        &(mdoc),
        "a.txt",
        true,
    ))?;
    assert!(((!(hml0.matched) && (hml0.matched_lines == 0)) && (oml0 == "")));
    let (hml0j, oml0j) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "-m".to_owned(),
            "0".to_owned(),
            "--json".to_owned(),
            "x\\ny".to_owned(),
        ]),
        &(mdoc),
        "a.txt",
        true,
    ))?;
    assert!(((!(hml0j.matched) && (hml0j.matched_lines == 0)) && (oml0j == "")));
    let (hml_all, oml_all) = (cli_run_slice(
        &([
            "-U".to_owned(),
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "-I".to_owned(),
            "x\\ny".to_owned(),
        ]),
        "x\ny\n",
        "a.txt",
        true,
    ))?;
    assert!(((!(hml_all.matched) && (hml_all.matched_lines == 0)) && (oml_all == "1-x\n2-y\n")));
    let mut nd: &[u8] = b"a\x00x\x00b\x00c\x00";
    let mut o_nd: Options = (argv_opts(
        &([
            "--null-data".to_owned(),
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "-I".to_owned(),
            "x".to_owned(),
        ]),
    ))?;
    let mut e_nd: Engine = (Engine_new(&(o_nd)))?;
    let mut sh_nd: Shape = file_shape(&(o_nd));
    let mut sink_nd: Bytes = Vec::<u8>::new();
    let mut ctx_nd: Ctx = Ctx_new(0, 0);
    let mut h_nd: FileHit = (search_slice(
        b"a.txt",
        &(o_nd),
        &(e_nd),
        false,
        nd,
        BinaryCheck::Checked,
        &mut (sink_nd),
        &mut (ctx_nd),
        &(make_paint(b"a.txt", &(o_nd), false, sh_nd)),
        sh_nd,
    ))?;
    let mut want_nd: &[u8] = b"1:a\x002-x\x003-b\x004-c\x00";
    assert!(
        ((h_nd.matched && (h_nd.matched_lines == 1))
            && std_bytes_eq(&((sink_nd).as_slice()), want_nd))
    );
    let mut o_ndj: Options = (argv_opts(
        &([
            "--null-data".to_owned(),
            "--passthru".to_owned(),
            "-n".to_owned(),
            "-v".to_owned(),
            "-m".to_owned(),
            "1".to_owned(),
            "--json".to_owned(),
            "x".to_owned(),
        ]),
    ))?;
    let mut e_ndj: Engine = (Engine_new(&(o_ndj)))?;
    let mut sh_ndj: Shape = file_shape(&(o_ndj));
    let mut sink_ndj: Bytes = Vec::<u8>::new();
    let mut ctx_ndj: Ctx = Ctx_new(0, 0);
    let mut h_ndj: FileHit = (search_slice(
        b"a.txt",
        &(o_ndj),
        &(e_ndj),
        false,
        nd,
        BinaryCheck::Checked,
        &mut (sink_ndj),
        &mut (ctx_ndj),
        &(make_paint(b"a.txt", &(o_ndj), false, sh_ndj)),
        sh_ndj,
    ))?;
    let mut out_ndj: String = String::from_utf8_lossy(&((sink_ndj).as_slice())).into_owned();
    assert!((h_ndj.matched && (h_ndj.matched_lines == 1)));
    assert!((std_text_count(&(out_ndj), "\"type\":\"match\"".to_owned()) == 1));
    assert!((std_text_count(&(out_ndj), "\"type\":\"context\"".to_owned()) == 3));
    assert!((out_ndj).contains("\"matched_lines\":1,\"matches\":0"));
    {
        let _layers = layer("std.os.Libc");
        {
            let (hs, sts, os) = (passthru_stream_two(
                &([
                    "--passthru".to_owned(),
                    "-n".to_owned(),
                    "-v".to_owned(),
                    "-m".to_owned(),
                    "1".to_owned(),
                    "-I".to_owned(),
                    "x".to_owned(),
                ]),
                b"a\n",
                b"x\nb\nc\n",
            ))?;
            assert!(((hs.matched && (hs.matched_lines == 1)) && (hs.matches == 0)));
            assert!(
                (((sts.matched_lines == 1) && passthru_opt_eq(sts.remaining, 0)) && !(sts.done))
            );
            assert!((os == "1:a\n2-x\n3-b\n4-c\n"));
            let (hsj, stj, osj) = (passthru_stream_two(
                &([
                    "--passthru".to_owned(),
                    "-n".to_owned(),
                    "-v".to_owned(),
                    "-m".to_owned(),
                    "1".to_owned(),
                    "--json".to_owned(),
                    "x".to_owned(),
                ]),
                b"a\n",
                b"x\nb\nc\n",
            ))?;
            assert!(((hsj.matched && (hsj.matched_lines == 1)) && (stj.matched_lines == 1)));
            assert!((std_text_count(&(osj), "\"type\":\"begin\"".to_owned()) == 1));
            assert!((std_text_count(&(osj), "\"type\":\"match\"".to_owned()) == 1));
            assert!((std_text_count(&(osj), "\"type\":\"context\"".to_owned()) == 3));
            assert!((std_text_count(&(osj), "\"type\":\"end\"".to_owned()) == 1));
            assert!((osj).contains("\"matched_lines\":1,\"matches\":0"));
            let (hp, stp, op) = (passthru_stream_two(
                &([
                    "--passthru".to_owned(),
                    "-n".to_owned(),
                    "-v".to_owned(),
                    "-m".to_owned(),
                    "2".to_owned(),
                    "-I".to_owned(),
                    "x".to_owned(),
                ]),
                b"x\nx\na\n",
                b"b\nc\n",
            ))?;
            assert!(((hp.matched && (hp.matched_lines == 2)) && passthru_opt_eq(stp.remaining, 0)));
            assert!((op == "1-x\n2-x\n3:a\n4:b\n5-c\n"));
            let (hsq, stq, osq) = (passthru_stream_two(
                &([
                    "--passthru".to_owned(),
                    "-v".to_owned(),
                    "-q".to_owned(),
                    "-m".to_owned(),
                    "1".to_owned(),
                    "x".to_owned(),
                ]),
                b"a\n",
                b"x\nb\nc\n",
            ))?;
            assert!(
                (((hsq.matched && (hsq.matched_lines == 1)) && passthru_opt_eq(stq.remaining, 0))
                    && (osq == ""))
            );
            let (hsnd, stnd, osnd) = (passthru_stream_two(
                &([
                    "--null-data".to_owned(),
                    "--passthru".to_owned(),
                    "-n".to_owned(),
                    "-v".to_owned(),
                    "-m".to_owned(),
                    "1".to_owned(),
                    "-I".to_owned(),
                    "x".to_owned(),
                ]),
                b"a\x00",
                b"x\x00b\x00c\x00",
            ))?;
            assert!(
                ((hsnd.matched && (hsnd.matched_lines == 1)) && passthru_opt_eq(stnd.remaining, 0))
            );
            let mut bsnd: Vec<u8> = (osnd).as_bytes().to_vec();
            assert!(std_bytes_eq(&((bsnd).as_slice()), want_nd));
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:2741
/// P1: --vimgrep/-o columns and offsets follow the rewritten line
#[test]
fn test_output_tests_2741() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "aba\n",
            &((t_opts(
                &([
                    "--vimgrep".to_owned(),
                    "-o".to_owned(),
                    "-r".to_owned(),
                    "XX".to_owned(),
                    "a".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:1:XX\na.txt:1:4:XX\n")
    );
    assert!(
        ((whole_out(
            "xabyab\n",
            &((argv_opts(
                &([
                    "-N".to_owned(),
                    "-r".to_owned(),
                    "$1".to_owned(),
                    "-o".to_owned(),
                    "-b".to_owned(),
                    "(a)b".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:a\na.txt:3:a\n")
    );
    assert!(
        ((whole_out(
            "aXbXc\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-o".to_owned(),
                    "-b".to_owned(),
                    "--column".to_owned(),
                    "-r".to_owned(),
                    "ZZZZ".to_owned(),
                    "X".to_owned()
                ])
            ))?)
        ))? == "1:2:1:ZZZZ\n1:7:6:ZZZZ\n")
    );
    Ok(())
}

// apps/bgrep/output_tests.blood:2747
/// P1: --crlf counts a final $ on an unterminated EOF line
#[test]
fn test_output_tests_2747() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "a\r\nb",
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "--count-matches".to_owned(),
                    "-I".to_owned(),
                    "$".to_owned()
                ])
            ))?)
        ))? == "2\r\n")
    );
    assert!(
        ((whole_out(
            "a\r\nb",
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-c".to_owned(),
                    "-I".to_owned(),
                    "$".to_owned()
                ])
            ))?)
        ))? == "2\r\n")
    );
    let mut j: String = (whole_out(
        "a\r\nb",
        &((argv_opts(&(["--crlf".to_owned(), "--json".to_owned(), "$".to_owned()])))?),
    ))?;
    assert!((j).contains("\"matched_lines\":2"));
    assert!((j).contains("\"line_number\":2,\"absolute_offset\":3,\"submatches\":[]"));
    assert!((std_text_count(&(j), "\"type\":\"match\"".to_owned()) == 2));
    Ok(())
}

// apps/bgrep/output_tests.blood:2756
/// P1: -c/--count-matches count a match inside the after-context window
#[test]
fn test_output_tests_2756() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "a\na\na\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-C".to_owned(),
                    "1".to_owned(),
                    "-c".to_owned(),
                    "-m".to_owned(),
                    "2".to_owned(),
                    "a".to_owned()
                ])
            ))?)
        ))? == "3\n")
    );
    assert!(
        ((whole_out(
            "a\nx\na\nx\na\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-C".to_owned(),
                    "1".to_owned(),
                    "-c".to_owned(),
                    "-m".to_owned(),
                    "2".to_owned(),
                    "a".to_owned()
                ])
            ))?)
        ))? == "2\n")
    );
    assert!(
        ((whole_out(
            "a\na\na\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-A".to_owned(),
                    "2".to_owned(),
                    "-c".to_owned(),
                    "-m".to_owned(),
                    "1".to_owned(),
                    "a".to_owned()
                ])
            ))?)
        ))? == "3\n")
    );
    assert!(
        ((whole_out(
            "a\na\na\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-B".to_owned(),
                    "1".to_owned(),
                    "-c".to_owned(),
                    "-m".to_owned(),
                    "2".to_owned(),
                    "a".to_owned()
                ])
            ))?)
        ))? == "2\n")
    );
    assert!(
        ((whole_out(
            "a\na\na\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-C".to_owned(),
                    "1".to_owned(),
                    "--count-matches".to_owned(),
                    "-m".to_owned(),
                    "2".to_owned(),
                    "a".to_owned()
                ])
            ))?)
        ))? == "3\n")
    );
    Ok(())
}

// apps/bgrep/output_tests.blood:2764
/// P1: true multiline -U -v --passthru matches rg 16.0.0
#[test]
fn test_output_tests_2764() -> Result<(), TestError> {
    let mut doc: String = "aa\na\nb\ncc\n".to_owned();
    assert!(
        ((whole_out(
            &(doc),
            &((argv_opts(
                &([
                    "-U".to_owned(),
                    "-v".to_owned(),
                    "--passthru".to_owned(),
                    "-n".to_owned(),
                    "-I".to_owned(),
                    "a\\nb".to_owned()
                ])
            ))?)
        ))? == "1:aa\n2-a\n3-b\n4:cc\n")
    );
    assert!(
        ((whole_out(
            &(doc),
            &((argv_opts(
                &([
                    "-U".to_owned(),
                    "-v".to_owned(),
                    "--passthru".to_owned(),
                    "-o".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "a\\nb".to_owned()
                ])
            ))?)
        ))? == "aa\na\nb\ncc\n")
    );
    assert!(
        ((whole_out(
            &(doc),
            &((argv_opts(
                &([
                    "-U".to_owned(),
                    "-v".to_owned(),
                    "--passthru".to_owned(),
                    "-r".to_owned(),
                    "X".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "a\\nb".to_owned()
                ])
            ))?)
        ))? == "aa\na\nb\ncc\n")
    );
    let mut j: String = (whole_out(
        &(doc),
        &((argv_opts(
            &([
                "-U".to_owned(),
                "-v".to_owned(),
                "--passthru".to_owned(),
                "--json".to_owned(),
                "a\\nb".to_owned(),
            ]),
        ))?),
    ))?;
    assert!((std_text_count(&(j), "\"type\":\"match\"".to_owned()) == 2));
    assert!((std_text_count(&(j), "\"type\":\"context\"".to_owned()) == 2));
    assert!((j).contains("\"matched_lines\":2,\"matches\":0"));
    Ok(())
}

// apps/bgrep/output_tests.blood:2775
/// homebrew-tap #36: --mmap/--no-mmap parse last-wins and the run settles ripgrep's map choice
#[test]
fn test_output_tests_2775() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc");
        {
            assert!(matches!(
                ((parse_argv(&(["x".to_owned()])))?).mmap,
                MmapMode::Auto
            ));
            assert!(matches!(
                ((parse_argv(&(["--mmap".to_owned(), "x".to_owned()])))?).mmap,
                MmapMode::Always
            ));
            assert!(matches!(
                ((parse_argv(&(["--mmap".to_owned(), "--no-mmap".to_owned(), "x".to_owned()])))?)
                    .mmap,
                MmapMode::Never
            ));
            assert!(matches!(
                ((parse_argv(&(["--no-mmap".to_owned(), "--mmap".to_owned(), "x".to_owned()])))?)
                    .mmap,
                MmapMode::Always
            ));
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_n36_run".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut file: Bytes = (named_put(&(root), b"a.txt", b"needle\n"))?;
            let mut o: Options = named_opts(MmapMode::Auto);
            o.roots = vec![(file).clone()];
            assert!(matches!(mmap_for_run(&(o), 0u8), MmapMode::Always));
            assert!(matches!(mmap_for_run(&(o), 2u8), MmapMode::Always));
            assert!(matches!(mmap_for_run(&(o), 1u8), MmapMode::Never));
            o.mmap = MmapMode::Always;
            assert!(matches!(mmap_for_run(&(o), 1u8), MmapMode::Never));
            o.mmap = MmapMode::Never;
            assert!(matches!(mmap_for_run(&(o), 0u8), MmapMode::Never));
            o.mmap = MmapMode::Auto;
            o.roots = vec![(file).clone(), path_bytes((root).as_bytes())];
            assert!(matches!(mmap_for_run(&(o), 0u8), MmapMode::Never));
            o.roots = vec![path_bytes(b"-")];
            assert!(matches!(mmap_for_run(&(o), 0u8), MmapMode::Never));
            o.roots = vec![
                (file).clone(),
                (file).clone(),
                (file).clone(),
                (file).clone(),
                (file).clone(),
                (file).clone(),
                (file).clone(),
                (file).clone(),
                (file).clone(),
                (file).clone(),
            ];
            assert!(matches!(mmap_for_run(&(o), 0u8), MmapMode::Always));
            (o.roots).push((file).clone());
            assert!(matches!(mmap_for_run(&(o), 0u8), MmapMode::Never));
            o.implicit_root = true;
            o.roots = vec![path_bytes(b".")];
            assert!(matches!(mmap_for_run(&(o), 0u8), MmapMode::Never));
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:2815
/// homebrew-tap #36: a mapped stop prints owed -B lines and counts its match like rg --stats
#[test]
fn test_output_tests_2815() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_n36_stop".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut fill: Bytes = Vec::<u8>::new();
            for i in 1..6001 {
                (fill).extend_from_slice(("filler ").as_bytes());
                let mut digits: Bytes = Vec::<u8>::new();
                (digits).push_u64(i);
                for _k in (digits).len()..6 {
                    (fill).push(48u8);
                }
                (fill).extend_from_slice(&((digits).as_slice()));
                (fill).push(NL);
            }
            let mut bm: Bytes = (fill).clone();
            (bm).extend_from_slice(
                b"ctx_before_1\nctx_before_2\nneedle \x00 match\nneedle after\n",
            );
            let mut bm_path: Bytes = (named_put(&(root), b"bm.txt", &((bm).as_slice())))?;
            let mut b2: Bytes = (fill).clone();
            (b2).extend_from_slice(b"pre line\nctx \x00 line\nneedle x\n");
            let mut b2_path: Bytes = (named_put(&(root), b"b2.txt", &((b2).as_slice())))?;
            let mut o: Options = named_opts(MmapMode::Always);
            o.line_number = true;
            o.before = 2;
            let mut got_bm: Bytes = (named_search(&((bm_path).as_slice()), &(o)))?;
            let mut want_bm: Bytes = Vec::<u8>::new();
            (want_bm).extend_from_slice(b"6001-ctx_before_1\n6002-ctx_before_2\n");
            let mut notice_bm: Bytes = named_notice(84033);
            (want_bm).extend_from_slice(&((notice_bm).as_slice()));
            assert!(std_bytes_eq(
                &((got_bm).as_slice()),
                &((want_bm).as_slice())
            ));
            let (hit_b2, got_b2) = (named_hit(&((b2_path).as_slice()), &(o)))?;
            assert!(!(hit_b2.matched));
            assert!(std_bytes_eq(&((got_b2).as_slice()), b"6001-pre line\n"));
            let mut body: Bytes = named_late2();
            let mut late2: Bytes = (named_put(&(root), b"late2.txt", &((body).as_slice())))?;
            let mut st_map: Options = named_opts(MmapMode::Always);
            st_map.stats = true;
            let (hit_map, _out_map) = (named_hit(&((late2).as_slice()), &(st_map)))?;
            assert!(((hit_map.matched_lines == 10001) && (hit_map.searched == 118901)));
            let mut st_read: Options = named_opts(MmapMode::Never);
            st_read.stats = true;
            let (hit_read, _out_read) = (named_hit(&((late2).as_slice()), &(st_read)))?;
            assert!(((hit_read.matched_lines == 5554) && (hit_read.searched == 65529)));
        }
    };
    Ok(())
}

// apps/bgrep/output_tests.blood:2868
/// push_path_styled percent-encodes ESC, BEL, C1 and URI-unsafe bytes in OSC-8 URLs
#[test]
fn test_output_tests_2868() -> Result<(), TestError> {
    let mut opts: Options = (t_opts(
        &([
            "--color".to_owned(),
            "always".to_owned(),
            "--hyperlink-format".to_owned(),
            "default".to_owned(),
            "needle".to_owned(),
        ]),
    ))?;
    let mut fmt: Format = fmt_for(&(opts), true);
    let mut bad: Vec<u8> = vec![
        b'.', b'/', b'b', b'a', b'd', 0x1Bu8, 0x5Cu8, b'x', 0x07u8, b'y', 0x9Bu8, b' ', b'#', b'?',
        b'%', b'.', b't', b'x', b't',
    ];
    let mut out: Bytes = Vec::<u8>::new();
    push_path_styled(&mut (out), &((bad).as_slice()), fmt);
    let mut raw: &[u8] = (out).as_slice();
    let mut prefix: String = "\x1b]8;;file://".to_owned();
    assert!((raw.len() > prefix.len()));
    assert!(std_bytes_eq(
        &(&(raw)[0..prefix.len()]),
        (prefix).as_bytes()
    ));
    let mut end_url: usize = prefix.len();
    while ((end_url + 1) < raw.len()) {
        if ((raw)[end_url] == 0x1Bu8) && ((raw)[(end_url + 1)] == 0x5Cu8) {
            break;
        };
        end_url += 1;
    }
    assert!(((end_url + 1) < raw.len()));
    let mut url: String = (std_bytes_to_str(&(&(raw)[prefix.len()..end_url])))?;
    let mut want: String = if (std_os_target_os() == 2u8) {
        "./bad%1B/x%07y%9B%20%23%3F%25.txt".to_owned()
    } else {
        "./bad%1B%5Cx%07y%9B%20%23%3F%25.txt".to_owned()
    };
    assert!((url == want));
    for b in (&(raw)[prefix.len()..end_url]).iter().cloned() {
        assert!(((b >= 0x21u8) && (b <= 0x7Eu8)));
    }
    Ok(())
}
