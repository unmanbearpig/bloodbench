// Ported from apps/bgrep/l1_bgrep_fast_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/l1_bgrep_fast_tests.blood:6
pub fn l1_naive_span_count(mut data: &[u8], mut needle: &[u8], mut word: bool) -> usize {
    if ((needle.len() == 0) || (data.len() < needle.len())) {
        return 0;
    };
    let mut last: usize = (data.len() - needle.len());
    let mut at: usize = 0;
    let mut count: usize = 0;
    while (at <= last) {
        if lit_holds(data, at, needle) && (!(word) || word_ok(data, at, (at + needle.len()))) {
            count += 1;
            at = (at + needle.len());
        } else {
            at += 1;
        };
    }
    count
}

// apps/bgrep/l1_bgrep_fast_tests.blood:22
pub fn l1_scan_span_count(
    mut data: &[u8],
    mut e: &Engine,
    mut opts: &Options,
) -> Result<usize, Errno> {
    Ok({
        let mut found: Scan = (scan_block(data, &(*opts), &(*e), None, true))?;
        submatch_total(&(found))
    })
}

// apps/bgrep/l1_bgrep_fast_tests.blood:27
/// L1 exact literal active cursor matches naive across 256B and 128B blocks with -w
#[test]
fn test_l1_bgrep_fast_tests_27() -> Result<(), TestError> {
    let mut buf: Bytes = Vec::<u8>::with_capacity(4096);
    let mut parts: &[String] = &([
        "fn ".to_owned(),
        "fn".to_owned(),
        "xfn".to_owned(),
        "fn_x".to_owned(),
        "_fn".to_owned(),
        " fnx ".to_owned(),
        "fn ".to_owned(),
        "\n".to_owned(),
    ]);
    let mut i: usize = 0;
    while (i < 520) {
        (buf).extend_from_slice(((parts)[(i % parts.len())]).as_bytes());
        i += 1;
    }
    let mut data: &[u8] = (buf).as_slice();
    let mut needle: &[u8] = b"fn";
    let mut want: usize = l1_naive_span_count(data, needle, true);
    assert!((want > 100));
    let mut s: CollectSink = CollectSink_new();
    drive_exact_pair_plan(
        data,
        needle,
        make_lit_probe(needle, false),
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        None,
        &mut (s),
    );
    assert!(
        (submatch_total(
            &(Scan {
                lines: s.lines.clone(),
                binary: false
            })
        ) == want)
    );
    Ok(())
}

// apps/bgrep/l1_bgrep_fast_tests.blood:44
/// L1 cached Engine.Literal probe matches fallback probe for -w and small files
#[test]
fn test_l1_bgrep_fast_tests_44() -> Result<(), TestError> {
    let mut opts: Options = (t_opts(&(["-F".to_owned(), "-w".to_owned(), "fn".to_owned()])))?;
    let mut data: &[u8] = &(("fn fnx _fn fn\nfn_x fn\n").as_bytes().to_vec());
    let mut cached: Engine = make_literal_engine(("fn").as_bytes().to_vec(), false, false);
    let mut fallback: Engine = Engine::Literal {
        needle: ("fn").as_bytes().to_vec(),
        fold: false,
        fold_needle: None,
        probe: None,
        has_nl: false,
    };
    let mut want: usize = l1_naive_span_count(data, b"fn", true);
    assert!((want == 3));
    assert!(((l1_scan_span_count(data, &(cached), &(opts)))? == want));
    assert!(((l1_scan_span_count(data, &(fallback), &(opts)))? == want));
    assert!(((count_block(data, &(opts), &(cached), None))? == 2));
    assert!(((count_block(data, &(opts), &(fallback), None))? == 2));
    Ok(())
}

// apps/bgrep/l1_bgrep_fast_tests.blood:57
/// L1 regex whole-buffer direct emit matches CollectSink line scan
#[test]
fn test_l1_bgrep_fast_tests_57() -> Result<(), TestError> {
    let mut opts: Options = (t_opts(&(["ab+c".to_owned()])))?;
    let mut e: Engine = (Engine_new(&(opts)))?;
    let mut data: &[u8] = &(("abbbc\nno\nabc\nabbbbbbc\nab\n").as_bytes().to_vec());
    let mut count: usize = (count_block(data, &(opts), &(e), None))?;
    let mut found: Scan = (scan_block(data, &(opts), &(e), None, false))?;
    assert!(((count == 3) && ((found.lines).len() == 3)));
    assert!(
        (((((found.lines)[0]).number == 1) && (((found.lines)[1]).number == 3))
            && (((found.lines)[2]).number == 4))
    );
    Ok(())
}

// apps/bgrep/l1_bgrep_fast_tests.blood:67
pub fn l1_push_u16le(mut b: &mut Bytes, mut s: &str) -> () {
    for i in 0..(*s).len() {
        (*b).push((s).as_bytes()[i]);
        (*b).push(0u8);
    }
}

// apps/bgrep/l1_bgrep_fast_tests.blood:74
/// L1 scan_human_block_reuse restores path and preserves buffers on PCRE error
#[test]
fn test_l1_bgrep_fast_tests_74() -> Result<(), TestError> {
    let mut opts: Options = (argv_opts(&(["-H".to_owned(), "-F".to_owned(), "hit".to_owned()])))?;
    let mut e: Engine = (Engine_new(&(opts)))?;
    let mut path_buf: Bytes = Vec::<u8>::with_capacity(32);
    (path_buf).extend_from_slice(("dir/file.txt").as_bytes());
    let mut orig_len: usize = (path_buf).len();
    let mut out: Bytes = Vec::<u8>::with_capacity(64);
    (out).extend_from_slice(("before\n").as_bytes());
    let mut hh: HumanHit = (scan_human_block_reuse(
        b"hit\nmiss\n",
        &mut (path_buf),
        1,
        &(opts),
        &(e),
        None,
        &mut (out),
    ))?;
    assert!((hh.matched_lines == 1));
    assert!(((path_buf).len() == orig_len));
    assert!((String::from_utf8_lossy(&((path_buf).as_slice())).into_owned() == "dir/file.txt"));
    assert!(
        (String::from_utf8_lossy(&((out).as_slice())).into_owned()
            == "before\ndir/file.txt:1:hit\n")
    );
    let mut evil_b: Vec<u8> = vec![b'a'; 43];
    (evil_b)[40] = b'!';
    (evil_b)[41] = b'b';
    (evil_b)[42] = b'\n';
    let mut o_ev: Options =
        (argv_opts(&(["-H".to_owned(), "-P".to_owned(), "((a+)+)b\\1".to_owned()])))?;
    let mut e_ev: Engine = (Engine_new(&(o_ev)))?;
    let mut path_ev: Bytes = Vec::<u8>::with_capacity(32);
    (path_ev).extend_from_slice(("dir/evil.txt").as_bytes());
    let mut ev_len: usize = (path_ev).len();
    let mut out_ev: Bytes = Vec::<u8>::with_capacity(32);
    (out_ev).extend_from_slice(("kept\n").as_bytes());
    let mut code: i32 = 0;
    match (|| -> Result<_, Errno> {
        Ok({
            let _ = (scan_human_block_reuse(
                &((evil_b).as_slice()),
                &mut (path_ev),
                1,
                &(o_ev),
                &(e_ev),
                None,
                &mut (out_ev),
            ))?;
        })
    })() {
        Ok(value) => value,
        Err(Errno { code: c }) => {
            code = c;
        }
    };
    assert!((code == ERR_PCRE_MATCH_LIMIT));
    assert!(((path_ev).len() == ev_len));
    assert!((String::from_utf8_lossy(&((path_ev).as_slice())).into_owned() == "dir/evil.txt"));
    assert!((String::from_utf8_lossy(&((out_ev).as_slice())).into_owned() == "kept\n"));
    Ok(())
}

