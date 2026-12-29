// Ported from apps/bgrep/count_simd_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/count_simd_tests.blood:3
pub fn t_raw_b(mut s: &str) -> Bytes {
    let mut b: Bytes = Vec::<u8>::new();
    (b).extend_from_slice((s).as_bytes());
    b.clone()
}

// apps/bgrep/count_simd_tests.blood:5
pub fn t_find_sub(mut hay: &[u8], mut needle: &[u8]) -> usize {
    if ((needle.len() == 0usize) || (hay.len() < needle.len())) {
        return hay.len();
    };
    for i in 0usize..=(hay.len() - needle.len()) {
        if std_bytes_eq(&(&(hay)[i..(i + needle.len())]), needle) {
            return i;
        };
    }
    hay.len()
}

// apps/bgrep/count_simd_tests.blood:13
pub fn ref_count_lines_naive(mut data: &[u8], mut needle: &[u8]) -> usize {
    let mut n: usize = data.len();
    let mut m: usize = needle.len();
    if ((m == 0usize) || (n < m)) {
        return 0usize;
    };
    let mut starts: usize = ((n - m) + 1usize);
    let mut count: usize = 0usize;
    let mut matched: bool = false;
    for i in 0usize..starts {
        if ((data)[i] == NL) {
            matched = false;
        } else if !(matched) && std_bytes_eq(&(&(data)[i..(i + m)]), needle) {
            count += 1usize;
            matched = true;
        };
    }
    count
}

// apps/bgrep/count_simd_tests.blood:31
/// count_literal_lines_simd matches naive across lengths, start offsets, overlaps, and multi-chunk borrows
#[test]
fn test_count_simd_tests_31() -> Result<(), TestError> {
    let mut needles: Vec<&[u8]> = vec![
        b"x",
        b"fn",
        b"fn ",
        b"hot,",
        b"hot,2",
        b"aaaaaa",
        b"0123456789abcdefX",
    ];
    let mut sample: Bytes = Vec::<u8>::new();
    for rep in 0usize..4usize {
        (sample).extend_from_slice(b"redhot,21\nhot,hot,hot,2\naaaaaaaaaa\n");
        (sample).extend_from_slice(
            b"no match here at all on this reasonably long padding line 1234567890\n",
        );
        (sample)
            .extend_from_slice(b"fn compute(x) fn two()\n0123456789abcdefX-mid-0123456789abcdefX");
        if ((rep % 2usize) == 0usize) {
            (sample).push(NL);
        } else {
            (sample).extend_from_slice(b"xxx\n");
        };
    }
    (sample).extend_from_slice(b"hot,");
    for _ in 0usize..200usize {
        (sample).push((b"z")[0]);
    }
    (sample).extend_from_slice(b"hot,2\nend-hot,2");
    let mut data: &[u8] = (sample).as_slice();
    for ni in 0usize..(needles).len() {
        let mut nd: &[u8] = (needles)[ni];
        let mut pr: LitScanProbe = make_lit_probe(nd, false);
        assert!((count_literal_lines_simd(data, nd, pr) == ref_count_lines_naive(data, nd)));
        for len in 0usize..=140usize {
            assert!(
                (count_literal_lines_simd(&(&(data)[0usize..len]), nd, pr)
                    == ref_count_lines_naive(&(&(data)[0usize..len]), nd))
            );
        }
        for off in 0usize..=64usize {
            assert!(
                (count_literal_lines_simd(&(&(data)[off..data.len()]), nd, pr)
                    == ref_count_lines_naive(&(&(data)[off..data.len()]), nd))
            );
        }
    }
    Ok(())
}

// apps/bgrep/count_simd_tests.blood:59
/// par_search_explicit_roots matches -j1 lines, preserves mixed deferred order, and excludes amplifying modes
#[test]
fn test_count_simd_tests_59() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemEnv,std.sys.SystemStdio,std.sys.SystemProcess,std.sys.ProcSys,std.os.Libc,std.tasks.Tasks=std.tasks.PoolTasks,std.sys.Clock.Live",
        );
        {
            let mut dir: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_par_exp".to_owned()))?;
            defer!({
                let _ = std_os_remove_all(dir.to_owned());
                ();
            });
            let mut d1: String = format!("{}/d1", dir);
            let mut d2: String = format!("{}/d2", dir);
            (std_sys_Fs_create_dir(d1.to_owned()))?;
            (std_sys_Fs_create_dir(d2.to_owned()))?;
            (std_sys_write_text(&(format!("{}/n1.txt", d1)), "needle D1_MARK\n"))?;
            (std_sys_write_text(&(format!("{}/n2.txt", d2)), "needle D2_MARK\n"))?;
            let mut big1_p: String = format!("{}/big1.txt", dir);
            let mut big2_p: String = format!("{}/big2.txt", dir);
            let mut b1: Bytes = Vec::<u8>::with_capacity(140_000usize);
            (b1).extend_from_slice(b"needle B1_MARK\n");
            for _ in 0usize..14_000usize {
                (b1).extend_from_slice(b"padding12\n");
            }
            (std_sys_write_text(&((big1_p).to_owned()), &((utf8(&(b1)))?)))?;
            let mut b2: Bytes = Vec::<u8>::with_capacity(140_000usize);
            (b2).extend_from_slice(b"needle B2_MARK\n");
            for _ in 0usize..14_000usize {
                (b2).extend_from_slice(b"padding12\n");
            }
            (std_sys_write_text(&((big2_p).to_owned()), &((utf8(&(b2)))?)))?;
            let mut roots: Vec<Bytes> = vec![];
            (roots).push(t_raw_b(&(d1)));
            (roots).push(t_raw_b(&(big1_p)));
            for i in 0usize..20usize {
                let mut p: String = format!("{}/f{}.txt", dir, i);
                (std_sys_write_text(
                    &((p).to_owned()),
                    &(if ((i % 2usize) == 0usize) {
                        format!("alpha\nneedle {}\n", i)
                    } else {
                        "alpha\nbeta\n".to_owned()
                    }),
                ))?;
                (roots).push(t_raw_b(&(p)));
            }
            (roots).push(t_raw_b(&(format!("{}/f0.txt", dir))));
            (roots).push(t_raw_b(&(d2)));
            (roots).push(t_raw_b(&(big2_p)));
            (roots).push(t_raw_b(&(format!("{}/missing.txt", dir))));
            let mut opts: Options = Options_new();
            opts.fixed = true;
            opts.query = "needle".to_owned();
            opts.patterns = vec!["needle".to_owned()];
            opts.mode = Mode::Lines;
            opts.with_filename = true;
            opts.no_messages = true;
            opts.no_ignore = true;
            opts.roots = (roots).clone();
            assert!(can_par_explicit_roots(
                &(opts),
                false,
                4usize,
                SinkMode::Buffer
            ));
            let mut ok_l: Options = copy_options(&(opts));
            ok_l.mode = Mode::List;
            assert!(can_par_explicit_roots(
                &(ok_l),
                false,
                4usize,
                SinkMode::Buffer
            ));
            let mut ok_c: Options = copy_options(&(opts));
            ok_c.mode = Mode::Count;
            assert!(can_par_explicit_roots(
                &(ok_c),
                false,
                4usize,
                SinkMode::Buffer
            ));
            let mut bad_vg: Options = copy_options(&(opts));
            bad_vg.vimgrep = true;
            assert!(!(can_par_explicit_roots(&(bad_vg), false, 4usize, SinkMode::Buffer)));
            let mut bad_z: Options = copy_options(&(opts));
            bad_z.search_zip = true;
            assert!(!(can_par_explicit_roots(&(bad_z), false, 4usize, SinkMode::Buffer)));
            let mut bad_h: Options = copy_options(&(opts));
            bad_h.heading = true;
            assert!(!(can_par_explicit_roots(&(bad_h), false, 4usize, SinkMode::Buffer)));
            let mut bad_o: Options = copy_options(&(opts));
            bad_o.only_matching = true;
            assert!(!(can_par_explicit_roots(&(bad_o), false, 4usize, SinkMode::Buffer)));
            let mut bad_cm: Options = copy_options(&(opts));
            bad_cm.mode = Mode::CountMatches;
            assert!(!(can_par_explicit_roots(&(bad_cm), false, 4usize, SinkMode::Buffer)));
            let mut bad_cs: Options = copy_options(&(opts));
            bad_cs.mode = Mode::Count;
            bad_cs.stats = true;
            assert!(!(can_par_explicit_roots(&(bad_cs), false, 4usize, SinkMode::Buffer)));
            let mut bad_sep: Options = copy_options(&(opts));
            bad_sep.field_sep = "123456789".to_owned();
            assert!(!(can_par_explicit_roots(&(bad_sep), false, 4usize, SinkMode::Buffer)));
            let mut bad_hl: Options = copy_options(&(opts));
            bad_hl.hyperlink = HyperlinkFormat::Default;
            assert!(!(can_par_explicit_roots(&(bad_hl), false, 4usize, SinkMode::Buffer)));
            let mut bad_nc: Options = copy_options(&(opts));
            bad_nc.mode = Mode::Count;
            bad_nc.null_data = true;
            assert!(!(can_par_explicit_roots(&(bad_nc), false, 4usize, SinkMode::Buffer)));
            let mut bad_nl: Options = copy_options(&(opts));
            bad_nl.mode = Mode::List;
            bad_nl.null_data = true;
            assert!(!(can_par_explicit_roots(&(bad_nl), false, 4usize, SinkMode::Buffer)));
            let mut w_opts: Options = make_explicit_worker_opts(&(opts));
            assert!(((w_opts.threads == 1usize) && ((w_opts.roots).len() == 0usize)));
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
                quiet: false,
                matched: false,
                had_error: false,
            };
            let mut sink: Bytes = Vec::<u8>::new();
            let (dir_idxs, serial_idxs) = (par_search_explicit_roots(
                &((roots).as_slice()),
                &(w_opts),
                &(e),
                false,
                4usize,
                SinkMode::Buffer,
                &mut (totals),
                &mut (status),
                &mut (sink),
            ))?;
            assert!((status.matched && status.had_error));
            assert!(
                ((((dir_idxs).len() == 2usize) && ((dir_idxs)[0] == 0usize))
                    && ((dir_idxs)[1] == 23usize))
            );
            assert!(
                ((((serial_idxs).len() == 2usize) && ((serial_idxs)[0] == 1usize))
                    && ((serial_idxs)[1] == 24usize))
            );
            assert!(((totals.lines == 11usize) && (totals.searches == 21usize)));
            let mut par_lines: Vec<String> = std_text_split(&((utf8(&(sink)))?), "\n".to_owned());
            let mut seq_sink: Bytes = Vec::<u8>::new();
            let mut seq_totals: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut seq_status: RunResult = RunResult {
                quiet: false,
                matched: false,
                had_error: false,
            };
            let mut sc: Bytes = Vec::<u8>::new();
            let mut cx: Ctx = Ctx_new(0usize, 0usize);
            for ri in 2usize..23usize {
                let _ = (search_one_seq(
                    &(((roots)[ri]).as_slice()),
                    &(opts),
                    &(e),
                    false,
                    PathOrigin::Explicit,
                    &mut (seq_totals),
                    &mut (seq_status),
                    &mut (sc),
                    &mut (seq_sink),
                    &mut (cx),
                    SinkMode::Buffer,
                ))?;
            }
            let mut seq_lines: Vec<String> =
                std_text_split(&((utf8(&(seq_sink)))?), "\n".to_owned());
            (par_lines).sort();
            (seq_lines).sort();
            assert!((par_lines == seq_lines));
            let mut def_sink: Bytes = Vec::<u8>::new();
            (drain_explicit_deferred(
                &((roots).as_slice()),
                &((dir_idxs).as_slice()),
                &((serial_idxs).as_slice()),
                &(opts),
                &(e),
                false,
                4usize,
                SinkMode::Buffer,
                &mut (totals),
                &mut (status),
                &mut (sc),
                &mut (def_sink),
                &mut (cx),
            ))?;
            let mut dv: &[u8] = (def_sink).as_slice();
            let mut o_d1: usize = t_find_sub(dv, b"D1_MARK");
            let mut o_b1: usize = t_find_sub(dv, b"B1_MARK");
            let mut o_d2: usize = t_find_sub(dv, b"D2_MARK");
            let mut o_b2: usize = t_find_sub(dv, b"B2_MARK");
            assert!(((((o_d1 < o_b1) && (o_b1 < o_d2)) && (o_d2 < o_b2)) && (o_b2 < dv.len())));
        }
    };
    Ok(())
}