// apps/bgrep/l1_bgrep_fast_tests.blood:111
/// L1 walked UTF-16LE BOM huge file keeps match before late NUL
#[test]
fn test_l1_bgrep_fast_tests_111() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_u16_late_nul".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut path: String = std_path_join(&(root), "u16.txt");
            let mut b: Bytes = Vec::<u8>::with_capacity(620000);
            (b).push(0xFFu8);
            (b).push(0xFEu8);
            let mut line: String =
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n".to_owned();
            let mut chars: usize = 0;
            while (chars < 32800) {
                l1_push_u16le(&mut (b), &(line));
                chars += line.len();
            }
            l1_push_u16le(&mut (b), "needle\n");
            chars += 7;
            while (chars < 40000) {
                l1_push_u16le(&mut (b), &(line));
                chars += line.len();
            }
            (b).push(0u8);
            (b).push(0u8);
            chars += 1;
            while (chars < 270000) {
                l1_push_u16le(&mut (b), &(line));
                chars += line.len();
            }
            assert!(((b).len() > 524288));
            (std_sys_Fs_write(&(path), &((b).into_vec())))?;
            let mut opts: Options = (argv_opts(&(["needle".to_owned()])))?;
            let (m, had_err, _, out): (bool, bool, Totals, String) =
                (run_par_dir(&(root), &(opts), false, 2))?;
            assert!((m && !(had_err)));
            assert!((out).contains("needle"));
        }
    };
    Ok(())
}