// apps/bgrep/count_simd_tests.blood:158
/// par_search_explicit_roots preserves earlier matches on PCRE match limit (whole-file and -m1 streaming)
#[test]
fn test_count_simd_tests_158() -> Result<(), TestError> {
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemEnv,std.sys.SystemStdio,std.sys.SystemProcess,std.os.Libc,std.tasks.Tasks=std.tasks.PoolTasks",
        );
        {
            let mut dir: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_par_pcre".to_owned()))?;
            defer!({
                let _ = std_os_remove_all(dir.to_owned());
                ();
            });
            let mut evil_b: Bytes = Vec::<u8>::with_capacity(43usize);
            for _ in 0usize..40usize {
                (evil_b).push(b'a');
            }
            (evil_b).extend_from_slice(b"!b\n");
            let mut roots: Vec<Bytes> = vec![];
            for i in 0usize..16usize {
                let mut p: String = format!("{}/f{}.txt", dir, i);
                if ((i == 7usize) || (i == 15usize)) {
                    (std_sys_write_text(&((p).to_owned()), &((utf8(&(evil_b)))?)))?;
                } else {
                    (std_sys_write_text(&(p), &(format!("aabaa {}\n", i))))?;
                };
                (roots).push(t_raw_b(&(p)));
            }
            for use_m1 in ([false, true]).iter().cloned() {
                let mut opts: Options = if use_m1 {
                    (argv_opts(
                        &([
                            "-H".to_owned(),
                            "-N".to_owned(),
                            "-m1".to_owned(),
                            "-P".to_owned(),
                            "--no-messages".to_owned(),
                            "((a+)+)b\\1".to_owned(),
                        ]),
                    ))?
                } else {
                    (argv_opts(
                        &([
                            "-H".to_owned(),
                            "-N".to_owned(),
                            "-P".to_owned(),
                            "--no-messages".to_owned(),
                            "((a+)+)b\\1".to_owned(),
                        ]),
                    ))?
                };
                opts.mode = Mode::Lines;
                let mut e: Engine = (Engine_new(&(opts)))?;
                assert!(is_direct_human(&(opts), false, file_shape(&(opts))));
                if use_m1 {
                    assert!(is_early_stream(&(opts), file_shape(&(opts))));
                };
                let mut w_opts: Options = make_explicit_worker_opts(&(opts));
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
                    quiet: false,
                    matched: false,
                    had_error: false,
                };
                let mut sink: Bytes = Vec::<u8>::new();
                let _ = (par_search_explicit_roots(
                    &((roots).as_slice()),
                    &(w_opts),
                    &(e),
                    false,
                    2usize,
                    SinkMode::Buffer,
                    &mut (totals),
                    &mut (status),
                    &mut (sink),
                ))?;
                assert!((status.matched && status.had_error));
                let mut sv: &[u8] = (sink).as_slice();
                for i in 0usize..16usize {
                    if (i != 7usize) && (i != 15usize) {
                        let mut tag: String = format!("aabaa {}\n", i);
                        assert!((t_find_sub(sv, (tag).as_bytes()) < sv.len()));
                    };
                }
            }
            let mut e_opts: Options = (argv_opts(
                &([
                    "-H".to_owned(),
                    "-N".to_owned(),
                    "-P".to_owned(),
                    "((a+)+)b\\1".to_owned(),
                ]),
            ))?;
            e_opts.mode = Mode::Lines;
            let mut ew_opts: Options = make_explicit_worker_opts(&(e_opts));
            let mut e_eng: Engine = (Engine_new(&(e_opts)))?;
            let mut ni: std_sync_Atomic<usize> = std_sync_Atomic_new(0usize);
            let mut sf: std_sync_Atomic<usize> = std_sync_Atomic_new(0usize);
            let mut mx: std_sync_Mutex<i32> = std_sync_Mutex_new(0i32);
            let mut wout: ExplicitWorkerOut = run_explicit_worker(
                &((roots).as_slice()),
                &(ew_opts),
                &(e_eng),
                false,
                SinkMode::Buffer,
                16usize,
                &(ni),
                &(sf),
                &(mx),
            );
            let _ = std_sync_Atomic_into_inner(ni.clone());
            let _ = std_sync_Atomic_into_inner(sf.clone());
            let mut first_err: i32 = std_sync_Mutex_into_inner(mx.clone());
            assert!(
                ((((first_err == 0i32) && wout.had_error) && wout.matched)
                    && ((wout.errs).len() == 2usize))
            );
            assert!(
                ((((wout.errs)[0]).code == ERR_PCRE_MATCH_LIMIT)
                    && (((wout.errs)[1]).code == ERR_PCRE_MATCH_LIMIT))
            );
        }
    };
    Ok(())
}

// apps/bgrep/count_simd_tests.blood:216
/// try_par_pread_count_fast counts 2 MiB file, falls back on long line, and lets PCRE error override earlier fallback
#[test]
fn test_count_simd_tests_216() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc,std.sys.SystemFs,std.tasks.Tasks=std.tasks.PoolTasks");
        {
            let mut dir: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_pfast".to_owned()))?;
            defer!({
                let _ = std_os_remove_all(dir.to_owned());
                ();
            });
            let mut p_ok: String = format!("{}/ok.txt", dir);
            let mut buf: Bytes = Vec::<u8>::with_capacity(2_200_000usize);
            for _ in 0usize..220_000usize {
                (buf).extend_from_slice(b"redhot,21\n");
            }
            (std_sys_write_text(&((p_ok).to_owned()), &((utf8(&(buf)))?)))?;
            let mut opts: Options = Options_new();
            opts.fixed = true;
            opts.query = "hot,".to_owned();
            opts.patterns = vec!["hot,".to_owned()];
            opts.mode = Mode::Count;
            let mut e: Engine = (Engine_new(&(opts)))?;
            let mut fd: std_os_Fd = (std_os_open(p_ok.to_owned(), sys::O_RDONLY, 0u32))?;
            defer!(std_os_close_quiet(fd.clone()));
            let mut got: Option<usize> = (try_par_pread_count_fast(
                ((fd).borrow()).raw_fd(),
                (buf).len(),
                4usize,
                &(opts),
                &(e),
            ))?;
            assert!((got == Some(220_000usize)));
            let mut p_long: String = format!("{}/long.txt", dir);
            let mut lbuf: Bytes = Vec::<u8>::with_capacity(2_200_000usize);
            for _ in 0usize..2_200_000usize {
                (lbuf).push(b'a');
            }
            (std_sys_write_text(&((p_long).to_owned()), &((utf8(&(lbuf)))?)))?;
            let mut lfd: std_os_Fd = (std_os_open(p_long.to_owned(), sys::O_RDONLY, 0u32))?;
            defer!(std_os_close_quiet(lfd.clone()));
            assert!(matches!(
                (try_par_pread_count_fast(
                    ((lfd).borrow()).raw_fd(),
                    (lbuf).len(),
                    4usize,
                    &(opts),
                    &(e)
                ))?,
                None
            ));
            let mut p_mix: String = format!("{}/mix.txt", dir);
            let mut mbuf: Bytes = Vec::<u8>::with_capacity(2_200_000usize);
            for _ in 0usize..500usize {
                (mbuf).extend_from_slice(b"x\n");
            }
            for _ in 0usize..(PAR_WINDOW + 1024usize) {
                (mbuf).push(b'x');
            }
            (mbuf).push(NL);
            while ((mbuf).len() < 2_100_000usize) {
                (mbuf).extend_from_slice(b"x\n");
            }
            for _ in 0usize..40usize {
                (mbuf).push(b'a');
            }
            (mbuf).extend_from_slice(b"!b\n");
            while ((mbuf).len() < 2_200_000usize) {
                (mbuf).extend_from_slice(b"x\n");
            }
            (std_sys_write_text(&((p_mix).to_owned()), &((utf8(&(mbuf)))?)))?;
            let mut p_opts: Options =
                (argv_opts(&(["-c".to_owned(), "-P".to_owned(), "((a+)+)b\\1".to_owned()])))?;
            let mut p_eng: Engine = (Engine_new(&(p_opts)))?;
            let mut mfd: std_os_Fd = (std_os_open(p_mix.to_owned(), sys::O_RDONLY, 0u32))?;
            defer!(std_os_close_quiet(mfd.clone()));
            let mut err_code: i32 = match (|| -> Result<_, Errno> {
                Ok({
                    let _ = (try_par_pread_count_fast(
                        ((mfd).borrow()).raw_fd(),
                        (mbuf).len(),
                        4usize,
                        &(p_opts),
                        &(p_eng),
                    ))?;
                    0i32
                })
            })() {
                Ok(value) => value,
                Err(Errno { code: code }) => code,
            };
            assert!((err_code == ERR_PCRE_MATCH_LIMIT));
        }
    };
    Ok(())
}

// apps/bgrep/count_simd_tests.blood:267
pub fn t_flip_byte(mut src: &[u8], mut idx: usize, mut ch: u8) -> Bytes {
    let mut out: Bytes = Vec::<u8>::with_capacity((src).len());
    (out).extend_from_slice(&(&(src)[0usize..idx]));
    (out).push(ch);
    (out).extend_from_slice(&(&(src)[(idx + 1usize)..(src).len()]));
    out.clone()
}

// apps/bgrep/count_simd_tests.blood:275
/// count_literal_lines_simd exhaustively covers offsets/lengths 0..=130, needle tiers 1..=65, cross-lane newlines, and false positives
#[test]
fn test_count_simd_tests_275() -> Result<(), TestError> {
    let mut n1: &[u8] = b"q";
    let mut n2: &[u8] = b"qr";
    let mut n3: &[u8] = b"qrs";
    let mut n4: &[u8] = b"qrst";
    let mut n5: &[u8] = b"qrstu";
    let mut n8: &[u8] = b"qrstuvwx";
    let mut n9: &[u8] = b"qrstuvwxy";
    let mut n16: &[u8] = b"qrstuvwxyz012345";
    let mut n17: &[u8] = b"qrstuvwxyz0123456";
    let mut n32: &[u8] = b"qrstuvwxyz0123456789abcdefghijkl";
    let mut n64: &[u8] = b"qrstuvwxyz0123456789abcdefghijklmnopqrstuvwxyz0123456789abcdefgh";
    let mut n65: &[u8] = b"qrstuvwxyz0123456789abcdefghijklmnopqrstuvwxyz0123456789abcdefghi";
    let mut needles: Vec<&[u8]> = vec![n1, n2, n3, n4, n5, n8, n9, n16, n17, n32, n64, n65];
    let mut pad: usize = 200usize;
    let mut boundary_starts: Vec<usize> = vec![
        31usize, 32usize, 33usize, 63usize, 64usize, 65usize, 95usize, 96usize, 127usize, 128usize,
        129usize, 130usize, 191usize, 192usize,
    ];
    let mut nls: Vec<usize> = vec![
        31usize, 32usize, 63usize, 64usize, 95usize, 96usize, 127usize, 128usize,
    ];
    let mut empty: Bytes = Vec::<u8>::with_capacity(260usize);
    for _ in 0usize..260usize {
        (empty).push(b'Z');
    }
    let mut ev: &[u8] = (empty).as_slice();
    for ni in 0usize..(needles).len() {
        let mut nd: &[u8] = (needles)[ni];
        let mut pr: LitScanProbe = make_lit_probe(nd, false);
        let mut big: Bytes = Vec::<u8>::with_capacity(((pad + (nd).len()) + pad));
        for _ in 0usize..pad {
            (big).push(b'A');
        }
        (big).extend_from_slice(nd);
        for _ in 0usize..pad {
            (big).push(b'B');
        }
        let mut bv: &[u8] = (big).as_slice();
        for off in 0usize..=130usize {
            assert!(
                (count_literal_lines_simd(&(&(bv)[(pad - off)..(pad + (nd).len())]), nd, pr)
                    == 1usize)
            );
            assert!(
                (count_literal_lines_simd(
                    &(&(bv)[(pad - off)..((pad + (nd).len()) + 1usize)]),
                    nd,
                    pr
                ) == 1usize)
            );
            assert!(
                (count_literal_lines_simd(
                    &(&(bv)[(pad - off)..((pad + (nd).len()) + (pad - off))]),
                    nd,
                    pr
                ) == 1usize)
            );
        }
        for off in ([191usize, 192usize]).iter().cloned() {
            assert!(
                (count_literal_lines_simd(&(&(bv)[(pad - off)..(pad + (nd).len())]), nd, pr)
                    == 1usize)
            );
            assert!(
                (count_literal_lines_simd(
                    &(&(bv)[(pad - off)..((pad + (nd).len()) + 1usize)]),
                    nd,
                    pr
                ) == 1usize)
            );
            assert!(
                (count_literal_lines_simd(
                    &(&(bv)[(pad - off)..((pad + (nd).len()) + (pad - off))]),
                    nd,
                    pr
                ) == 1usize)
            );
        }
        for tlen in 0usize..=130usize {
            let mut want: usize = if (tlen >= (nd).len()) { 1usize } else { 0usize };
            assert!((count_literal_lines_simd(&(&(bv)[pad..(pad + tlen)]), nd, pr) == want));
            if (tlen < (nd).len()) {
                assert!(
                    (count_literal_lines_simd(
                        &(&(bv)[((pad + (nd).len()) - tlen)..(pad + (nd).len())]),
                        nd,
                        pr
                    ) == 0usize)
                );
            };
        }
        for si in 0usize..(boundary_starts).len() {
            let mut st: usize = (boundary_starts)[si];
            let mut mid: usize = (st / 2usize);
            let mut last: usize = (st - 1usize);
            let mut blen: usize = ((st + (nd).len()) - 1usize);
            assert!((count_literal_lines_simd(&(&(bv)[pad..(pad + blen)]), nd, pr) == 1usize));
            assert!(
                (count_literal_lines_simd(&(&(bv)[(pad - mid)..((pad - mid) + blen)]), nd, pr)
                    == 1usize)
            );
            assert!(
                (count_literal_lines_simd(&(&(bv)[(pad - last)..((pad - last) + blen)]), nd, pr)
                    == 1usize)
            );
        }
        for li in 0usize..(nls).len() {
            let mut nl_at: usize = (nls)[li];
            if (nl_at > (nd).len()) {
                let mut with_nl: Bytes = Vec::<u8>::with_capacity(340usize);
                let mut no_nl: Bytes = Vec::<u8>::with_capacity(340usize);
                (with_nl).extend_from_slice(nd);
                (no_nl).extend_from_slice(nd);
                while ((with_nl).len() < nl_at) {
                    (with_nl).push(b'X');
                    (no_nl).push(b'X');
                }
                (with_nl).push(NL);
                (no_nl).push(b'X');
                (with_nl).extend_from_slice(nd);
                (no_nl).extend_from_slice(nd);
                while ((with_nl).len() < (260usize + (nd).len())) {
                    (with_nl).push(b'Y');
                    (no_nl).push(b'Y');
                }
                assert!((count_literal_lines_simd(&((with_nl).as_slice()), nd, pr) == 2usize));
                assert!((count_literal_lines_simd(&((no_nl).as_slice()), nd, pr) == 1usize));
            };
        }
        for zlen in 0usize..=260usize {
            assert!((count_literal_lines_simd(&(&(ev)[0usize..zlen]), nd, pr) == 0usize));
        }
    }
    let mut fp_needles: Vec<&[u8]> = vec![n5, n8, n9, n16, n17];
    let mut fp_offs: Vec<usize> = vec![
        0usize, 31usize, 32usize, 63usize, 64usize, 127usize, 128usize,
    ];
    for fi in 0usize..(fp_needles).len() {
        let mut nd: &[u8] = (fp_needles)[fi];
        let mut pr: LitScanProbe = make_lit_probe(nd, false);
        for k in 0usize..(nd).len() {
            let mut decoy: Bytes = t_flip_byte(nd, k, b'*');
            let mut dv: &[u8] = (decoy).as_slice();
            let mut total: usize = (200usize + (nd).len());
            for oi in 0usize..(fp_offs).len() {
                let mut off: usize = (fp_offs)[oi];
                let mut b: Bytes = Vec::<u8>::with_capacity(total);
                for _ in 0usize..off {
                    (b).push(b'A');
                }
                (b).extend_from_slice(dv);
                while ((b).len() < total) {
                    (b).push(b'B');
                }
                assert!((count_literal_lines_simd(&((b).as_slice()), nd, pr) == 0usize));
            }
            let mut same_line: Bytes = Vec::<u8>::with_capacity(260usize);
            (same_line).extend_from_slice(dv);
            while ((same_line).len() < 31usize) {
                (same_line).push(b'A');
            }
            (same_line).extend_from_slice(dv);
            while ((same_line).len() < 63usize) {
                (same_line).push(b'A');
            }
            (same_line).extend_from_slice(nd);
            while ((same_line).len() < 260usize) {
                (same_line).push(b'B');
            }
            assert!((count_literal_lines_simd(&((same_line).as_slice()), nd, pr) == 1usize));
            let mut next_line: Bytes = Vec::<u8>::with_capacity(260usize);
            (next_line).extend_from_slice(dv);
            while ((next_line).len() < 31usize) {
                (next_line).push(b'A');
            }
            (next_line).push(NL);
            (next_line).extend_from_slice(nd);
            (next_line).push(NL);
            (next_line).extend_from_slice(dv);
            while ((next_line).len() < 260usize) {
                (next_line).push(b'B');
            }
            assert!((count_literal_lines_simd(&((next_line).as_slice()), nd, pr) == 1usize));
        }
    }
    Ok(())
}

// apps/bgrep/count_simd_tests.blood:407
/// pair prefilter and 2/3-way alternation match across 0..=130, 256/320B boundaries, short tails, and false positives
#[test]
fn test_count_simd_tests_407() -> Result<(), TestError> {
    let mut o_pair: Options = (argv_opts(&(["-c".to_owned(), "k..z".to_owned()])))?;
    let mut e_pair: Engine = (Engine_new(&(o_pair)))?;
    let mut o_pair_i: Options =
        (argv_opts(&(["-c".to_owned(), "-i".to_owned(), "k..z".to_owned()])))?;
    let mut e_pair_i: Engine = (Engine_new(&(o_pair_i)))?;
    let mut o_alt3: Options = (argv_opts(&(["-c".to_owned(), "foo|bar|baz".to_owned()])))?;
    let mut e_alt3: Engine = (Engine_new(&(o_alt3)))?;
    let mut o_pair2: Options = (argv_opts(&(["-c".to_owned(), "foobar|bazqux".to_owned()])))?;
    let mut e_pair2: Engine = (Engine_new(&(o_pair2)))?;
    let mut o_trip3: Options =
        (argv_opts(&(["-c".to_owned(), "foobar|barbaz|bazqux".to_owned()])))?;
    let mut e_trip3: Engine = (Engine_new(&(o_trip3)))?;
    let mut extra_offs: Vec<usize> = vec![255usize, 256usize, 257usize, 319usize, 320usize];
    for step in 0usize..136usize {
        let mut off: usize = if (step <= 130usize) {
            step
        } else {
            (extra_offs)[(step - 131usize)]
        };
        let mut br3: &[u8] = if ((step % 3usize) == 0usize) {
            b"foo"
        } else if ((step % 3usize) == 1usize) {
            b"bar"
        } else {
            b"baz"
        };
        let mut br6: &[u8] = if ((step % 3usize) == 0usize) {
            b"foobar"
        } else if ((step % 3usize) == 1usize) {
            b"barbaz"
        } else {
            b"bazqux"
        };
        let mut br2: &[u8] = if ((step % 2usize) == 0usize) {
            b"foobar"
        } else {
            b"bazqux"
        };
        for trail in ([0usize, 40usize]).iter().cloned() {
            let mut bp: Bytes = Vec::<u8>::with_capacity(((off + 4usize) + trail));
            for _ in 0usize..off {
                (bp).push(b'a');
            }
            (bp).extend_from_slice(b"k12z");
            for _ in 0usize..trail {
                (bp).push(b'a');
            }
            assert!(((count_block(&((bp).as_slice()), &(o_pair), &(e_pair), None))? == 1usize));
            let mut bi: Bytes = Vec::<u8>::with_capacity(((off + 4usize) + trail));
            for _ in 0usize..off {
                (bi).push(b'a');
            }
            (bi).extend_from_slice(b"K99Z");
            for _ in 0usize..trail {
                (bi).push(b'a');
            }
            assert!(((count_block(&((bi).as_slice()), &(o_pair_i), &(e_pair_i), None))? == 1usize));
            let mut ba: Bytes = Vec::<u8>::with_capacity(((off + 3usize) + trail));
            for _ in 0usize..off {
                (ba).push(b'm');
            }
            (ba).extend_from_slice(br3);
            for _ in 0usize..trail {
                (ba).push(b'm');
            }
            assert!(((count_block(&((ba).as_slice()), &(o_alt3), &(e_alt3), None))? == 1usize));
            let mut bt: Bytes = Vec::<u8>::with_capacity(((off + 6usize) + trail));
            for _ in 0usize..off {
                (bt).push(b'm');
            }
            (bt).extend_from_slice(br6);
            for _ in 0usize..trail {
                (bt).push(b'm');
            }
            assert!(((count_block(&((bt).as_slice()), &(o_trip3), &(e_trip3), None))? == 1usize));
            let mut b2: Bytes = Vec::<u8>::with_capacity(((off + 6usize) + trail));
            for _ in 0usize..off {
                (b2).push(b'm');
            }
            (b2).extend_from_slice(br2);
            for _ in 0usize..trail {
                (b2).push(b'm');
            }
            assert!(((count_block(&((b2).as_slice()), &(o_pair2), &(e_pair2), None))? == 1usize));
        }
    }
    let mut fill: Bytes = Vec::<u8>::with_capacity(40usize);
    for _ in 0usize..40usize {
        (fill).push(b'm');
    }
    let mut fv: &[u8] = (fill).as_slice();
    for zlen in 0usize..=40usize {
        assert!(((count_block(&(&(fv)[0usize..zlen]), &(o_pair), &(e_pair), None))? == 0usize));
        assert!(((count_block(&(&(fv)[0usize..zlen]), &(o_pair_i), &(e_pair_i), None))? == 0usize));
        assert!(((count_block(&(&(fv)[0usize..zlen]), &(o_alt3), &(e_alt3), None))? == 0usize));
        assert!(((count_block(&(&(fv)[0usize..zlen]), &(o_pair2), &(e_pair2), None))? == 0usize));
        assert!(((count_block(&(&(fv)[0usize..zlen]), &(o_trip3), &(e_trip3), None))? == 0usize));
    }
    let mut branches: Vec<&[u8]> = vec![b"foobar", b"barbaz", b"bazqux"];
    let mut fp_offs: Vec<usize> = vec![
        0usize, 31usize, 32usize, 63usize, 64usize, 96usize, 127usize, 128usize,
    ];
    for bi in 0usize..(branches).len() {
        let mut br: &[u8] = (branches)[bi];
        for k in 0usize..(br).len() {
            let mut decoy: Bytes = t_flip_byte(br, k, b'X');
            let mut dv: &[u8] = (decoy).as_slice();
            for oi in 0usize..(fp_offs).len() {
                let mut off: usize = (fp_offs)[oi];
                for trail in ([0usize, 10usize, 40usize]).iter().cloned() {
                    let mut b: Bytes = Vec::<u8>::with_capacity(((off + 6usize) + trail));
                    for _ in 0usize..off {
                        (b).push(b'm');
                    }
                    (b).extend_from_slice(dv);
                    for _ in 0usize..trail {
                        (b).push(b'm');
                    }
                    assert!(
                        ((count_block(&((b).as_slice()), &(o_trip3), &(e_trip3), None))? == 0usize)
                    );
                    if (bi != 1usize) {
                        assert!(
                            ((count_block(&((b).as_slice()), &(o_pair2), &(e_pair2), None))?
                                == 0usize)
                        );
                    };
                }
            }
            for tail_gap in ([4usize, 20usize, 36usize]).iter().cloned() {
                let mut b: Bytes = Vec::<u8>::with_capacity(120usize);
                for _ in 0usize..48usize {
                    (b).push(b'm');
                }
                (b).extend_from_slice(dv);
                for _ in 0usize..tail_gap {
                    (b).push(b'm');
                }
                (b).extend_from_slice(br);
                assert!(
                    ((count_block(&((b).as_slice()), &(o_trip3), &(e_trip3), None))? == 1usize)
                );
                if (bi != 1usize) {
                    assert!(
                        ((count_block(&((b).as_slice()), &(o_pair2), &(e_pair2), None))? == 1usize)
                    );
                };
            }
        }
    }
    Ok(())
}