// apps/bgrep/l1_bgrep_fast_tests.blood:147
/// L1 --passthru -v unterminated EOF line advances by terminators only
#[test]
fn test_l1_bgrep_fast_tests_147() -> Result<(), TestError> {
    let mut opts: Options = (argv_opts(
        &([
            "--passthru".to_owned(),
            "-v".to_owned(),
            "-n".to_owned(),
            "-I".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    let mut e: Engine = (Engine_new(&(opts)))?;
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
    let mut sink: Bytes = Vec::<u8>::with_capacity(128);
    let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
    let mut shape: Shape = file_shape(&(opts));
    let mut paint: Paint = make_paint(b"a.txt", &(opts), false, shape);
    let mut data: Vec<u8> = text("foo\nbar");
    (stream_part(
        b"a.txt",
        &(opts),
        &(e),
        &mut (st),
        &mut (sink),
        &mut (ctx),
        &(paint),
        shape,
        &((data).as_slice()),
    ))?;
    assert!((st.line_no == 2));
    assert!(((utf8(&(sink)))? == "1-foo\n2:bar\n"));
    Ok(())
}

// apps/bgrep/l1_bgrep_fast_tests.blood:164
/// L1 lean_read_in_dir continues past full buffer, BOM, and boundary NUL without reopening
#[test]
fn test_l1_bgrep_fast_tests_164() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc,std.sys.SystemFs");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_lean_read".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            let mut trust: bool = lean_trusts_short_eof(&(dir), false);
            let mut sizes: &[usize] = &([
                0, 1, 4095, 4096, 65535, 65536, 65537, 131072, 262143, 262144, 262145,
            ]);
            let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let mut policy: ReadPolicy = ReadPolicy {
                binary: BinaryScan::Check,
                encoding: Encoding::Auto,
                known_size: None,
                expect_reg: true,
            };
            for si in 0..sizes.len() {
                let mut sz: usize = (sizes)[si];
                let mut nm: String = format!("f_{}.txt", sz);
                let mut raw: Bytes = Vec::<u8>::with_capacity(sz);
                for k in 0..sz {
                    (raw).push(if ((k + 1) == sz) { b'Z' } else { b'a' });
                }
                (std_sys_Fs_write(&(std_path_join(&(root), &(nm))), &((raw).into_vec())))?;
                let mut nb: Bytes = make_cstr_bytes(&((nm).as_bytes().to_vec()));
                let mut loaded: Load =
                    lean_read_in_dir(&(dir), &(nb), 0, nm.len(), &mut (scratch), policy, trust);
                match loaded.clone() {
                    Load::Whole => {
                        assert!((sz < WALKED_WHOLE_MAX));
                        assert!(((scratch).len() == sz));
                        if (sz > 0) {
                            assert!(((scratch).as_bytes()[(sz - 1)] == b'Z'));
                        };
                    }
                    Load::Huge { fd: fd, size: size } => {
                        std_os_close_quiet(fd.clone());
                        assert!((sz >= WALKED_WHOLE_MAX));
                        assert!((size == sz));
                        assert!((((scratch).len() <= sz) && ((scratch).len() >= READ_BLOCK)));
                    }
                    Load::HugeBom { fd: fd, .. } => {
                        std_os_close_quiet(fd.clone());
                        assert!(false);
                    }
                    Load::Binary { .. } => {
                        assert!(false)
                    }
                    Load::Failed { .. } => {
                        assert!(false)
                    }
                };
            }
            let mut bom_nm: String = "bom_big.txt".to_owned();
            let mut bom: Bytes = Vec::<u8>::with_capacity(70003);
            (bom).push(0xEFu8);
            (bom).push(0xBBu8);
            (bom).push(0xBFu8);
            for _k in 0..70000 {
                (bom).push(b'b');
            }
            (std_sys_Fs_write(&(std_path_join(&(root), &(bom_nm))), &((bom).into_vec())))?;
            let mut cold: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let mut bom_nb: Bytes = make_cstr_bytes(&((bom_nm).as_bytes().to_vec()));
            let mut bl: Load = lean_read_in_dir(
                &(dir),
                &(bom_nb),
                0,
                bom_nm.len(),
                &mut (cold),
                policy,
                trust,
            );
            match bl.clone() {
                Load::Whole => {
                    assert!(((cold).len() == 70000))
                }
                Load::Huge { fd: fd, .. } => {
                    std_os_close_quiet(fd.clone());
                    assert!(false);
                }
                Load::HugeBom { fd: fd, .. } => {
                    std_os_close_quiet(fd.clone());
                    assert!(false);
                }
                Load::Binary { .. } => {
                    assert!(false)
                }
                Load::Failed { .. } => {
                    assert!(false)
                }
            };
            let mut bin_nm: String = "bin_late.dat".to_owned();
            let mut bin: Bytes = Vec::<u8>::with_capacity(300000);
            for k in 0..300000 {
                (bin).push(if (k == 100000) { 0u8 } else { b'c' });
            }
            (std_sys_Fs_write(&(std_path_join(&(root), &(bin_nm))), &((bin).into_vec())))?;
            let mut bin_nb: Bytes = make_cstr_bytes(&((bin_nm).as_bytes().to_vec()));
            let mut bres: Load = lean_read_in_dir(
                &(dir),
                &(bin_nb),
                0,
                bin_nm.len(),
                &mut (scratch),
                policy,
                trust,
            );
            match bres.clone() {
                Load::Binary {
                    at: at,
                    stream: stream,
                } => {
                    assert!(((at == 100000) && stream));
                }
                Load::Huge { fd: fd, .. } => {
                    std_os_close_quiet(fd.clone());
                    assert!(false);
                }
                Load::HugeBom { fd: fd, .. } => {
                    std_os_close_quiet(fd.clone());
                    assert!(false);
                }
                Load::Whole => {
                    assert!(false)
                }
                Load::Failed { .. } => {
                    assert!(false)
                }
            };
        }
    };
    Ok(())
}

// apps/bgrep/l1_bgrep_fast_tests.blood:236
pub fn l1_alt_dispatch(
    mut data: &[u8],
    mut from: usize,
    mut plan: &AltPlan,
    mut word: bool,
) -> Option<Submatch> {
    let mut mode: u8 = 0u8;
    let mut fp: usize = 0;
    alt_next_dispatch(data, from, &(*plan), word, &mut (mode), &mut (fp))
}

// apps/bgrep/l1_bgrep_fast_tests.blood:242
/// L1 AltPlan common_pair matches leftmost-first, word, limit, suffix-shared, and fallbacks
#[test]
fn test_l1_bgrep_fast_tests_242() -> Result<(), TestError> {
    let mut n1: Vec<Vec<u8>> = vec![text("kmalloc"), text("kzalloc"), text("kcalloc")];
    let mut p1: AltPlan = AltPlan_build(&(n1), false);
    match p1.common_pair {
        Some(cp) => {
            assert!(cp.c1_rare)
        }
        None => {
            assert!(false)
        }
    };
    let mut hay: Bytes = Vec::<u8>::with_capacity(1024);
    for _i in 0..40 {
        (hay).extend_from_slice(("k0 k1 k2 k3 ").as_bytes());
    }
    (hay).extend_from_slice(("\nxkmalloc kmalloc kzalloc_2 kcalloc\n").as_bytes());
    for _i in 0..40 {
        (hay).extend_from_slice(("XXXX YYYY ZZZZ ").as_bytes());
    }
    (hay).extend_from_slice(("kcalloc").as_bytes());
    let mut data: &[u8] = (hay).as_slice();
    let mut s_all: CollectSink = CollectSink_new();
    drive_alternation_plan(
        data,
        &(p1),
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
        &mut (s_all),
    );
    assert!(
        (submatch_total(
            &(Scan {
                lines: s_all.lines.clone(),
                binary: false
            })
        ) == 5)
    );
    let mut s_word: CollectSink = CollectSink_new();
    drive_alternation_plan(
        data,
        &(p1),
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        None,
        &mut (s_word),
    );
    assert!(
        (submatch_total(
            &(Scan {
                lines: s_word.lines.clone(),
                binary: false
            })
        ) == 3)
    );
    let mut s_lim: CollectSink = CollectSink_new();
    drive_alternation_plan(
        data,
        &(p1),
        MatchFlags {
            fold: false,
            word: false,
            spans: false,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        Some(1),
        &mut (s_lim),
    );
    assert!(((s_lim.lines).len() == 1));
    match l1_alt_dispatch(data, 0, &(p1), false) {
        Some(m) => {
            assert!(((m.start == 482) && (m.end == 489)));
        }
        _ => {
            assert!(false)
        }
    };
    match l1_alt_dispatch(data, 0, &(p1), true) {
        Some(m) => {
            assert!(((m.start == 490) && (m.end == 497)));
        }
        _ => {
            assert!(false)
        }
    };
    match l1_alt_dispatch(data, 483, &(p1), false) {
        Some(m) => {
            assert!(((m.start == 490) && (m.end == 497)));
        }
        _ => {
            assert!(false)
        }
    };
    match l1_alt_dispatch(data, (data.len() - 7), &(p1), true) {
        Some(m) => {
            assert!(((m.start == (data.len() - 7)) && (m.end == data.len())));
        }
        _ => {
            assert!(false)
        }
    };
    assert!(matches!(
        l1_alt_dispatch(data, (data.len() - 6), &(p1), false),
        None
    ));
    let mut sp_buf: Bytes = Vec::<u8>::with_capacity(800);
    for _i in 0..40 {
        (sp_buf).extend_from_slice(("abcd efgh ").as_bytes());
    }
    (sp_buf).extend_from_slice(("kmalloc").as_bytes());
    for _i in 0..30 {
        (sp_buf).extend_from_slice(("abcd efgh ").as_bytes());
    }
    (sp_buf).extend_from_slice(("kzalloc").as_bytes());
    let mut sp_data: &[u8] = (sp_buf).as_slice();
    let mut s_sp: CollectSink = CollectSink_new();
    drive_alternation_plan(
        sp_data,
        &(p1),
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
        &mut (s_sp),
    );
    assert!(
        (submatch_total(
            &(Scan {
                lines: s_sp.lines.clone(),
                binary: false
            })
        ) == 2)
    );
    match l1_alt_dispatch(sp_data, 0, &(p1), false) {
        Some(m) => {
            assert!(((m.start == 400) && (m.end == 407)));
        }
        _ => {
            assert!(false)
        }
    };
    match l1_alt_dispatch(sp_data, 17, &(p1), false) {
        Some(m) => {
            assert!(((m.start == 400) && (m.end == 407)));
        }
        _ => {
            assert!(false)
        }
    };
    match l1_alt_dispatch(sp_data, 401, &(p1), false) {
        Some(m) => {
            assert!(((m.start == 707) && (m.end == 714)));
        }
        _ => {
            assert!(false)
        }
    };
    assert!(matches!(l1_alt_dispatch(sp_data, 708, &(p1), false), None));
    assert!(matches!(
        l1_alt_dispatch(&(&(sp_data)[0..400]), 0, &(p1), false),
        None
    ));
    let mut s_sp_miss: CollectSink = CollectSink_new();
    drive_alternation_plan(
        &(&(sp_data)[0..400]),
        &(p1),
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
        &mut (s_sp_miss),
    );
    assert!(((s_sp_miss.lines).len() == 0));
    let mut p_short: AltPlan = AltPlan_build(&(vec![text("kfoo"), text("kfoobar")]), false);
    let mut p_long: AltPlan = AltPlan_build(&(vec![text("kfoobar"), text("kfoo")]), false);
    assert!(matches!(p_short.common_pair, Some(_)));
    assert!(matches!(p_long.common_pair, Some(_)));
    match l1_alt_dispatch(b"xx kfoobar yy", 0, &(p_short), false) {
        Some(m) => {
            assert!(((m.start == 3) && (m.end == 7)));
        }
        _ => {
            assert!(false)
        }
    };
    match l1_alt_dispatch(b"xx kfoobar yy", 0, &(p_long), false) {
        Some(m) => {
            assert!(((m.start == 3) && (m.end == 10)));
        }
        _ => {
            assert!(false)
        }
    };
    match l1_alt_dispatch(b"kfoobar xx kfoobar yy", 1, &(p_short), false) {
        Some(m) => {
            assert!(((m.start == 11) && (m.end == 15)));
        }
        _ => {
            assert!(false)
        }
    };
    match l1_alt_dispatch(b"kfoobar xx kfoobar yy", 1, &(p_long), false) {
        Some(m) => {
            assert!(((m.start == 11) && (m.end == 18)));
        }
        _ => {
            assert!(false)
        }
    };
    let mut p_suf: AltPlan = AltPlan_build(&(vec![text("malloc_k"), text("calloc_k")]), false);
    match p_suf.common_pair {
        Some(cp) => {
            assert!(((cp.k1 > cp.k2) && cp.c1_rare))
        }
        None => {
            assert!(false)
        }
    };
    match l1_alt_dispatch(b"zz calloc_k", 0, &(p_suf), false) {
        Some(m) => {
            assert!(((m.start == 3) && (m.end == 11)));
        }
        _ => {
            assert!(false)
        }
    };
    match l1_alt_dispatch(b"malloc_k zz calloc_k", 1, &(p_suf), false) {
        Some(m) => {
            assert!(((m.start == 12) && (m.end == 20)));
        }
        _ => {
            assert!(false)
        }
    };
    let mut suf_buf: Bytes = Vec::<u8>::with_capacity(420);
    for _i in 0..40 {
        (suf_buf).extend_from_slice(("abcd efgh ").as_bytes());
    }
    (suf_buf).extend_from_slice(("calloc_k").as_bytes());
    let mut suf_data: &[u8] = (suf_buf).as_slice();
    match l1_alt_dispatch(suf_data, 13, &(p_suf), false) {
        Some(m) => {
            assert!(((m.start == 400) && (m.end == 408)));
        }
        _ => {
            assert!(false)
        }
    };
    let mut s_suf: CollectSink = CollectSink_new();
    drive_alternation_plan(
        suf_data,
        &(p_suf),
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
        &mut (s_suf),
    );
    assert!(
        (submatch_total(
            &(Scan {
                lines: s_suf.lines.clone(),
                binary: false
            })
        ) == 1)
    );
    let mut p_empty: AltPlan =
        AltPlan_build(&(vec![text("kmalloc"), text(""), text("kzalloc")]), false);
    assert!(matches!(p_empty.common_pair, None));
    let mut p_fold: AltPlan = AltPlan_build(&(vec![text("kmalloc"), text("kzalloc")]), true);
    assert!(matches!(p_fold.common_pair, None));
    Ok(())
}

// apps/bgrep/l1_bgrep_fast_tests.blood:376
/// L1 common_pair_next scans dense false positives to EOF without bailing when small_pair and teddy are absent
#[test]
fn test_l1_bgrep_fast_tests_376() -> Result<(), TestError> {
    let mut needles: Vec<Vec<u8>> = vec![text("kmalloc"), text("kzalloc")];
    let mut plan: AltPlan = AltPlan_build(&(needles), false);
    plan.small_pair = None;
    plan.teddy = None;
    let mut cp: AltCommonPair = match plan.common_pair {
        Some(c) => c,
        None => {
            assert!(false);
            return Ok(());
        }
    };
    let mut min_len: usize = plan.min_len;
    let mut blocks: usize = 60;
    let mut raw: Vec<u8> = vec![113u8; (blocks * min_len)];
    let mut bi: usize = 0;
    while (bi < blocks) {
        (raw)[((bi * min_len) + cp.k1)] = cp.c1;
        (raw)[((bi * min_len) + cp.k2)] = cp.c2;
        bi += 1;
    }
    let mut pad_to: usize = ((raw).len() + 32usize);
    while ((raw).len() < pad_to) {
        (raw).push(b'x');
    }
    let mut data: &[u8] = (raw).as_slice();
    let mut starts: usize = (((data).len() - min_len) + 1usize);
    assert!((((blocks - 1usize) * min_len) < (starts - 1usize)));
    let mut slot: &[u8] = (plan.slot).as_slice();
    let mut a: &[u8] = (&(data)[cp.k1..(cp.k1 + starts)]);
    let mut b: &[u8] = (&(data)[cp.k2..(cp.k2 + starts)]);
    let mut at: usize = 0;
    let mut rare: bool = (cp.c1_rare && (starts >= 256));
    let mut fp: usize = 0;
    let mut bailed: bool = true;
    let mut res: Option<Submatch> = common_pair_next(
        data,
        0,
        a,
        b,
        starts,
        cp,
        &(plan),
        slot,
        false,
        &mut (at),
        &mut (rare),
        &mut (fp),
        &mut (bailed),
    );
    assert!(matches!(res, None));
    assert!(!(bailed));
    assert!((at == starts));
    assert!((fp >= 32));
    let mut cm: u8 = 0u8;
    let mut cfp: usize = 0usize;
    let mut cres: Option<Submatch> =
        alt_next_common_pair(data, 0, cp, &(plan), false, &mut (cm), &mut (cfp));
    assert!(
        (if let None = (cres)
            && (cm != 3u8)
        {
            true
        } else {
            false
        })
    );
    let mut xbuf: Vec<u8> = vec![b'x'; 300usize];
    let mut xdata: &[u8] = (xbuf).as_slice();
    let mut xstarts: usize = (((xdata).len() - min_len) + 1usize);
    let mut xslot: &[u8] = (plan.slot).as_slice();
    let mut xa: &[u8] = (&(xdata)[cp.k1..(cp.k1 + xstarts)]);
    let mut xb: &[u8] = (&(xdata)[cp.k2..(cp.k2 + xstarts)]);
    let mut xat: usize = 0usize;
    let mut xrare: bool = true;
    let mut xfp: usize = 0usize;
    let mut xbailed: bool = false;
    let mut xres: Option<Submatch> = common_pair_next(
        xdata,
        0,
        xa,
        xb,
        xstarts,
        cp,
        &(plan),
        xslot,
        false,
        &mut (xat),
        &mut (xrare),
        &mut (xfp),
        &mut (xbailed),
    );
    assert!(
        (if let None = (xres)
            && (xat == xstarts)
            && !(xbailed)
        {
            true
        } else {
            false
        })
    );
    let mut bail_needles: Vec<Vec<u8>> = vec![text("kmalloc"), text("kzalloc"), text("kcalloc")];
    let mut bail_plan: AltPlan = AltPlan_build(&(bail_needles), false);
    assert!(matches!(bail_plan.common_pair, Some(_)));
    assert!(((matches!(bail_plan.small_pair, Some(_))) || (matches!(bail_plan.teddy, Some(_)))));
    let mut bcp: AltCommonPair = match bail_plan.common_pair {
        Some(c) => c,
        None => {
            assert!(false);
            return Ok(());
        }
    };
    let mut bmin: usize = bail_plan.min_len;
    let mut braw: Vec<u8> = vec![113u8; (blocks * bmin)];
    let mut bj: usize = 0;
    while (bj < blocks) {
        (braw)[((bj * bmin) + bcp.k1)] = bcp.c1;
        (braw)[((bj * bmin) + bcp.k2)] = bcp.c2;
        bj += 1;
    }
    let mut bpad_to: usize = ((braw).len() + 32usize);
    while ((braw).len() < bpad_to) {
        (braw).push(b'x');
    }
    let mut bdata: &[u8] = (braw).as_slice();
    let mut bstarts: usize = (((bdata).len() - bmin) + 1usize);
    let mut bslot: &[u8] = (bail_plan.slot).as_slice();
    let mut ba: &[u8] = (&(bdata)[bcp.k1..(bcp.k1 + bstarts)]);
    let mut bb: &[u8] = (&(bdata)[bcp.k2..(bcp.k2 + bstarts)]);
    let mut bat: usize = 0usize;
    let mut brare: bool = (bcp.c1_rare && (bstarts >= 256));
    let mut bfp: usize = 0usize;
    let mut bbailed: bool = false;
    let mut bres: Option<Submatch> = common_pair_next(
        bdata,
        0,
        ba,
        bb,
        bstarts,
        bcp,
        &(bail_plan),
        bslot,
        false,
        &mut (bat),
        &mut (brare),
        &mut (bfp),
        &mut (bbailed),
    );
    assert!(
        (if let None = (bres)
            && bbailed
            && (bat < bstarts)
            && (bfp >= 32)
        {
            true
        } else {
            false
        })
    );
    let mut bm: u8 = 0u8;
    let mut bcfp: usize = 0usize;
    let mut bcres: Option<Submatch> =
        alt_next_common_pair(bdata, 0, bcp, &(bail_plan), false, &mut (bm), &mut (bcfp));
    assert!(
        (if let None = (bcres)
            && (bm == 3u8)
        {
            true
        } else {
            false
        })
    );
    let mut e32: Vec<u8> = vec![113u8; (32usize * bmin)];
    let mut ej: usize = 0;
    while (ej < 32usize) {
        (e32)[((ej * bmin) + bcp.k1)] = bcp.c1;
        (e32)[((ej * bmin) + bcp.k2)] = bcp.c2;
        ej += 1;
    }
    let mut e32d: &[u8] = (e32).as_slice();
    let mut e32s: usize = (((e32d).len() - bmin) + 1usize);
    assert!(((31usize * bmin) == (e32s - 1usize)));
    let mut e32a: &[u8] = (&(e32d)[bcp.k1..(bcp.k1 + e32s)]);
    let mut e32b: &[u8] = (&(e32d)[bcp.k2..(bcp.k2 + e32s)]);
    let mut e32at: usize = 0usize;
    let mut e32rare: bool = false;
    let mut e32fp: usize = 0usize;
    let mut e32bailed: bool = false;
    let mut e32res: Option<Submatch> = common_pair_next(
        e32d,
        0,
        e32a,
        e32b,
        e32s,
        bcp,
        &(bail_plan),
        bslot,
        false,
        &mut (e32at),
        &mut (e32rare),
        &mut (e32fp),
        &mut (e32bailed),
    );
    assert!(
        (if let None = (e32res)
            && (e32at == e32s)
            && !(e32bailed)
            && (e32fp == 32usize)
        {
            true
        } else {
            false
        })
    );
    Ok(())
}

// apps/bgrep/l1_bgrep_fast_tests.blood:484
/// L1 lean unsorted walk donates huge-file siblings and preserves rel_off across nested dirs
#[test]
fn test_l1_bgrep_fast_tests_484() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_lean_donate".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut sub: String = std_path_join(&(root), "sub");
            (std_os_mkdir_all(sub.to_owned()))?;
            let mut big: Bytes = Vec::<u8>::with_capacity((PAR_HUGE_MIN + 64));
            for _i in 0..(PAR_HUGE_MIN / 8) {
                (big).extend_from_slice(("aaaaaaaa").as_bytes());
            }
            (big).extend_from_slice(("\nkmalloc(1)\n").as_bytes());
            (std_sys_Fs_write(&(std_path_join(&(sub), "00_big.c")), &((big).into_vec())))?;
            for i in 0..12 {
                let mut body: String = if ((i % 2) == 0) {
                    format!("kzalloc({})\n", i)
                } else {
                    "nothing\n".to_owned()
                };
                (std_sys_Fs_write(&(format!("{}/s_{}.c", sub, i)), &(text(&(body)))))?;
            }
            (std_sys_Fs_write(
                &(std_path_join(&(root), "top.c")),
                &(text("kcalloc(1, 2)\n")),
            ))?;
            let mut opts: Options = (argv_opts(
                &([
                    "--no-ignore".to_owned(),
                    "--hidden".to_owned(),
                    "-a".to_owned(),
                    "-H".to_owned(),
                    "-n".to_owned(),
                    "kmalloc|kzalloc|kcalloc".to_owned(),
                ]),
            ))?;
            let (m, had_err, _, out): (bool, bool, Totals, String) =
                (run_par_dir(&(root), &(opts), false, 4))?;
            assert!((m && !(had_err)));
            assert!((std_bytes_count_byte(&((out).as_bytes().to_vec()), NL) == 8));
            assert!((out).contains("sub/00_big.c"));
            assert!((out).contains("top.c"));
            let mut mdir: String = std_path_join(&(root), "wm");
            (std_os_mkdir_all(mdir.to_owned()))?;
            let mut filler: String =
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcde\n".to_owned();
            let mut clean: Bytes = Vec::<u8>::with_capacity((HUGE + 256usize));
            (clean).extend_from_slice(b"WM_TOP\n");
            for _i in 0usize..16_384usize {
                (clean).extend_from_slice((filler).as_bytes());
            }
            (clean).extend_from_slice(b"WM_MID\n");
            for _i in 0usize..16_384usize {
                (clean).extend_from_slice((filler).as_bytes());
            }
            (clean).extend_from_slice(b"WM_TAIL");
            (std_sys_Fs_write(
                &(std_path_join(&(mdir), "clean.txt")),
                &((clean).into_vec()),
            ))?;
            let mut lnul: Vec<u8> = vec![b'x'; (HUGE + 128usize)];
            (lnul)[0] = b'W';
            (lnul)[1] = b'M';
            (lnul)[2] = b'_';
            (lnul)[3] = b'\n';
            (lnul)[READ_BLOCK] = 0u8;
            (lnul)[(CHUNK + 8usize)] = b'\n';
            (std_sys_Fs_write(&(std_path_join(&(mdir), "nul64k.txt")), &(lnul)))?;
            let mut bom: Vec<u8> = vec![b'b'; (HUGE + 64usize)];
            (bom)[0] = 0xEFu8;
            (bom)[1] = 0xBBu8;
            (bom)[2] = 0xBFu8;
            (bom)[3] = b'W';
            (bom)[4] = b'M';
            (bom)[5] = b'_';
            (bom)[6] = b'\n';
            (std_sys_Fs_write(&(std_path_join(&(mdir), "bom.txt")), &(bom)))?;
            let mut modes: &[&[String]] = &([
                &[
                    "--no-ignore".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "-H".to_owned(),
                    "-c".to_owned(),
                    "-F".to_owned(),
                    "WM_".to_owned(),
                ],
                &[
                    "--no-ignore".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "-H".to_owned(),
                    "-n".to_owned(),
                    "-F".to_owned(),
                    "WM_".to_owned(),
                ],
                &[
                    "--no-ignore".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "-l".to_owned(),
                    "-F".to_owned(),
                    "WM_".to_owned(),
                ],
                &[
                    "--no-ignore".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "--files-without-match".to_owned(),
                    "-F".to_owned(),
                    "WM_".to_owned(),
                ],
                &[
                    "--no-ignore".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "-H".to_owned(),
                    "-c".to_owned(),
                    "-m".to_owned(),
                    "2".to_owned(),
                    "-F".to_owned(),
                    "WM_".to_owned(),
                ],
            ]);
            for argv in (modes).iter().copied() {
                let mut o_on: Options = (argv_opts(&(argv)))?;
                o_on.walk_mmap = true;
                let mut o_off: Options = (argv_opts(&(argv)))?;
                o_off.walk_mmap = false;
                let (m1, e1, t1, s1) = (run_par_dir(&(mdir), &(o_on), false, 1usize))?;
                let (m2, e2, t2, s2) = (run_par_dir(&(mdir), &(o_off), false, 1usize))?;
                assert!(
                    (((((m1 == m2) && !(e1)) && !(e2)) && (t1.lines == t2.lines)) && (s1 == s2))
                );
                let (m3, e3, t3, s3) = (run_par_dir(&(mdir), &(o_on), false, 4usize))?;
                let (m4, e4, t4, s4) = (run_par_dir(&(mdir), &(o_off), false, 4usize))?;
                assert!(
                    (((((m3 == m4) && !(e3)) && !(e4)) && (t3.lines == t4.lines)) && (s3 == s4))
                );
            }
            let mut fdir: String = std_path_join(&(root), "fs");
            (std_os_mkdir_all(fdir.to_owned()))?;
            let mut fsz: usize = (FLAT_STRIPE_MIN + 1024usize);
            let mut f1: Vec<u8> = vec![b'a'; fsz];
            (f1)[0] = b'W';
            (f1)[1] = b'M';
            (f1)[2] = b'_';
            (f1)[3] = b'\n';
            let mut k: usize = 1024usize;
            while (k < fsz) {
                (f1)[k] = b'\n';
                k += 1024usize;
            }
            (std_sys_Fs_write(&(std_path_join(&(fdir), "a.txt")), &(f1)))?;
            let mut f2: Vec<u8> = vec![b'b'; fsz];
            (f2)[0] = b'W';
            (f2)[1] = b'M';
            (f2)[2] = b'_';
            (f2)[3] = b'\n';
            (f2)[(CHUNK + 5usize)] = 0u8;
            let mut j: usize = 1024usize;
            while (j < fsz) {
                (f2)[j] = b'\n';
                j += 1024usize;
            }
            (std_sys_Fs_write(&(std_path_join(&(fdir), "b.txt")), &(f2)))?;
            let mut fc_on: Options = (argv_opts(
                &([
                    "--no-ignore".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "-H".to_owned(),
                    "-c".to_owned(),
                    "-F".to_owned(),
                    "WM_".to_owned(),
                ]),
            ))?;
            fc_on.walk_mmap = true;
            let mut fc_off: Options = (argv_opts(
                &([
                    "--no-ignore".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "-H".to_owned(),
                    "-c".to_owned(),
                    "-F".to_owned(),
                    "WM_".to_owned(),
                ]),
            ))?;
            fc_off.walk_mmap = false;
            let (fm1, fe1, ft1, fs1) = (run_par_dir(&(fdir), &(fc_on), false, 4usize))?;
            let (fm2, fe2, ft2, fs2) = (run_par_dir(&(fdir), &(fc_off), false, 4usize))?;
            assert!(
                ((((((fm1 && (fm1 == fm2)) && !(fe1)) && !(fe2)) && (ft1.lines == 1usize))
                    && (ft2.lines == 1usize))
                    && (fs1 == fs2))
            );
            if std_os_linux() {
                let mut lsz: usize = HUGE;
                let mut lbuf: Vec<u8> = vec![b'x'; lsz];
                let mut li: usize = 0usize;
                while (li < 109226usize) {
                    (lbuf)[((li * 3usize) + 2usize)] = b'\n';
                    li += 1usize;
                }
                (lbuf)[((109226usize * 3usize) + 1usize)] = 0u8;
                let mut lp: String = std_path_join(&(root), "late_flush.txt");
                (std_sys_Fs_write(&(lp), &(lbuf)))?;
                let mut lo: Options = (argv_opts(
                    &([
                        "-j1".to_owned(),
                        "--block-buffered".to_owned(),
                        "-I".to_owned(),
                        "-F".to_owned(),
                        "x".to_owned(),
                    ]),
                ))?;
                lo.walk_mmap = true;
                let mut le: Engine = (Engine_new(&(lo)))?;
                let mut lfd: std_os_Fd = (std_os_open(lp.to_owned(), sys::O_RDONLY, 0u32))?;
                defer!(std_os_close_quiet(lfd.clone()));
                let mut lc: Bytes = Vec::<u8>::new();
                let mut lsink: Bytes = Vec::<u8>::new();
                let mut lctx: Ctx = Ctx_new(0usize, 0usize);
                let mut lshape: Shape = file_shape(&(lo));
                let mut lpaint: Paint = make_paint((lp).as_bytes(), &(lo), false, lshape);
                let mut lres: Option<FileHit> = (try_search_walked_huge_mapped(
                    (lp).as_bytes(),
                    &(lo),
                    &(le),
                    &(lfd),
                    lsz,
                    &mut (lc),
                    &mut (lsink),
                    &mut (lctx),
                    &(lpaint),
                    lshape,
                    SinkMode::Flush,
                ))?;
                assert!(
                    (if let None = (lres)
                        && ((lsink).len() == 0usize)
                    {
                        true
                    } else {
                        false
                    })
                );
            };
        }
    };
    Ok(())
}