// apps/bgrep/count_simd_tests.blood:508
/// DotPair extraction rejects unsupported patterns and picks rarer non-sk anchor
#[test]
fn test_count_simd_tests_508() -> Result<(), TestError> {
    assert!(matches!(
        try_build_dot_pair("k..z", false),
        Some(DotPair {
            b1: 107u8,
            b2: 122u8,
            dots: 2usize,
            anchor_second: true,
            b1_sk: false,
            b2_sk: false,
            ..
        })
    ));
    assert!(matches!(
        try_build_dot_pair("z..k", false),
        Some(DotPair {
            b1: 122u8,
            b2: 107u8,
            dots: 2usize,
            anchor_second: false,
            b1_sk: false,
            b2_sk: false,
            ..
        })
    ));
    assert!(matches!(
        try_build_dot_pair("k..z", true),
        Some(DotPair {
            b1: 107u8,
            m1: 32u8,
            b2: 122u8,
            m2: 32u8,
            dots: 2usize,
            anchor_second: true,
            b1_sk: true,
            b2_sk: false,
            whole: true
        })
    ));
    assert!(matches!(
        try_build_dot_pair("z..k", true),
        Some(DotPair {
            b1: 122u8,
            m1: 32u8,
            b2: 107u8,
            m2: 32u8,
            dots: 2usize,
            anchor_second: false,
            b1_sk: false,
            b2_sk: true,
            whole: true
        })
    ));
    assert!(matches!(
        try_build_dot_pair("s..z", true),
        Some(DotPair {
            anchor_second: true,
            b1_sk: true,
            b2_sk: false,
            whole: true,
            ..
        })
    ));
    assert!(matches!(try_build_dot_pair("s..k", true), None));
    assert!(matches!(
        try_build_dot_pair("a..z", true),
        Some(DotPair {
            b1: 97u8,
            m1: 32u8,
            b2: 122u8,
            m2: 32u8,
            dots: 2usize,
            anchor_second: true,
            b1_sk: false,
            b2_sk: false,
            whole: true
        })
    ));
    assert!(matches!(
        try_build_dot_pair("a.k..z", false),
        Some(DotPair {
            b1: 107u8,
            b2: 122u8,
            dots: 2usize,
            ..
        })
    ));
    assert!(matches!(
        try_build_dot_pair("k..z+", false),
        Some(DotPair {
            b1: 107u8,
            b2: 122u8,
            dots: 2usize,
            ..
        })
    ));
    assert!(matches!(
        try_build_dot_pair("k..z[a|b]", false),
        Some(DotPair {
            b1: 107u8,
            b2: 122u8,
            dots: 2usize,
            ..
        })
    ));
    assert!(matches!(
        try_build_dot_pair("k..z[]a]", false),
        Some(DotPair {
            b1: 107u8,
            b2: 122u8,
            dots: 2usize,
            ..
        })
    ));
    assert!(matches!(
        try_build_dot_pair("k..z[^]a]", false),
        Some(DotPair {
            b1: 107u8,
            b2: 122u8,
            dots: 2usize,
            ..
        })
    ));
    assert!(matches!(
        try_build_dot_pair("k.z", false),
        Some(DotPair { dots: 1usize, .. })
    ));
    assert!(matches!(
        try_build_dot_pair("k........z", false),
        Some(DotPair { dots: 8usize, .. })
    ));
    assert!(matches!(
        try_build_dot_pair("1..2", true),
        Some(DotPair {
            b1: 49u8,
            m1: 0u8,
            b2: 50u8,
            m2: 0u8,
            dots: 2usize,
            ..
        })
    ));
    let mut reject: &[String] = &([
        "kz".to_owned(),
        "k|z".to_owned(),
        "k..z|x".to_owned(),
        "x|k..z".to_owned(),
        "k..?z".to_owned(),
        "k..z?".to_owned(),
        "k..z*".to_owned(),
        "k..z{0,1}".to_owned(),
        "k.{2}z".to_owned(),
        "k.+z".to_owned(),
        "k.*z".to_owned(),
        "k+..z".to_owned(),
        "(?s)k..z".to_owned(),
        "k..z(?i)".to_owned(),
        "(?-u)k..z".to_owned(),
        "k\\..z".to_owned(),
        "k..z[[:alpha:]]".to_owned(),
        "(k..z)".to_owned(),
        "k.........z".to_owned(),
        "k[a]z".to_owned(),
        "k..z+*".to_owned(),
        "k..z+{0}".to_owned(),
        "k..z+{0,1}".to_owned(),
        "k..z+??".to_owned(),
        "k..z+?{0}".to_owned(),
        "k..z++*".to_owned(),
        "k..z+?*".to_owned(),
    ]);
    for i in 0usize..(reject).len() {
        assert!(matches!(try_build_dot_pair(&((reject)[i]), false), None));
    }
    let mut e_kz: Engine = (Engine_new(&((argv_opts(&(["k..z".to_owned()])))?)))?;
    assert!(matches!(
        e_kz,
        Engine::Regex {
            dot_pair: Some(_),
            ..
        }
    ));
    let mut chained: &[String] = &([
        "k..z+*".to_owned(),
        "k..z+{0}".to_owned(),
        "k..z+{0,1}".to_owned(),
        "k..z+??".to_owned(),
        "k..z+?{0}".to_owned(),
        "k..z++*".to_owned(),
        "k..z+?*".to_owned(),
    ]);
    for i in 0usize..(chained).len() {
        let mut opts_c: Options =
            (argv_opts(&(["-a".to_owned(), "-c".to_owned(), ((chained)[i]).to_owned()])))?;
        let mut eng_c: Engine = (Engine_new(&(opts_c)))?;
        assert!(matches!(eng_c, Engine::Regex { dot_pair: None, .. }));
        assert!(((count_block(b"kab\n", &(opts_c), &(eng_c), None))? == 1usize));
    }
    Ok(())
}

// apps/bgrep/count_simd_tests.blood:545
/// DotPair and 3/4-byte pair-skip SIMD handle UTF-8 boundaries, fold twins, and repeated needles
#[test]
fn test_count_simd_tests_545() -> Result<(), TestError> {
    let mut o_kz: Options = (argv_opts(&(["-a".to_owned(), "-c".to_owned(), "k..z".to_owned()])))?;
    let mut e_kz: Engine = (Engine_new(&(o_kz)))?;
    let mut o_kzi: Options = (argv_opts(
        &([
            "-a".to_owned(),
            "-c".to_owned(),
            "-i".to_owned(),
            "k..z".to_owned(),
        ]),
    ))?;
    let mut e_kzi: Engine = (Engine_new(&(o_kzi)))?;
    let mut o_zk: Options = (argv_opts(&(["-a".to_owned(), "-c".to_owned(), "z..k".to_owned()])))?;
    let mut e_zk: Engine = (Engine_new(&(o_zk)))?;
    let mut o_zki: Options = (argv_opts(
        &([
            "-a".to_owned(),
            "-c".to_owned(),
            "-i".to_owned(),
            "z..k".to_owned(),
        ]),
    ))?;
    let mut e_zki: Engine = (Engine_new(&(o_zki)))?;
    let mut o_szi: Options = (argv_opts(
        &([
            "-a".to_owned(),
            "-c".to_owned(),
            "-i".to_owned(),
            "s..z".to_owned(),
        ]),
    ))?;
    let mut e_szi: Engine = (Engine_new(&(o_szi)))?;
    let mut o_rare: Options =
        (argv_opts(&(["-a".to_owned(), "-c".to_owned(), "k[a-z]+z".to_owned()])))?;
    let mut e_rare: Engine = (Engine_new(&(o_rare)))?;
    let mut pads: &[usize] = &([
        0usize, 1usize, 2usize, 30usize, 31usize, 32usize, 60usize, 61usize, 62usize, 63usize,
        64usize, 65usize, 124usize, 125usize, 126usize, 127usize, 128usize, 129usize, 253usize,
        255usize, 256usize,
    ]);
    for pi in 0usize..(pads).len() {
        let mut pad: usize = (pads)[pi];
        let mut buf: Bytes = Vec::<u8>::with_capacity((pad + 64usize));
        for _ in 0usize..pad {
            (buf).push(b'm');
        }
        (buf).push(b'k');
        (buf).push(0xC3u8);
        (buf).push(0xA9u8);
        (buf).extend_from_slice(b"az\n");
        for _ in 0usize..40usize {
            (buf).push(b'm');
        }
        assert!(((count_block(&((buf).as_slice()), &(o_kz), &(e_kz), None))? == 1usize));
        (buf).clear();
        for _ in 0usize..pad {
            (buf).push(b'm');
        }
        (buf).extend_from_slice(b"k");
        (buf).push(0xF0u8);
        (buf).push(0x9Fu8);
        (buf).push(0x98u8);
        (buf).push(0x80u8);
        (buf).push(0xF0u8);
        (buf).push(0x9Fu8);
        (buf).push(0x98u8);
        (buf).push(0x81u8);
        (buf).push(b'z');
        for _ in 0usize..40usize {
            (buf).push(b'm');
        }
        assert!(((count_block(&((buf).as_slice()), &(o_kz), &(e_kz), None))? == 1usize));
        (buf).clear();
        for _ in 0usize..pad {
            (buf).push(b'm');
        }
        (buf).extend_from_slice(b"k");
        (buf).push(0xF0u8);
        (buf).push(0x9Fu8);
        (buf).push(0x98u8);
        (buf).push(0x80u8);
        (buf).push(0xF0u8);
        (buf).push(0x9Fu8);
        (buf).push(0x98u8);
        (buf).push(0x81u8);
        (buf).extend_from_slice(b"az");
        assert!(((count_block(&((buf).as_slice()), &(o_kz), &(e_kz), None))? == 0usize));
        (buf).clear();
        for _ in 0usize..pad {
            (buf).push(b'm');
        }
        (buf).push(b'k');
        (buf).push(0xFFu8);
        (buf).push(0xFFu8);
        (buf).push(b'z');
        assert!(((count_block(&((buf).as_slice()), &(o_kz), &(e_kz), None))? == 0usize));
        (buf).clear();
        for _ in 0usize..pad {
            (buf).push(b'm');
        }
        (buf).extend_from_slice(b"ka\nbz");
        assert!(((count_block(&((buf).as_slice()), &(o_kz), &(e_kz), None))? == 0usize));
        (buf).clear();
        for _ in 0usize..pad {
            (buf).push(b'm');
        }
        (buf).push(0xE2u8);
        (buf).push(0x84u8);
        (buf).push(0xAAu8);
        (buf).push(0xF0u8);
        (buf).push(0x9Fu8);
        (buf).push(0x98u8);
        (buf).push(0x80u8);
        (buf).push(0xF0u8);
        (buf).push(0x9Fu8);
        (buf).push(0x98u8);
        (buf).push(0x81u8);
        (buf).push(b'Z');
        assert!(((count_block(&((buf).as_slice()), &(o_kzi), &(e_kzi), None))? == 1usize));
        assert!(((count_block(&((buf).as_slice()), &(o_kz), &(e_kz), None))? == 0usize));
        (buf).clear();
        for _ in 0usize..pad {
            (buf).push(b'm');
        }
        (buf).push(b'Z');
        (buf).push(0xF0u8);
        (buf).push(0x9Fu8);
        (buf).push(0x98u8);
        (buf).push(0x80u8);
        (buf).push(0xF0u8);
        (buf).push(0x9Fu8);
        (buf).push(0x98u8);
        (buf).push(0x81u8);
        (buf).push(0xE2u8);
        (buf).push(0x84u8);
        (buf).push(0xAAu8);
        assert!(((count_block(&((buf).as_slice()), &(o_zki), &(e_zki), None))? == 1usize));
        assert!(((count_block(&((buf).as_slice()), &(o_zk), &(e_zk), None))? == 0usize));
        (buf).clear();
        for _ in 0usize..pad {
            (buf).push(b'm');
        }
        (buf).push(b'z');
        (buf).push(0xC3u8);
        (buf).push(0xA9u8);
        (buf).push(b'a');
        (buf).push(b'k');
        assert!(((count_block(&((buf).as_slice()), &(o_zk), &(e_zk), None))? == 1usize));
        (buf).clear();
        for _ in 0usize..pad {
            (buf).push(b'm');
        }
        (buf).push(0xC5u8);
        (buf).push(0xBFu8);
        (buf).extend_from_slice(b"abz");
        assert!(((count_block(&((buf).as_slice()), &(o_szi), &(e_szi), None))? == 1usize));
        (buf).clear();
        for _ in 0usize..pad {
            (buf).push(b'm');
        }
        (buf).extend_from_slice(b"kabcz");
        assert!(((count_block(&((buf).as_slice()), &(o_rare), &(e_rare), None))? == 1usize));
        for rep3 in ([b"aaa", b"aba", b"ok!"]).iter().cloned() {
            let mut pr: LitScanProbe = make_lit_probe(rep3, false);
            (buf).clear();
            for _ in 0usize..pad {
                (buf).push(b'x');
            }
            (buf).extend_from_slice(rep3);
            (buf).push(NL);
            assert!((count_literal_lines_simd(&((buf).as_slice()), rep3, pr) == 1usize));
        }
        for rep4 in ([b"aaaa", b"abba", b"WARN"]).iter().cloned() {
            let mut pr: LitScanProbe = make_lit_probe(rep4, false);
            (buf).clear();
            for _ in 0usize..pad {
                (buf).push(b'x');
            }
            (buf).extend_from_slice(rep4);
            (buf).push(NL);
            assert!((count_literal_lines_simd(&((buf).as_slice()), rep4, pr) == 1usize));
        }
    }
    Ok(())
}

// apps/bgrep/count_simd_tests.blood:654
/// ClassPair extraction, contiguous ranges, and DotPair.whole flags
#[test]
fn test_count_simd_tests_654() -> Result<(), TestError> {
    assert!(is_plain_ascii_regex_byte(b'a'));
    assert!(!(is_plain_ascii_regex_byte(0u8)));
    assert!(!(is_plain_ascii_regex_byte(NL)));
    assert!(!(is_plain_ascii_regex_byte(13u8)));
    assert!(!(is_plain_ascii_regex_byte(128u8)));
    assert!(!(is_plain_ascii_regex_byte(b'[')));
    assert!(!(is_plain_ascii_regex_byte(92u8)));
    assert!((byteset_contiguous_range(ByteSet256_empty()) == (false, 0u8, 0u8)));
    assert!(
        (byteset_contiguous_range(ByteSet256 {
            w0: 1usize,
            w1: 0usize,
            wide: true
        }) == (false, 0u8, 0u8))
    );
    assert!(matches!(try_build_class_pair("", false), None));
    assert!(matches!(try_build_class_pair("k[a-z]", false), None));
    assert!(matches!(try_build_class_pair("k[]z", false), None));
    assert!(matches!(try_build_class_pair("^k[a-z]+z", false), None));
    assert!(matches!(try_build_class_pair("k[a-z]+z$", false), None));
    assert!(matches!(try_build_class_pair("k[a-z]?z", false), None));
    assert!(matches!(try_build_class_pair("k[a-z]+z", true), None));
    assert!(matches!(try_build_class_pair("s[0-9]+k", true), None));
    assert!(matches!(try_build_class_pair("k[\\n]+z", false), None));
    assert!(matches!(try_build_class_pair("k[\\r]+z", false), None));
    assert!(matches!(try_build_class_pair("k[\\x00]+z", false), None));
    let mut cp_az: ClassPair = match try_build_class_pair("k[a-z]+z", false) {
        Some(c) => c,
        None => {
            assert!(false);
            return Ok(());
        }
    };
    assert!(
        ((((((cp_az.min_rep == 1u8) && cp_az.has_range) && (cp_az.cls_lo == b'a'))
            && (cp_az.cls_span == 25u8))
            && cp_az.whole)
            && cp_az.anchor_second)
    );
    assert!(
        (((cp_allows_byte(cp_az, b'a') && cp_allows_byte(cp_az, b'z'))
            && !(cp_allows_byte(cp_az, b'A')))
            && !(cp_allows_byte(cp_az, 0x80u8)))
    );
    let mut cp_star: ClassPair = match try_build_class_pair("k[0-9]*?z", false) {
        Some(c) => c,
        None => {
            assert!(false);
            return Ok(());
        }
    };
    assert!(
        ((((cp_star.min_rep == 0u8) && cp_star.has_range) && (cp_star.cls_lo == b'0'))
            && (cp_star.cls_span == 9u8))
    );
    let mut cp_fold: ClassPair = match try_build_class_pair("k[a-f]+z", true) {
        Some(c) => c,
        None => {
            assert!(false);
            return Ok(());
        }
    };
    assert!(
        (((!(cp_fold.has_range) && cp_fold.b1_sk) && !(cp_fold.b2_sk)) && cp_fold.anchor_second)
    );
    assert!(
        ((cp_allows_byte(cp_fold, b'A') && cp_allows_byte(cp_fold, b'f'))
            && !(cp_allows_byte(cp_fold, b'g')))
    );
    let mut cp_fwd: ClassPair = match try_build_class_pair("z[0-9]+k", true) {
        Some(c) => c,
        None => {
            assert!(false);
            return Ok(());
        }
    };
    assert!(((!(cp_fwd.anchor_second) && !(cp_fwd.b1_sk)) && cp_fwd.b2_sk));
    assert!(matches!(
        try_build_dot_pair("a..e", false),
        Some(DotPair { whole: true, .. })
    ));
    assert!(matches!(
        try_build_dot_pair("xa..e", false),
        Some(DotPair { whole: false, .. })
    ));
    assert!(matches!(
        try_build_dot_pair("a..e+", false),
        Some(DotPair { whole: false, .. })
    ));
    assert!(matches!(
        try_build_dot_pair("^a..e$", false),
        Some(DotPair { whole: false, .. })
    ));
    Ok(())
}

// apps/bgrep/count_simd_tests.blood:698
/// DotPair and ClassPair bare helpers guard empty, undersized, OOB, and u64::MAX inputs
#[test]
fn test_count_simd_tests_698() -> Result<(), TestError> {
    let mut empty: &[u8] = b"";
    let mut tiny: &[u8] = b"ab";
    let mut big: [u8; 80] = [65u8; 80];
    let mut big_sl: &[u8] = (&(big)[0usize..80usize]);
    let mut short_sl: &[u8] = (&(big)[0usize..63usize]);
    let mut umax: usize = usize::MAX;
    assert!(!(sk_twin_ends_at(empty, 0usize, 107u8)));
    assert!(!(sk_twin_ends_at(tiny, 2usize, 107u8)));
    assert!(!(sk_twin_ends_at(tiny, umax, 115u8)));
    assert!(!(sk_twin_ends_at(tiny, 1usize, 97u8)));
    assert!(!(sk_twin_starts_at(empty, 0usize, 107u8)));
    assert!(!(sk_twin_starts_at(tiny, 0usize, 107u8)));
    assert!(!(sk_twin_starts_at(tiny, umax, 115u8)));
    assert!(!(sk_twin_starts_at(tiny, 0usize, 97u8)));
    let mut dp_ok: DotPair = match try_build_dot_pair("a..e", false) {
        Some(d) => d,
        None => {
            assert!(false);
            return Ok(());
        }
    };
    let mut dp_bad0: DotPair = DotPair {
        dots: 0usize,
        ..dp_ok
    };
    let mut dp_bad9: DotPair = DotPair {
        dots: 9usize,
        ..dp_ok
    };
    assert!(!(dot_pair_ok_back(empty, 0usize, dp_ok)));
    assert!(!(dot_pair_ok_back(tiny, 1usize, dp_ok)));
    assert!(!(dot_pair_ok_back(big_sl, umax, dp_ok)));
    assert!(!(dot_pair_ok_back(big_sl, 5usize, dp_bad0)));
    assert!(!(dot_pair_ok_back(big_sl, 20usize, dp_bad9)));
    assert!(!(dot_pair_ok_fwd(empty, 0usize, dp_ok)));
    assert!(!(dot_pair_ok_fwd(tiny, 0usize, dp_ok)));
    assert!(!(dot_pair_ok_fwd(big_sl, umax, dp_ok)));
    assert!(!(dot_pair_ok_fwd(big_sl, 0usize, dp_bad0)));
    assert!(!(dot_pair_ok_fwd(big_sl, 0usize, dp_bad9)));
    assert!((drain_dot_blk64(empty, empty, empty, 0usize, dp_ok, false) == 0usize));
    assert!((drain_dot_blk64(big_sl, short_sl, short_sl, 0usize, dp_ok, false) == 80usize));
    assert!(
        (drain_dot_blk64(
            big_sl,
            &(&(big_sl)[0usize..70usize]),
            &(&(big_sl)[0usize..69usize]),
            0usize,
            dp_ok,
            false
        ) == 80usize)
    );
    assert!(
        (drain_dot_blk64(
            big_sl,
            &(&(big_sl)[0usize..70usize]),
            &(&(big_sl)[0usize..70usize]),
            umax,
            dp_ok,
            false
        ) == 80usize)
    );
    assert!(
        (drain_dot_blk64(
            big_sl,
            &(&(big_sl)[0usize..78usize]),
            &(&(big_sl)[0usize..78usize]),
            0usize,
            dp_ok,
            false
        ) == 80usize)
    );
    assert!(
        (drain_dot_blk64(
            big_sl,
            &(&(big_sl)[0usize..70usize]),
            &(&(big_sl)[0usize..70usize]),
            0usize,
            dp_bad0,
            false
        ) == 80usize)
    );
    assert!((scan_dot_pair_hit(empty, 0usize, dp_ok) == 0usize));
    assert!((scan_dot_pair_hit(big_sl, umax, dp_ok) == 80usize));
    assert!((scan_dot_pair_hit(big_sl, 0usize, dp_bad9) == 80usize));
    let mut cp_ok: ClassPair = match try_build_class_pair("k[a-z]+z", false) {
        Some(c) => c,
        None => {
            assert!(false);
            return Ok(());
        }
    };
    let mut cp_wide: ClassPair = ClassPair {
        cls: ByteSet256 {
            w0: 1usize,
            w1: 0usize,
            wide: true,
        },
        ..cp_ok
    };
    let mut cp_rep2: ClassPair = ClassPair {
        min_rep: 2u8,
        ..cp_ok
    };
    assert!(matches!(try_build_class_pair("k[a-z]++z", false), None));
    assert!(matches!(try_build_class_pair("k[a-z]*+z", false), None));
    assert!(!(class_pair_ok_back(empty, 0usize, 0usize, cp_ok)));
    assert!(!(class_pair_ok_back(tiny, 1usize, 0usize, cp_ok)));
    assert!(!(class_pair_ok_back(big_sl, umax, 0usize, cp_ok)));
    assert!(!(class_pair_ok_back(big_sl, 10usize, umax, cp_ok)));
    assert!(!(class_pair_ok_back(big_sl, 10usize, 0usize, cp_wide)));
    assert!(!((class_pair_ok_fwd(empty, 0usize, cp_ok)).0));
    assert!(!((class_pair_ok_fwd(tiny, 0usize, cp_ok)).0));
    assert!(!((class_pair_ok_fwd(big_sl, umax, cp_ok)).0));
    assert!(!((class_pair_ok_fwd(big_sl, 0usize, cp_wide)).0));
    assert!((next_cp_blk_range(empty, empty, 0usize, b'z', 0u8, b'a', 25u8) == 0usize));
    assert!((next_cp_blk_range(short_sl, short_sl, 0usize, b'z', 0u8, b'a', 25u8) == 0usize));
    assert!((next_cp_blk_range(big_sl, short_sl, 3usize, b'z', 0u8, b'a', 25u8) == 3usize));
    assert!((next_cp_blk_range(big_sl, big_sl, umax, b'z', 0u8, b'a', 25u8) == umax));
    assert!(
        ((drain_cp_blk64_range(empty, empty, empty, 0usize, 0usize, 0usize, cp_ok)).0 == 0usize)
    );
    assert!(
        ((drain_cp_blk64_range(big_sl, short_sl, short_sl, 0usize, 0usize, 0usize, cp_ok)).0
            == 80usize)
    );
    assert!(
        ((drain_cp_blk64_range(big_sl, big_sl, big_sl, 0usize, 1usize, 0usize, cp_ok)).0
            == 80usize)
    );
    assert!(
        ((drain_cp_blk64_range(big_sl, big_sl, big_sl, umax, 0usize, 0usize, cp_ok)).0 == 80usize)
    );
    assert!(
        ((drain_cp_blk64_range(big_sl, big_sl, big_sl, 0usize, umax, umax, cp_ok)).0 == 80usize)
    );
    assert!((scan_class_pair_hit(empty, 0usize, cp_ok) == 0usize));
    assert!((scan_class_pair_hit(tiny, 0usize, cp_ok) == 2usize));
    assert!((scan_class_pair_hit(big_sl, umax, cp_ok) == 80usize));
    assert!((scan_class_pair_hit(big_sl, 0usize, cp_wide) == 80usize));
    assert!((scan_class_pair_hit(big_sl, 0usize, cp_rep2) == 80usize));
    let mut o_cp: Options =
        (argv_opts(&(["-a".to_owned(), "-c".to_owned(), "k[a-z]+z".to_owned()])))?;
    let mut e_cp: Engine = (Engine_new(&(o_cp)))?;
    assert!(((count_block(b"", &(o_cp), &(e_cp), None))? == 0usize));
    assert!(((count_block(b"k", &(o_cp), &(e_cp), None))? == 0usize));
    assert!(((count_block(b"kz", &(o_cp), &(e_cp), None))? == 0usize));
    assert!(((count_block(b"kkaz", &(o_cp), &(e_cp), None))? == 1usize));
    assert!(((count_block(b"kazaz\r\n", &(o_cp), &(e_cp), None))? == 1usize));
    assert!(((count_block(b"ka\x00z\nk\x80z\n", &(o_cp), &(e_cp), None))? == 0usize));
    let mut o_cps: Options =
        (argv_opts(&(["-a".to_owned(), "-c".to_owned(), "k[0-9]*z".to_owned()])))?;
    let mut e_cps: Engine = (Engine_new(&(o_cps)))?;
    assert!(((count_block(b"kz\nk9z\nk012z", &(o_cps), &(e_cps), None))? == 3usize));
    let mut o_cpf: Options = (argv_opts(
        &([
            "-a".to_owned(),
            "-c".to_owned(),
            "-i".to_owned(),
            "k[0-9]+z".to_owned(),
        ]),
    ))?;
    let mut e_cpf: Engine = (Engine_new(&(o_cpf)))?;
    assert!(((count_block(b"\xE2\x84\xAA42Z\nK7z", &(o_cpf), &(e_cpf), None))? == 2usize));
    let mut o_cp_fwd: Options = (argv_opts(
        &([
            "-a".to_owned(),
            "-c".to_owned(),
            "-i".to_owned(),
            "z[0-9]+k".to_owned(),
        ]),
    ))?;
    let mut e_cp_fwd: Engine = (Engine_new(&(o_cp_fwd)))?;
    assert!(((count_block(b"Z42\xE2\x84\xAA\nz7K", &(o_cp_fwd), &(e_cp_fwd), None))? == 2usize));
    let mut o_ae: Options = (argv_opts(&(["-a".to_owned(), "-c".to_owned(), "a..e".to_owned()])))?;
    let mut e_ae: Engine = (Engine_new(&(o_ae)))?;
    assert!(
        ((count_block(
            b"a\x80xe\na\xFFxe\na\xC3xe\na\xC0\xAFe\n",
            &(o_ae),
            &(e_ae),
            None
        ))? == 0usize)
    );
    assert!(
        ((count_block(
            b"a\xC3\xA9xe\na\xE2\x82\xAC\xF0\x9F\x98\x80e\na\xC3\xA9e\n",
            &(o_ae),
            &(e_ae),
            None
        ))? == 2usize)
    );
    let mut buf: Bytes = Vec::<u8>::with_capacity(128usize);
    let mut o_inv: Options = (argv_opts(
        &([
            "-a".to_owned(),
            "-c".to_owned(),
            "-v".to_owned(),
            "a..e".to_owned(),
        ]),
    ))?;
    let mut e_inv: Engine = (Engine_new(&(o_inv)))?;
    let mut o_w: Options = (argv_opts(
        &([
            "-a".to_owned(),
            "-c".to_owned(),
            "-w".to_owned(),
            "k[a-z]+z".to_owned(),
        ]),
    ))?;
    let mut e_w: Engine = (Engine_new(&(o_w)))?;
    let mut o_o: Options =
        (argv_opts(&(["-a".to_owned(), "-o".to_owned(), "k[a-z]+z".to_owned()])))?;
    let mut e_o: Engine = (Engine_new(&(o_o)))?;
    for pad in 0usize..66usize {
        (buf).clear();
        for _ in 0usize..pad {
            (buf).push(b'm');
        }
        (buf).extend_from_slice(b"kabz");
        assert!(((count_block(&((buf).as_slice()), &(o_cp), &(e_cp), None))? == 1usize));
        (buf).push(NL);
        assert!(((count_block(&((buf).as_slice()), &(o_cp), &(e_cp), None))? == 1usize));
    }
    assert!(((count_block(b"abce\nnope\n", &(o_inv), &(e_inv), None))? == 1usize));
    assert!(((count_block(b"xkazx\nkaz\n", &(o_w), &(e_w), None))? == 1usize));
    let mut sc_o: Scan = (scan_block(b"kaz kbz\n", &(o_o), &(e_o), None, true))?;
    assert!((((sc_o.lines).len() == 1usize) && ((((sc_o.lines)[0]).matches).len() == 2usize)));
    let mut o_l: Options =
        (argv_opts(&(["-a".to_owned(), "-l".to_owned(), "k[a-z]+z".to_owned()])))?;
    let mut e_l: Engine = (Engine_new(&(o_l)))?;
    assert!(((count_block(b"kaz\nkbz\n", &(o_l), &(e_l), Some(1usize)))? == 1usize));
    let mut o_n: Options = (argv_opts(&(["-a".to_owned(), "-n".to_owned(), "a..e".to_owned()])))?;
    let mut e_n: Engine = (Engine_new(&(o_n)))?;
    let mut sc_n: Scan = (scan_block(b"miss\nabce\nmiss\na12e\n", &(o_n), &(e_n), None, false))?;
    assert!(
        ((((sc_n.lines).len() == 2usize) && (((sc_n.lines)[0]).number == 2usize))
            && (((sc_n.lines)[1]).number == 4usize))
    );
    let mut o_f: Options = (argv_opts(
        &([
            "-a".to_owned(),
            "-c".to_owned(),
            "-F".to_owned(),
            "a..e".to_owned(),
        ]),
    ))?;
    let mut e_f: Engine = (Engine_new(&(o_f)))?;
    assert!(((count_block(b"abce\na..e\n", &(o_f), &(e_f), None))? == 1usize));
    let mut o_ik: Options = (argv_opts(
        &([
            "-a".to_owned(),
            "-c".to_owned(),
            "-i".to_owned(),
            "i[0-9]+k".to_owned(),
        ]),
    ))?;
    let mut e_ik: Engine = (Engine_new(&(o_ik)))?;
    assert!(((count_block(b"I7K\ni7\xE2\x84\xAA\nI7\n", &(o_ik), &(e_ik), None))? == 2usize));
    assert!(((count_block(b"aaee\n", &(o_ae), &(e_ae), None))? == 1usize));
    Ok(())
}