// apps/bgrep/l1_bgrep_fast_tests.blood:587
pub fn l1_read_fifo_chunks(
    mut dir: &std_os_DirFd,
    mut root: &str,
    mut name: &str,
    mut script: &str,
    mut scratch: &mut Bytes,
    mut policy: ReadPolicy,
) -> Result<Load, IoError> {
    Ok({
        let mut fifo: String = std_path_join(root, name);
        let mut mk: std_sys_Command = std_sys_command("/usr/bin/env");
        std_sys_arg(&mut (mk), "sh");
        std_sys_arg(&mut (mk), "-c");
        std_sys_arg(
            &mut (mk),
            &(format!(
                "mkfifo '{}' && ( ( ({}) > '{}' ) </dev/null >/dev/null 2>&1 & )",
                fifo, script, fifo
            )),
        );
        let _ = (std_sys_Process_run_status(mk.clone()))?;
        let mut nb: Bytes = make_cstr_bytes(&((name).as_bytes().to_vec()));
        lean_read_in_dir(
            &(*dir),
            &(nb),
            0,
            (*name).len(),
            &mut (*scratch),
            policy,
            true,
        )
    })
}

// apps/bgrep/l1_bgrep_fast_tests.blood:601
pub fn l1_drain_huge_decoded(mut load: Load, mut scratch: &mut Bytes) -> Option<Bytes> {
    match load.clone() {
        Load::Huge { fd: fd, size: size } => {
            defer!(std_os_close_quiet(fd.clone()));
            if (size != 0usize) {
                return None;
            };
            let mut ok: bool = match (|| -> Result<_, Errno> {
                Ok({
                    {
                        loop {
                            if (((*scratch).read_from_fd(fd.clone(), READ_BLOCK))? == 0usize) {
                                break;
                            };
                        }
                    };
                    true
                })
            })() {
                Ok(value) => value,
                Err(Errno { .. }) => false,
            };
            if !(ok) {
                return None;
            };
            let (mut tc, bskip) = Transcoder_sniff(Encoding::Auto, &((*scratch).as_slice()));
            if !(Transcoder_needs_decode(tc)) {
                return None;
            };
            let mut out: Bytes = Vec::<u8>::new();
            let mut rv: &[u8] = (*scratch).as_slice();
            if (rv.len() > bskip) {
                Transcoder_decode_chunk(&mut (tc), &(&(rv)[bskip..rv.len()]), true, &mut (out));
            };
            Some(out.clone())
        }
        other => {
            let _ = close_load(other.clone());
            None
        }
    }
}