// apps/bgrep/count_simd_tests.blood:831
pub fn oracle_cp_first_hit(mut data: &[u8], mut cp: ClassPair) -> usize {
    let mut n: usize = (data).len();
    let mut min_r: usize = (cp.min_rep as usize);
    if (n <= (min_r + 1usize)) {
        return n;
    };
    if cp.anchor_second {
        for p2 in (min_r + 1usize)..n {
            if (((data)[p2] | cp.m2) != cp.b2) {
                continue;
            };
            let mut ok_cls: bool = true;
            let mut j: usize = p2;
            while (j > 0usize) && ok_cls {
                j -= 1usize;
                let mut steps: usize = ((p2 - 1usize) - j);
                let mut ch: u8 = (data)[j];
                if (steps >= min_r) {
                    if ((ch | cp.m1) == cp.b1) {
                        return p2;
                    };
                    if cp.b1_sk && (ch >= 128u8) && sk_twin_ends_at(data, j, cp.b1) {
                        return p2;
                    };
                };
                if !(cp_allows_byte(cp, ch)) {
                    ok_cls = false;
                };
            }
        }
        return n;
    };
    let mut end_ex: usize = ((n - min_r) - 1usize);
    for p1 in 0usize..end_ex {
        if (((data)[p1] | cp.m1) != cp.b1) {
            continue;
        };
        let mut ok_cls: bool = true;
        let mut j: usize = (p1 + 1usize);
        while (j < n) && ok_cls {
            let mut steps: usize = ((j - p1) - 1usize);
            let mut ch: u8 = (data)[j];
            if (steps >= min_r) {
                if ((ch | cp.m2) == cp.b2) {
                    return p1;
                };
                if cp.b2_sk && (ch >= 128u8) && sk_twin_starts_at(data, j, cp.b2) {
                    return p1;
                };
            };
            if !(cp_allows_byte(cp, ch)) {
                ok_cls = false;
            };
            j += 1usize;
        }
    }
    n
}

// apps/bgrep/count_simd_tests.blood:872
pub fn cp_oracle_matches_buf(mut s: &[u8], mut cp: ClassPair, mut scratch: &mut Bytes) -> bool {
    if (scan_class_pair_hit(s, 0usize, cp) != oracle_cp_first_hit(s, cp)) {
        return false;
    };
    (*scratch).clear();
    for _ in 0usize..61usize {
        (*scratch).push(b'!');
    }
    (*scratch).extend_from_slice(s);
    for _ in 0usize..64usize {
        (*scratch).push(b'!');
    }
    (scan_class_pair_hit(&((*scratch).as_slice()), 0usize, cp)
        == oracle_cp_first_hit(&((*scratch).as_slice()), cp))
}

// apps/bgrep/count_simd_tests.blood:882
pub fn check_cp_oracle_buf(mut s: &[u8], mut cp: ClassPair, mut scratch: &mut Bytes) -> () {
    assert!(cp_oracle_matches_buf(s, cp, &mut (*scratch)));
}

// apps/bgrep/count_simd_tests.blood:886
/// ClassPair monotonic rejection matches brute-force oracle and stays linear on 1 MiB all-z
#[test]
fn test_count_simd_tests_886() -> Result<(), TestError> {
    let mut scratch: Bytes = Vec::<u8>::with_capacity(192usize);
    let mut raw: Bytes = Vec::<u8>::with_capacity(32usize);
    let mut pats_ascii: &[String] = &([
        "k[a-z]+z".to_owned(),
        "k[a-z]*z".to_owned(),
        "z[a-z]+a".to_owned(),
        "z[a-z]*a".to_owned(),
        "z[a-z]+z".to_owned(),
        "z[a-z]*z".to_owned(),
        "z[a-y]+a".to_owned(),
        "z[a-y]*a".to_owned(),
    ]);
    let mut alph4: [u8; 4] = [b'k', b'z', b'a', b'!'];
    for pi in 0usize..(pats_ascii).len() {
        let mut cp: ClassPair = match try_build_class_pair(&((pats_ascii)[pi]), false) {
            Some(c) => c,
            None => {
                assert!(false);
                return Ok(());
            }
        };
        let mut total: usize = 1usize;
        for slen in 0usize..7usize {
            for code in 0usize..total {
                (raw).clear();
                let mut v: usize = code;
                for _ in 0usize..slen {
                    (raw).push((alph4)[(v & 3usize)]);
                    v = (v >> 2usize);
                }
                check_cp_oracle_buf(&((raw).as_slice()), cp, &mut (scratch));
            }
            total = (total * 4usize);
        }
        (scratch).clear();
        for _ in 0usize..200usize {
            (scratch).push(b'z');
        }
        (scratch).extend_from_slice(b"ka!zzka!kzz!z!zza!k!z");
        assert!(
            (scan_class_pair_hit(&((scratch).as_slice()), 0usize, cp)
                == oracle_cp_first_hit(&((scratch).as_slice()), cp))
        );
    }
    let mut pats_fold: &[String] = &([
        "k[a-f]+f".to_owned(),
        "k[a-f]*f".to_owned(),
        "f[a-f]+k".to_owned(),
        "f[a-f]*k".to_owned(),
        "s[a-f]+f".to_owned(),
        "f[a-f]+s".to_owned(),
    ]);
    let mut alph_k: [u8; 9] = [
        b'k', b'f', b'a', b'!', 0xC5u8, 0xBFu8, 0xE2u8, 0x84u8, 0xAAu8,
    ];
    let mut alph_s: [u8; 9] = [
        b's', b'f', b'a', b'!', 0xC5u8, 0xBFu8, 0xE2u8, 0x84u8, 0xAAu8,
    ];
    for pi in 0usize..(pats_fold).len() {
        let mut cp: ClassPair = match try_build_class_pair(&((pats_fold)[pi]), true) {
            Some(c) => c,
            None => {
                assert!(false);
                return Ok(());
            }
        };
        let mut use_s: bool = (pi >= 4usize);
        for slen in 0usize..5usize {
            let mut total: usize = 1usize;
            for _ in 0usize..slen {
                total = (total * 9usize);
            }
            for code in 0usize..total {
                (raw).clear();
                let mut v: usize = code;
                for _ in 0usize..slen {
                    let mut idx: usize = (v % 9usize);
                    v = (v / 9usize);
                    (raw).push(if use_s { (alph_s)[idx] } else { (alph_k)[idx] });
                }
                assert!(
                    (scan_class_pair_hit(&((raw).as_slice()), 0usize, cp)
                        == oracle_cp_first_hit(&((raw).as_slice()), cp))
                );
            }
        }
        let mut pat: String = (pats_fold)[pi].clone();
        verify_property(
            "bgrep_class_pair_fold".to_owned(),
            (0x9E37_79B9_7F4A_7C15usize ^ pi),
            2048usize,
            128usize,
            |mut t| {
                let mut slen: usize = (t).uint_span(5usize, 20usize);
                (raw).clear();
                for _ in 0usize..slen {
                    let mut idx: usize = (t).pick(9usize);
                    (raw).push(if use_s { (alph_s)[idx] } else { (alph_k)[idx] });
                }
                (t).show("pat".to_owned(), pat.to_owned());
                (t).show("len".to_owned(), slen);
                cp_oracle_matches_buf(&((raw).as_slice()), cp, &mut (scratch))
            },
        );
    }
    let mut meg: Bytes = Vec::<u8>::with_capacity(1_048_576usize);
    for _ in 0usize..1_048_576usize {
        (meg).push(b'z');
    }
    let mut meg_sl: &[u8] = (meg).as_slice();
    let mut lin_pats: &[String] = &([
        "k[a-z]+z".to_owned(),
        "k[a-z]*z".to_owned(),
        "z[a-z]+a".to_owned(),
        "z[a-z]*a".to_owned(),
    ]);
    for pi in 0usize..(lin_pats).len() {
        let mut cp: ClassPair = match try_build_class_pair(&((lin_pats)[pi]), false) {
            Some(c) => c,
            None => {
                assert!(false);
                return Ok(());
            }
        };
        assert!((scan_class_pair_hit(meg_sl, 0usize, cp) == 1_048_576usize));
    }
    let mut cp_fa: ClassPair = match try_build_class_pair("z[a-z]+a", false) {
        Some(c) => c,
        None => {
            assert!(false);
            return Ok(());
        }
    };
    assert!(!(cp_fa.anchor_second));
    Ok(())
}

// apps/bgrep/count_simd_tests.blood:968
pub fn count_lit_matches_needles(
    mut t: &mut std_Tape,
    mut sl: &[u8],
    mut needles: &[String],
    mut bad_pr: LitScanProbe,
) -> bool {
    for ni in 0usize..(needles).len() {
        let mut nd_v: Vec<u8> = ((needles)[ni]).as_bytes().to_vec();
        let mut nd: &[u8] = (nd_v).as_slice();
        let mut want: usize = ref_count_lines_naive(sl, nd);
        let mut got: usize = count_literal_lines_simd(sl, nd, make_lit_probe(nd, false));
        let mut got_bad: usize = count_literal_lines_simd(sl, nd, bad_pr);
        if ((got != want) || (got_bad != want)) {
            (*t).show("needle".to_owned(), (needles)[ni].clone());
            (*t).show("want".to_owned(), want);
            (*t).show("got".to_owned(), got);
            (*t).show("got_bad".to_owned(), got_bad);
            return false;
        };
    }
    true
}

// apps/bgrep/count_simd_tests.blood:986
pub fn count_lit_fold_matches_needles(
    mut t: &mut std_Tape,
    mut rsl: &[u8],
    mut lsl: &[u8],
    mut needles: &[String],
    mut bad_pr: LitScanProbe,
) -> bool {
    for ni in 0usize..(needles).len() {
        let mut nd_v: Vec<u8> = ((needles)[ni]).as_bytes().to_vec();
        let mut nd: &[u8] = (nd_v).as_slice();
        let mut want: usize = ref_count_lines_naive(lsl, nd);
        let mut got: usize = count_lit_fold_lines_simd(rsl, nd, make_lit_probe(nd, true));
        let mut got_bad: usize = count_lit_fold_lines_simd(rsl, nd, bad_pr);
        if ((got != want) || (got_bad != want)) {
            (*t).show("needle".to_owned(), (needles)[ni].clone());
            (*t).show("want".to_owned(), want);
            (*t).show("got".to_owned(), got);
            (*t).show("got_bad".to_owned(), got_bad);
            return false;
        };
    }
    true
}

// apps/bgrep/count_simd_tests.blood:1004
/// w4 count_literal_lines_simd tiers, rare-byte prefix bailout, and direct guards
#[test]
fn test_count_simd_tests_1004() -> Result<(), TestError> {
    let mut empty: &[u8] = b"";
    let mut bad_pr: LitScanProbe = LitScanProbe {
        has_pair: true,
        k1: 99usize,
        k2: 99usize,
        c1: 0u8,
        m1: 0u8,
        c2: 0u8,
        m2: 0u8,
    };
    let mut umax: usize = usize::MAX;
    assert!((count_literal_lines_simd(empty, empty, bad_pr) == 0usize));
    assert!((count_literal_lines_simd(b"abc", empty, bad_pr) == 0usize));
    assert!((count_literal_lines_simd(b"ab", b"abcd", bad_pr) == 0usize));
    assert!((count_lit_tail(empty, b"a", 0usize, 0usize, 0usize) == 0usize));
    assert!((count_lit_tail(b"abc", empty, 0usize, 3usize, 0usize) == 0usize));
    assert!((count_lit_tail(b"ab", b"abcd", 0usize, umax, 1usize) == 0usize));
    assert!((count_lit_tail(b"aaa", b"a", 99usize, umax, 0usize) == 0usize));
    let (rc0, ra0) = count_lit_rare_prefix(empty, b"!", 0usize, b'!');
    assert!(((rc0 == 0usize) && (ra0 == 0usize)));
    let (rc1, ra1) = count_lit_rare_prefix(b"short!", b"!", 0usize, b'!');
    assert!(((rc1 == 0usize) && (ra1 == 0usize)));
    let (rc2, ra2) = count_lit_rare_prefix(b"abc", b"abc", 3usize, b'c');
    assert!(((rc2 == 0usize) && (ra2 == 0usize)));
    let (rc3, ra3) = count_lit_rare_prefix(b"abc", b"abc", 0usize, b'x');
    assert!(((rc3 == 0usize) && (ra3 == 0usize)));
    let (rc4, ra4) = count_lit_rare_prefix(b"a\nb", b"a\nb", 1usize, b'\n');
    assert!(((rc4 == 0usize) && (ra4 == 0usize)));
    assert!((count_lit_m1(empty, b"a", b'a') == 0usize));
    assert!((count_lit_m1(b"ab", b"ab", b'a') == 0usize));
    assert!((count_lit_m1(b"aaaa", b"a", b'b') == 0usize));
    assert!((count_lit_m2(b"a", b"ab") == 0usize));
    assert!((count_lit_m2(b"abc", b"abc") == 0usize));
    assert!((count_lit_m3(b"ab", b"abc", 0usize, 1usize) == 0usize));
    assert!((count_lit_m3(b"abc", b"abc", 1usize, 1usize) == 0usize));
    assert!((count_lit_m3(b"abc", b"abc", 3usize, 0usize) == 0usize));
    assert!((count_lit_m4(b"abc", b"abcd", 0usize, 1usize) == 0usize));
    assert!((count_lit_m4(b"abcd", b"abcd", 2usize, 2usize) == 0usize));
    assert!((count_lit_m4(b"abcd", b"abcd", 0usize, 4usize) == 0usize));
    assert!((count_lit_pair_u32(b"abc", b"abc", 0usize, 1usize) == 0usize));
    assert!((count_lit_pair_u32(b"123456789", b"123456789", 0usize, 1usize) == 0usize));
    assert!((count_lit_pair_u32(b"abcde", b"abcde", 5usize, 0usize) == 0usize));
    assert!((count_lit_pair_u64(b"1234567", b"1234567", 0usize, 1usize) == 0usize));
    assert!(
        (count_lit_pair_u64(b"0123456789abcdefg", b"0123456789abcdefg", 0usize, 1usize) == 0usize)
    );
    assert!((count_lit_pair_u64(b"0123456789", b"0123456789", 0usize, 10usize) == 0usize));
    assert!((count_lit_pair_long(b"a", b"a", 0usize, 0usize) == 0usize));
    assert!((count_lit_pair_long(b"ab", b"abcd", 0usize, 1usize) == 0usize));
    assert!((count_lit_pair_long(b"abcd", b"abcd", 4usize, 0usize) == 0usize));
    let mut lhay: Bytes = Vec::<u8>::with_capacity(200usize);
    for _ in 0usize..16usize {
        (lhay).push(b'.');
    }
    (lhay).extend_from_slice(b"abcdefgh");
    for _ in 0usize..20usize {
        (lhay).push(b'.');
    }
    (lhay).extend_from_slice(b"abcdefgh\n");
    for _ in 0usize..80usize {
        (lhay).push(b'.');
    }
    (lhay).extend_from_slice(b"abcdefgh\n");
    for _ in 0usize..64usize {
        (lhay).push(b'.');
    }
    let mut lsl: &[u8] = (lhay).as_slice();
    let mut lsl64: &[u8] = (&(lsl)[0usize..76usize]);
    assert!((count_lit_pair_long(lsl64, b"ab", 0usize, 1usize) == 0usize));
    assert!((count_lit_pair_long(lsl64, b"abc", 0usize, 2usize) == 0usize));
    assert!((count_lit_pair_long(lsl64, b"abcdefg", 0usize, 6usize) == 0usize));
    assert!((count_lit_pair_long(lsl, b"ab", 0usize, 1usize) == 0usize));
    assert!((count_lit_pair_long(lsl, b"abc", 0usize, 2usize) == 0usize));
    assert!((count_lit_pair_long(lsl, b"abcdefg", 0usize, 6usize) == 0usize));
    assert!((count_lit_pair_long(lsl64, b"abcdefgh", 0usize, 7usize) == 1usize));
    assert!((count_lit_pair_long(lsl, b"abcdefgh", 0usize, 7usize) == 2usize));
    let mut sparse: Bytes = Vec::<u8>::with_capacity(4096usize);
    for i in 0usize..4096usize {
        if ((i == 500usize) || (i == 2500usize)) {
            (sparse).push(b'!');
        } else if ((i % 97usize) == 96usize) {
            (sparse).push(b'\n');
        } else {
            (sparse).push(b'a');
        };
    }
    let (sc, sa) = count_lit_rare_prefix(&((sparse).as_slice()), b"!", 0usize, b'!');
    assert!(((sc == 2usize) && (sa == 4096usize)));
    assert!(
        (count_literal_lines_simd(&((sparse).as_slice()), b"!", make_lit_probe(b"!", false))
            == 2usize)
    );
    let mut dense: Bytes = Vec::<u8>::with_capacity(4096usize);
    for i in 0usize..4096usize {
        if (((i % 64usize) == 10usize) || ((i % 64usize) == 20usize)) {
            (dense).extend_from_slice(b"ok!");
        } else if ((i % 64usize) == 30usize) {
            (dense).extend_from_slice(b"no!");
        } else if ((i % 64usize) == 63usize) {
            (dense).push(b'\n');
        } else {
            (dense).push(b'e');
        };
    }
    let (dc, da) = count_lit_rare_prefix(&((dense).as_slice()), b"ok!", 2usize, b'!');
    assert!(((da < ((dense).len() - 2usize)) && (dc > 0usize)));
    let mut d_sl: &[u8] = (dense).as_slice();
    assert!(
        (count_literal_lines_simd(d_sl, b"ok!", make_lit_probe(b"ok!", false))
            == ref_count_lines_naive(d_sl, b"ok!"))
    );
    let mut needles: &[String] = &([
        "!".to_owned(),
        "z".to_owned(),
        "ok".to_owned(),
        "ok!".to_owned(),
        "WARN".to_owned(),
        "this".to_owned(),
        "alpha".to_owned(),
        "01234567".to_owned(),
        "dictionary".to_owned(),
        "0123456789abcdef".to_owned(),
        "abcdefghijklmnopqrst".to_owned(),
    ]);
    let mut sizes: &[usize] = &([
        0usize, 1usize, 2usize, 3usize, 4usize, 16usize, 31usize, 32usize, 33usize, 63usize,
        64usize, 65usize, 127usize, 128usize, 129usize, 255usize, 256usize, 257usize, 513usize,
        1025usize,
    ]);
    let mut buf: Bytes = Vec::<u8>::new();
    for si in 0usize..(sizes).len() {
        let mut target: usize = (sizes)[si];
        verify_property(
            "bgrep_count_lit_lines_simd".to_owned(),
            (0x9e37_79b9_7f4a_7c15usize ^ si),
            4usize,
            64usize,
            |mut t| {
                (buf).clear();
                while ((buf).len() < target) {
                    let mut r: usize = (t).pick(16usize);
                    if (r == 0usize) {
                        (buf).push(b'\n');
                    } else if (r == 1usize) && (target >= 4usize) {
                        (buf).extend_from_slice(b"ok!WARNthis!z");
                    } else if (r == 2usize) && (target >= 16usize) {
                        (buf).extend_from_slice(b"dictionary0123456789abcdefghijklmnopqrst");
                    } else if (r == 3usize) {
                        (buf).extend_from_slice(b"alpha01234567");
                    } else {
                        (buf).push((b'a' + ((t).pick(26usize) as u8)));
                    };
                }
                (t).show("target".to_owned(), target);
                count_lit_matches_needles(
                    &mut (t),
                    &(&((buf).as_slice())[0usize..target]),
                    &(needles),
                    bad_pr,
                )
            },
        );
    }
    let mut one: Bytes = Vec::<u8>::new();
    for _ in 0usize..40usize {
        (one).extend_from_slice(b"WARN....");
    }
    assert!(
        (count_literal_lines_simd(&((one).as_slice()), b"WARN", make_lit_probe(b"WARN", false))
            == 1usize)
    );
    let mut no_nl: &[u8] = b"xxxxWARN";
    assert!((count_literal_lines_simd(no_nl, b"WARN", make_lit_probe(b"WARN", false)) == 1usize));
    Ok(())
}