// apps/bgrep/l1_bgrep_fast_tests.blood:627
/// L1 lean_read_in_dir does not truncate short-read BOM files or miss split BOMs
#[test]
fn test_l1_bgrep_fast_tests_627() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc,std.sys.SystemFs,std.sys.SystemProcess");
        {
            if (std_os_target_os() >= 2u8) {
                return Ok(());
            };
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_bom_short".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            let mut policy: ReadPolicy = ReadPolicy {
                binary: BinaryScan::Check,
                encoding: Encoding::Auto,
                known_size: None,
                expect_reg: true,
            };
            let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let mut t1: LoadTag = close_load(
                (l1_read_fifo_chunks(
                    &(dir),
                    &(root),
                    "utf8_short.fifo",
                    "/usr/bin/env printf '\\357\\273\\277x\\n'; sleep 0.15; /usr/bin/env printf 'TAIL\\n'",
                    &mut (scratch),
                    policy,
                ))?,
            );
            assert!(
                ((matches!(t1, LoadTag::Whole))
                    && std_bytes_eq(&((scratch).as_slice()), b"x\nTAIL\n"))
            );
            let mut t2: LoadTag = close_load(
                (l1_read_fifo_chunks(
                    &(dir),
                    &(root),
                    "utf8_3chunk.fifo",
                    "/usr/bin/env printf '\\357\\273\\277x\\n'; sleep 0.15; /usr/bin/env printf 'MID\\n'; sleep 0.15; /usr/bin/env printf 'TAIL\\n'",
                    &mut (scratch),
                    policy,
                ))?,
            );
            assert!(
                ((matches!(t2, LoadTag::Whole))
                    && std_bytes_eq(&((scratch).as_slice()), b"x\nMID\nTAIL\n"))
            );
            let mut t3: LoadTag = close_load(
                (l1_read_fifo_chunks(
                    &(dir),
                    &(root),
                    "utf8_split1.fifo",
                    "/usr/bin/env printf '\\357'; sleep 0.15; /usr/bin/env printf '\\273\\277x\\n'; sleep 0.15; /usr/bin/env printf 'TAIL\\n'",
                    &mut (scratch),
                    policy,
                ))?,
            );
            assert!(
                ((matches!(t3, LoadTag::Whole))
                    && std_bytes_eq(&((scratch).as_slice()), b"x\nTAIL\n"))
            );
            let mut t4: LoadTag = close_load(
                (l1_read_fifo_chunks(
                    &(dir),
                    &(root),
                    "utf8_split2.fifo",
                    "/usr/bin/env printf '\\357\\273'; sleep 0.15; /usr/bin/env printf '\\277x\\n'; sleep 0.15; /usr/bin/env printf 'TAIL\\n'",
                    &mut (scratch),
                    policy,
                ))?,
            );
            assert!(
                ((matches!(t4, LoadTag::Whole))
                    && std_bytes_eq(&((scratch).as_slice()), b"x\nTAIL\n"))
            );
            let mut t5: LoadTag = close_load(
                (l1_read_fifo_chunks(
                    &(dir),
                    &(root),
                    "utf8_split111.fifo",
                    "/usr/bin/env printf '\\357'; sleep 0.15; /usr/bin/env printf '\\273'; sleep 0.15; /usr/bin/env printf '\\277'; sleep 0.15; /usr/bin/env printf 'TAIL\\n'",
                    &mut (scratch),
                    policy,
                ))?,
            );
            assert!(
                ((matches!(t5, LoadTag::Whole))
                    && std_bytes_eq(&((scratch).as_slice()), b"TAIL\n"))
            );
            let mut t6: LoadTag = close_load(
                (l1_read_fifo_chunks(
                    &(dir),
                    &(root),
                    "trunc1.fifo",
                    "/usr/bin/env printf '\\357'",
                    &mut (scratch),
                    policy,
                ))?,
            );
            assert!(
                (((matches!(t6, LoadTag::Whole)) && ((scratch).len() == 1))
                    && ((scratch).as_bytes()[0] == 0xEFu8))
            );
            let mut t7: LoadTag = close_load(
                (l1_read_fifo_chunks(
                    &(dir),
                    &(root),
                    "trunc2.fifo",
                    "/usr/bin/env printf '\\357'; sleep 0.15; /usr/bin/env printf '\\273'",
                    &mut (scratch),
                    policy,
                ))?,
            );
            assert!(
                ((((matches!(t7, LoadTag::Whole)) && ((scratch).len() == 2))
                    && ((scratch).as_bytes()[0] == 0xEFu8))
                    && ((scratch).as_bytes()[1] == 0xBBu8))
            );
            let mut l8: Load = (l1_read_fifo_chunks(
                &(dir),
                &(root),
                "utf16le_split.fifo",
                "/usr/bin/env printf '\\377'; sleep 0.15; /usr/bin/env printf '\\376x\\000\\n\\000'; sleep 0.15; /usr/bin/env printf 'T\\000A\\000I\\000L\\000\\n\\000'",
                &mut (scratch),
                policy,
            ))?;
            let mut d8: Option<Bytes> = l1_drain_huge_decoded(l8.clone(), &mut (scratch));
            let Some(dec8) = (d8.clone()) else {
                assert!(false);
                return Ok(());
            };
            assert!(std_bytes_eq(&((dec8).as_slice()), b"x\nTAIL\n"));
            let mut l9: Load = (l1_read_fifo_chunks(
                &(dir),
                &(root),
                "utf16be_split.fifo",
                "/usr/bin/env printf '\\376'; sleep 0.15; /usr/bin/env printf '\\377\\000x\\000\\n'; sleep 0.15; /usr/bin/env printf '\\000T\\000A\\000I\\000L\\000\\n'",
                &mut (scratch),
                policy,
            ))?;
            let mut d9: Option<Bytes> = l1_drain_huge_decoded(l9.clone(), &mut (scratch));
            let Some(dec9) = (d9.clone()) else {
                assert!(false);
                return Ok(());
            };
            assert!(std_bytes_eq(&((dec9).as_slice()), b"x\nTAIL\n"));
            let mut le_reg: String = "utf16le_reg.txt".to_owned();
            let mut le_b: Bytes = Vec::<u8>::with_capacity(32);
            (le_b).push(0xFFu8);
            (le_b).push(0xFEu8);
            l1_push_u16le(&mut (le_b), "x\nTAIL\n");
            (std_sys_Fs_write(&(std_path_join(&(root), &(le_reg))), &((le_b).into_vec())))?;
            let mut le_nb: Bytes = make_cstr_bytes(&((le_reg).as_bytes().to_vec()));
            let mut le_load: Load = lean_read_in_dir(
                &(dir),
                &(le_nb),
                0,
                le_reg.len(),
                &mut (scratch),
                policy,
                true,
            );
            let mut le_tag: LoadTag = close_load(le_load.clone());
            assert!(
                ((matches!(le_tag, LoadTag::Whole))
                    && std_bytes_eq(&((scratch).as_slice()), b"x\nTAIL\n"))
            );
            let mut be_reg: String = "utf16be_reg.txt".to_owned();
            let mut be_b: Bytes = Vec::<u8>::with_capacity(32);
            (be_b).push(0xFEu8);
            (be_b).push(0xFFu8);
            let mut be_text: String = "x\nTAIL\n".to_owned();
            for i in 0..be_text.len() {
                (be_b).push(0u8);
                (be_b).push((be_text).as_bytes()[i]);
            }
            (std_sys_Fs_write(&(std_path_join(&(root), &(be_reg))), &((be_b).into_vec())))?;
            let mut be_nb: Bytes = make_cstr_bytes(&((be_reg).as_bytes().to_vec()));
            let mut be_load: Load = lean_read_in_dir(
                &(dir),
                &(be_nb),
                0,
                be_reg.len(),
                &mut (scratch),
                policy,
                true,
            );
            let mut be_tag: LoadTag = close_load(be_load.clone());
            assert!(
                ((matches!(be_tag, LoadTag::Whole))
                    && std_bytes_eq(&((scratch).as_slice()), b"x\nTAIL\n"))
            );
            let mut t10: LoadTag = close_load(
                (l1_read_fifo_chunks(
                    &(dir),
                    &(root),
                    "nonbom.fifo",
                    "/usr/bin/env printf '\\357'; sleep 0.15; /usr/bin/env printf 'AB\\n'",
                    &mut (scratch),
                    policy,
                ))?,
            );
            assert!(
                ((((matches!(t10, LoadTag::Whole)) && ((scratch).len() == 4))
                    && ((scratch).as_bytes()[0] == 0xEFu8))
                    && std_bytes_eq(&(&((scratch).as_slice())[1..4]), b"AB\n"))
            );
            let mut noreg: ReadPolicy = ReadPolicy {
                binary: BinaryScan::Check,
                encoding: Encoding::Auto,
                known_size: None,
                expect_reg: false,
            };
            let mut t11: LoadTag = close_load(
                (l1_read_fifo_chunks(
                    &(dir),
                    &(root),
                    "utf8_short_noreg.fifo",
                    "/usr/bin/env printf '\\357\\273\\277x\\n'; sleep 0.15; /usr/bin/env printf 'TAIL\\n'",
                    &mut (scratch),
                    noreg,
                ))?,
            );
            assert!(
                ((matches!(t11, LoadTag::Whole))
                    && std_bytes_eq(&((scratch).as_slice()), b"x\nTAIL\n"))
            );
        }
    };
    Ok(())
}

// apps/bgrep/l1_bgrep_fast_tests.blood:757
/// find_uni_fold_small 2-needle tail with fwd_pad falls back to scalar
#[test]
fn test_l1_bgrep_fast_tests_757() -> Result<(), TestError> {
    let mut n0_opt: Option<FoldNeedle> = build_fold_needle(b"\xC3\xA9abz");
    let mut n1_opt: Option<FoldNeedle> = build_fold_needle(b"\xC3\xBCcdq");
    let Some(n0) = (n0_opt.clone()) else {
        assert!(false);
        return Ok(());
    };
    let Some(n1) = (n1_opt.clone()) else {
        assert!(false);
        return Ok(());
    };
    assert!((n0.has_sec && (n0.sec_off > n0.anchor_min_off)));
    let mut min_off: usize = if (n0.anchor_min_off < n1.anchor_min_off) {
        n0.anchor_min_off
    } else {
        n1.anchor_min_off
    };
    let mut fwd0: usize = (n0.sec_off - n0.anchor_min_off);
    let mut fwd1: usize = if n1.has_sec && (n1.sec_off > n1.anchor_min_off) {
        (n1.sec_off - n1.anchor_min_off)
    } else {
        0usize
    };
    let mut fwd_pad: usize = if (fwd0 > fwd1) { fwd0 } else { fwd1 };
    assert!((fwd_pad > 0usize));
    let mut fns: [FoldNeedle; 2] = [n0.clone(), n1.clone()];
    for rem in 64usize..=((64usize + fwd_pad) + 2usize) {
        let mut total: usize = (min_off + rem);
        let mut miss: Vec<u8> = vec![b'.'; total];
        assert!(matches!(
            find_uni_fold_small(&((miss).as_slice()), 0usize, total, &(fns), false),
            None
        ));
        let mut hit: Vec<u8> = vec![b'.'; total];
        let mut pos: usize = (total - 5usize);
        (hit)[pos] = 0xC3u8;
        (hit)[(pos + 1usize)] = 0x89u8;
        (hit)[(pos + 2usize)] = b'A';
        (hit)[(pos + 3usize)] = b'B';
        (hit)[(pos + 4usize)] = b'Z';
        let mut got: Option<Submatch> =
            find_uni_fold_small(&((hit).as_slice()), 0usize, total, &(fns), false);
        assert!(
            (if let Some(sm) = (got)
                && (sm.start == pos)
                && (sm.end == (pos + 5usize))
            {
                true
            } else {
                false
            })
        );
    }
    Ok(())
}

// apps/bgrep/l1_bgrep_fast_tests.blood:786
/// align_up_read_block rounds up to READ_BLOCK and clamps to size
#[test]
fn test_l1_bgrep_fast_tests_786() -> Result<(), TestError> {
    assert!((align_up_read_block(0usize, HUGE) == 0usize));
    assert!((align_up_read_block(1usize, HUGE) == READ_BLOCK));
    assert!((align_up_read_block((READ_BLOCK - 1usize), HUGE) == READ_BLOCK));
    assert!((align_up_read_block(READ_BLOCK, HUGE) == READ_BLOCK));
    assert!((align_up_read_block((READ_BLOCK + 1usize), HUGE) == (READ_BLOCK * 2usize)));
    assert!((align_up_read_block((HUGE - 1usize), HUGE) == HUGE));
    assert!((align_up_read_block(HUGE, HUGE) == HUGE));
    assert!((align_up_read_block((HUGE + 99usize), HUGE) == HUGE));
    assert!(
        (align_up_read_block((READ_BLOCK + 5usize), (READ_BLOCK + 10usize))
            == (READ_BLOCK + 10usize))
    );
    Ok(())
}