// apps/bgrep/count_simd_tests.blood:1126
/// w5 count_byte_avx2, find_fold_with_probe bound, and count_lit_fold_lines_simd parity
#[test]
fn test_count_simd_tests_1126() -> Result<(), TestError> {
    let mut cb_sizes: &[usize] = &([
        0usize,
        1usize,
        255usize,
        256usize,
        8191usize,
        8192usize,
        8193usize,
        65279usize,
        65280usize,
        65281usize,
        131072usize,
    ]);
    let mut all_nl: Bytes = Vec::<u8>::with_capacity(131072usize);
    let mut mix: Bytes = Vec::<u8>::with_capacity(131072usize);
    for i in 0usize..131072usize {
        (all_nl).push(b'\n');
        (mix).push(
            if (((i % 37usize) == 11usize) || ((i % 256usize) == 255usize)) {
                b'\n'
            } else {
                b'a'
            },
        );
    }
    let mut av: &[u8] = (all_nl).as_slice();
    let mut mv: &[u8] = (mix).as_slice();
    for si in 0usize..(cb_sizes).len() {
        let mut k: usize = (cb_sizes)[si];
        assert!((count_byte_avx2(&(&(av)[0usize..k]), b'\n') == k));
        assert!(
            (count_byte_avx2(&(&(mv)[0usize..k]), b'\n')
                == std_bytes_count_byte(&(&(mv)[0usize..k]), b'\n'))
        );
    }
    let mut bounded: &[u8] = b"aaaaaaaXbbbb";
    let mut single_pr: LitScanProbe = make_lit_probe(b"x", true);
    assert!((find_fold_with_probe(bounded, 0usize, 7usize, b"x", single_pr) == 7usize));
    assert!((find_fold_with_probe(bounded, 0usize, 8usize, b"x", single_pr) == 7usize));
    let mut bad_pr: LitScanProbe = LitScanProbe {
        has_pair: true,
        k1: 99usize,
        k2: 99usize,
        c1: 0u8,
        m1: 0u8,
        c2: 0u8,
        m2: 0u8,
    };
    let mut needles: &[String] = &([
        "!".to_owned(),
        "z".to_owned(),
        "x".to_owned(),
        "ok".to_owned(),
        "ok!".to_owned(),
        "warn".to_owned(),
        "this".to_owned(),
        "alpha".to_owned(),
        "handled".to_owned(),
        "01234567".to_owned(),
        "dictionary".to_owned(),
        "0123456789abcdef".to_owned(),
    ]);
    let mut sizes: &[usize] = &([
        0usize, 1usize, 2usize, 3usize, 4usize, 31usize, 32usize, 63usize, 64usize, 65usize,
        127usize, 128usize, 129usize, 255usize, 256usize, 257usize, 513usize, 1025usize,
    ]);
    let mut raw: Bytes = Vec::<u8>::new();
    let mut low: Bytes = Vec::<u8>::new();
    for si in 0usize..(sizes).len() {
        let mut target: usize = (sizes)[si];
        verify_property(
            "bgrep_count_lit_fold_lines_simd".to_owned(),
            (0x517c_c1b7_2722_0a95usize ^ si),
            4usize,
            64usize,
            |mut t| {
                (raw).clear();
                (low).clear();
                while ((raw).len() < target) {
                    let mut r: usize = (t).pick(16usize);
                    let mut chunk: &[u8] = if (r == 0usize) {
                        b"\n"
                    } else if (r == 1usize) && (target >= 4usize) {
                        b"Ok!wArNThIs!Z"
                    } else if (r == 2usize) && (target >= 16usize) {
                        b"DiCtIoNaRy0123456789AbCdEf"
                    } else if (r == 3usize) {
                        b"AlPhA HaNdLeD"
                    } else if (t).bool() {
                        b"X"
                    } else {
                        b"e"
                    };
                    for ci in 0usize..(chunk).len() {
                        if ((raw).len() < target) {
                            let mut b: u8 = (chunk)[ci];
                            (raw).push(b);
                            (low).push(std_text_ascii_lower(b));
                        };
                    }
                }
                (t).show("target".to_owned(), target);
                count_lit_fold_matches_needles(
                    &mut (t),
                    &(&((raw).as_slice())[0usize..target]),
                    &(&((low).as_slice())[0usize..target]),
                    &(needles),
                    bad_pr,
                )
            },
        );
    }
    let mut one: Bytes = Vec::<u8>::new();
    for _ in 0usize..40usize {
        (one).extend_from_slice(b"hAnDlEd.");
    }
    assert!(
        (count_lit_fold_lines_simd(
            &((one).as_slice()),
            b"handled",
            make_lit_probe(b"handled", true)
        ) == 1usize)
    );
    assert!(
        (count_lit_fold_lines_simd(b"xxxxWaRn", b"warn", make_lit_probe(b"warn", true)) == 1usize)
    );
    let mut dense: Bytes = Vec::<u8>::with_capacity(4096usize);
    let mut dlow: Bytes = Vec::<u8>::with_capacity(4096usize);
    for i in 0usize..4096usize {
        let mut ch: &[u8] = if ((i % 64usize) == 10usize) {
            b"wArN"
        } else if ((i % 64usize) == 24usize) {
            b"WaRn"
        } else if ((i % 64usize) == 40usize) {
            b"ward"
        } else if ((i % 64usize) == 63usize) {
            b"\n"
        } else {
            b"a"
        };
        for ci in 0usize..(ch).len() {
            (dense).push((ch)[ci]);
            (dlow).push(std_text_ascii_lower((ch)[ci]));
        }
    }
    let (dc, da) = count_lit_fold_rare_prefix(&((dense).as_slice()), b"warn", 0usize, b'w', 32u8);
    assert!(((da < ((dense).len() - 3usize)) && (dc > 0usize)));
    assert!(
        (count_lit_fold_lines_simd(
            &((dense).as_slice()),
            b"warn",
            make_lit_probe(b"warn", true)
        ) == ref_count_lines_naive(&((dlow).as_slice()), b"warn"))
    );
    {
        let _layers = layer("std.os.Libc,std.sys.SystemFs");
        {
            let mut dir: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_w5_pcre".to_owned()))?;
            defer!({
                let _ = std_os_remove_all(dir.to_owned());
                ();
            });
            let mut o_ln: Options = (argv_opts(
                &([
                    "--mmap".to_owned(),
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-P".to_owned(),
                    "((a+)+)b\\1".to_owned(),
                ]),
            ))?;
            let mut o_tx: Options = (argv_opts(
                &([
                    "--mmap".to_owned(),
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-a".to_owned(),
                    "-n".to_owned(),
                    "-P".to_owned(),
                    "((a+)+)b\\1".to_owned(),
                ]),
            ))?;
            let mut e_ln: Engine = (Engine_new(&(o_ln)))?;
            let mut e_tx: Engine = (Engine_new(&(o_tx)))?;
            let mut evil: Bytes = Vec::<u8>::with_capacity(43usize);
            for _ in 0usize..40usize {
                (evil).push(b'a');
            }
            (evil).extend_from_slice(b"!b\n");
            let mut ev: &[u8] = (evil).as_slice();
            for kind in 0usize..4usize {
                let mut p: String = format!("{}/c{}.bin", dir, kind);
                let mut buf: Bytes = Vec::<u8>::with_capacity((HUGE + 64usize));
                for _ in 0usize..131_072usize {
                    (buf).extend_from_slice(b"x\n");
                }
                if (kind == 1usize) {
                    (buf).extend_from_slice(b"aabaa\x00\n");
                } else if (kind == 3usize) {
                    (buf).extend_from_slice(b"z\x00\n");
                } else {
                    (buf).extend_from_slice(b"aabaa\n");
                };
                (buf).extend_from_slice(ev);
                if (kind == 2usize) {
                    (buf).extend_from_slice(b"z\x00\n");
                };
                while ((buf).len() < HUGE) {
                    (buf).extend_from_slice(b"x\n");
                }
                {
                    let mut wf: std_os_Fd = (std_sys_Fs_open(&(p), std_sys_OpenHow::Truncate))?;
                    defer!(std_os_close_quiet(wf.clone()));
                    (std_sys_Fs_write_all(wf.clone(), (buf).as_slice()))?;
                };
                let mut fd: std_os_Fd = (std_os_open(p.to_owned(), sys::O_RDONLY, 0u32))?;
                defer!(std_os_close_quiet(fd.clone()));
                let mut carry: Bytes = Vec::<u8>::new();
                let mut sink: Bytes = Vec::<u8>::new();
                (sink).extend_from_slice(b"pre\n");
                let mut ctx: Ctx = Ctx_new(0usize, 0usize);
                let mut pv: Vec<u8> = (p).as_bytes().to_vec();
                let mut code: i32 = match (|| -> Result<_, Many> {
                    Ok({
                        let _ = (try_search_huge_mapped_lines(
                            &((pv).as_slice()),
                            &(o_ln),
                            &(e_ln),
                            &(fd),
                            (buf).len(),
                            PathOrigin::Explicit,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(make_paint(&((pv).as_slice()), &(o_ln), false, file_shape(&(o_ln)))),
                            file_shape(&(o_ln)),
                            SinkMode::Buffer,
                        ))?;
                        0i32
                    })
                })() {
                    Ok(value) => value,
                    Err(Many::Errno(Errno { code: c })) => c,
                    Err(e) => return Err(e.into()),
                };
                assert!((code == ERR_PCRE_MATCH_LIMIT));
                let mut want: &[u8] = if (kind == 0usize) {
                    b"pre\n131073:aabaa\n"
                } else {
                    b"pre\n"
                };
                assert!(std_bytes_eq(&((sink).as_slice()), want));
                if (kind == 1usize) {
                    (carry).clear();
                    (sink).clear();
                    (sink).extend_from_slice(b"pre\n");
                    let mut tcode: i32 = match (|| -> Result<_, Many> {
                        Ok({
                            let _ = (try_search_huge_mapped_lines(
                                &((pv).as_slice()),
                                &(o_tx),
                                &(e_tx),
                                &(fd),
                                (buf).len(),
                                PathOrigin::Explicit,
                                &mut (carry),
                                &mut (sink),
                                &mut (ctx),
                                &(make_paint(
                                    &((pv).as_slice()),
                                    &(o_tx),
                                    false,
                                    file_shape(&(o_tx)),
                                )),
                                file_shape(&(o_tx)),
                                SinkMode::Buffer,
                            ))?;
                            0i32
                        })
                    })() {
                        Ok(value) => value,
                        Err(Many::Errno(Errno { code: c })) => c,
                        Err(e) => return Err(e.into()),
                    };
                    assert!((tcode == ERR_PCRE_MATCH_LIMIT));
                    assert!(std_bytes_eq(
                        &((sink).as_slice()),
                        b"pre\n131073:aabaa\x00\n"
                    ));
                };
            }
        }
    };
    Ok(())
}
