// Ported from apps/bgrep/binary_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/binary_tests.blood:4
/// scan skips a file with a NUL in its first 8 KiB
#[test]
fn test_binary_tests_4() -> Result<(), TestError> {
    let mut data: Vec<u8> = vec![65u8, 0u8, 66u8];
    assert!(is_binary(&((data).as_slice())));
    let mut needle_a: Vec<u8> = text("A");
    let mut got: Scan = lit_scan(&((data).as_slice()), &((needle_a).as_slice()), false);
    assert!(got.binary);
    assert!(((got.lines).len() == 0));
    Ok(())
}

// apps/bgrep/binary_tests.blood:13
/// the reader allocates only its 8 KiB head before the binary verdict
#[test]
fn test_binary_tests_13() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_lean".to_owned()))?;
            let mut path: String = std_path_join(&(root), "big.bin");
            let mut body: Vec<u8> = vec![65u8; 70000];
            (body)[3] = 0u8;
            (std_sys_Fs_write(&(path), &(body)))?;
            let mut into: Bytes = Vec::<u8>::with_capacity(1024);
            let mut load: Load = read_lean(
                (path).as_bytes(),
                &mut (into),
                ReadPolicy {
                    binary: BinaryScan::Check,
                    encoding: Encoding::Auto,
                    known_size: None,
                    expect_reg: false,
                },
            );
            let mut binary: bool = matches!(close_load(load.clone()), LoadTag::Binary { .. });
            assert!(binary);
            assert!(((into).len() == 8192));
            (std_os_remove_all(root.to_owned()))?;
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:29
/// full-buffer NUL detection catches late NUL past 8 KiB and honors -a/--text
#[test]
fn test_binary_tests_29() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_nul".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut path: String = std_path_join(&(root), "late.bin");
            let mut body: Vec<u8> = Vec::<u8>::with_capacity(110000);
            let mut foo_ln: Vec<u8> = text("foo\n");
            let mut bar_ln: Vec<u8> = text("bar\n");
            (body).extend_from_slice(&((foo_ln).as_slice()));
            for _i in 0..100000 {
                (body).push(120u8);
            }
            (body).push(10u8);
            let mut nul_off: usize = (body).len();
            (body).push(0u8);
            (body).extend_from_slice(&((bar_ln).as_slice()));
            assert!(is_binary(&((body).as_slice())));
            (std_sys_Fs_write(&(path), &(body)))?;
            let mut into: Bytes = Vec::<u8>::new();
            let mut load: Load = read_lean(
                (path).as_bytes(),
                &mut (into),
                ReadPolicy {
                    binary: BinaryScan::Check,
                    encoding: Encoding::Auto,
                    known_size: None,
                    expect_reg: false,
                },
            );
            assert!(match close_load(load.clone()) {
                LoadTag::Binary { at: at } => {
                    (at == nul_off)
                }
                _ => {
                    false
                }
            });
            let mut load_a: Load = read_lean(
                (path).as_bytes(),
                &mut (into),
                ReadPolicy {
                    binary: BinaryScan::Allow,
                    encoding: Encoding::Auto,
                    known_size: None,
                    expect_reg: false,
                },
            );
            assert!(matches!(close_load(load_a.clone()), LoadTag::Whole));
            let mut opts_bar: Options = (argv_opts(&(["bar".to_owned()])))?;
            let mut e_bar: Engine = (Engine_new(&(opts_bar)))?;
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut w_hit: FileHit = (search_file(
                (path).as_bytes(),
                &(opts_bar),
                &(e_bar),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(w_hit.matched) && ((sink).len() == 0)));
            let mut x_hit: FileHit = (search_file(
                (path).as_bytes(),
                &(opts_bar),
                &(e_bar),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(x_hit.matched);
            let mut notice: String = (utf8(&(sink)))?;
            assert!((notice).contains(
                &(format!(
                    "binary file matches (found \"\\0\" byte around offset {})",
                    nul_off
                ))
            ));
            (sink).clear();
            let mut opts_miss: Options = (argv_opts(&(["zzzz_missing".to_owned()])))?;
            let mut e_miss: Engine = (Engine_new(&(opts_miss)))?;
            let mut m_hit: FileHit = (search_file(
                (path).as_bytes(),
                &(opts_miss),
                &(e_miss),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(m_hit.matched) && ((sink).len() == 0)));
            (sink).clear();
            let mut opts_text: Options = (argv_opts(&(["-a".to_owned(), "bar".to_owned()])))?;
            let mut e_text: Engine = (Engine_new(&(opts_text)))?;
            let mut t_hit: FileHit = (search_file(
                (path).as_bytes(),
                &(opts_text),
                &(e_text),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((t_hit.matched && (t_hit.matched_lines == 1)));
            assert!(
                (std_bytes_find_byte(&((sink).as_slice()), 0, (sink).len(), 0u8) < (sink).len())
            );
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:80
/// streamed huge file aborts cleanly on late NUL across -j 1 and -j 4 with --json binary_offset
#[test]
fn test_binary_tests_80() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_hnul".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut path: String = std_path_join(&(root), "huge.bin");
            let mut filler: Vec<u8> = vec![97u8; 63];
            (filler).push(10u8);
            let mut body: Vec<u8> = Vec::<u8>::with_capacity(9000000);
            let mut ne_ln: Vec<u8> = text("needle_early\n");
            let mut na_ln: Vec<u8> = text("needle_after\n");
            (body).extend_from_slice(&((ne_ln).as_slice()));
            while ((body).len() < 8500000) {
                (body).extend_from_slice(&((filler).as_slice()));
            }
            let mut nul_off: usize = (body).len();
            (body).push(0u8);
            (body).extend_from_slice(&((na_ln).as_slice()));
            (std_sys_Fs_write(&(path), &(body)))?;
            let mut opts1: Options =
                (argv_opts(&(["-j1".to_owned(), "needle_early|needle_after".to_owned()])))?;
            let mut e1: Engine = (Engine_new(&(opts1)))?;
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink1: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut h1: FileHit = (search_file(
                (path).as_bytes(),
                &(opts1),
                &(e1),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink1),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h1.matched && (h1.matched_lines == 1)));
            let mut out1: String = (utf8(&(sink1)))?;
            assert!((out1).contains("needle_early"));
            assert!(!((out1).contains("needle_after")));
            assert!((out1).contains(&(format!("WARNING: stopped searching binary file after match (found \"\\0\" byte around offset {})",nul_off))));
            let mut opts_j: Options = (argv_opts(
                &([
                    "-j4".to_owned(),
                    "--json".to_owned(),
                    "needle_early|needle_after".to_owned(),
                ]),
            ))?;
            let mut ej: Engine = (Engine_new(&(opts_j)))?;
            let mut sinkj: Bytes = Vec::<u8>::new();
            let mut hj: FileHit = (search_file(
                (path).as_bytes(),
                &(opts_j),
                &(ej),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sinkj),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((hj.matched && (hj.matched_lines == 1)));
            let mut outj: String = (utf8(&(sinkj)))?;
            assert!((outj).contains(&(format!("\"binary_offset\":{}", nul_off))));
            let mut opts_a: Options = (argv_opts(
                &([
                    "-j4".to_owned(),
                    "-a".to_owned(),
                    "-c".to_owned(),
                    "needle_early|needle_after".to_owned(),
                ]),
            ))?;
            let mut ea: Engine = (Engine_new(&(opts_a)))?;
            let mut sinka: Bytes = Vec::<u8>::new();
            let mut ha: FileHit = (search_file(
                (path).as_bytes(),
                &(opts_a),
                &(ea),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sinka),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((ha.matched && (ha.matched_lines == 2)));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:125
/// max-count 0 suppresses matches for -l, -q, and explicit binary files; explicit binary skips truncated line
#[test]
fn test_binary_tests_125() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut dir: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_m0_bin".to_owned()))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(dir));
            });
            let mut txt_path: String = format!("{}/two.txt", dir);
            (std_sys_Fs_write(&(txt_path), &(text("foo\nbar\n"))))?;
            let mut bin_path: String = format!("{}/bin.dat", dir);
            let mut b: Vec<u8> = Vec::<u8>::new();
            (b).push(102u8);
            (b).push(111u8);
            (b).push(111u8);
            (b).push(0u8);
            (b).push(98u8);
            (b).push(10u8);
            (std_sys_Fs_write(&(bin_path), &(b)))?;
            let mut ol: Options = (argv_opts(
                &([
                    "-m".to_owned(),
                    "0".to_owned(),
                    "-l".to_owned(),
                    "foo".to_owned(),
                ]),
            ))?;
            assert!(matches!(file_limit(&(ol)), Some(0usize)));
            let mut oq: Options = (argv_opts(
                &([
                    "-m".to_owned(),
                    "0".to_owned(),
                    "-q".to_owned(),
                    "foo".to_owned(),
                ]),
            ))?;
            assert!(matches!(file_limit(&(oq)), Some(0usize)));
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut el: Engine = (Engine_new(&(ol)))?;
            let mut hl: FileHit = (search_file(
                (txt_path).as_bytes(),
                &(ol),
                &(el),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(hl.matched) && ((sink).len() == 0usize)));
            let mut om: Options =
                (argv_opts(&(["-m".to_owned(), "0".to_owned(), "foo".to_owned()])))?;
            let mut em: Engine = (Engine_new(&(om)))?;
            let mut hb: FileHit = (search_file(
                (bin_path).as_bytes(),
                &(om),
                &(em),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(hb.matched) && ((sink).len() == 0usize)));
            let mut long_path: String = format!("{}/long.bin", dir);
            let mut lb: Vec<u8> = Vec::<u8>::with_capacity(9030);
            (lb).push(102u8);
            (lb).push(111u8);
            (lb).push(111u8);
            (lb).push(98u8);
            (lb).push(97u8);
            (lb).push(114u8);
            (lb).push(0u8);
            for _i in 0..8189usize {
                (lb).push(32u8);
            }
            (lb).push(102u8);
            (lb).push(111u8);
            (lb).push(111u8);
            (lb).push(98u8);
            (lb).push(97u8);
            (lb).push(114u8);
            (lb).push(10u8);
            (std_sys_Fs_write(&(long_path), &(lb)))?;
            let mut ov: Options = (argv_opts(&(["-v".to_owned(), "foobar".to_owned()])))?;
            let mut ev: Engine = (Engine_new(&(ov)))?;
            let mut hv: FileHit = (search_file(
                (long_path).as_bytes(),
                &(ov),
                &(ev),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(hv.matched) && ((sink).len() == 0usize)));
            let mut ow: Options = (argv_opts(&(["-w".to_owned(), "fo".to_owned()])))?;
            let mut ew: Engine = (Engine_new(&(ow)))?;
            let mut hw: FileHit = (search_file(
                (long_path).as_bytes(),
                &(ow),
                &(ew),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(hw.matched) && ((sink).len() == 0usize)));
            let mut od: Options = (argv_opts(&([" $".to_owned()])))?;
            let mut ed: Engine = (Engine_new(&(od)))?;
            let mut hd: FileHit = (search_file(
                (long_path).as_bytes(),
                &(od),
                &(ed),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(hd.matched) && ((sink).len() == 0usize)));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:180
/// mode_is_stdin_source accepts FIFO, regular file, and socket; rejects /dev/null chardev
#[test]
fn test_binary_tests_180() -> Result<(), TestError> {
    assert!(mode_is_stdin_source((4096u16 | 384u16)));
    assert!(mode_is_stdin_source((32768u16 | 420u16)));
    assert!(mode_is_stdin_source((49152u16 | 493u16)));
    assert!(!(mode_is_stdin_source((8192u16 | 438u16))));
    assert!(!(mode_is_stdin_source((16384u16 | 493u16))));
    assert!(!(mode_is_stdin_source((24576u16 | 384u16))));
    assert!(!(mode_is_stdin_source(0u16)));
    Ok(())
}

// apps/bgrep/binary_tests.blood:190
/// early-exit 64 KiB streaming for -q and -l matches rg binary cutoff
#[test]
fn test_binary_tests_190() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_qstream".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_in: String = std_path_join(&(root), "in64k.bin");
            let mut b_in: Vec<u8> = Vec::<u8>::with_capacity(63000);
            let mut foo_ln: Vec<u8> = text("foo\n");
            (b_in).extend_from_slice(&((foo_ln).as_slice()));
            for _i in 0..61440 {
                (b_in).push(120u8);
            }
            (b_in).push(0u8);
            (b_in).push(10u8);
            (std_sys_Fs_write(&(p_in), &(b_in)))?;
            let mut p_past: String = std_path_join(&(root), "past64k.bin");
            let mut b_past: Vec<u8> = Vec::<u8>::with_capacity(70000);
            (b_past).extend_from_slice(&((foo_ln).as_slice()));
            for _i in 0..69632 {
                (b_past).push(120u8);
            }
            (b_past).push(0u8);
            (b_past).push(10u8);
            (std_sys_Fs_write(&(p_past), &(b_past)))?;
            let mut o_q: Options = (argv_opts(&(["-q".to_owned(), "foo".to_owned()])))?;
            let mut e: Engine = (Engine_new(&(o_q)))?;
            let mut scratch: Bytes = Vec::<u8>::with_capacity(65536);
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut h_in: FileHit = (search_file(
                (p_in).as_bytes(),
                &(o_q),
                &(e),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(!(h_in.matched));
            let mut h_past: FileHit = (search_file(
                (p_past).as_bytes(),
                &(o_q),
                &(e),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(h_past.matched);
            assert!(((scratch).len() <= 65536));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:227
/// is_early_stream preserves 64 KiB early streaming on multi-core -l, --files-without-match, and -m1, and NUL past 64 KiB agrees across modes
#[test]
fn test_binary_tests_227() -> Result<(), TestError> {
    let mut o_l: Options = (argv_opts(&(["-l".to_owned(), "(foo|bar)[0-9]+".to_owned()])))?;
    assert!(is_early_stream(&(o_l), file_shape(&(o_l))));
    let mut o_fwm: Options = (argv_opts(
        &([
            "--files-without-match".to_owned(),
            "-v".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(is_early_stream(&(o_fwm), file_shape(&(o_fwm))));
    let mut o_m1: Options = (argv_opts(&(["-m1".to_owned(), "(foo|bar)[0-9]+".to_owned()])))?;
    assert!(is_early_stream(&(o_m1), file_shape(&(o_m1))));
    let mut o_m2: Options = (argv_opts(&(["-m2".to_owned(), "(foo|bar)[0-9]+".to_owned()])))?;
    assert!(!(is_early_stream(&(o_m2), file_shape(&(o_m2)))));
    let mut o_plain: Options = (argv_opts(&(["(foo|bar)[0-9]+".to_owned()])))?;
    assert!(!(is_early_stream(&(o_plain), file_shape(&(o_plain)))));
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_nul64k".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_past: String = std_path_join(&(root), "past64k.bin");
            let mut b_past: Vec<u8> = Vec::<u8>::with_capacity(70100);
            let mut hdr: Vec<u8> = text("foo\nbar\nfoo\n");
            let mut tail_foo: Vec<u8> = text("\nfoo\n");
            (b_past).extend_from_slice(&((hdr).as_slice()));
            for _i in 0..70000 {
                (b_past).push(b'x');
            }
            (b_past).push(0u8);
            (b_past).extend_from_slice(&((tail_foo).as_slice()));
            (std_sys_Fs_write(&(p_past), &(b_past)))?;
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut o_p: Options = (argv_opts(&(["(foo|qux)".to_owned()])))?;
            let mut e_p: Engine = (Engine_new(&(o_p)))?;
            let mut h_p: FileHit = (search_file(
                (p_past).as_bytes(),
                &(o_p),
                &(e_p),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h_p.matched && (h_p.matched_lines == 2)));
            let mut out_p: String = (utf8(&(sink)))?;
            assert!((out_p).contains("WARNING: stopped searching binary file after match (found \"\\0\" byte around offset 70012)"));
            (sink).clear();
            let mut o_2: Options = (argv_opts(&(["-m2".to_owned(), "(foo|qux)".to_owned()])))?;
            let mut h_2: FileHit = (search_file(
                (p_past).as_bytes(),
                &(o_2),
                &((Engine_new(&(o_2)))?),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h_2.matched && (h_2.matched_lines == 2)));
            assert!(!(std_text_contains(&((utf8(&(sink)))?), "WARNING".to_owned())));
            (sink).clear();
            let mut o_1: Options = (argv_opts(&(["-m1".to_owned(), "(foo|qux)".to_owned()])))?;
            let mut h_1: FileHit = (search_file(
                (p_past).as_bytes(),
                &(o_1),
                &((Engine_new(&(o_1)))?),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h_1.matched && (h_1.matched_lines == 1)));
            (sink).clear();
            let mut o_list: Options = (argv_opts(&(["-l".to_owned(), "(foo|qux)".to_owned()])))?;
            let mut h_list: FileHit = (search_file(
                (p_past).as_bytes(),
                &(o_list),
                &((Engine_new(&(o_list)))?),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h_list.matched && ((utf8(&(sink)))? == format!("{}\n", p_past))));
            (sink).clear();
            let mut o_q: Options = (argv_opts(&(["-q".to_owned(), "(foo|qux)".to_owned()])))?;
            let mut h_q: FileHit = (search_file(
                (p_past).as_bytes(),
                &(o_q),
                &((Engine_new(&(o_q)))?),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h_q.matched && ((sink).len() == 0)));
            (sink).clear();
            let mut o_c: Options = (argv_opts(&(["-c".to_owned(), "(foo|qux)".to_owned()])))?;
            let mut h_c: FileHit = (search_file(
                (p_past).as_bytes(),
                &(o_c),
                &((Engine_new(&(o_c)))?),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(h_c.matched) && ((sink).len() == 0)));
            let mut root_fd: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            defer!(std_os_DirFd_close_quiet(root_fd.clone()));
            let mut sink_par: Bytes = Vec::<u8>::new();
            let mut ctx_par: Ctx = Ctx_new(0, 0);
            let mut pf_cstr: Bytes = walk_new_cstr("past64k.bin");
            let mut pf_shape: Shape = file_shape(&(o_p));
            let mut pf_cfg: WalkFileCfg = WalkFileCfg {
                color: false,
                shape: pf_shape,
                early_64k: is_early_stream(&(o_p), pf_shape),
                sink_mode: SinkMode::Buffer,
                expect_reg: false,
                trust_short: false,
                allow_mmap: false,
            };
            let mut log = FragmentLog {
                rows: Vec::<u8>::new(),
                dir_rows: Vec::<u8>::new(),
                dirty: false,
            };
            let mut shown_past: Bytes = path_bytes((p_past).as_bytes());
            let mut h_at: FileHit = match search_walked_direct_reuse(
                &(root_fd),
                &(pf_cstr),
                0,
                11,
                &mut (shown_past),
                &(o_p),
                &(e_p),
                pf_cfg,
                b"",
                &mut (scratch),
                &mut (sink_par),
                &mut (ctx_par),
                &mut (log),
            ) {
                Ok(h) => h,
                Err(code) => return Err(Errno { code: code }.into()),
            };
            assert!((h_at.matched && ((utf8(&(sink_par)))? == out_p)));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:306
/// HUGE >= 4 MiB 64 KiB binary NUL parity (12 KiB vs 70 KiB vs 210 KiB) and leftmost-first -o/--json/--count-matches '(a|ab)'
#[test]
fn test_binary_tests_306() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "ab\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "(a|ab)".to_owned()
                ])
            ))?)
        ))? == "a\n")
    );
    assert!(
        ((whole_out(
            "abab\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "(a|ab)".to_owned()
                ])
            ))?)
        ))? == "a\na\n")
    );
    assert!(
        ((whole_out(
            "aba\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "(a*|b)".to_owned()
                ])
            ))?)
        ))? == "a\na\n")
    );
    assert!(
        ((whole_out(
            "ab\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "a?(ab)?".to_owned()
                ])
            ))?)
        ))? == "a\n\n")
    );
    assert!(
        ((whole_out(
            "abab\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "--count-matches".to_owned(),
                    "(a|aba)".to_owned()
                ])
            ))?)
        ))? == "2\n")
    );
    assert!(
        ((whole_out(
            "abab\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "-o".to_owned(),
                    "(a|aba)".to_owned()
                ])
            ))?)
        ))? == "2\n")
    );
    let mut js_ab: String = (whole_out(
        "ab\n",
        &((argv_opts(&(["--json".to_owned(), "(a|ab)".to_owned()])))?),
    ))?;
    assert!((js_ab).contains("\"match\":{\"text\":\"a\"},\"start\":0,\"end\":1"));
    assert!((js_ab).contains("\"matches\":1"));
    assert!(!(pattern_needs_pike_spans("[0-9]{4}-[0-9]{2}-[0-9]{2}")));
    assert!(!(pattern_needs_pike_spans("(?i)fo[o0|*?+]")));
    assert!(!(pattern_needs_pike_spans("a{1,2}")));
    assert!(pattern_needs_pike_spans("(a|ab)"));
    assert!(pattern_needs_pike_spans("a{1,2}a"));
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_huge64k".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut line64: Vec<u8> =
                text("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\n");
            let mut hit_ln: Vec<u8> =
                text("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxfoo\n");
            let mut p12: String = std_path_join(&(root), "nul12k.bin");
            let mut b12: Vec<u8> = Vec::<u8>::with_capacity((HUGE + 65536));
            while ((b12).len() < 4096) {
                (b12).extend_from_slice(&((line64).as_slice()));
            }
            (b12).extend_from_slice(&((hit_ln).as_slice()));
            while ((b12).len() < 12288) {
                (b12).extend_from_slice(&((line64).as_slice()));
            }
            let mut nul12: usize = (b12).len();
            (b12).push(0u8);
            (b12).push(NL);
            while ((b12).len() < (HUGE + 4096)) {
                (b12).extend_from_slice(&((line64).as_slice()));
            }
            (std_sys_Fs_write(&(p12), &(b12)))?;
            let mut o_seq: Options =
                (argv_opts(&(["-j1".to_owned(), "(foo|qux)[0-9]*".to_owned()])))?;
            let mut e_seq: Engine = (Engine_new(&(o_seq)))?;
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut h12_w: FileHit = (search_file(
                (p12).as_bytes(),
                &(o_seq),
                &(e_seq),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(h12_w.matched) && ((sink).len() == 0)));
            let mut h12_x: FileHit = (search_file(
                (p12).as_bytes(),
                &(o_seq),
                &(e_seq),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                (h12_x.matched
                    && std_text_contains(
                        &((utf8(&(sink)))?),
                        format!(
                            "binary file matches (found \"\\0\" byte around offset {})",
                            nul12
                        )
                    ))
            );
            let mut p70: String = std_path_join(&(root), "nul70k.bin");
            let mut b70: Vec<u8> = Vec::<u8>::with_capacity((PAR_HUGE_MIN + 65536));
            while ((b70).len() < 10240) {
                (b70).extend_from_slice(&((line64).as_slice()));
            }
            (b70).extend_from_slice(&((hit_ln).as_slice()));
            while ((b70).len() < 67584) {
                (b70).extend_from_slice(&((line64).as_slice()));
            }
            (b70).extend_from_slice(&((hit_ln).as_slice()));
            while ((b70).len() < 71680) {
                (b70).extend_from_slice(&((line64).as_slice()));
            }
            let mut nul70: usize = (b70).len();
            (b70).push(0u8);
            (b70).push(NL);
            while ((b70).len() < (PAR_HUGE_MIN + 4096)) {
                (b70).extend_from_slice(&((line64).as_slice()));
            }
            (std_sys_Fs_write(&(p70), &(b70)))?;
            (sink).clear();
            let mut h70_1: FileHit = (search_file(
                (p70).as_bytes(),
                &(o_seq),
                &(e_seq),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut out70_1: String = (utf8(&(sink)))?;
            assert!((h70_1.matched && (h70_1.matched_lines == 1)));
            assert!((out70_1).contains(&(format!("WARNING: stopped searching binary file after match (found \"\\0\" byte around offset {})",nul70))));
            let mut o_par: Options =
                (argv_opts(&(["-j4".to_owned(), "(foo|qux)[0-9]*".to_owned()])))?;
            let mut e_par: Engine = (Engine_new(&(o_par)))?;
            (sink).clear();
            let mut h70_4: FileHit = (search_file(
                (p70).as_bytes(),
                &(o_par),
                &(e_par),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                ((h70_4.matched && (h70_4.matched_lines == 1)) && ((utf8(&(sink)))? == out70_1))
            );
            let mut p210: String = std_path_join(&(root), "nul210k.bin");
            let mut b210: Vec<u8> = Vec::<u8>::with_capacity((PAR_HUGE_MIN + 65536));
            while ((b210).len() < 153600) {
                (b210).extend_from_slice(&((line64).as_slice()));
            }
            (b210).extend_from_slice(&((hit_ln).as_slice()));
            while ((b210).len() < 209920) {
                (b210).extend_from_slice(&((line64).as_slice()));
            }
            (b210).extend_from_slice(&((hit_ln).as_slice()));
            while ((b210).len() < 215040) {
                (b210).extend_from_slice(&((line64).as_slice()));
            }
            let mut nul210: usize = (b210).len();
            (b210).push(0u8);
            (b210).push(NL);
            while ((b210).len() < (PAR_HUGE_MIN + 4096)) {
                (b210).extend_from_slice(&((line64).as_slice()));
            }
            (std_sys_Fs_write(&(p210), &(b210)))?;
            (sink).clear();
            let mut h210_1: FileHit = (search_file(
                (p210).as_bytes(),
                &(o_seq),
                &(e_seq),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut out210_1: String = (utf8(&(sink)))?;
            assert!((h210_1.matched && (h210_1.matched_lines == 1)));
            assert!((out210_1).contains(&(format!("WARNING: stopped searching binary file after match (found \"\\0\" byte around offset {})",nul210))));
            (sink).clear();
            let mut h210_4: FileHit = (search_file(
                (p210).as_bytes(),
                &(o_par),
                &(e_par),
                false,
                PathOrigin::Walked,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                ((h210_4.matched && (h210_4.matched_lines == 1)) && ((utf8(&(sink)))? == out210_1))
            );
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:408
/// torture-test fixes: binary -c/--json/-uuu, late NUL -l -v, all-binary --files-without-match, .gitignore BOM, P0-3 pipe, P2-18 cap reuse
#[test]
fn test_binary_tests_408() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_torture".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut binp: String = std_path_join(&(root), "exp.bin");
            let mut bd: Vec<u8> = ("NEEDLE\naXb\nNEEDLE\n").as_bytes().to_vec();
            (bd)[8] = 0u8;
            (std_sys_Fs_write(&(binp), &(bd)))?;
            let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut oc: Options =
                (argv_opts(&(["-I".to_owned(), "-c".to_owned(), "NEEDLE".to_owned()])))?;
            let mut hc: FileHit = (search_file(
                (binp).as_bytes(),
                &(oc),
                &((Engine_new(&(oc)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(((hc.matched && (hc.matched_lines == 2)) && ((utf8(&(sink)))? == "2\n")));
            (sink).clear();
            let mut oj: Options = (argv_opts(&(["--json".to_owned(), "NEEDLE".to_owned()])))?;
            let mut hj: FileHit = (search_file(
                (binp).as_bytes(),
                &(oj),
                &((Engine_new(&(oj)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut js: String = (utf8(&(sink)))?;
            assert!(
                (((hj.matched && (hj.matched_lines == 2)) && (hj.matches == 2))
                    && (hj.bytes_printed > 0))
            );
            assert!((js).contains("\"binary_offset\":8"));
            assert!((js).contains("\"type\":\"match\""));
            assert!((js).contains(&(format!("\"bytes_printed\":{}", hj.bytes_printed))));
            let mut bdir: String = std_path_join(&(root), "allbin");
            (std_sys_Fs_make_dir_all(&(bdir)))?;
            (std_sys_Fs_write(&(std_path_join(&(bdir), "b.bin")), &(bd)))?;
            let (m_fwm, _, _, o_fwm) = (run_par_dir(
                &(bdir),
                &((argv_opts(&(["--files-without-match".to_owned(), "NEEDLE".to_owned()])))?),
                false,
                2,
            ))?;
            assert!((m_fwm && (o_fwm == "")));
            let (m_u3, _, _, o_u3) = (run_par_dir(
                &(bdir),
                &((argv_opts(&(["-uuu".to_owned(), "NEEDLE".to_owned()])))?),
                false,
                2,
            ))?;
            assert!((m_u3 && (o_u3).contains("binary file matches")));
            let (m_u3c, _, _, o_u3c) = (run_par_dir(
                &(bdir),
                &((argv_opts(&(["-uuu".to_owned(), "-c".to_owned(), "NEEDLE".to_owned()])))?),
                false,
                2,
            ))?;
            assert!((m_u3c && (o_u3c).contains(":2\n")));
            let mut ldir: String = std_path_join(&(root), "late");
            (std_sys_Fs_make_dir_all(&(ldir)))?;
            let mut lb: Vec<u8> = Vec::<u8>::with_capacity(72016);
            let mut line_v: Vec<u8> = ("hello\n").as_bytes().to_vec();
            for _i in 0..12000 {
                for j in 0..(line_v).len() {
                    (lb).push((line_v)[j]);
                }
            }
            (lb).push(0u8);
            (lb).push(10u8);
            (std_sys_Fs_write(&(std_path_join(&(ldir), "late.bin")), &(lb)))?;
            let (m_lv, _, _, o_lv) = (run_par_dir(
                &(ldir),
                &((argv_opts(&(["-l".to_owned(), "-v".to_owned(), "NEEDLE".to_owned()])))?),
                false,
                2,
            ))?;
            assert!((m_lv && (o_lv).contains("late.bin\n")));
            let (m_lv_all, _, _, o_lv_all) = (run_par_dir(
                &(ldir),
                &((argv_opts(&(["-l".to_owned(), "-v".to_owned(), "hello".to_owned()])))?),
                false,
                2,
            ))?;
            assert!((!(m_lv_all) && (o_lv_all == "")));
            let mut gdir: String = std_path_join(&(root), "bom");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(gdir), ".git"))))?;
            let mut gi: Vec<u8> = vec![239u8, 187u8, 191u8];
            let mut rule_v: Vec<u8> = ("secret.txt\n").as_bytes().to_vec();
            for j in 0..(rule_v).len() {
                (gi).push((rule_v)[j]);
            }
            (std_sys_Fs_write(&(std_path_join(&(gdir), ".gitignore")), &(gi)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(gdir), "secret.txt")),
                &(("HIT\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(gdir), "keep.txt")),
                &(("HIT\n").as_bytes().to_vec()),
            ))?;
            let (m_bom, _, _, o_bom) =
                (run_par_dir(&(gdir), &((argv_opts(&(["HIT".to_owned()])))?), false, 2))?;
            assert!(((m_bom && (o_bom).contains("keep.txt")) && !((o_bom).contains("secret.txt"))));
            let mut bigf: String = std_path_join(&(root), "med.txt");
            let mut med: Vec<u8> = vec![97u8; 100000];
            (med)[99999] = 10u8;
            (std_sys_Fs_write(&(bigf), &(med)))?;
            let mut smallf: String = std_path_join(&(root), "sm.txt");
            (std_sys_Fs_write(&(smallf), &(("hi\n").as_bytes().to_vec())))?;
            let mut reuse_buf: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let _ = close_load(read_lean(
                (bigf).as_bytes(),
                &mut (reuse_buf),
                ReadPolicy {
                    binary: BinaryScan::Check,
                    encoding: Encoding::Auto,
                    known_size: None,
                    expect_reg: false,
                },
            ));
            let mut grown_cap: usize = (reuse_buf).capacity();
            assert!((grown_cap >= 100000));
            let _ = close_load(read_lean(
                (smallf).as_bytes(),
                &mut (reuse_buf),
                ReadPolicy {
                    binary: BinaryScan::Check,
                    encoding: Encoding::Auto,
                    known_size: None,
                    expect_reg: false,
                },
            ));
            assert!((((reuse_buf).capacity() == grown_cap) && ((reuse_buf).len() == 3)));
            let mut fifo_ok: bool = if (std_os_target_os() == 2u8) {
                true
            } else {
                let mut fifo: String = std_path_join(&(root), "stream.fifo");
                let mut mk = std_sys_command("/usr/bin/env");
                std_sys_arg(&mut (mk), "sh");
                std_sys_arg(&mut (mk), "-c");
                std_sys_arg(
                    &mut (mk),
                    &(format!(
                        "mkfifo '{}' && ( (seq 1 100000 > '{}') </dev/null >/dev/null 2>&1 & )",
                        fifo, fifo
                    )),
                );
                let _ = (std_sys_Process_run_status(mk))?;
                let mut fbuf: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
                let mut fsink: Bytes = Vec::<u8>::new();
                let mut fctx: Ctx = Ctx_new(0, 0);
                let mut of: Options =
                    (argv_opts(&(["-I".to_owned(), "-N".to_owned(), "99999".to_owned()])))?;
                let mut hf: FileHit = (search_file(
                    (fifo).as_bytes(),
                    &(of),
                    &((Engine_new(&(of)))?),
                    false,
                    PathOrigin::Explicit,
                    &mut (fbuf),
                    &mut (fsink),
                    &mut (fctx),
                    SinkMode::Buffer,
                ))?;
                (hf.matched && ((utf8(&(fsink)))? == "99999\n"))
            };
            assert!(fifo_ok);
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:509
/// P2-16: FIFO NUL streams once without reopening and reports its offset
#[test]
fn test_binary_tests_509() -> Result<(), TestError> {
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            if (std_os_target_os() >= 2u8) {
                return Ok(());
            };
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_fifo_nul".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut buf: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let mut fifo1: String = std_path_join(&(root), "early.fifo");
            let mut o1: Options =
                (argv_opts(&(["-I".to_owned(), "-N".to_owned(), "early_hit".to_owned()])))?;
            let mut e1: Engine = (Engine_new(&(o1)))?;
            let mut mk1 = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk1), "sh");
            std_sys_arg(&mut (mk1), "-c");
            std_sys_arg(
                &mut (mk1),
                &(format!(
                    "mkfifo '{}' && ( ( {{ printf 'early_hit\\n'; head -c 70000 /dev/zero | tr '\\000' a; printf '\\nmid\\000nul\\nlate_hit\\n'; }} > '{}' ) </dev/null >/dev/null 2>&1 & )",
                    fifo1, fifo1
                )),
            );
            let _ = (std_sys_Process_run_status(mk1))?;
            let mut sink1: Bytes = Vec::<u8>::new();
            let mut ctx1: Ctx = Ctx_new(0, 0);
            let mut h1: FileHit = (search_file(
                (fifo1).as_bytes(),
                &(o1),
                &(e1),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink1),
                &mut (ctx1),
                SinkMode::Buffer,
            ))?;
            let mut out1: String = (utf8(&(sink1)))?;
            assert!(
                (h1.matched
                    && (out1
                        == "early_hit\nbinary file matches (found \"\\0\" byte around offset 70014)\n"))
            );
            let mut fifo2: String = std_path_join(&(root), "late.fifo");
            let mut o2: Options =
                (argv_opts(&(["-I".to_owned(), "-N".to_owned(), "late_hit".to_owned()])))?;
            let mut e2: Engine = (Engine_new(&(o2)))?;
            let mut mk2 = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk2), "sh");
            std_sys_arg(&mut (mk2), "-c");
            std_sys_arg(
                &mut (mk2),
                &(format!(
                    "mkfifo '{}' && ( ( {{ printf 'early_hit\\n'; head -c 70000 /dev/zero | tr '\\000' a; printf '\\nmid\\000nul\\nlate_hit\\n'; }} > '{}' ) </dev/null >/dev/null 2>&1 & )",
                    fifo2, fifo2
                )),
            );
            let _ = (std_sys_Process_run_status(mk2))?;
            let mut sink2: Bytes = Vec::<u8>::new();
            let mut ctx2: Ctx = Ctx_new(0, 0);
            let mut h2: FileHit = (search_file(
                (fifo2).as_bytes(),
                &(o2),
                &(e2),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink2),
                &mut (ctx2),
                SinkMode::Buffer,
            ))?;
            let mut out2: String = (utf8(&(sink2)))?;
            assert!(
                (h2.matched
                    && (out2 == "binary file matches (found \"\\0\" byte around offset 70014)\n"))
            );
            let mut fifo3: String = std_path_join(&(root), "earlynul.fifo");
            let mut o3: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "early_hit|late_hit".to_owned(),
                ]),
            ))?;
            let mut e3: Engine = (Engine_new(&(o3)))?;
            let mut mk3 = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk3), "sh");
            std_sys_arg(&mut (mk3), "-c");
            std_sys_arg(
                &mut (mk3),
                &(format!(
                    "mkfifo '{}' && ( ( {{ printf 'early_hit\\n\\000late_hit\\n'; }} > '{}' ) </dev/null >/dev/null 2>&1 & )",
                    fifo3, fifo3
                )),
            );
            let _ = (std_sys_Process_run_status(mk3))?;
            let mut sink3: Bytes = Vec::<u8>::new();
            let mut ctx3: Ctx = Ctx_new(0, 0);
            let mut h3: FileHit = (search_file(
                (fifo3).as_bytes(),
                &(o3),
                &(e3),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink3),
                &mut (ctx3),
                SinkMode::Buffer,
            ))?;
            let mut out3: String = (utf8(&(sink3)))?;
            assert!(
                (h3.matched
                    && (out3 == "binary file matches (found \"\\0\" byte around offset 10)\n"))
            );
            assert!(!((out3).contains("early_hit")));
            let mut fifo4: String = std_path_join(&(root), "earlynul_miss.fifo");
            let mut o4: Options =
                (argv_opts(&(["-I".to_owned(), "-N".to_owned(), "absent_xyz".to_owned()])))?;
            let mut e4: Engine = (Engine_new(&(o4)))?;
            let mut mk4 = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk4), "sh");
            std_sys_arg(&mut (mk4), "-c");
            std_sys_arg(
                &mut (mk4),
                &(format!(
                    "mkfifo '{}' && ( ( {{ printf 'early_hit\\n\\000late_hit\\n'; }} > '{}' ) </dev/null >/dev/null 2>&1 & )",
                    fifo4, fifo4
                )),
            );
            let _ = (std_sys_Process_run_status(mk4))?;
            let mut sink4: Bytes = Vec::<u8>::new();
            let mut ctx4: Ctx = Ctx_new(0, 0);
            let mut h4: FileHit = (search_file(
                (fifo4).as_bytes(),
                &(o4),
                &(e4),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink4),
                &mut (ctx4),
                SinkMode::Buffer,
            ))?;
            assert!((!(h4.matched) && ((sink4).len() == 0)));
            let mut fifo5b: String = std_path_join(&(root), "prefixB.fifo");
            let mut o5b: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-B".to_owned(),
                    "2".to_owned(),
                    "match".to_owned(),
                ]),
            ))?;
            let mut e5b: Engine = (Engine_new(&(o5b)))?;
            let mut mk5b = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk5b), "sh");
            std_sys_arg(&mut (mk5b), "-c");
            std_sys_arg(
                &mut (mk5b),
                &(format!(
                    "mkfifo '{}' && ( ( printf 'a\\000match\\n' > '{}' ) </dev/null >/dev/null 2>&1 & )",
                    fifo5b, fifo5b
                )),
            );
            let _ = (std_sys_Process_run_status(mk5b))?;
            let mut sink5b: Bytes = Vec::<u8>::new();
            let mut ctx5b: Ctx = Ctx_new(o5b.before, o5b.after);
            let mut h5b: FileHit = (search_file(
                (fifo5b).as_bytes(),
                &(o5b),
                &(e5b),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink5b),
                &mut (ctx5b),
                SinkMode::Buffer,
            ))?;
            assert!((!(h5b.matched) && ((sink5b).len() == 0)));
            let mut fifo5c: String = std_path_join(&(root), "prefixC.fifo");
            let mut o5c: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-C".to_owned(),
                    "2".to_owned(),
                    "match".to_owned(),
                ]),
            ))?;
            let mut e5c: Engine = (Engine_new(&(o5c)))?;
            let mut mk5c = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk5c), "sh");
            std_sys_arg(&mut (mk5c), "-c");
            std_sys_arg(
                &mut (mk5c),
                &(format!(
                    "mkfifo '{}' && ( ( printf 'a\\000match\\n' > '{}' ) </dev/null >/dev/null 2>&1 & )",
                    fifo5c, fifo5c
                )),
            );
            let _ = (std_sys_Process_run_status(mk5c))?;
            let mut sink5c: Bytes = Vec::<u8>::new();
            let mut ctx5c: Ctx = Ctx_new(o5c.before, o5c.after);
            let mut h5c: FileHit = (search_file(
                (fifo5c).as_bytes(),
                &(o5c),
                &(e5c),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink5c),
                &mut (ctx5c),
                SinkMode::Buffer,
            ))?;
            assert!((!(h5c.matched) && ((sink5c).len() == 0)));
            let mut fifo5p: String = std_path_join(&(root), "prefixP.fifo");
            let mut o5p: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "--passthru".to_owned(),
                    "match".to_owned(),
                ]),
            ))?;
            let mut e5p: Engine = (Engine_new(&(o5p)))?;
            let mut mk5p = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk5p), "sh");
            std_sys_arg(&mut (mk5p), "-c");
            std_sys_arg(
                &mut (mk5p),
                &(format!(
                    "mkfifo '{}' && ( ( printf 'a\\000match\\n' > '{}' ) </dev/null >/dev/null 2>&1 & )",
                    fifo5p, fifo5p
                )),
            );
            let _ = (std_sys_Process_run_status(mk5p))?;
            let mut sink5p: Bytes = Vec::<u8>::new();
            let mut ctx5p: Ctx = Ctx_new(o5p.before, o5p.after);
            let mut h5p: FileHit = (search_file(
                (fifo5p).as_bytes(),
                &(o5p),
                &(e5p),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink5p),
                &mut (ctx5p),
                SinkMode::Buffer,
            ))?;
            assert!((!(h5p.matched) && ((sink5p).len() == 0)));
            let mut fifo5q: String = std_path_join(&(root), "prefixQ.fifo");
            let mut o5q: Options = (argv_opts(
                &([
                    "-q".to_owned(),
                    "-B".to_owned(),
                    "2".to_owned(),
                    "match".to_owned(),
                ]),
            ))?;
            let mut e5q: Engine = (Engine_new(&(o5q)))?;
            let mut mk5q = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk5q), "sh");
            std_sys_arg(&mut (mk5q), "-c");
            std_sys_arg(
                &mut (mk5q),
                &(format!(
                    "mkfifo '{}' && ( ( printf 'a\\000match\\n' > '{}' ) </dev/null >/dev/null 2>&1 & )",
                    fifo5q, fifo5q
                )),
            );
            let _ = (std_sys_Process_run_status(mk5q))?;
            let mut sink5q: Bytes = Vec::<u8>::new();
            let mut ctx5q: Ctx = Ctx_new(o5q.before, o5q.after);
            let mut h5q: FileHit = (search_file(
                (fifo5q).as_bytes(),
                &(o5q),
                &(e5q),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink5q),
                &mut (ctx5q),
                SinkMode::Buffer,
            ))?;
            assert!((h5q.matched && ((sink5q).len() == 0)));
            let mut fifo5l: String = std_path_join(&(root), "prefixL.fifo");
            let mut o5l: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-l".to_owned(),
                    "-B".to_owned(),
                    "2".to_owned(),
                    "match".to_owned(),
                ]),
            ))?;
            let mut e5l: Engine = (Engine_new(&(o5l)))?;
            let mut mk5l = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk5l), "sh");
            std_sys_arg(&mut (mk5l), "-c");
            std_sys_arg(
                &mut (mk5l),
                &(format!(
                    "mkfifo '{}' && ( ( printf 'a\\000match\\n' > '{}' ) </dev/null >/dev/null 2>&1 & )",
                    fifo5l, fifo5l
                )),
            );
            let _ = (std_sys_Process_run_status(mk5l))?;
            let mut sink5l: Bytes = Vec::<u8>::new();
            let mut ctx5l: Ctx = Ctx_new(o5l.before, o5l.after);
            let mut h5l: FileHit = (search_file(
                (fifo5l).as_bytes(),
                &(o5l),
                &(e5l),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink5l),
                &mut (ctx5l),
                SinkMode::Buffer,
            ))?;
            let mut out5l: String = (utf8(&(sink5l)))?;
            assert!((h5l.matched && (out5l).contains(&(fifo5l))));
            let mut fifo5w: String = std_path_join(&(root), "prefixW.fifo");
            let mut o5w: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "--files-without-match".to_owned(),
                    "-B".to_owned(),
                    "2".to_owned(),
                    "match".to_owned(),
                ]),
            ))?;
            let mut e5w: Engine = (Engine_new(&(o5w)))?;
            let mut mk5w = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk5w), "sh");
            std_sys_arg(&mut (mk5w), "-c");
            std_sys_arg(
                &mut (mk5w),
                &(format!(
                    "mkfifo '{}' && ( ( printf 'a\\000match\\n' > '{}' ) </dev/null >/dev/null 2>&1 & )",
                    fifo5w, fifo5w
                )),
            );
            let _ = (std_sys_Process_run_status(mk5w))?;
            let mut sink5w: Bytes = Vec::<u8>::new();
            let mut ctx5w: Ctx = Ctx_new(o5w.before, o5w.after);
            let mut h5w: FileHit = (search_file(
                (fifo5w).as_bytes(),
                &(o5w),
                &(e5w),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink5w),
                &mut (ctx5w),
                SinkMode::Buffer,
            ))?;
            assert!((!(h5w.matched) && ((sink5w).len() == 0)));
            let mut fifo5m: String = std_path_join(&(root), "prefixM.fifo");
            let mut o5m: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-B".to_owned(),
                    "2".to_owned(),
                    "match".to_owned(),
                ]),
            ))?;
            let mut e5m: Engine = (Engine_new(&(o5m)))?;
            let mut mk5m = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk5m), "sh");
            std_sys_arg(&mut (mk5m), "-c");
            std_sys_arg(
                &mut (mk5m),
                &(format!(
                    "mkfifo '{}' && ( ( printf 'match\\000\\n' > '{}' ) </dev/null >/dev/null 2>&1 & )",
                    fifo5m, fifo5m
                )),
            );
            let _ = (std_sys_Process_run_status(mk5m))?;
            let mut sink5m: Bytes = Vec::<u8>::new();
            let mut ctx5m: Ctx = Ctx_new(o5m.before, o5m.after);
            let mut h5m: FileHit = (search_file(
                (fifo5m).as_bytes(),
                &(o5m),
                &(e5m),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink5m),
                &mut (ctx5m),
                SinkMode::Buffer,
            ))?;
            assert!(h5m.matched);
            let mut src6: String = std_path_join(&(root), "u16_src.bin");
            let mut u16_b: Vec<u8> = vec![0xFFu8, 0xFEu8];
            for _i in 0..4500 {
                for b in (("alpha line\n").as_bytes().to_vec()).iter().cloned() {
                    (u16_b).push(b);
                    (u16_b).push(0u8);
                }
            }
            (u16_b).push(0u8);
            (u16_b).push(0u8);
            for b in (("tail\n").as_bytes().to_vec()).iter().cloned() {
                (u16_b).push(b);
                (u16_b).push(0u8);
            }
            (std_sys_Fs_write(&(src6), &(u16_b)))?;
            let mut fifo6: String = std_path_join(&(root), "u16.fifo");
            let mut o6: Options =
                (argv_opts(&(["-I".to_owned(), "-N".to_owned(), "alpha line".to_owned()])))?;
            let mut e6: Engine = (Engine_new(&(o6)))?;
            let mut mk6 = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk6), "sh");
            std_sys_arg(&mut (mk6), "-c");
            std_sys_arg(
                &mut (mk6),
                &(format!(
                    "mkfifo '{}' && ( (cat '{}' > '{}') </dev/null >/dev/null 2>&1 & )",
                    fifo6, src6, fifo6
                )),
            );
            let _ = (std_sys_Process_run_status(mk6))?;
            let mut sink6: Bytes = Vec::<u8>::new();
            let mut ctx6: Ctx = Ctx_new(0, 0);
            let mut h6: FileHit = (search_file(
                (fifo6).as_bytes(),
                &(o6),
                &(e6),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink6),
                &mut (ctx6),
                SinkMode::Buffer,
            ))?;
            let mut out6: String = (utf8(&(sink6)))?;
            assert!(h6.matched);
            assert!((out6).contains("alpha line\n"));
            assert!(
                (out6).contains("binary file matches (found \"\\0\" byte around offset 49500)")
            );
            assert!(!((out6).contains("tail")));
            let mut src7: String = std_path_join(&(root), "u16_tail_src.bin");
            let mut u16_7: Vec<u8> = vec![0xFFu8, 0xFEu8];
            (u16_7).push(0x61u8);
            (u16_7).push(0u8);
            (u16_7).push(0u8);
            (u16_7).push(0u8);
            for _i in 0..5000 {
                (u16_7).push(0x78u8);
                (u16_7).push(0u8);
            }
            for b in (("\nmatch\n").as_bytes().to_vec()).iter().cloned() {
                (u16_7).push(b);
                (u16_7).push(0u8);
            }
            (std_sys_Fs_write(&(src7), &(u16_7)))?;
            let mut fifo7: String = std_path_join(&(root), "u16_tail.fifo");
            let mut o7: Options =
                (argv_opts(&(["-I".to_owned(), "-N".to_owned(), "match".to_owned()])))?;
            let mut e7: Engine = (Engine_new(&(o7)))?;
            let mut mk7 = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk7), "sh");
            std_sys_arg(&mut (mk7), "-c");
            std_sys_arg(
                &mut (mk7),
                &(format!(
                    "mkfifo '{}' && ( (cat '{}' > '{}') </dev/null >/dev/null 2>&1 & )",
                    fifo7, src7, fifo7
                )),
            );
            let _ = (std_sys_Process_run_status(mk7))?;
            let mut sink7: Bytes = Vec::<u8>::new();
            let mut ctx7: Ctx = Ctx_new(0, 0);
            let mut h7: FileHit = (search_file(
                (fifo7).as_bytes(),
                &(o7),
                &(e7),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink7),
                &mut (ctx7),
                SinkMode::Buffer,
            ))?;
            let mut out7: String = (utf8(&(sink7)))?;
            assert!(h7.matched);
            assert!((out7 == "binary file matches (found \"\\0\" byte around offset 1)\n"));
            let mut src8: String = std_path_join(&(root), "bom_then_fffe.bin");
            let mut b8: Vec<u8> = vec![0xEFu8, 0xBBu8, 0xBFu8, 0xFFu8, 0xFEu8];
            for b in (("\nmatch\n").as_bytes().to_vec()).iter().cloned() {
                (b8).push(b);
            }
            (b8).push(0u8);
            (b8).push(0x78u8);
            (b8).push(0x0Au8);
            (std_sys_Fs_write(&(src8), &(b8)))?;
            let mut fifo8: String = std_path_join(&(root), "bom_then_fffe.fifo");
            let mut o8: Options =
                (argv_opts(&(["-I".to_owned(), "-N".to_owned(), "match".to_owned()])))?;
            let mut e8: Engine = (Engine_new(&(o8)))?;
            let mut mk8 = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk8), "sh");
            std_sys_arg(&mut (mk8), "-c");
            std_sys_arg(
                &mut (mk8),
                &(format!(
                    "mkfifo '{}' && ( (cat '{}' > '{}') </dev/null >/dev/null 2>&1 & )",
                    fifo8, src8, fifo8
                )),
            );
            let _ = (std_sys_Process_run_status(mk8))?;
            let mut sink8: Bytes = Vec::<u8>::new();
            let mut ctx8: Ctx = Ctx_new(0, 0);
            let mut h8: FileHit = (search_file(
                (fifo8).as_bytes(),
                &(o8),
                &(e8),
                false,
                PathOrigin::Explicit,
                &mut (buf),
                &mut (sink8),
                &mut (ctx8),
                SinkMode::Buffer,
            ))?;
            let mut out8: String = (utf8(&(sink8)))?;
            assert!(h8.matched);
            assert!((out8 == "binary file matches (found \"\\0\" byte around offset 9)\n"));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:745
/// a DT_REG read whose first chunk is short is never truncated (proc seq_file, FUSE, NFS)
#[test]
fn test_binary_tests_745() -> Result<(), TestError> {
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            if (std_os_target_os() == 2u8) {
                return Ok(());
            };
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_shortreg".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut fifo: String = std_path_join(&(root), "short.fifo");
            let mut mk = std_sys_command("/usr/bin/env");
            std_sys_arg(&mut (mk), "sh");
            std_sys_arg(&mut (mk), "-c");
            std_sys_arg(
                &mut (mk),
                &(format!(
                    "mkfifo '{}' && ( (head -c 3000 /dev/zero | tr '\\000' a; sleep 0.3; printf 'TAIL\\n') > '{}' </dev/null 2>/dev/null & )",
                    fifo, fifo
                )),
            );
            let _ = (std_sys_Process_run_status(mk))?;
            let mut buf: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let mut tag: LoadTag = close_load(read_lean(
                (fifo).as_bytes(),
                &mut (buf),
                ReadPolicy {
                    expect_reg: true,
                    binary: BinaryScan::Check,
                    encoding: Encoding::Auto,
                    known_size: None,
                },
            ));
            assert!(matches!(tag, LoadTag::Whole));
            assert!(
                (((buf).len() == 3005)
                    && std_bytes_eq(&(&((buf).as_slice())[3000..3005]), b"TAIL\n"))
            );
            if (std_os_target_os() == 0u8) {
                let mut maps: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
                let _ = close_load(read_lean(
                    ("/proc/self/smaps").as_bytes(),
                    &mut (maps),
                    ReadPolicy {
                        expect_reg: true,
                        binary: BinaryScan::Check,
                        encoding: Encoding::Auto,
                        known_size: None,
                    },
                ));
                assert!(
                    (((maps).len() > 8192) && (((maps).as_slice())[((maps).len() - 1)] == 10u8))
                );
            };
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:772
/// regression: parallel context seam, late NUL rewind binary_offset, and JSON AVX2 escapes
#[test]
fn test_binary_tests_772() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_rc".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut cf: String = std_path_join(&(root), "ctx.txt");
            let mut cb: Bytes = Vec::<u8>::with_capacity(2500000);
            let mut ln: usize = 0;
            while ((cb).len() < 2400000) {
                ln += 1;
                let mut off: usize = (cb).len();
                if (((off >= 524180) && (off <= 524400)) || ((off >= 1048480) && (off <= 1048700)))
                {
                    (cb).extend_from_slice(("SEAM_HIT_").as_bytes());
                    (cb).push_u64(ln);
                    (cb).extend_from_slice((" payload line\n").as_bytes());
                } else {
                    (cb).extend_from_slice(("pad_line_").as_bytes());
                    (cb).push_u64(ln);
                    (cb).extend_from_slice((" ordinary filler text here\n").as_bytes());
                };
            }
            (std_sys_Fs_write(&(cf), &(((cb).as_slice()).to_vec())))?;
            let mut s1: Bytes = Vec::<u8>::new();
            let mut s8: Bytes = Vec::<u8>::new();
            let mut sc: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let mut c1: Ctx = Ctx_new(3, 3);
            let mut c8: Ctx = Ctx_new(3, 3);
            let mut o1: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-j1".to_owned(),
                    "-C3".to_owned(),
                    "-n".to_owned(),
                    "SEAM_HIT".to_owned(),
                ]),
            ))?;
            let mut o8: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-j8".to_owned(),
                    "-C3".to_owned(),
                    "-n".to_owned(),
                    "SEAM_HIT".to_owned(),
                ]),
            ))?;
            let _ = (search_file(
                (cf).as_bytes(),
                &(o1),
                &((Engine_new(&(o1)))?),
                false,
                PathOrigin::Explicit,
                &mut (sc),
                &mut (s1),
                &mut (c1),
                SinkMode::Buffer,
            ))?;
            let _ = (search_file(
                (cf).as_bytes(),
                &(o8),
                &((Engine_new(&(o8)))?),
                false,
                PathOrigin::Explicit,
                &mut (sc),
                &mut (s8),
                &mut (c8),
                SinkMode::Buffer,
            ))?;
            assert!((((utf8(&(s1)))? == (utf8(&(s8)))?) && ((s1).len() > 0)));
            let mut nf: String = std_path_join(&(root), "nul.bin");
            let mut nb: Bytes = Vec::<u8>::with_capacity(2700000);
            for _ in 0..40000 {
                (nb).extend_from_slice(
                    ("clean line zero hits padding 0123456789abcdef\n").as_bytes(),
                );
            }
            let mut nul_off: usize = ((nb).len() + 13);
            (nb).extend_from_slice(("nul_line_here").as_bytes());
            (nb).push(0u8);
            (nb).extend_from_slice(("after\n").as_bytes());
            for _ in 0..18000 {
                (nb).extend_from_slice(
                    ("tail line after nul padding 0123456789abcdef!\n").as_bytes(),
                );
            }
            let mut nv: Vec<u8> = ((nb).as_slice()).to_vec();
            let mut tag_v: Vec<u8> = ("PRE_HIT").as_bytes().to_vec();
            for j in 0..(tag_v).len() {
                (nv)[(100000 + j)] = (tag_v)[j];
            }
            (std_sys_Fs_write(&(nf), &(nv)))?;
            let mut oj1: Options =
                (argv_opts(&(["-j1".to_owned(), "--json".to_owned(), "PRE_HIT".to_owned()])))?;
            let mut oj8: Options =
                (argv_opts(&(["-j8".to_owned(), "--json".to_owned(), "PRE_HIT".to_owned()])))?;
            let mut j1: Bytes = Vec::<u8>::new();
            let mut j8: Bytes = Vec::<u8>::new();
            let mut jc1: Ctx = Ctx_new(0, 0);
            let mut jc8: Ctx = Ctx_new(0, 0);
            let _ = (search_file(
                (nf).as_bytes(),
                &(oj1),
                &((Engine_new(&(oj1)))?),
                false,
                PathOrigin::Explicit,
                &mut (sc),
                &mut (j1),
                &mut (jc1),
                SinkMode::Buffer,
            ))?;
            let _ = (search_file(
                (nf).as_bytes(),
                &(oj8),
                &((Engine_new(&(oj8)))?),
                false,
                PathOrigin::Explicit,
                &mut (sc),
                &mut (j8),
                &mut (jc8),
                SinkMode::Buffer,
            ))?;
            let mut needle_bo: String = format!("\"binary_offset\":{}", nul_off);
            assert!(std_text_contains(&((utf8(&(j1)))?), needle_bo.to_owned()));
            assert!(std_text_contains(&((utf8(&(j8)))?), needle_bo.to_owned()));
            let mut jb: Bytes = Vec::<u8>::new();
            let mut raw_j: Bytes = Vec::<u8>::new();
            for _ in 0..140 {
                (raw_j).push(b'a');
            }
            (raw_j).push(b'"');
            (raw_j).push(b'\\');
            (raw_j).push(9u8);
            (raw_j).push(1u8);
            std_json_push_str_bytes(&mut (jb), (raw_j).as_slice());
            let mut jtxt: String = (utf8(&(jb)))?;
            assert!((jtxt).contains("aaaa\\\"\\\\\\t\\u0001"));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:845
/// regression: UTF-16LE, UTF-16BE, and UTF-8 BOM auto-transcoding and -E none
#[test]
fn test_binary_tests_845() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_u16".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut units: Vec<u16> = vec![
                105u16, 100u16, 44u16, 110u16, 97u16, 109u16, 101u16, 10u16, 49u16, 44u16, 97u16,
                108u16, 105u16, 99u16, 101u16, 32u16, 55357u16, 56960u16, 32u16, 99u16, 97u16,
                102u16, 233u16, 10u16,
            ];
            let mut le_b: Vec<u8> = vec![255u8, 254u8];
            let mut be_b: Vec<u8> = vec![254u8, 255u8];
            for i in 0..(units).len() {
                let mut u: u16 = (units)[i];
                let mut lo: u8 = ((u & 255u16) as u8);
                let mut hi: u8 = ((u >> 8u16) as u8);
                (le_b).push(lo);
                (le_b).push(hi);
                (be_b).push(hi);
                (be_b).push(lo);
            }
            let mut le_p: String = std_path_join(&(root), "le.csv");
            let mut be_p: String = std_path_join(&(root), "be.csv");
            let mut u8_p: String = std_path_join(&(root), "u8.txt");
            let mut nul_p: String = std_path_join(&(root), "nul_le.csv");
            (std_sys_Fs_write(&(le_p), &(le_b)))?;
            (std_sys_Fs_write(&(be_p), &(be_b)))?;
            let mut u8_b: Vec<u8> = vec![239u8, 187u8, 191u8];
            let mut id_v: Vec<u8> = ("id,name\n").as_bytes().to_vec();
            for i in 0..(id_v).len() {
                (u8_b).push((id_v)[i]);
            }
            (std_sys_Fs_write(&(u8_p), &(u8_b)))?;
            let mut nul_le: Vec<u8> = vec![
                255u8, 254u8, 104u8, 0u8, 105u8, 0u8, 0u8, 0u8, 120u8, 0u8, 10u8, 0u8,
            ];
            (std_sys_Fs_write(&(nul_p), &(nul_le)))?;
            let mut sc: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut o_nb: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-b".to_owned(),
                    "alice".to_owned(),
                ]),
            ))?;
            let mut e_nb: Engine = (Engine_new(&(o_nb)))?;
            let mut h_le: FileHit = (search_file(
                (le_p).as_bytes(),
                &(o_nb),
                &(e_nb),
                false,
                PathOrigin::Explicit,
                &mut (sc),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h_le.matched && ((utf8(&(sink)))? == "2:8:1,alice 🚀 café\n")));
            (sink).clear();
            let mut h_be: FileHit = (search_file(
                (be_p).as_bytes(),
                &(o_nb),
                &(e_nb),
                false,
                PathOrigin::Explicit,
                &mut (sc),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h_be.matched && ((utf8(&(sink)))? == "2:8:1,alice 🚀 café\n")));
            let mut o_q: Options = (argv_opts(&(["-q".to_owned(), "café".to_owned()])))?;
            (sink).clear();
            let mut h_q: FileHit = (search_file(
                (le_p).as_bytes(),
                &(o_q),
                &((Engine_new(&(o_q)))?),
                false,
                PathOrigin::Explicit,
                &mut (sc),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(h_q.matched);
            let mut o_none: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-E".to_owned(),
                    "none".to_owned(),
                    "alice".to_owned(),
                ]),
            ))?;
            (sink).clear();
            let mut h_none: FileHit = (search_file(
                (le_p).as_bytes(),
                &(o_none),
                &((Engine_new(&(o_none)))?),
                false,
                PathOrigin::Explicit,
                &mut (sc),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(!(h_none.matched));
            let mut o_id: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-b".to_owned(),
                    "^id".to_owned(),
                ]),
            ))?;
            (sink).clear();
            let mut h_u8: FileHit = (search_file(
                (u8_p).as_bytes(),
                &(o_id),
                &((Engine_new(&(o_id)))?),
                false,
                PathOrigin::Explicit,
                &mut (sc),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h_u8.matched && ((utf8(&(sink)))? == "1:0:id,name\n")));
            let (wm, _, _, wout) =
                (run_par_dir(&(root), &((argv_opts(&(["alice".to_owned()])))?), false, 2))?;
            assert!(((wm && (wout).contains("le.csv")) && (wout).contains("be.csv")));
            let (wn, _, _, _) =
                (run_par_dir(&(root), &((argv_opts(&(["hi".to_owned()])))?), false, 2))?;
            assert!(!(wn));
            let mut st_u16: Utf16State = Utf16State_new(false);
            let mut dec: Bytes = Vec::<u8>::new();
            let mut p1: Vec<u8> = vec![61u8, 216u8, 128u8];
            let mut p2: Vec<u8> = vec![222u8, 65u8];
            transcode_utf16_chunk(&mut (st_u16), &((p1).as_slice()), false, &mut (dec));
            transcode_utf16_chunk(&mut (st_u16), &((p2).as_slice()), true, &mut (dec));
            let mut dv: &[u8] = (dec).as_slice();
            assert!(
                ((((dv.len() == 7) && ((dv)[4] == 239u8)) && ((dv)[5] == 191u8))
                    && ((dv)[6] == 189u8))
            );
            assert!(std_text_starts_with(&((utf8(&(dec)))?), "🚀".to_owned()));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:921
/// final crush walk & -f/--file: pattern files, empty -f, -g over -t/-T, -t hidden file, -q -j4, walked --binary utf16
#[test]
fn test_binary_tests_921() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemProcess,std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic,std.sys.Clock.Live",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_fcrush".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), "sub"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".hdir"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "a.txt")),
                &(("foo 1\nbar 2\nFOO 3\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".hidden.txt")),
                &(("foo hidden\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".hdir/in.txt")),
                &(("foo hdir\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "ign.txt")),
                &(("foo ign\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".ignore")),
                &(("ign.txt\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "sub/nested.rs")),
                &(("foo rs\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "p1.pat")),
                &(("foo\r\nbar\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "upper.pat")),
                &(("FOO\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "empty.pat")),
                &(("").as_bytes().to_vec()),
            ))?;
            let mut o_f: Options = (argv_opts(
                &([
                    "-f".to_owned(),
                    std_path_join(&(root), "p1.pat"),
                    std_path_join(&(root), "a.txt"),
                ]),
            ))?;
            let _ = (load_pattern_files(&mut (o_f)))?;
            assert!(
                ((((o_f.patterns).len() == 2) && ((o_f.patterns)[0] == "foo"))
                    && ((o_f.patterns)[1] == "bar"))
            );
            let mut up_path: String = std_path_join(&(root), "upper.pat");
            let mut o_su: Options = (argv_opts(
                &([
                    "-S".to_owned(),
                    format!("--file={}", up_path),
                    std_path_join(&(root), "a.txt"),
                ]),
            ))?;
            let _ = (load_pattern_files(&mut (o_su)))?;
            assert!(!(o_su.ignore_case));
            let mut o_sl: Options = (argv_opts(
                &([
                    "-S".to_owned(),
                    "-f".to_owned(),
                    std_path_join(&(root), "p1.pat"),
                    std_path_join(&(root), "a.txt"),
                ]),
            ))?;
            let _ = (load_pattern_files(&mut (o_sl)))?;
            assert!(o_sl.ignore_case);
            let mut o_miss: Options = (argv_opts(
                &([
                    "-f".to_owned(),
                    std_path_join(&(root), "nope.pat"),
                    std_path_join(&(root), "a.txt"),
                ]),
            ))?;
            let mut miss_err: bool = match (|| -> Result<_, Fault> {
                Ok({
                    let _ = (load_pattern_files(&mut (o_miss)))?;
                    false
                })
            })() {
                Ok(value) => value,
                Err(Fault::Usage { .. }) => true,
                Err(e) => return Err(e.into()),
            };
            assert!(miss_err);
            let mut r_ef: RunResult = (run_with_args(
                &([
                    "--files-without-match".to_owned(),
                    "-f".to_owned(),
                    std_path_join(&(root), "empty.pat"),
                    std_path_join(&(root), "a.txt"),
                ]),
                &(vec![]),
            ))?;
            assert!(!(r_ef.matched));
            let mut r_m0: RunResult = (run_with_args(
                &([
                    "-m".to_owned(),
                    "0".to_owned(),
                    "--json".to_owned(),
                    "foo".to_owned(),
                    std_path_join(&(root), "a.txt"),
                ]),
                &(vec![]),
            ))?;
            assert!(!(r_m0.matched));
            let mut o_t: Options = (argv_opts(
                &([
                    "-l".to_owned(),
                    "-t".to_owned(),
                    "txt".to_owned(),
                    "foo".to_owned(),
                ]),
            ))?;
            let mut tt: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut st_buf: Bytes = Vec::<u8>::new();
            let mut ct: Ctx = Ctx_new(0, 0);
            let _ = (par_search_dir(
                (root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(o_t),
                &((Engine_new(&(o_t)))?),
                false,
                1,
                SinkMode::Buffer,
                &mut (tt),
                &mut (st_buf),
                &mut (ct),
            ))?;
            let mut out_t: String = (utf8(&(st_buf)))?;
            assert!(((out_t).contains(".hidden.txt") && (out_t).contains("a.txt")));
            assert!((!((out_t).contains("ign.txt")) && !((out_t).contains(".hdir"))));
            let mut o_gt: Options = (argv_opts(
                &([
                    "-l".to_owned(),
                    "-T".to_owned(),
                    "txt".to_owned(),
                    "-g".to_owned(),
                    "*.txt".to_owned(),
                    "foo".to_owned(),
                ]),
            ))?;
            let mut tgt: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sgt: Bytes = Vec::<u8>::new();
            let mut cgt: Ctx = Ctx_new(0, 0);
            let mut ex_gt: walk_Options = {
                let _layers = layer("EmptyEnv");
                {
                    walk_opts(
                        &(vec![(root).to_owned()]),
                        &(o_gt),
                        walk_GitIgnorePolicy::RepoOnly,
                    )
                }
            };
            let _ = (par_search_dir(
                (root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &((ex_gt.excludes).as_slice()),
                &(o_gt),
                &((Engine_new(&(o_gt)))?),
                false,
                1,
                SinkMode::Buffer,
                &mut (tgt),
                &mut (sgt),
                &mut (cgt),
            ))?;
            assert!(std_text_contains(&((utf8(&(sgt)))?), "a.txt".to_owned()));
            let mut o_gs: Options = (argv_opts(
                &([
                    "-l".to_owned(),
                    "-g".to_owned(),
                    "**/sub/*".to_owned(),
                    "foo".to_owned(),
                ]),
            ))?;
            let mut tgs: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sgs: Bytes = Vec::<u8>::new();
            let mut cgs: Ctx = Ctx_new(0, 0);
            let mut ex_gs: walk_Options = {
                let _layers = layer("EmptyEnv");
                {
                    walk_opts(
                        &(vec![(root).to_owned()]),
                        &(o_gs),
                        walk_GitIgnorePolicy::RepoOnly,
                    )
                }
            };
            let _ = (par_search_dir(
                (root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &((ex_gs.excludes).as_slice()),
                &(o_gs),
                &((Engine_new(&(o_gs)))?),
                false,
                1,
                SinkMode::Buffer,
                &mut (tgs),
                &mut (sgs),
                &mut (cgs),
            ))?;
            let mut out_gs: String = (utf8(&(sgs)))?;
            assert!(
                ((out_gs).contains(&(t_host_path("sub/nested.rs")))
                    && !((out_gs).contains("a.txt")))
            );
            let mut o_q: Options = (argv_opts(
                &([
                    "-q".to_owned(),
                    "-t".to_owned(),
                    "rust".to_owned(),
                    "-j".to_owned(),
                    "4".to_owned(),
                    "--sort=path".to_owned(),
                    "(?i)foo".to_owned(),
                ]),
            ))?;
            let mut tq: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sq: Bytes = Vec::<u8>::new();
            let mut cq: Ctx = Ctx_new(0, 0);
            let mut rq: ParDirOutcome = (par_search_dir(
                (root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(o_q),
                &((Engine_new(&(o_q)))?),
                false,
                4,
                SinkMode::Buffer,
                &mut (tq),
                &mut (sq),
                &mut (cq),
            ))?;
            assert!((rq.matched && !(rq.had_error)));
            let mut u16_nul: Vec<u8> = vec![0xFFu8, 0xFEu8];
            for b in (("hello\n").as_bytes().to_vec()).iter().cloned() {
                (u16_nul).push(b);
                (u16_nul).push(0u8);
            }
            (u16_nul).push(0u8);
            (u16_nul).push(0u8);
            for b in (("tail\n").as_bytes().to_vec()).iter().cloned() {
                (u16_nul).push(b);
                (u16_nul).push(0u8);
            }
            (std_sys_Fs_write(&(std_path_join(&(root), "u16nul.txt")), &(u16_nul)))?;
            let mut o_bin: Options =
                (argv_opts(&(["--binary".to_owned(), "-H".to_owned(), "hello".to_owned()])))?;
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
                &(o_bin),
                &((Engine_new(&(o_bin)))?),
                false,
                1,
                SinkMode::Buffer,
                &mut (tb),
                &mut (sb),
                &mut (cb),
            ))?;
            assert!(std_text_contains(
                &((utf8(&(sb)))?),
                "u16nul.txt: binary file matches".to_owned()
            ));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1002
/// 40-40 speed paths: lazy-NUL -c, whole-mmap -A/-B context NUL safety, fused --json, and adaptive 1B->2B scanner
#[test]
fn test_binary_tests_1002() -> Result<(), TestError> {
    let mut hay: Bytes = Vec::<u8>::with_capacity(6000);
    for _i in 0..20 {
        (hay).extend_from_slice(("O_filler_line_without_match_here_0123456789\n").as_bytes());
    }
    for _i in 0..80 {
        (hay).extend_from_slice(("plain_ascii_padding_line_for_256b_simd_loop\n").as_bytes());
    }
    (hay).extend_from_slice(("hit_O_P: RARE_NOPE at_end\n").as_bytes());
    for _i in 0..20 {
        (hay).extend_from_slice(("f_only_and_n_only_filler_for_pair_fallback\n").as_bytes());
    }
    (hay).extend_from_slice(("fn real_match()\n").as_bytes());
    let mut hdata: &[u8] = (hay).as_slice();
    let mut o_np: Options = (argv_opts(&(["-c".to_owned(), "RARE_NOPE".to_owned()])))?;
    assert!(((count_block(hdata, &(o_np), &((Engine_new(&(o_np)))?), None))? == 1));
    let mut o_fn: Options = (argv_opts(&(["-c".to_owned(), "fn ".to_owned()])))?;
    assert!(((count_block(hdata, &(o_fn), &((Engine_new(&(o_fn)))?), None))? == 1));
    let mut o_fn_s: Options = (argv_opts(&(["fn ".to_owned()])))?;
    let mut sc_fn: Scan = (scan_block(hdata, &(o_fn_s), &((Engine_new(&(o_fn_s)))?), None, false))?;
    assert!((((sc_fn.lines).len() == 1) && (((sc_fn.lines)[0]).start < hdata.len())));
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_40_40".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_cnt: String = std_path_join(&(root), "huge_cnt.bin");
            let mut b_cnt: Vec<u8> = Vec::<u8>::with_capacity(2200000);
            for _i in 0..46600 {
                push_s(
                    &mut (b_cnt),
                    "normal filler line with some words 0123456789\n",
                );
            }
            push_s(&mut (b_cnt), "NEEDLE");
            (b_cnt).push(0u8);
            push_s(&mut (b_cnt), "NEEDLE\n");
            push_s(&mut (b_cnt), "NEEDLE");
            (b_cnt).push(0u8);
            push_s(&mut (b_cnt), "other\n");
            push_s(&mut (b_cnt), "other");
            (b_cnt).push(0u8);
            push_s(&mut (b_cnt), "NEEDLE\n");
            (std_sys_Fs_write(&(p_cnt), &(b_cnt)))?;
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut o_c: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "NEEDLE".to_owned(),
                ]),
            ))?;
            let mut h_c: FileHit = (search_file(
                (p_cnt).as_bytes(),
                &(o_c),
                &((Engine_new(&(o_c)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(((h_c.matched && (h_c.matched_lines == 3)) && ((utf8(&(sink)))? == "3\n")));
            (sink).clear();
            let mut o_ca: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-a".to_owned(),
                    "-c".to_owned(),
                    "NEEDLE".to_owned(),
                ]),
            ))?;
            let mut h_ca: FileHit = (search_file(
                (p_cnt).as_bytes(),
                &(o_ca),
                &((Engine_new(&(o_ca)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(((h_ca.matched && (h_ca.matched_lines == 3)) && ((utf8(&(sink)))? == "3\n")));
            (sink).clear();
            let mut o_cm: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "-m2".to_owned(),
                    "-w".to_owned(),
                    "NEEDLE".to_owned(),
                ]),
            ))?;
            let mut h_cm: FileHit = (search_file(
                (p_cnt).as_bytes(),
                &(o_cm),
                &((Engine_new(&(o_cm)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(((h_cm.matched && (h_cm.matched_lines == 2)) && ((utf8(&(sink)))? == "2\n")));
            (sink).clear();
            let mut o_l: Options =
                (argv_opts(&(["-j1".to_owned(), "-l".to_owned(), "NEEDLE".to_owned()])))?;
            let mut h_l: FileHit = (search_file(
                (p_cnt).as_bytes(),
                &(o_l),
                &((Engine_new(&(o_l)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                (h_l.matched && std_text_contains(&((utf8(&(sink)))?), "huge_cnt.bin".to_owned()))
            );
            let mut p_ctx: String = std_path_join(&(root), "huge_ctx.txt");
            let mut b_ctx: Vec<u8> = Vec::<u8>::with_capacity(2200000);
            for _i in 0..23300 {
                push_s(
                    &mut (b_ctx),
                    "normal filler line with some words 0123456789\n",
                );
            }
            push_s(
                &mut (b_ctx),
                "b2_first\nb1_first\nHIT_ONE\na1_first\na2_first\n",
            );
            push_s(&mut (b_ctx), "b2_adj\nb1_adj\nHIT_ONE\na1_adj\na2_adj\n");
            for _i in 0..23300 {
                push_s(
                    &mut (b_ctx),
                    "normal filler line with some words 0123456789\n",
                );
            }
            push_s(&mut (b_ctx), "b2_far\nb1_far\nHIT_ONE\na1_far\na2_far\n");
            (std_sys_Fs_write(&(p_ctx), &(b_ctx)))?;
            (sink).clear();
            let mut c2: Ctx = Ctx_new(2, 2);
            let mut o_ctx: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-A2".to_owned(),
                    "-B2".to_owned(),
                    "HIT_ONE".to_owned(),
                ]),
            ))?;
            let mut h_ctx: FileHit = (search_file(
                (p_ctx).as_bytes(),
                &(o_ctx),
                &((Engine_new(&(o_ctx)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (c2),
                SinkMode::Buffer,
            ))?;
            let mut out_ctx: String = (utf8(&(sink)))?;
            assert!((h_ctx.matched && (h_ctx.matched_lines == 3)));
            assert!((out_ctx).contains("b2_first\nb1_first\nHIT_ONE\na1_first\na2_first\nb2_adj\nb1_adj\nHIT_ONE\na1_adj\na2_adj\n--\nb2_far\nb1_far\nHIT_ONE\na1_far\na2_far\n"));
            (sink).clear();
            let mut c0: Ctx = Ctx_new(2, 2);
            let mut o_ctx0: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-A2".to_owned(),
                    "-B2".to_owned(),
                    "NO_SUCH_NEEDLE_XYZ".to_owned(),
                ]),
            ))?;
            let mut h_ctx0: FileHit = (search_file(
                (p_ctx).as_bytes(),
                &(o_ctx0),
                &((Engine_new(&(o_ctx0)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (c0),
                SinkMode::Buffer,
            ))?;
            assert!((!(h_ctx0.matched) && ((sink).len() == 0)));
            let mut p_an: String = std_path_join(&(root), "huge_ctx_after_nul.bin");
            let mut b_an: Vec<u8> = Vec::<u8>::with_capacity(2200000);
            for _i in 0..46600 {
                push_s(
                    &mut (b_an),
                    "normal filler line with some words 0123456789\n",
                );
            }
            push_s(&mut (b_an), "before_ok\nCTX_MATCH\nafter_bad");
            (b_an).push(0u8);
            push_s(&mut (b_an), "tail\n");
            (std_sys_Fs_write(&(p_an), &(b_an)))?;
            (sink).clear();
            let mut ca: Ctx = Ctx_new(1, 1);
            let mut o_an: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-A1".to_owned(),
                    "-B1".to_owned(),
                    "CTX_MATCH".to_owned(),
                ]),
            ))?;
            let mut h_an: FileHit = (search_file(
                (p_an).as_bytes(),
                &(o_an),
                &((Engine_new(&(o_an)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ca),
                SinkMode::Buffer,
            ))?;
            assert!(h_an.matched);
            assert!((find_nul_range(&((sink).as_slice()), 0, (sink).len()) == (sink).len()));
            assert!(std_text_contains(
                &((utf8(&(sink)))?),
                "binary file matches".to_owned()
            ));
            let mut p_bn: String = std_path_join(&(root), "huge_ctx_before_nul.bin");
            let mut b_bn: Vec<u8> = Vec::<u8>::with_capacity(2200000);
            for _i in 0..46600 {
                push_s(
                    &mut (b_bn),
                    "normal filler line with some words 0123456789\n",
                );
            }
            push_s(&mut (b_bn), "before_bad");
            (b_bn).push(0u8);
            push_s(&mut (b_bn), "line\nCTX_MATCH\nafter_ok\n");
            (std_sys_Fs_write(&(p_bn), &(b_bn)))?;
            (sink).clear();
            let mut cb: Ctx = Ctx_new(1, 1);
            let mut o_bn: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-A1".to_owned(),
                    "-B1".to_owned(),
                    "CTX_MATCH".to_owned(),
                ]),
            ))?;
            let mut h_bn: FileHit = (search_file(
                (p_bn).as_bytes(),
                &(o_bn),
                &((Engine_new(&(o_bn)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (cb),
                SinkMode::Buffer,
            ))?;
            assert!(h_bn.matched);
            assert!((find_nul_range(&((sink).as_slice()), 0, (sink).len()) == (sink).len()));
            assert!(std_text_contains(
                &((utf8(&(sink)))?),
                "binary file matches".to_owned()
            ));
            let mut p_dn: String = std_path_join(&(root), "huge_ctx_dense_nul.bin");
            let mut b_dn: Vec<u8> = Vec::<u8>::with_capacity(2300000);
            for _i in 0..46600 {
                push_s(
                    &mut (b_dn),
                    "normal filler line with some words 0123456789\n",
                );
            }
            for _i in 0..4200 {
                push_s(&mut (b_dn), "DENSE_CTX_HIT\n");
            }
            push_s(&mut (b_dn), "after_dense_bad");
            (b_dn).push(0u8);
            push_s(&mut (b_dn), "end\n");
            (std_sys_Fs_write(&(p_dn), &(b_dn)))?;
            (sink).clear();
            let mut cd: Ctx = Ctx_new(1, 1);
            let mut o_dn: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-A1".to_owned(),
                    "-B1".to_owned(),
                    "DENSE_CTX_HIT".to_owned(),
                ]),
            ))?;
            let mut h_dn: FileHit = (search_file(
                (p_dn).as_bytes(),
                &(o_dn),
                &((Engine_new(&(o_dn)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (cd),
                SinkMode::Buffer,
            ))?;
            assert!(h_dn.matched);
            assert!((find_nul_range(&((sink).as_slice()), 0, (sink).len()) == (sink).len()));
            assert!(std_text_contains(
                &((utf8(&(sink)))?),
                "binary file matches".to_owned()
            ));
            (sink).clear();
            let mut cj: Ctx = Ctx_new(0, 0);
            let mut o_js: Options =
                (argv_opts(&(["-j1".to_owned(), "--json".to_owned(), "NEEDLE".to_owned()])))?;
            let mut h_js: FileHit = (search_file(
                (p_cnt).as_bytes(),
                &(o_js),
                &((Engine_new(&(o_js)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (cj),
                SinkMode::Buffer,
            ))?;
            let mut out_js: String = (utf8(&(sink)))?;
            assert!((h_js.matched && (h_js.matched_lines == 3)));
            assert!((out_js).contains("\"line_number\":46601"));
            assert!((out_js).contains("\"binary_offset\":"));
            assert!(!((out_js).contains("\"binary_offset\":null")));
            assert!((out_js).contains("\\u0000"));
            (std_sys_Fs_write(&(std_path_join(&(root), "keep.rs")), &(text("pat\n"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "drop.rs")), &(text("pat\n"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "other.txt")), &(text("pat\n"))))?;
            let mut o_nt: Options = (argv_opts(
                &([
                    "-l".to_owned(),
                    "-t".to_owned(),
                    "rust".to_owned(),
                    "-g".to_owned(),
                    "!drop.rs".to_owned(),
                    "pat".to_owned(),
                ]),
            ))?;
            let mut tnt: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut snt: Bytes = Vec::<u8>::new();
            let mut cnt: Ctx = Ctx_new(0, 0);
            let mut ex_nt: walk_Options = {
                let _layers = layer("EmptyEnv");
                {
                    walk_opts(
                        &(vec![(root).to_owned()]),
                        &(o_nt),
                        walk_GitIgnorePolicy::RepoOnly,
                    )
                }
            };
            let _ = (par_search_dir(
                (root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &((ex_nt.excludes).as_slice()),
                &(o_nt),
                &((Engine_new(&(o_nt)))?),
                false,
                1,
                SinkMode::Buffer,
                &mut (tnt),
                &mut (snt),
                &mut (cnt),
            ))?;
            let mut out_nt: String = (utf8(&(snt)))?;
            assert!(
                (((out_nt).contains("keep.rs") && !((out_nt).contains("drop.rs")))
                    && !((out_nt).contains("other.txt")))
            );
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1159
/// Audit #3 P1-4 (1): huge explicit lazy-NUL never emits post-NUL matches after non-matching NUL
#[test]
fn test_binary_tests_1159() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,std.tasks.PoolTasks");
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_p14_1".to_owned()))?;
            defer!({
                let _ = match (|| -> Result<_, IoError> {
                    Ok({
                        (std_sys_Fs_remove_tree(&(root)))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => false,
                };
            });
            let mut p_post: String = std_path_join(&(root), "post_nul.bin");
            let mut b_post: Vec<u8> = Vec::<u8>::with_capacity(2700000);
            for _i in 0..2200 {
                push_s(
                    &mut (b_post),
                    "normal filler line with some words 0123456789\n",
                );
            }
            push_s(&mut (b_post), "nonmatching_line_with_nul");
            let mut nul_post: usize = (b_post).len();
            (b_post).push(0u8);
            push_s(&mut (b_post), "here\n");
            for _i in 0..55000 {
                push_s(
                    &mut (b_post),
                    "normal filler line with some words 0123456789\n",
                );
            }
            for i in 0..5 {
                push_s(&mut (b_post), &(format!("POST_NUL_MATCH_{}\n", i)));
            }
            (std_sys_Fs_write(&(p_post), &(b_post)))?;
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut want_notice: String = format!(
                "binary file matches (found \"\\0\" byte around offset {})\n",
                nul_post
            );
            let mut o_dir: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "POST_NUL_MATCH".to_owned(),
                ]),
            ))?;
            let mut h_dir: FileHit = (search_file(
                (p_post).as_bytes(),
                &(o_dir),
                &((Engine_new(&(o_dir)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut out_dir: String = (utf8(&(sink)))?;
            assert!((h_dir.matched && (out_dir == want_notice)));
            (sink).clear();
            let mut c_ctx: Ctx = Ctx_new(1, 1);
            let mut o_ctx: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-C1".to_owned(),
                    "POST_NUL_MATCH".to_owned(),
                ]),
            ))?;
            let mut h_ctx: FileHit = (search_file(
                (p_post).as_bytes(),
                &(o_ctx),
                &((Engine_new(&(o_ctx)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (c_ctx),
                SinkMode::Buffer,
            ))?;
            let mut out_ctx: String = (utf8(&(sink)))?;
            assert!((h_ctx.matched && (out_ctx == want_notice)));
            let mut p_mix: String = std_path_join(&(root), "pre_and_post_nul.bin");
            let mut b_mix: Vec<u8> = Vec::<u8>::with_capacity(2700000);
            for _i in 0..1600 {
                push_s(
                    &mut (b_mix),
                    "normal filler line with some words 0123456789\n",
                );
            }
            push_s(&mut (b_mix), "PRE_NUL_ONLY_MATCH\n");
            for _i in 0..600 {
                push_s(
                    &mut (b_mix),
                    "normal filler line with some words 0123456789\n",
                );
            }
            push_s(&mut (b_mix), "nonmatching_line_with_nul");
            let mut nul_mix: usize = (b_mix).len();
            (b_mix).push(0u8);
            push_s(&mut (b_mix), "here\n");
            for _i in 0..55000 {
                push_s(
                    &mut (b_mix),
                    "normal filler line with some words 0123456789\n",
                );
            }
            push_s(&mut (b_mix), "PRE_NUL_ONLY_MATCH_POST_FORBIDDEN\n");
            (std_sys_Fs_write(&(p_mix), &(b_mix)))?;
            (sink).clear();
            ctx = Ctx_new(0, 0);
            let mut o_m: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "PRE_NUL_ONLY_MATCH".to_owned(),
                ]),
            ))?;
            let mut h_m: FileHit = (search_file(
                (p_mix).as_bytes(),
                &(o_m),
                &((Engine_new(&(o_m)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut out_m: String = (utf8(&(sink)))?;
            assert!((h_m.matched && (h_m.matched_lines == 1)));
            assert!(
                (out_m
                    == format!(
                        "binary file matches (found \"\\0\" byte around offset {})\n",
                        nul_mix
                    ))
            );
            (sink).clear();
            o_m.mmap = MmapMode::Always;
            let mut h_mm: FileHit = (search_file(
                (p_mix).as_bytes(),
                &(o_m),
                &((Engine_new(&(o_m)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut out_mm: String = (utf8(&(sink)))?;
            assert!(
                (h_mm.matched
                    && (out_mm == "PRE_NUL_ONLY_MATCH\nPRE_NUL_ONLY_MATCH_POST_FORBIDDEN\n"))
            );
            (sink).clear();
            let mut cm: Ctx = Ctx_new(1, 1);
            let mut o_mc: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-C1".to_owned(),
                    "PRE_NUL_ONLY_MATCH".to_owned(),
                ]),
            ))?;
            let mut h_mc: FileHit = (search_file(
                (p_mix).as_bytes(),
                &(o_mc),
                &((Engine_new(&(o_mc)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (cm),
                SinkMode::Buffer,
            ))?;
            let mut out_mc: String = (utf8(&(sink)))?;
            assert!((h_mc.matched && (h_mc.matched_lines == 1)));
            assert!(
                (out_mc
                    == format!(
                        "normal filler line with some words 0123456789\nPRE_NUL_ONLY_MATCH\nnormal filler line with some words 0123456789\nbinary file matches (found \"\\0\" byte around offset {})\n",
                        nul_mix
                    ))
            );
            let mut p_dp: String = std_path_join(&(root), "dense_post_nul.bin");
            let mut b_dp: Vec<u8> = Vec::<u8>::with_capacity(2500000);
            for _i in 0..2200 {
                push_s(
                    &mut (b_dp),
                    "normal filler line with some words 0123456789\n",
                );
            }
            push_s(&mut (b_dp), "nonmatching_chunk0_nul");
            let mut nul_dp: usize = (b_dp).len();
            (b_dp).push(0u8);
            push_s(&mut (b_dp), "here\n");
            for _i in 0..46600 {
                push_s(
                    &mut (b_dp),
                    "normal filler line with some words 0123456789\n",
                );
            }
            for i in 0..4200 {
                push_s(&mut (b_dp), &(format!("DENSE_POST_NUL_{}\n", i)));
            }
            (std_sys_Fs_write(&(p_dp), &(b_dp)))?;
            (sink).clear();
            let mut cdp: Ctx = Ctx_new(2, 1);
            let mut o_dp: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-B2".to_owned(),
                    "-A1".to_owned(),
                    "DENSE_POST_NUL".to_owned(),
                ]),
            ))?;
            let mut h_dp: FileHit = (search_file(
                (p_dp).as_bytes(),
                &(o_dp),
                &((Engine_new(&(o_dp)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (cdp),
                SinkMode::Buffer,
            ))?;
            assert!(
                (h_dp.matched
                    && ((utf8(&(sink)))?
                        == format!(
                            "binary file matches (found \"\\0\" byte around offset {})\n",
                            nul_dp
                        )))
            );
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1254
/// Audit #3 P1-4 (2): huge explicit lazy_context preserves cross-chunk -B2 lines on chunk NUL stop
#[test]
fn test_binary_tests_1254() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,std.tasks.PoolTasks");
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_p14_2".to_owned()))?;
            defer!({
                let _ = match (|| -> Result<_, IoError> {
                    Ok({
                        (std_sys_Fs_remove_tree(&(root)))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => false,
                };
            });
            let mut p_x: String = std_path_join(&(root), "cross_chunk_b2_nul.bin");
            let mut b_x: Vec<u8> = Vec::<u8>::with_capacity(2250000);
            for i in 0..4200 {
                push_s(&mut (b_x), &(format!("BOUNDARY_X_HIT_{}\n", i)));
            }
            while (((b_x).len() + 26) < HUGE) {
                push_s(
                    &mut (b_x),
                    "normal filler line with some words 0123456789\n",
                );
            }
            push_s(&mut (b_x), "CTX_B2_CROSS\n");
            push_s(&mut (b_x), "CTX_B1_CROSS_PAD_TO_BOUNDARY_0123456789\n");
            assert!(((b_x).len() > HUGE));
            push_s(&mut (b_x), "BOUNDARY_X_HIT_FINAL\n");
            push_s(&mut (b_x), "after_boundary_nul");
            let mut nul_x: usize = (b_x).len();
            (b_x).push(0u8);
            push_s(&mut (b_x), "tail\n");
            (std_sys_Fs_write(&(p_x), &(b_x)))?;
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(2, 1);
            let mut o_x: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-B2".to_owned(),
                    "-A1".to_owned(),
                    "BOUNDARY_X_HIT".to_owned(),
                ]),
            ))?;
            let mut h_x: FileHit = (search_file(
                (p_x).as_bytes(),
                &(o_x),
                &((Engine_new(&(o_x)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut out_x: String = (utf8(&(sink)))?;
            let mut want_tail: String = format!(
                "--\nCTX_B2_CROSS\nCTX_B1_CROSS_PAD_TO_BOUNDARY_0123456789\nBOUNDARY_X_HIT_FINAL\nbinary file matches (found \"\\0\" byte around offset {})\n",
                nul_x
            );
            assert!((h_x.matched && (h_x.matched_lines == 4201)));
            assert!((find_nul_range(&((sink).as_slice()), 0, (sink).len()) == (sink).len()));
            assert!((out_x).ends_with(&(want_tail)));
            (sink).clear();
            let mut ctx_n: Ctx = Ctx_new(2, 1);
            let mut o_xn: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-B2".to_owned(),
                    "-A1".to_owned(),
                    "BOUNDARY_X_HIT".to_owned(),
                ]),
            ))?;
            let mut h_xn: FileHit = (search_file(
                (p_x).as_bytes(),
                &(o_xn),
                &((Engine_new(&(o_xn)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx_n),
                SinkMode::Buffer,
            ))?;
            let mut out_xn: String = (utf8(&(sink)))?;
            let mut total_pre_lines: usize =
                std_bytes_count_byte(&(&((b_x).as_slice())[0..nul_x]), NL);
            let mut want_tail_n: String = format!(
                "--\n{}-CTX_B2_CROSS\n{}-CTX_B1_CROSS_PAD_TO_BOUNDARY_0123456789\n{}:BOUNDARY_X_HIT_FINAL\nbinary file matches (found \"\\0\" byte around offset {})\n",
                (total_pre_lines - 2),
                (total_pre_lines - 1),
                total_pre_lines,
                nul_x
            );
            assert!((h_xn.matched && (h_xn.matched_lines == 4201)));
            assert!((find_nul_range(&((sink).as_slice()), 0, (sink).len()) == (sink).len()));
            assert!((out_xn).ends_with(&(want_tail_n)));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1303
/// Audit #3 P1-4 (3): huge explicit lazy_context preserves pre-NUL EOF ring match on NUL stop
#[test]
fn test_binary_tests_1303() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,std.tasks.PoolTasks");
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_p14_3".to_owned()))?;
            defer!({
                let _ = match (|| -> Result<_, IoError> {
                    Ok({
                        (std_sys_Fs_remove_tree(&(root)))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => false,
                };
            });
            let mut p_e: String = std_path_join(&(root), "eof_ring_nul.bin");
            let mut b_e: Vec<u8> = Vec::<u8>::with_capacity(2300000);
            for _i in 0..46600 {
                push_s(
                    &mut (b_e),
                    "normal filler line with some words 0123456789\n",
                );
            }
            for i in 0..4200 {
                push_s(&mut (b_e), &(format!("DENSE_EOF_HIT_{}\n", i)));
            }
            push_s(&mut (b_e), "eof_gap_1\neof_gap_2\neof_gap_3\neof_gap_4\n");
            push_s(&mut (b_e), "DENSE_EOF_HIT_LAST\n");
            push_s(&mut (b_e), "after_eof_bad");
            let mut nul_e: usize = (b_e).len();
            (b_e).push(0u8);
            push_s(&mut (b_e), "tail\n");
            (std_sys_Fs_write(&(p_e), &(b_e)))?;
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(2, 1);
            let mut o_e: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-B2".to_owned(),
                    "-A1".to_owned(),
                    "DENSE_EOF_HIT".to_owned(),
                ]),
            ))?;
            let mut h_e: FileHit = (search_file(
                (p_e).as_bytes(),
                &(o_e),
                &((Engine_new(&(o_e)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut out_e: String = (utf8(&(sink)))?;
            let mut want_tail: String = format!(
                "DENSE_EOF_HIT_4199\neof_gap_1\n--\neof_gap_3\neof_gap_4\nDENSE_EOF_HIT_LAST\nbinary file matches (found \"\\0\" byte around offset {})\n",
                nul_e
            );
            assert!((h_e.matched && (h_e.matched_lines == 4201)));
            assert!((find_nul_range(&((sink).as_slice()), 0, (sink).len()) == (sink).len()));
            assert!((out_e).ends_with(&(want_tail)));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1332
/// P0-4 & P0-5: binary -v, --json NUL-to-NL, -j4 sorted --binary -c, and UTF-16 NUL
#[test]
fn test_binary_tests_1332() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_p045".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut p_fb: String = std_path_join(&(root), "foobar.bin");
            let mut b_fb: Vec<u8> = text("foo");
            (b_fb).push(0u8);
            push_s(&mut (b_fb), "bar\n");
            (std_sys_Fs_write(&(p_fb), &(b_fb)))?;
            let mut ov1: Options = (argv_opts(&(["-v".to_owned(), "foo".to_owned()])))?;
            let mut hv1: FileHit = (search_file(
                (p_fb).as_bytes(),
                &(ov1),
                &((Engine_new(&(ov1)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                (hv1.matched
                    && std_text_contains(&((utf8(&(sink)))?), "binary file matches".to_owned()))
            );
            let mut p_ff: String = std_path_join(&(root), "foofoo.bin");
            let mut b_ff: Vec<u8> = text("foo");
            (b_ff).push(0u8);
            push_s(&mut (b_ff), "foo\n");
            (std_sys_Fs_write(&(p_ff), &(b_ff)))?;
            (sink).clear();
            let mut ov2: Options = (argv_opts(&(["-v".to_owned(), "^foo$".to_owned()])))?;
            let mut hv2: FileHit = (search_file(
                (p_ff).as_bytes(),
                &(ov2),
                &((Engine_new(&(ov2)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((!(hv2.matched) && ((sink).len() == 0)));
            let mut p_jn: String = std_path_join(&(root), "json_nul.bin");
            let mut b_jn: Vec<u8> = text("before needle");
            (b_jn).push(0u8);
            push_s(&mut (b_jn), "after\n");
            (std_sys_Fs_write(&(p_jn), &(b_jn)))?;
            (sink).clear();
            let mut oj1: Options = (argv_opts(&(["--json".to_owned(), "needle".to_owned()])))?;
            let mut hj1: FileHit = (search_file(
                (p_jn).as_bytes(),
                &(oj1),
                &((Engine_new(&(oj1)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut out_j1: String = (utf8(&(sink)))?;
            assert!(((hj1.matched && (hj1.matched_lines == 1)) && (out_j1).contains("\\u0000")));
            assert!(
                ((out_j1).contains("\"text\":\"before needle\\u0000after\\n\"")
                    && (out_j1).contains("\"binary_offset\":13"))
            );
            (sink).clear();
            let mut oj2: Options = (argv_opts(&(["--json".to_owned(), "^after$".to_owned()])))?;
            let mut hj2: FileHit = (search_file(
                (p_jn).as_bytes(),
                &(oj2),
                &((Engine_new(&(oj2)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut out_j2: String = (utf8(&(sink)))?;
            assert!((!(hj2.matched) && (out_j2.len() == 0)));
            let mut wdir: String = std_path_join(&(root), "walk_huge_bin");
            (std_sys_Fs_make_dir_all(&(wdir)))?;
            let mut hb: Vec<u8> = Vec::<u8>::with_capacity(2200000);
            for _i in 0..46600 {
                push_s(&mut (hb), "normal filler line with some words 0123456789\n");
            }
            push_s(&mut (hb), "pre");
            (hb).push(0u8);
            push_s(&mut (hb), "AFTER_NUL\n");
            (std_sys_Fs_write(&(std_path_join(&(wdir), "big.bin")), &(hb)))?;
            let (mc1, ec1, _, oc1) = (run_par_dir(
                &(wdir),
                &((argv_opts(&(["--binary".to_owned(), "-c".to_owned(), "^pre$".to_owned()])))?),
                false,
                1,
            ))?;
            let (mc4, ec4, _, oc4) = (run_par_dir(
                &(wdir),
                &((argv_opts(&(["--binary".to_owned(), "-c".to_owned(), "^pre$".to_owned()])))?),
                false,
                4,
            ))?;
            assert!(
                (((((!(mc1) && !(ec1)) && !(mc4)) && !(ec4)) && (oc1 == oc4)) && (oc1.len() == 0))
            );
            let (mj1, ej1, _, oj1) = (run_par_dir(
                &(wdir),
                &((argv_opts(
                    &([
                        "--binary".to_owned(),
                        "--json".to_owned(),
                        "AFTER_NUL".to_owned(),
                    ]),
                ))?),
                false,
                1,
            ))?;
            let (mj4, ej4, _, oj4) = (run_par_dir(
                &(wdir),
                &((argv_opts(
                    &([
                        "--binary".to_owned(),
                        "--json".to_owned(),
                        "AFTER_NUL".to_owned(),
                    ]),
                ))?),
                false,
                4,
            ))?;
            assert!(
                ((((mj1 && !(ej1)) && mj4) && !(ej4))
                    && ((strip_json_elapsed(&(oj1)))? == (strip_json_elapsed(&(oj4)))?))
            );
            assert!((oj4).contains("\"line_number\":46601"));
            assert!((oj4).contains("\"text\":\"pre\\u0000AFTER_NUL\\n\""));
            assert!((oj4).contains("\"binary_offset\":2143603"));
            let mut p_u16: String = std_path_join(&(root), "u16_nul.bin");
            let mut u16b: Vec<u8> = vec![0xFFu8, 0xFEu8];
            let mut u16_s: String = "pre\0AFTER_U16\n".to_owned();
            for i in 0..u16_s.len() {
                (u16b).push((u16_s).as_bytes()[i]);
                (u16b).push(0u8);
            }
            (std_sys_Fs_write(&(p_u16), &(u16b)))?;
            (sink).clear();
            let mut ou1: Options = (argv_opts(&(["--json".to_owned(), "^AFTER_U16$".to_owned()])))?;
            let mut hu1: FileHit = (search_file(
                (p_u16).as_bytes(),
                &(ou1),
                &((Engine_new(&(ou1)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut out_u1: String = (utf8(&(sink)))?;
            assert!(((hu1.matched && (hu1.matched_lines == 1)) && !((out_u1).contains("\\u0000"))));
            assert!((out_u1).contains("\"text\":\"AFTER_U16\\n\""));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1411
/// P1-4 & P1-5: huge -j1 lazy trailing NUL notice and huge --stats bytes_printed + -c --stats matches
#[test]
fn test_binary_tests_1411() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_p145".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_tn: String = std_path_join(&(root), "trailing_nul.bin");
            let mut b_tn: Vec<u8> = Vec::<u8>::with_capacity(2700000);
            push_s(&mut (b_tn), "before_early\nEARLY_HIT\nafter_early\n");
            for _i in 0..56000 {
                push_s(
                    &mut (b_tn),
                    "normal filler line with some words 0123456789\n",
                );
            }
            let mut nul_pos: usize = (b_tn).len();
            (b_tn).push(0u8);
            push_s(&mut (b_tn), "tail_after_nul\n");
            (std_sys_Fs_write(&(p_tn), &(b_tn)))?;
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut od: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "EARLY_HIT".to_owned(),
                ]),
            ))?;
            let mut hd: FileHit = (search_file(
                (p_tn).as_bytes(),
                &(od),
                &((Engine_new(&(od)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut out_d: String = (utf8(&(sink)))?;
            assert!((hd.matched && (out_d).contains("EARLY_HIT\n")));
            assert!((out_d).contains(
                &(format!(
                    "binary file matches (found \"\\0\" byte around offset {})",
                    nul_pos
                ))
            ));
            (sink).clear();
            let mut cc: Ctx = Ctx_new(1, 1);
            let mut oc: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-C".to_owned(),
                    "1".to_owned(),
                    "EARLY_HIT".to_owned(),
                ]),
            ))?;
            let mut hc: FileHit = (search_file(
                (p_tn).as_bytes(),
                &(oc),
                &((Engine_new(&(oc)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (cc),
                SinkMode::Buffer,
            ))?;
            let mut out_c: String = (utf8(&(sink)))?;
            assert!((hc.matched && (out_c).contains("before_early\nEARLY_HIT\nafter_early\n")));
            assert!((out_c).contains(
                &(format!(
                    "binary file matches (found \"\\0\" byte around offset {})",
                    nul_pos
                ))
            ));
            let mut p_st: String = std_path_join(&(root), "huge_stats.txt");
            let mut b_st: Vec<u8> = Vec::<u8>::with_capacity(2400000);
            for _i in 0..50000 {
                push_s(
                    &mut (b_st),
                    "NEEDLE middle NEEDLE padding 0123456789abcdef\n",
                );
            }
            (std_sys_Fs_write(&(p_st), &(b_st)))?;
            (sink).clear();
            ctx = Ctx_new(0, 0);
            let mut os4: Options = (argv_opts(
                &([
                    "-j4".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "--stats".to_owned(),
                    "NEEDLE".to_owned(),
                ]),
            ))?;
            let mut hs4: FileHit = (search_file(
                (p_st).as_bytes(),
                &(os4),
                &((Engine_new(&(os4)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(((hs4.matched && (hs4.matched_lines == 50000)) && (hs4.matches == 100000)));
            assert!(((hs4.bytes_printed == (sink).len()) && (hs4.bytes_printed > 0)));
            (sink).clear();
            ctx = Ctx_new(0, 0);
            let mut osc1: Options = (argv_opts(
                &([
                    "-j1".to_owned(),
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "--stats".to_owned(),
                    "NEEDLE".to_owned(),
                ]),
            ))?;
            let mut hsc1: FileHit = (search_file(
                (p_st).as_bytes(),
                &(osc1),
                &((Engine_new(&(osc1)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(((hsc1.matched && (hsc1.matched_lines == 50000)) && (hsc1.matches == 100000)));
            assert!(((utf8(&(sink)))? == "50000\n"));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1466
/// w1b parity: }/] literals, \\< \\>, -P UCP/escapes, --json order, --passthru/-m/-C, --colors, --stats binary, and -U -o \\n
#[test]
fn test_binary_tests_1466() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "fn f() { ok }\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "}".to_owned()])))?)
        ))? == "fn f() { ok }\n")
    );
    assert!(
        ((whole_out(
            "arr[0] = 1\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "]".to_owned()])))?)
        ))? == "arr[0] = 1\n")
    );
    assert!((Engine_new(&((argv_opts(&(["{a}".to_owned()])))?))).is_err());
    assert!(
        ((whole_out(
            "xfoo foo_bar\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "\\<foo".to_owned()
                ])
            ))?)
        ))? == "foo\n")
    );
    assert!(
        ((whole_out(
            "foo_bar xfoo!\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "foo\\>".to_owned()
                ])
            ))?)
        ))? == "foo\n")
    );
    assert!(
        ((whole_out(
            "123 café\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-P".to_owned(),
                    "-o".to_owned(),
                    "[[:alpha:]]+".to_owned()
                ])
            ))?)
        ))? == "café\n")
    );
    assert!(
        ((whole_out(
            "a+b\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-P".to_owned(),
                    "\\Qa+b\\E".to_owned()
                ])
            ))?)
        ))? == "a+b\n")
    );
    assert!(
        ((whole_out(
            "a\tb\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-P".to_owned(),
                    "-o".to_owned(),
                    "\\h+".to_owned()
                ])
            ))?)
        ))? == "\t\n")
    );
    assert!(
        ((whole_out(
            "ab cd\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-P".to_owned(),
                    "-o".to_owned(),
                    "\\G\\w".to_owned()
                ])
            ))?)
        ))? == "a\nb\n")
    );
    assert!(
        ((whole_out(
            "a-a\nbc-b\nbc-c\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-P".to_owned(),
                    "(?|(a)|(b)(c))-\\1".to_owned()
                ])
            ))?)
        ))? == "a-a\nbc-b\n")
    );
    assert!(
        ((whole_out(
            "hi 😀!\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-P".to_owned(),
                    "-o".to_owned(),
                    "\\p{Emoji}".to_owned()
                ])
            ))?)
        ))? == "😀\n")
    );
    assert!((Engine_new(&((argv_opts(&(["-P".to_owned(), "\\p{Letter}".to_owned()])))?))).is_err());
    let mut o_jl: Options =
        (argv_opts(&(["--json".to_owned(), "-l".to_owned(), "foo".to_owned()])))?;
    assert!((!(o_jl.json) && (matches!(o_jl.mode, Mode::List))));
    let mut o_lj: Options =
        (argv_opts(&(["-l".to_owned(), "--json".to_owned(), "foo".to_owned()])))?;
    assert!((o_lj.json && (matches!(o_lj.mode, Mode::Lines))));
    let mut o_jc: Options =
        (argv_opts(&(["--json".to_owned(), "-c".to_owned(), "foo".to_owned()])))?;
    assert!((!(o_jc.json) && (matches!(o_jc.mode, Mode::Count))));
    let mut o_cj: Options =
        (argv_opts(&(["-c".to_owned(), "--json".to_owned(), "foo".to_owned()])))?;
    assert!((o_cj.json && (matches!(o_cj.mode, Mode::Lines))));
    let mut o_pt_a: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "--passthru".to_owned(),
            "-A".to_owned(),
            "1".to_owned(),
            "HIT".to_owned(),
        ]),
    ))?;
    assert!((!(o_pt_a.passthru) && (o_pt_a.after == 1)));
    let mut o_a_pt: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-A".to_owned(),
            "1".to_owned(),
            "--passthru".to_owned(),
            "HIT".to_owned(),
        ]),
    ))?;
    assert!((o_a_pt.passthru && (o_a_pt.after == 0)));
    assert!(
        ((whole_out(
            "0\nHIT 1\n2\nHIT 2\n3\nHIT 3\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "--passthru".to_owned(),
                    "-m".to_owned(),
                    "2".to_owned(),
                    "HIT".to_owned()
                ])
            ))?)
        ))? == "1-0\n2:HIT 1\n3-2\n4:HIT 2\n5-3\n6-HIT 3\n")
    );
    assert!(
        (parse_argv(&(["--colors".to_owned(), "bogus".to_owned(), "foo".to_owned()]))).is_err()
    );
    assert!(
        (parse_argv(
            &([
                "--color".to_owned(),
                "never".to_owned(),
                "--colors".to_owned(),
                "bogus".to_owned(),
                "foo".to_owned()
            ])
        ))
        .is_err()
    );
    assert!(
        (parse_argv(
            &([
                "--colors".to_owned(),
                "foo:bar:baz".to_owned(),
                "foo".to_owned()
            ])
        ))
        .is_err()
    );
    assert!(
        (parse_argv(
            &([
                "--colors".to_owned(),
                "match:fg:notacolor".to_owned(),
                "foo".to_owned()
            ])
        ))
        .is_err()
    );
    let mut o_blue: Options = (argv_opts(
        &([
            "--color".to_owned(),
            "always".to_owned(),
            "--colors".to_owned(),
            "path:fg:blue".to_owned(),
            "--colors".to_owned(),
            "match:none".to_owned(),
            "-H".to_owned(),
            "-N".to_owned(),
            "foo".to_owned(),
        ]),
    ))?;
    assert!(
        ((whole_out_color("foo bar\n", &(o_blue), true))?
            == "\x1b[0m\x1b[34ma.txt\x1b[0m:foo bar\n")
    );
    assert!(
        ((whole_out(
            "foo\nbar\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-U".to_owned(),
                    "-o".to_owned(),
                    "\\n".to_owned()
                ])
            ))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "bar\nfoo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-U".to_owned(),
                    "-o".to_owned(),
                    "\\nfoo".to_owned()
                ])
            ))?)
        ))? == "2:foo\n")
    );
    Ok(())
}

// apps/bgrep/binary_tests.blood:1513
/// regression: 262145-byte UTF-8 BOM walked file keeps its tail (no 196 KiB truncation)
#[test]
fn test_binary_tests_1513() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_bom_tail".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut sub: String = std_path_join(&(root), "sub");
            (std_sys_Fs_make_dir_all(&(sub)))?;
            let mut path: String = std_path_join(&(sub), "bom.txt");
            let mut b: Bytes = Vec::<u8>::with_capacity(280_000);
            (b).push(239u8);
            (b).push(187u8);
            (b).push(191u8);
            let mut pad: String =
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n".to_owned();
            while ((b).len() < 262_045) {
                (b).extend_from_slice((pad).as_bytes());
            }
            (b).extend_from_slice(("NEEDLE_AT_TAIL").as_bytes());
            while ((b).len() < 262_145) {
                (b).push(120u8);
            }
            assert!(((b).len() == 262_145));
            (std_sys_Fs_write(&(path), &((b).into_vec())))?;
            let mut opts: Options = (argv_opts(&(["NEEDLE_AT_TAIL".to_owned()])))?;
            let (m, _, _, out): (bool, bool, Totals, String) =
                (run_par_dir(&(root), &(opts), false, 2))?;
            assert!(m);
            assert!((out).contains("bom.txt"));
            assert!((out).contains("NEEDLE_AT_TAIL"));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1536
/// top8 #5: -E / --encoding transcoding (latin1, iso-8859-1, iso_8859_1, windows-1252, cp1252, utf-16/le/be, utf-8, none, invalid)
#[test]
fn test_binary_tests_1536() -> Result<(), TestError> {
    let mut bad_enc: bool = match (|| -> Result<_, Fault> {
        Ok({
            let _ = (argv_opts(&(["-E".to_owned(), "bogus-enc".to_owned(), "hello".to_owned()])))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { .. }) => true,
        Err(Fault::Help | Fault::Version | Fault::TypeList) => false,
        Err(e) => unreachable!("{e:?}"),
    };
    assert!(bad_enc);
    assert!(matches!(
        ((argv_opts(&(["-E".to_owned(), "auto".to_owned(), "a".to_owned()])))?).encoding,
        Encoding::Auto
    ));
    assert!(matches!(
        ((argv_opts(&(["-E".to_owned(), "none".to_owned(), "a".to_owned()])))?).encoding,
        Encoding::None
    ));
    assert!(matches!(
        ((argv_opts(&(["-E".to_owned(), "UTF-8".to_owned(), "a".to_owned()])))?).encoding,
        Encoding::Utf8
    ));
    assert!(matches!(
        ((argv_opts(&(["-E".to_owned(), "utf8".to_owned(), "a".to_owned()])))?).encoding,
        Encoding::Utf8
    ));
    assert!(matches!(
        ((argv_opts(&(["-E".to_owned(), "utf-16".to_owned(), "a".to_owned()])))?).encoding,
        Encoding::Utf16
    ));
    assert!(matches!(
        ((argv_opts(&(["-E".to_owned(), "UTF-16LE".to_owned(), "a".to_owned()])))?).encoding,
        Encoding::Utf16Le
    ));
    assert!(matches!(
        ((argv_opts(&(["-E".to_owned(), "utf-16be".to_owned(), "a".to_owned()])))?).encoding,
        Encoding::Utf16Be
    ));
    assert!(matches!(
        ((argv_opts(&(["-E".to_owned(), "latin1".to_owned(), "a".to_owned()])))?).encoding,
        Encoding::Latin1
    ));
    assert!(matches!(
        ((argv_opts(&(["-E".to_owned(), "ISO-8859-1".to_owned(), "a".to_owned()])))?).encoding,
        Encoding::Latin1
    ));
    assert!(matches!(
        ((argv_opts(&(["-E".to_owned(), "iso_8859_1".to_owned(), "a".to_owned()])))?).encoding,
        Encoding::Latin1
    ));
    assert!(matches!(
        ((argv_opts(&(["-E".to_owned(), "windows-1252".to_owned(), "a".to_owned()])))?).encoding,
        Encoding::Windows1252
    ));
    assert!(matches!(
        ((argv_opts(&(["-E".to_owned(), "cp1252".to_owned(), "a".to_owned()])))?).encoding,
        Encoding::Windows1252
    ));
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_top8_enc".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_lat: String = std_path_join(&(root), "lat.txt");
            let mut lat_raw: Vec<u8> = vec![99u8, 97u8, 102u8, 0xE9u8, 10u8];
            (std_sys_Fs_write(&(p_lat), &(lat_raw)))?;
            let mut p_cp: String = std_path_join(&(root), "cp.txt");
            let mut cp_raw: Vec<u8> = vec![
                0x80u8, 32u8, 0x93u8, 104u8, 105u8, 0x94u8, 32u8, 0x96u8, 10u8,
            ];
            (std_sys_Fs_write(&(p_cp), &(cp_raw)))?;
            let mut p_u16l: String = std_path_join(&(root), "u16l.txt");
            let mut u16l_raw: Vec<u8> = vec![104u8, 0u8, 105u8, 0u8, 10u8, 0u8];
            (std_sys_Fs_write(&(p_u16l), &(u16l_raw)))?;
            let mut p_u16b: String = std_path_join(&(root), "u16b.txt");
            let mut u16b_raw: Vec<u8> = vec![0u8, 104u8, 0u8, 105u8, 0u8, 10u8];
            (std_sys_Fs_write(&(p_u16b), &(u16b_raw)))?;
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut o_lat: Options = (argv_opts(
                &([
                    "-E".to_owned(),
                    "iso_8859_1".to_owned(),
                    "café".to_owned(),
                    (p_lat).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_lat),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut h_lat: FileHit = (search_file(
                (p_lat).as_bytes(),
                &(o_lat),
                &((Engine_new(&(o_lat)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                (h_lat.matched
                    && (String::from_utf8_lossy(&((sink).as_slice())).into_owned() == "café\n"))
            );
            (sink).clear();
            let mut o_cp: Options = (argv_opts(
                &([
                    "-E".to_owned(),
                    "cp1252".to_owned(),
                    "€ “hi” –".to_owned(),
                    (p_cp).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_cp),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut h_cp: FileHit = (search_file(
                (p_cp).as_bytes(),
                &(o_cp),
                &((Engine_new(&(o_cp)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                (h_cp.matched
                    && (String::from_utf8_lossy(&((sink).as_slice())).into_owned()
                        == "€ “hi” –\n"))
            );
            (sink).clear();
            let mut o_u16: Options = (argv_opts(
                &([
                    "-E".to_owned(),
                    "utf-16".to_owned(),
                    "hi".to_owned(),
                    (p_u16l).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_u16),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut h_u16: FileHit = (search_file(
                (p_u16l).as_bytes(),
                &(o_u16),
                &((Engine_new(&(o_u16)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                (h_u16.matched
                    && (String::from_utf8_lossy(&((sink).as_slice())).into_owned() == "hi\n"))
            );
            (sink).clear();
            let mut o_u16b: Options = (argv_opts(
                &([
                    "-E".to_owned(),
                    "utf-16be".to_owned(),
                    "hi".to_owned(),
                    (p_u16b).to_owned(),
                ]),
            ))?;
            apply_output_defaults(
                &mut (o_u16b),
                OutputEnv {
                    stdout_tty: false,
                    single_file: true,
                    sole_stdin: false,
                },
            );
            let mut h_u16b: FileHit = (search_file(
                (p_u16b).as_bytes(),
                &(o_u16b),
                &((Engine_new(&(o_u16b)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                (h_u16b.matched
                    && (String::from_utf8_lossy(&((sink).as_slice())).into_owned() == "hi\n"))
            );
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1616
pub fn pipe_bytes_file(
    mut root: &str,
    mut name: &str,
    mut data: &Vec<u8>,
) -> Result<String, IoError> {
    Ok({
        let mut p: String = std_path_join(root, name);
        (std_sys_Fs_write(&(p), &(*data)))?;
        (p).to_owned()
    })
}

// apps/bgrep/binary_tests.blood:1623
pub fn pipe_spread_file(
    mut root: &str,
    mut name: &str,
    mut pre: &str,
    mut filler: usize,
    mut fill: u8,
    mut post: &str,
) -> Result<String, IoError> {
    Ok({
        let mut v: Vec<u8> = (pre).as_bytes().to_vec();
        for _i in 0..filler {
            (v).push(fill);
        }
        (v).push(0u8);
        let mut tail: Vec<u8> = (post).as_bytes().to_vec();
        (v).extend_from_slice(&((tail).as_slice()));
        (pipe_bytes_file(root, name, &(v)))?
    })
}

// apps/bgrep/binary_tests.blood:1632
/// p1: an explicit binary file with its NUL past the first block reports matches and the notice
#[test]
fn test_binary_tests_1632() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_p1_bin".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut late: String =
                (pipe_spread_file(&(root), "late.bin", "alpha\n", 70000usize, 121u8, "zzz\n"))?;
            let (h_late, o_late) =
                (t_search(&(late), &(["alpha".to_owned()]), PathOrigin::Explicit))?;
            assert!((h_late.matched && (h_late.matched_lines == 1)));
            assert!((o_late).contains("alpha"));
            assert!(
                (o_late).contains("binary file matches (found \"\\0\" byte around offset 70006)")
            );
            let mut early: String =
                (pipe_spread_file(&(root), "early.bin", "alpha\n", 0usize, 121u8, "zzz\n"))?;
            let (h_early, o_early) =
                (t_search(&(early), &(["alpha".to_owned()]), PathOrigin::Explicit))?;
            assert!(h_early.matched);
            assert!((o_early).contains("binary file matches (found \"\\0\" byte around offset 6)"));
            assert!(!((o_early).contains(":alpha")));
            let (h_c, o_c) = (t_search(
                &(late),
                &(["-c".to_owned(), "alpha".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_c.matched && ((o_c).trim()).ends_with(":1")));
            let (h_l, o_l) = (t_search(
                &(late),
                &(["-l".to_owned(), "alpha".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_l.matched && (o_l).contains("late.bin")));
            let (h_walk, o_walk) =
                (t_search(&(late), &(["alpha".to_owned()]), PathOrigin::Walked))?;
            assert!((h_walk.matched && (o_walk).contains(":alpha")));
            assert!((o_walk).contains("WARNING: stopped searching binary file after match"));
            assert!(!((o_walk).contains("binary file matches")));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1669
/// p1: a NUL-only tail past the first block still stops a walked file after its match
#[test]
fn test_binary_tests_1669() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_p1_tail".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p: String =
                (pipe_spread_file(&(root), "run.bin", "needle\n", 200000usize, 121u8, "tail\n"))?;
            let (h, o) = (t_search(&(p), &(["needle".to_owned()]), PathOrigin::Walked))?;
            assert!((h.matched && (o).contains(":needle")));
            assert!((o).contains("byte around offset 200007"));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1682
/// v0.1.4 P0-5: walked binary files search every complete line before the first NUL
#[test]
fn test_binary_tests_1682() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v014_bin".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_pre: String = (t_binary(&(root), "pre_nul.bin", "BM\n", 1, "xyz\n"))?;
            let (h_pre, out_pre) = (t_search(&(p_pre), &(["BM".to_owned()]), PathOrigin::Walked))?;
            assert!((h_pre.matched && (h_pre.matched_lines == 1)));
            assert!((out_pre).contains(":BM\n"));
            assert!((out_pre).contains("WARNING: stopped searching binary file after match (found \"\\0\" byte around offset 3)"));
            assert!(!((out_pre).contains("xyz")));
            let (h_l, out_l) = (t_search(
                &(p_pre),
                &(["-l".to_owned(), "BM".to_owned()]),
                PathOrigin::Walked,
            ))?;
            assert!((h_l.matched && (out_l == format!("{}\n", p_pre))));
            let (h_q, out_q) = (t_search(
                &(p_pre),
                &(["-q".to_owned(), "BM".to_owned()]),
                PathOrigin::Walked,
            ))?;
            assert!((h_q.matched && (out_q.len() == 0)));
            let (h_c, out_c) = (t_search(
                &(p_pre),
                &(["-c".to_owned(), "BM".to_owned()]),
                PathOrigin::Walked,
            ))?;
            assert!((!(h_c.matched) && (out_c.len() == 0)));
            let (h_cm, out_cm) = (t_search(
                &(p_pre),
                &(["--count-matches".to_owned(), "BM".to_owned()]),
                PathOrigin::Walked,
            ))?;
            assert!((!(h_cm.matched) && (out_cm.len() == 0)));
            let (h_j, out_j) = (t_search(
                &(p_pre),
                &(["--json".to_owned(), "BM".to_owned()]),
                PathOrigin::Walked,
            ))?;
            assert!(((h_j.matched && (h_j.matched_lines == 1)) && (h_j.matches == 1)));
            assert!((out_j).contains("\"bytes_searched\":3"));
            assert!((out_j).contains("\"binary_offset\":3"));
            assert!((out_j).contains("\"type\":\"match\""));
            let mut p_same: String = (t_binary(&(root), "same_line.bin", "BM", 1, "xyz\n"))?;
            let (h_same, out_same) =
                (t_search(&(p_same), &(["BM".to_owned()]), PathOrigin::Walked))?;
            assert!((!(h_same.matched) && (out_same.len() == 0)));
            let (h_same_j, out_same_j) = (t_search(
                &(p_same),
                &(["--json".to_owned(), "BM".to_owned()]),
                PathOrigin::Walked,
            ))?;
            assert!((!(h_same_j.matched) && !((out_same_j).contains("\"type\":\"match\""))));
            let mut p_spans: String =
                (t_binary(&(root), "spans.bin", "hello\nworld\n", 1, "tail\n"))?;
            let (h_world, out_world) =
                (t_search(&(p_spans), &(["world".to_owned()]), PathOrigin::Walked))?;
            assert!((h_world.matched && (out_world).contains(":world\n")));
            assert!((out_world).contains("byte around offset 12"));
            let (h_tail, out_tail) =
                (t_search(&(p_spans), &(["tail".to_owned()]), PathOrigin::Walked))?;
            assert!((!(h_tail.matched) && (out_tail.len() == 0)));
            let mut p_bmp: String = (t_binary(&(root), "plain.bmp", "BM\nx", 1, "yz\n"))?;
            let (h_bmp, out_bmp) = (t_search(&(p_bmp), &(["BM".to_owned()]), PathOrigin::Walked))?;
            assert!((h_bmp.matched && (out_bmp).contains(":BM\n")));
            assert!((out_bmp).contains("byte around offset 4"));
            let (h_v, out_v) = (t_search(
                &(p_pre),
                &(["-v".to_owned(), "BM".to_owned()]),
                PathOrigin::Walked,
            ))?;
            assert!((!(h_v.matched) && (out_v.len() == 0)));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1739
/// v0.1.4 P0-5: the parallel walker reports walked binary pre-NUL matches and `-l` paths
#[test]
fn test_binary_tests_1739() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v014_walk".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut _p: String = (t_binary(&(root), "pre.bin", "BM\n", 1, "xyz\n"))?;
            let mut _q: String = (t_binary(&(root), "same.bin", "BM", 1, "xyz\n"))?;
            let mut _t: String = (t_binary(&(root), "plain.txt", "no needle here\n", 0, ""))?;
            let (m_plain, out_plain) = (t_walk_hits(&(root), &(["BM".to_owned()])))?;
            assert!((m_plain && (out_plain).contains("pre.bin:BM")));
            assert!((out_plain).contains("WARNING: stopped searching binary file after match"));
            assert!(!((out_plain).contains("same.bin")));
            let (m_list, out_list) = (t_walk_hits(&(root), &(["-l".to_owned(), "BM".to_owned()])))?;
            assert!((m_list && (out_list).contains("pre.bin")));
            assert!(!((out_list).contains("same.bin")));
            let (m_json, out_json) =
                (t_walk_hits(&(root), &(["--json".to_owned(), "BM".to_owned()])))?;
            assert!((m_json && (out_json).contains("\"bytes_searched\":3")));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1761
/// v0.1.4 P1-11(2): an early NUL plus a long NUL run stops at the match chunk, not the file end
#[test]
fn test_binary_tests_1761() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v014_perf".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_tail: String = (t_binary(&(root), "tail.bin", "BM\n", 786433, ""))?;
            let (h_tail, out_tail) =
                (t_search(&(p_tail), &(["BM".to_owned()]), PathOrigin::Explicit))?;
            assert!(h_tail.matched);
            assert!(
                (out_tail).contains("binary file matches (found \"\\0\" byte around offset 3)")
            );
            assert!((h_tail.searched < 262144));
            let mut p_late: String = (t_binary(&(root), "late.bin", "", 786433, "NEEDLE\n"))?;
            let (h_late, out_late) =
                (t_search(&(p_late), &(["NEEDLE".to_owned()]), PathOrigin::Explicit))?;
            assert!((h_late.matched && (out_late).contains("binary file matches")));
            let (h_lc, out_lc) = (t_search(
                &(p_late),
                &(["-c".to_owned(), "NEEDLE".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!(((h_lc.matched && (h_lc.matched_lines == 1)) && (out_lc).ends_with(":1\n")));
            let (h_cm, out_cm) = (t_search(
                &(p_late),
                &(["--count-matches".to_owned(), "NEEDLE".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!(((h_cm.matched && (h_cm.matches == 1)) && (out_cm).ends_with(":1\n")));
            let (h_a, out_a) = (t_search(
                &(p_late),
                &(["-a".to_owned(), "NEEDLE".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_a.matched && (out_a).contains("NEEDLE")));
            let (h_v, out_v) = (t_search(
                &(p_late),
                &(["-v".to_owned(), "NEEDLE".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_v.matched && (out_v).contains("binary file matches")));
            let (h_j, out_j) = (t_search(
                &(p_tail),
                &(["--json".to_owned(), "BM".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_j.matched && (out_j).contains("\"binary_offset\":3")));
            assert!((out_j).contains("\"type\":\"match\""));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1796
/// v0.1.5 R1: --null-data splits records on NUL, keeps inner newlines, and never flags NUL binary
#[test]
fn test_binary_tests_1796() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_nd".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p: String = (t_binary_records(&(root), "n.dat", "foo\nbar", 1, "baz", 1))?;
            let (h_foo, out_foo) = (t_search(
                &(p),
                &(["--null-data".to_owned(), "-I".to_owned(), "foo".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_foo.matched && (h_foo.matched_lines == 1)));
            assert!(t_record(&(out_foo), "foo\nbar"));
            assert!(((out_foo).as_bytes()[(out_foo.len() - 1)] == 0u8));
            let (h_baz, out_baz) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "^baz$".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_baz.matched && t_record(&(out_baz), "baz")));
            assert!(((out_baz).as_bytes()[(out_baz.len() - 1)] == 0u8));
            let (h_bar, _out_bar) = (t_search(
                &(p),
                &(["--null-data".to_owned(), "-I".to_owned(), "^bar".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!(!(h_bar.matched));
            let (h_foobar, _out_foobar) = (t_search(
                &(p),
                &(["--null-data".to_owned(), "-I".to_owned(), "foo$".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!(!(h_foobar.matched));
            let (h_dot, out_dot) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "foo.bar".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((!(h_dot.matched) && (out_dot.len() == 0)));
            let (h_lit_nl, out_lit_nl) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "foo\nbar".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_lit_nl.matched && t_record(&(out_lit_nl), "foo\nbar")));
            let (h_sp, out_sp) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "foo\\s+bar".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_sp.matched && t_record(&(out_sp), "foo\nbar")));
            let (h_n0, out_n0) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-0".to_owned(),
                    "-H".to_owned(),
                    "foo".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_n0.matched && (out_n0.len() == (((p.len() + 1) + ("foo\nbar").len()) + 1))));
            assert!((out_n0).starts_with(&(p)));
            assert!(((out_n0).as_bytes()[p.len()] == 0u8));
            assert!((&(out_n0)[(p.len() + 1)..out_n0.len()]).starts_with("foo\nbar"));
            assert!(((out_n0).as_bytes()[(out_n0.len() - 1)] == 0u8));
            let (h_l, out_l) = (t_search(
                &(p),
                &(["--null-data".to_owned(), "-l".to_owned(), "foo".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_l.matched && (out_l.len() == (p.len() + 1))));
            assert!((out_l).starts_with(&(p)));
            assert!(((out_l).as_bytes()[(out_l.len() - 1)] == 0u8));
            let (h_c, out_c) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "foo".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_c.matched && t_record(&(out_c), "1")));
            assert!(((out_c).as_bytes()[(out_c.len() - 1)] == 0u8));
            assert!(!((out_c).contains("binary")));
            let mut p_ctx: String = (t_binary_records(&(root), "ctx.dat", "a", 1, "target", 1))?;
            let (h_ctx, out_ctx) = (t_search(
                &(p_ctx),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-A1".to_owned(),
                    "target".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_ctx.matched && t_record(&(out_ctx), "2:target")));
            assert!(((out_ctx).as_bytes()[(out_ctx.len() - 1)] == 0u8));
            let mut p_nl: String = (t_binary_records(&(root), "nl.dat", "x\ny", 1, "", 0))?;
            let (h_nl, out_nl) = (t_search(
                &(p_nl),
                &(["--null-data".to_owned(), "-I".to_owned(), "x\ny".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_nl.matched && t_record(&(out_nl), "x\ny")));
            assert!(((out_nl).as_bytes()[(out_nl.len() - 1)] == 0u8));
            let mut p_bin: String =
                (t_binary_records(&(root), "bin.dat", "hello", 1, "needle", 1))?;
            let (h_plain, out_plain) =
                (t_search(&(p_bin), &(["needle".to_owned()]), PathOrigin::Explicit))?;
            assert!((h_plain.matched && (out_plain).contains("binary file matches")));
            let (h_nd, out_nd) = (t_search(
                &(p_bin),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "needle".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_nd.matched && t_record(&(out_nd), "needle")));
            assert!(((out_nd).as_bytes()[(out_nd.len() - 1)] == 0u8));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1870
/// v0.1.5 R1: --null-data also governs walked files
#[test]
fn test_binary_tests_1870() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_nd_walk".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_w: String =
                (t_binary_records(&(root), "a.dat", "needle\nsecond", 1, "other", 1))?;
            let (m, out) =
                (t_walk_hits(&(root), &(["--null-data".to_owned(), "needle".to_owned()])))?;
            assert!(m);
            assert!(t_record(&(out), &(format!("{}:needle\nsecond", p_w))));
            assert!(((out).as_bytes()[(out.len() - 1)] == 0u8));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1882
/// v0.1.5 R1: --null-data reads a walked file past WALKED_WHOLE_MAX as one record
#[test]
fn test_binary_tests_1882() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_nd_big".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut pad: String = flags_repeat("x", 300_000usize);
            let mut rec: String = format!("pad{}\nneedle\nsecond", pad);
            let mut p: String = (t_binary_records(&(root), "big.dat", &(rec), 1, "", 0))?;
            assert!((rec.len() > 262144usize));
            let (m, out) =
                (t_walk_hits(&(root), &(["--null-data".to_owned(), "needle".to_owned()])))?;
            assert!(m);
            assert!((out.len() == (((p.len() + 1) + rec.len()) + 1)));
            assert!((out).starts_with(&(format!("{}:", p))));
            assert!((&(out)[(p.len() + 1)..out.len()]).starts_with(&(rec)));
            assert!(((out).as_bytes()[(out.len() - 1)] == 0u8));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1901
/// v0.1.5 R1: -a/--binary are last-flag-wins, and the ignore flags parse into Opts
#[test]
fn test_binary_tests_1901() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_ab".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut o_ab: Options = (t_opts(
                &([
                    "-a".to_owned(),
                    "--binary".to_owned(),
                    "needle".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!((o_ab.binary && !(o_ab.text)));
            let mut o_ba: Options = (t_opts(
                &([
                    "--binary".to_owned(),
                    "-a".to_owned(),
                    "needle".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!((o_ba.text && !(o_ba.binary)));
            let mut o_uuu_a: Options = (t_opts(
                &([
                    "-uuu".to_owned(),
                    "-a".to_owned(),
                    "needle".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!((o_uuu_a.text && !(o_uuu_a.binary)));
            let mut o_a_uuu: Options = (t_opts(
                &([
                    "-a".to_owned(),
                    "-uuu".to_owned(),
                    "needle".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!((o_a_uuu.binary && !(o_a_uuu.text)));
            let mut p: String = (t_binary_records(&(root), "bin.dat", "hello", 1, "needle", 1))?;
            let (h_ab, out_ab) = (t_search(
                &(p),
                &(["-a".to_owned(), "--binary".to_owned(), "needle".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_ab.matched && (out_ab).contains("binary file matches")));
            let (h_ba, out_ba) = (t_search(
                &(p),
                &(["--binary".to_owned(), "-a".to_owned(), "needle".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_ba.matched && (out_ba).contains("needle")));
            assert!(!((out_ba).contains("binary file matches")));
            let mut o_ig: Options = (t_opts(
                &([
                    "--no-ignore-dot".to_owned(),
                    "--no-ignore-global".to_owned(),
                    "--no-ignore-exclude".to_owned(),
                    "--no-ignore-files".to_owned(),
                    "--ignore-file-case-insensitive".to_owned(),
                    "--one-file-system".to_owned(),
                    "--require-git".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!(((o_ig.no_ignore_dot && o_ig.no_ignore_global) && o_ig.no_ignore_exclude));
            assert!(
                ((o_ig.no_ignore_files && o_ig.ignore_file_case_insensitive)
                    && o_ig.one_file_system)
            );
            assert!(!(o_ig.no_require_git));
            let mut o_nrg: Options = (t_opts(
                &([
                    "--require-git".to_owned(),
                    "--no-require-git".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!(o_nrg.no_require_git);
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1933
/// v0.1.5 R1 r3: --null-data starts a fresh context window per file and NUL-ends the gap
#[test]
fn test_binary_tests_1933() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_nd_files".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut f1: String = (t_binary_records(&(root), "f1.dat", "a\nx", 1, "b ny", 1))?;
            let mut f2: String = (t_binary_records(&(root), "f2.dat", "c\nx", 1, "d\ny", 1))?;
            let (m, out) = (flags_search_seq(
                &(vec![(f1).to_owned(), (f2).to_owned()]),
                &(vec![
                    "--null-data".to_owned(),
                    "-C".to_owned(),
                    "1".to_owned(),
                    "-I".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!(m);
            assert!(
                (out == join_records(
                    &([
                        "a\nx".to_owned(),
                        "b ny".to_owned(),
                        "--".to_owned(),
                        "c\nx".to_owned(),
                        "d\ny".to_owned()
                    ]),
                    0u8
                ))
            );
            let (mh, out_h) = (flags_search_seq(
                &(vec![(f1).to_owned(), (f2).to_owned()]),
                &(vec![
                    "--null-data".to_owned(),
                    "--heading".to_owned(),
                    "-H".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!(mh);
            assert!(
                (out_h
                    == join_records(
                        &([
                            f1.to_owned(),
                            "a\nx".to_owned(),
                            "".to_owned(),
                            f2.to_owned(),
                            "c\nx".to_owned()
                        ]),
                        0u8
                    ))
            );
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1953
/// v0.1.5 R1 r3: an inter-file gap is a record terminator under --null-data
#[test]
fn test_binary_tests_1953() -> Result<(), TestError> {
    let mut o: Options = (t_opts(
        &([
            "--null-data".to_owned(),
            "-C".to_owned(),
            "1".to_owned(),
            "x".to_owned(),
        ]),
    ))?;
    let mut b: Bytes = Vec::<u8>::new();
    assert!((push_group_sep_if_needed(&mut (b), &(o)) == 3));
    assert!(
        (((((b).len() == 3) && (((b).as_slice())[0] == 45u8)) && (((b).as_slice())[1] == 45u8))
            && (((b).as_slice())[2] == 0u8))
    );
    let mut oh: Options = (t_opts(
        &([
            "--null-data".to_owned(),
            "--heading".to_owned(),
            "x".to_owned(),
        ]),
    ))?;
    (b).clear();
    assert!(((push_group_sep_if_needed(&mut (b), &(oh)) == 1) && (((b).as_slice())[0] == 0u8)));
    let mut o_n: Options = (t_opts(&(["-C".to_owned(), "1".to_owned(), "x".to_owned()])))?;
    (b).clear();
    assert!(((push_group_sep_if_needed(&mut (b), &(o_n)) == 3) && (((b).as_slice())[2] == NL)));
    Ok(())
}

// apps/bgrep/binary_tests.blood:1967
/// v0.1.5 R1 r3: --no-unicode reaches PCRE2, the fold needles, and --null-data alike
#[test]
fn test_binary_tests_1967() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_uni2".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_cafe: String = (t_text(&(root), "cafe.txt", "café\n"))?;
            let (h_p, out_p) = (t_search(
                &(p_cafe),
                &([
                    "-I".to_owned(),
                    "-P".to_owned(),
                    "--no-unicode".to_owned(),
                    "-o".to_owned(),
                    "\\w+".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_p.matched && (out_p == "caf\n")));
            let mut p_sk: String = (t_text(&(root), "sk.txt", "ſſ\n"))?;
            let (h_alias, out_alias) = (t_search(
                &(p_sk),
                &([
                    "-I".to_owned(),
                    "-P".to_owned(),
                    "--no-pcre2-unicode".to_owned(),
                    "-i".to_owned(),
                    "s+".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((!(h_alias.matched) && (out_alias.len() == 0)));
            let (h_uni, out_uni) = (t_search(
                &(p_sk),
                &([
                    "-I".to_owned(),
                    "-P".to_owned(),
                    "-i".to_owned(),
                    "s+".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_uni.matched && (out_uni == "ſſ\n")));
            let mut p_nul: String = (t_binary_records(&(root), "sk.dat", "ſſ", 1, "", 0))?;
            let (h_nd, out_nd) = (t_search(
                &(p_nul),
                &([
                    "--null-data".to_owned(),
                    "--no-unicode".to_owned(),
                    "-i".to_owned(),
                    "-F".to_owned(),
                    "ss".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((!(h_nd.matched) && (out_nd.len() == 0)));
            let (h_ndu, out_ndu) = (t_search(
                &(p_nul),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-i".to_owned(),
                    "-F".to_owned(),
                    "ss".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_ndu.matched && t_record(&(out_ndu), "ſſ")));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:1994
/// P3: --null-data anchors the whole NUL record, not its inner newlines
#[test]
fn test_binary_tests_1994() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String = (t_fresh("b2_bgrep_jf_nulrec"))?;
            defer!(t_cleanup(&(root)));
            let mut p: String = t_host_join(&(root), "n.dat");
            let mut bytes: Vec<u8> = ("aaa\nbbb").as_bytes().to_vec();
            (bytes).push(0u8);
            (std_sys_Fs_write(&(p), &(bytes)))?;
            let (h_b, _ob) = (config_search(
                &(p),
                &(vec!["--null-data".to_owned(), "-I".to_owned(), "^bbb".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!(!(h_b.matched));
            let (h_a, _oa) = (config_search(
                &(p),
                &(vec!["--null-data".to_owned(), "-I".to_owned(), "aaa$".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!(!(h_a.matched));
            let (h_x, _ox) = (config_search(
                &(p),
                &(vec![
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-x".to_owned(),
                    "aaa".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(!(h_x.matched));
            let (h_s, out_s) = (config_search(
                &(p),
                &(vec!["--null-data".to_owned(), "-I".to_owned(), "^aaa".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_s.matched && t_record(&(out_s), "aaa\nbbb")));
            let (h_e, out_e) = (config_search(
                &(p),
                &(vec!["--null-data".to_owned(), "-I".to_owned(), "bbb$".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_e.matched && t_record(&(out_e), "aaa\nbbb")));
            let (h_w, out_w) = (config_search(
                &(p),
                &(vec![
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-x".to_owned(),
                    "aaa\nbbb".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_w.matched && t_record(&(out_w), "aaa\nbbb")));
            let (h_o, out_o) = (config_search(
                &(p),
                &(vec![
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-o".to_owned(),
                    "-N".to_owned(),
                    "bbb$".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_o.matched && t_record(&(out_o), "bbb")));
            let (h_u, out_u) = (config_search(
                &(p),
                &(vec![
                    "--null-data".to_owned(),
                    "-U".to_owned(),
                    "-I".to_owned(),
                    "^bbb".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_u.matched && t_record(&(out_u), "aaa\nbbb")));
            let (h_d, out_d) = (config_search(
                &(p),
                &(vec![
                    "--null-data".to_owned(),
                    "-U".to_owned(),
                    "--multiline-dotall".to_owned(),
                    "-I".to_owned(),
                    "aaa.bbb".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_d.matched && t_record(&(out_d), "aaa\nbbb")));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2030
pub fn flags_bin(
    mut root: &str,
    mut name: &str,
    mut pre: &str,
    mut post: &str,
) -> Result<String, IoError> {
    Ok({ (t_binary(root, name, pre, 1, post))? })
}

// apps/bgrep/binary_tests.blood:2034
pub fn flags_walk(mut root: &str, mut args: &[String]) -> Result<(bool, String, Totals), Many> {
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
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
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
            totals,
        )
    })
}

// apps/bgrep/binary_tests.blood:2045
pub fn flags_big_file(mut root: &str) -> Result<String, IoError> {
    Ok({
        let mut p: String = t_host_join(root, "big.txt");
        let mut s: String = "".to_owned();
        let mut i: usize = 0;
        while (s.len() < 430_000) {
            if ((i % 37) == 0) {
                (s).push_str("MATCH ");
            };
            let mut j: usize = 0;
            while (j < 48) {
                (s).push_str("x");
                j = (j + 1);
            }
            (s).push_str("\n");
            i = (i + 1);
        }
        (std_sys_Fs_write(&(p), &((s).as_bytes().to_vec())))?;
        (p).to_owned()
    })
}

// apps/bgrep/binary_tests.blood:2060
/// v0.1.5: -v reports the pre-NUL line of a walked binary, and --binary and -v --json keep rg parity
#[test]
fn test_binary_tests_2060() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_inv".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p: String = (flags_bin(&(root), "p.bmp", "BM\n", "xyz\n"))?;
            let (h_e, out_e) = (t_search(
                &(p),
                &(["-v".to_owned(), "needle".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!(h_e.matched);
            assert!((out_e).contains("binary file matches"));
            let (matched_w, out_w, _tm) =
                (flags_walk(&(root), &(["-v".to_owned(), "needle".to_owned()])))?;
            assert!(matched_w);
            assert!((out_w).contains(":BM\n"));
            assert!((out_w).contains("WARNING: stopped searching binary file after match"));
            assert!(!((out_w).contains("xyz")));
            let (h_b, out_b) = (t_search(
                &(p),
                &(["--binary".to_owned(), "-v".to_owned(), "needle".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_b.matched && (out_b).contains("binary file matches")));
            let (h_j, out_j) = (t_search(
                &(p),
                &(["-v".to_owned(), "--json".to_owned(), "needle".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_j.matched && (h_j.matched_lines == 2)));
            assert!((h_j.searched == 3));
            assert!((out_j).contains("\"line_number\":1"));
            assert!((out_j).contains("\"line_number\":2"));
            assert!((out_j).contains("\\u0000xyz\\n"));
            assert!((out_j).contains("\"bytes_searched\":3"));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2089
/// v0.1.5: --stats and --json bytes_searched count the pre-NUL prefix of an abandoned binary
#[test]
fn test_binary_tests_2089() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_stats".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut text: String = t_host_join(&(root), "t.txt");
            (std_sys_Fs_write(&(text), &(("0123456789ab").as_bytes().to_vec())))?;
            let mut bin: String = (flags_bin(&(root), "p.bmp", "BM\n", "xyz\n"))?;
            let (ht, _txt) = (t_search(
                &(text),
                &(["--stats".to_owned(), "zzz".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((ht.searched == 12));
            let (hb, _bin) = (t_search(
                &(bin),
                &(["--stats".to_owned(), "zzz".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((hb.searched == 3));
            let (hj, _jbin) = (t_search(
                &(bin),
                &(["--json".to_owned(), "zzz".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((hj.searched == 3));
            let (wm, wout, wt) =
                (flags_walk(&(root), &(["--stats".to_owned(), "zzz".to_owned()])))?;
            assert!((!(wm) && (wout.len() == 0)));
            assert!((((wt.searches == 2) && (wt.bytes == 15)) && (wt.matched_files == 0)));
            let (vm, vout, vt) = (flags_walk(
                &(root),
                &(["-v".to_owned(), "--stats".to_owned(), "zzz".to_owned()]),
            ))?;
            assert!((vm && (vout).contains(":BM\n")));
            assert!((((vt.searches == 2) && (vt.bytes == 15)) && (vt.matched_files == 2)));
            let (pm, pout, pt) = (flags_walk(
                &(root),
                &(["-v".to_owned(), "--stats".to_owned(), "BM".to_owned()]),
            ))?;
            assert!((pm && !((pout).contains(":BM\n"))));
            assert!((((pt.searches == 2) && (pt.bytes == 15)) && (pt.matched_files == 1)));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2122
/// v0.1.5: JSON line numbers count only newlines in NUL-bearing files
#[test]
fn test_binary_tests_2122() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v015_nul".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p: String = t_host_join(&(root), "n");
            let mut v: Vec<u8> = ("aa").as_bytes().to_vec();
            (v).push(0u8);
            (v).extend_from_slice(&(("bb\ncc needle").as_bytes().to_vec()));
            (v).push(0u8);
            (v).extend_from_slice(&(("dd\nee needle\n").as_bytes().to_vec()));
            (std_sys_Fs_write(&(p), &(v)))?;
            let (h, out) = (t_search(
                &(p),
                &(["--json".to_owned(), "needle".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!(((h.matched && (h.matched_lines == 2)) && (h.searched == 2)));
            assert!((out).contains("\"line_number\":2"));
            assert!((out).contains("\"line_number\":3"));
            assert!(!((out).contains("\"line_number\":5")));
            assert!((out).contains("cc needle\\u0000dd\\n"));
            assert!((out).contains("\"bytes_searched\":2"));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2144
/// P1-7: --files prints an explicit non-regular operand (/dev/null and a FIFO)
#[test]
fn test_binary_tests_2144() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,W15Env,std.tasks.Tasks.Deterministic,std.sys.Stdio.Capture,std.sys.Clock.Live",
        );
        {
            if std_os_windows() {
                return Ok(());
            };
            let mut present: bool = (std_sys_Fs_exists("/dev/null"))?;
            assert!(present);
            let mut r_dev: RunResult = (run_with_args(
                &([
                    "--no-config".to_owned(),
                    "--files".to_owned(),
                    "/dev/null".to_owned(),
                ]),
                &(vec![]),
            ))?;
            assert!((r_dev.matched && !(r_dev.had_error)));
            let mut root: String = (t_fresh("b2_bgrep_p17_fifo"))?;
            defer!(t_cleanup(&(root)));
            let mut fifo: String = std_path_join(&(root), "pipe");
            assert!(t_mkfifo(&(fifo)));
            let mut r_fifo: RunResult = (run_with_args(
                &([
                    "--no-config".to_owned(),
                    "--files".to_owned(),
                    (fifo).to_owned(),
                ]),
                &(vec![]),
            ))?;
            assert!((r_fifo.matched && !(r_fifo.had_error)));
            let mut r_dir: RunResult = (run_with_args(
                &([
                    "--no-config".to_owned(),
                    "--files".to_owned(),
                    (root).to_owned(),
                ]),
                &(vec![]),
            ))?;
            assert!((!(r_dir.matched) && !(r_dir.had_error)));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2168
/// P1-7: walk.RawWalk yields an explicit /dev/null operand instead of skipping it
#[test]
fn test_binary_tests_2168() -> Result<(), TestError> {
    if std_os_windows() {
        return Ok(());
    };
    {
        let _layers = layer("walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc");
        {
            let mut present: bool = (std_sys_Fs_exists("/dev/null"))?;
            assert!(present);
            let mut w: walk_RawWalk =
                walk_RawWalk_new(&(walk_RawOptions_from_strs(&(vec!["/dev/null".to_owned()]))));
            match walk_RawWalk_next(&mut (w)) {
                Some(e) => {
                    assert!(
                        (((e.rel).len() == 0usize)
                            && std_bytes_eq(&((e.name).as_slice()), b"null"))
                    );
                    assert!(!(matches!(e.kind, std_sys_FileKind::Dir)));
                }
                None => {
                    assert!(false)
                }
            };
            assert!(matches!(walk_RawWalk_next(&mut (w)), None));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2185
/// v0.1.6: empty --null-data records are lines and match empty patterns
#[test]
fn test_binary_tests_2185() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v016_nd".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p: String = (t_nuls(&(root), "f3", 3))?;
            let (h_c, out_c) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_c.matched && t_record(&(out_c), "3")));
            let (h_e, out_e) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "^$".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_e.matched && t_record(&(out_e), "3")));
            let (h_cm, out_cm) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "--count-matches".to_owned(),
                    "".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_cm.matched && t_record(&(out_cm), "3")));
            let (h_x, out_x) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-x".to_owned(),
                    "".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_x.matched && stream_nul_records(&(out_x), 3)));
            let (h_p, out_p) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "--passthru".to_owned(),
                    "".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_p.matched && stream_nul_records(&(out_p), 3)));
            let (h_o, out_o) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-o".to_owned(),
                    "".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_o.matched && stream_nul_records(&(out_o), 3)));
            let (h_v, out_v) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-v".to_owned(),
                    "".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((!(h_v.matched) && (out_v.len() == 0)));
            let (h_l, out_l) = (t_search(
                &(p),
                &(["--null-data".to_owned(), "-l".to_owned(), "".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!(
                ((h_l.matched && (out_l.len() == (p.len() + 1)))
                    && ((out_l).as_bytes()[(out_l.len() - 1)] == 0u8))
            );
            let (h_q, out_q) = (t_search(
                &(p),
                &(["--null-data".to_owned(), "-q".to_owned(), "".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_q.matched && (out_q.len() == 0)));
            let (h_fw, out_fw) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "--files-without-match".to_owned(),
                    "".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((!(h_fw.matched) && (out_fw.len() == 0)));
            let (h_a, out_a) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "a".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((!(h_a.matched) && (out_a.len() == 0)));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2223
/// v0.1.6: --null-data transcodes -E and BOM before NUL splitting
#[test]
fn test_binary_tests_2223() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v016_u16".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut le: String = (stream_utf16(
                &(root),
                "le16",
                &(["foo".to_owned(), "bar".to_owned()]),
                false,
                false,
            ))?;
            let mut be: String = (stream_utf16(
                &(root),
                "be16",
                &(["foo".to_owned(), "bar".to_owned()]),
                true,
                false,
            ))?;
            let mut bom_le: String = (stream_utf16(
                &(root),
                "bomle",
                &(["foo".to_owned(), "bar".to_owned()]),
                false,
                true,
            ))?;
            let mut bom_be: String = (stream_utf16(
                &(root),
                "bombe",
                &(["foo".to_owned(), "bar".to_owned()]),
                true,
                true,
            ))?;
            for path in ([
                (le).to_owned(),
                (be).to_owned(),
                (bom_le).to_owned(),
                (bom_be).to_owned(),
            ])
            .iter()
            .cloned()
            {
                let mut enc: String = if ((path == be) || (path == bom_be)) {
                    "utf-16be".to_owned()
                } else {
                    "utf-16le".to_owned()
                };
                let (h_c, out_c) = (t_search(
                    &(path),
                    &([
                        "--null-data".to_owned(),
                        "-E".to_owned(),
                        enc.to_owned(),
                        "-I".to_owned(),
                        "-c".to_owned(),
                        "foo".to_owned(),
                    ]),
                    PathOrigin::Explicit,
                ))?;
                assert!((h_c.matched && t_record(&(out_c), "1")));
            }
            let (h_b, out_b) = (t_search(
                &(bom_le),
                &(["--null-data".to_owned(), "-I".to_owned(), "foo".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_b.matched && t_record(&(out_b), "foo")));
            let (h_r, out_r) = (t_search(
                &(le),
                &([
                    "--null-data".to_owned(),
                    "-E".to_owned(),
                    "utf-16le".to_owned(),
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "^bar$".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_r.matched && t_record(&(out_r), "1")));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2246
/// v0.1.6: --crlf/--null-data and the Unicode flags obey last-flag-wins
#[test]
fn test_binary_tests_2246() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v016_lw".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut o_nc: Options = (t_opts(
                &([
                    "--null-data".to_owned(),
                    "--crlf".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!((o_nc.crlf && !(o_nc.null_data)));
            let mut o_cn: Options = (t_opts(
                &([
                    "--crlf".to_owned(),
                    "--null-data".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!((o_cn.null_data && !(o_cn.crlf)));
            let mut ab: String = (stream_raw(&(root), "ab", b"a\x00b\x00"))?;
            let (h_nc, out_nc) = (t_search(
                &(ab),
                &([
                    "--null-data".to_owned(),
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "a".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_nc.matched && (out_nc == "1\r\n")));
            let (h_cn, out_cn) = (t_search(
                &(ab),
                &([
                    "--crlf".to_owned(),
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "a".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_cn.matched && t_record(&(out_cn), "1")));
            let mut o_nu: Options = (t_opts(
                &([
                    "--no-unicode".to_owned(),
                    "--unicode".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!(!(o_nu.no_unicode));
            let mut o_un: Options = (t_opts(
                &([
                    "--unicode".to_owned(),
                    "--no-unicode".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!(o_un.no_unicode);
            let mut o_np: Options = (t_opts(
                &([
                    "--no-unicode".to_owned(),
                    "--pcre2-unicode".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!(!(o_np.no_unicode));
            let mut o_pn: Options = (t_opts(
                &([
                    "--pcre2-unicode".to_owned(),
                    "--no-unicode".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!(o_pn.no_unicode);
            let mut o_alias: Options = (t_opts(
                &([
                    "--no-unicode".to_owned(),
                    "--no-pcre2-unicode".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            assert!(o_alias.no_unicode);
            let mut o_alias2: Options =
                (t_opts(&(["--no-pcre2-unicode".to_owned(), "x".to_owned()])))?;
            assert!(o_alias2.no_unicode);
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2279
/// v0.1.6: a literal NUL under --null-data is refused, a mixed class is not
#[test]
fn test_binary_tests_2279() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            assert!(
                (stream_engine_refuses(&(vec!["--null-data".to_owned(), "\\x00".to_owned()])))?
            );
            assert!(
                (stream_engine_refuses(&(vec!["--null-data".to_owned(), "a\\x00b".to_owned()])))?
            );
            assert!(
                (stream_engine_refuses(&(vec!["--null-data".to_owned(), "[\\x00]".to_owned()])))?
            );
            assert!(
                !((stream_engine_refuses(
                    &(vec!["--null-data".to_owned(), "[a\\x00]".to_owned()])
                ))?)
            );
            assert!(
                !((stream_engine_refuses(
                    &(vec!["--null-data".to_owned(), "[\\x00-\\x01]".to_owned()])
                ))?)
            );
            assert!(!((stream_engine_refuses(&(vec!["\\x00".to_owned()])))?));
            assert!(
                !((stream_engine_refuses(
                    &(vec![
                        "--null-data".to_owned(),
                        "-P".to_owned(),
                        "\\x00".to_owned()
                    ])
                ))?)
            );
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2293
/// v0.1.6 R2: byte-mode -w, literal-NUL routing and one-byte empty steps
#[test]
fn test_binary_tests_2293() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v016_r2".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut ff: String = (stream_raw(&(root), "ff", b"\xff\n"))?;
            let mut eacute: String = (t_text(&(root), "eacute", "é\n"))?;
            let (h_wff, out_wff) = (t_search(
                &(ff),
                &([
                    "--no-unicode".to_owned(),
                    "-a".to_owned(),
                    "-I".to_owned(),
                    "-w".to_owned(),
                    "--count-matches".to_owned(),
                    "\\xff".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_wff.matched && (out_wff == "1\n")));
            let (h_wd, out_wd) = (t_search(
                &(ff),
                &([
                    "--no-unicode".to_owned(),
                    "-a".to_owned(),
                    "-I".to_owned(),
                    "-w".to_owned(),
                    "--count-matches".to_owned(),
                    ".".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_wd.matched && (out_wd == "1\n")));
            assert!(
                (stream_engine_refuses(
                    &(vec![
                        "--null-data".to_owned(),
                        "--no-unicode".to_owned(),
                        "-w".to_owned(),
                        "\\x00".to_owned()
                    ])
                ))?
            );
            assert!(
                (stream_engine_refuses(&(vec!["--null-data".to_owned(), "\\x00".to_owned()])))?
            );
            assert!(
                !((stream_engine_refuses(
                    &(vec![
                        "--null-data".to_owned(),
                        "--auto-hybrid-regex".to_owned(),
                        "\\x00".to_owned()
                    ])
                ))?)
            );
            assert!(
                (stream_engine_refuses(
                    &(vec!["--no-unicode".to_owned(), "[é]".to_owned(), "x".to_owned()])
                ))?
            );
            let (h_e, out_e) = (t_search(
                &(eacute),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "--count-matches".to_owned(),
                    "".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_e.matched && (out_e == "3\n")));
            let (h_a, out_a) = (t_search(
                &(eacute),
                &([
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "--count-matches".to_owned(),
                    "a*".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_a.matched && (out_a == "3\n")));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2323
/// v0.1.6 R3e: --null-data byte-mode empty matches step one byte
#[test]
fn test_binary_tests_2323() -> Result<(), TestError> {
    {
        let _layers =
            layer("std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v016_r3e".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut enul: String = (t_text(&(root), "enul", "é\x00"))?;
            let (h_nul, out_nul) = (t_search(
                &(enul),
                &([
                    "--null-data".to_owned(),
                    "--no-unicode".to_owned(),
                    "-I".to_owned(),
                    "--count-matches".to_owned(),
                    "".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_nul.matched && t_record(&(out_nul), "3")));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2335
/// P0: --null-data streams records across READ_BLOCK with exact numbers, offsets, and counts
#[test]
fn test_binary_tests_2335() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String = (t_fresh("b2_bgrep_v016_nd_stream"))?;
            defer!(t_cleanup(&(root)));
            let mut p: String = (stream_null_fixture(&(root), "stream.dat"))?;
            let mut st = (std_sys_Fs_stat(&(p)))?;
            assert!((st.len == 135594usize));
            let (h_n, o_n) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "hit".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_n.matched && (h_n.matched_lines == 3)));
            assert!(
                (o_n == join_records(
                    &([
                        "4:hit one".to_owned(),
                        "6:hit two".to_owned(),
                        "8:hit three".to_owned()
                    ]),
                    0u8
                ))
            );
            let (h_c, o_c) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-c".to_owned(),
                    "hit".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_c.matched && (h_c.matched_lines == 3)));
            assert!((o_c == join_records(&(["3".to_owned()]), 0u8)));
            let (h_o, o_o) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-o".to_owned(),
                    "hit".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_o.matched && (h_o.matched_lines == 3)));
            assert!(
                (o_o == join_records(
                    &(["hit".to_owned(), "hit".to_owned(), "hit".to_owned()]),
                    0u8
                ))
            );
            let (h_b, o_b) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-b".to_owned(),
                    "hit".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(h_b.matched);
            assert!(
                (o_b == join_records(
                    &([
                        "4:135538:hit one".to_owned(),
                        "6:135551:hit two".to_owned(),
                        "8:135578:hit three".to_owned()
                    ]),
                    0u8
                ))
            );
            let (h_ob, o_ob) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-b".to_owned(),
                    "-o".to_owned(),
                    "hit".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(h_ob.matched);
            assert!(
                (o_ob
                    == join_records(
                        &([
                            "4:135538:hit".to_owned(),
                            "6:135551:hit".to_owned(),
                            "8:135578:hit".to_owned()
                        ]),
                        0u8
                    ))
            );
            let (h_m, o_m) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-m".to_owned(),
                    "2".to_owned(),
                    "hit".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_m.matched && (h_m.matched_lines == 2)));
            assert!(
                (o_m == join_records(&(["4:hit one".to_owned(), "6:hit two".to_owned()]), 0u8))
            );
            let (h_a, o_a) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-A".to_owned(),
                    "1".to_owned(),
                    "hit".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_a.matched && (h_a.matched_lines == 3)));
            assert!(
                (o_a == join_records(
                    &([
                        "4:hit one".to_owned(),
                        "5-beta".to_owned(),
                        "6:hit two".to_owned(),
                        "7-gamma\nwith newline".to_owned(),
                        "8:hit three".to_owned(),
                        "9-omega".to_owned()
                    ]),
                    0u8
                ))
            );
            let (h_bb, o_bb) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-B".to_owned(),
                    "1".to_owned(),
                    "hit".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h_bb.matched && (h_bb.matched_lines == 3)));
            assert!(
                (o_bb
                    == join_records(
                        &([
                            "3-alpha".to_owned(),
                            "4:hit one".to_owned(),
                            "5-beta".to_owned(),
                            "6:hit two".to_owned(),
                            "7-gamma\nwith newline".to_owned(),
                            "8:hit three".to_owned()
                        ]),
                        0u8
                    ))
            );
            let (h_j, o_j) = (t_search(
                &(p),
                &([
                    "--null-data".to_owned(),
                    "--json".to_owned(),
                    "hit".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!(((h_j.matched && (h_j.matched_lines == 3)) && (h_j.matches == 3)));
            assert!((o_j).contains("\"text\":\"hit one\\u0000\""));
            assert!((o_j).contains("\"line_number\":4,\"absolute_offset\":135538,\"submatches\":[{\"match\":{\"text\":\"hit\"},\"start\":0,\"end\":3}]"));
            assert!((o_j).contains("\"line_number\":8,\"absolute_offset\":135578"));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2384
/// P0: --null-data walks the same record fixture at 1 and 2 workers
#[test]
fn test_binary_tests_2384() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String = (t_fresh("b2_bgrep_v016_nd_walk"))?;
            defer!(t_cleanup(&(root)));
            let mut _p: String = (stream_null_fixture(&(root), "data.dat"))?;
            (std_sys_Fs_make_dir_all(&(t_host_join(&(root), "sub"))))?;
            let mut want: String = join_records(
                &([
                    "4:hit one".to_owned(),
                    "6:hit two".to_owned(),
                    "8:hit three".to_owned(),
                ]),
                0u8,
            );
            let (m1, e1, o1) = (t_parallel_walk(
                &((root).to_owned()),
                &((t_opts(
                    &([
                        "--null-data".to_owned(),
                        "-I".to_owned(),
                        "-n".to_owned(),
                        "hit".to_owned(),
                    ]),
                ))?),
                1usize,
            ))?;
            assert!(((m1 && !(e1)) && (o1 == want)));
            let (m2, e2, o2) = (t_parallel_walk(
                &((root).to_owned()),
                &((t_opts(
                    &([
                        "--null-data".to_owned(),
                        "-I".to_owned(),
                        "-n".to_owned(),
                        "hit".to_owned(),
                    ]),
                ))?),
                2usize,
            ))?;
            assert!(((m2 && !(e2)) && (o2 == want)));
            let (c1, ce1, co1) = (t_parallel_walk(
                &((root).to_owned()),
                &((t_opts(
                    &([
                        "--null-data".to_owned(),
                        "-I".to_owned(),
                        "-c".to_owned(),
                        "hit".to_owned(),
                    ]),
                ))?),
                1usize,
            ))?;
            assert!(((c1 && !(ce1)) && (co1 == join_records(&(["3".to_owned()]), 0u8))));
            let (c2, ce2, co2) = (t_parallel_walk(
                &(root),
                &((t_opts(
                    &([
                        "--null-data".to_owned(),
                        "-I".to_owned(),
                        "-c".to_owned(),
                        "hit".to_owned(),
                    ]),
                ))?),
                2usize,
            ))?;
            assert!(((c2 && !(ce2)) && (co2 == join_records(&(["3".to_owned()]), 0u8))));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2405
/// P1: --json streams a NUL-padded 5k line with exact escapes and spans
#[test]
fn test_binary_tests_2405() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let mut pad: Vec<u8> = vec![0u8; 5000];
            let mut hitv: Vec<u8> = ("hit\n").as_bytes().to_vec();
            (pad).extend_from_slice(&((hitv).as_slice()));
            let mut data: &[u8] = (pad).as_slice();
            let mut o: Options = (t_opts(
                &([
                    "-a".to_owned(),
                    "--json".to_owned(),
                    "-o".to_owned(),
                    "hit".to_owned(),
                ]),
            ))?;
            let mut e: Engine = (Engine_new(&(o)))?;
            let mut shape: Shape = file_shape(&(o));
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut h: FileHit = (search_slice(
                ("a.txt").as_bytes(),
                &(o),
                &(e),
                false,
                data,
                BinaryCheck::Checked,
                &mut (sink),
                &mut (ctx),
                &(make_paint(("a.txt").as_bytes(), &(o), false, shape)),
                shape,
            ))?;
            let mut whole: String = (utf8(&(sink)))?;
            assert!((h.matched && (h.matched_lines == 1)));
            assert!((std_text_count(&(whole), "\\u0000".to_owned()) == 5000));
            assert!((whole).contains("\"line_number\":1,\"absolute_offset\":0,\"submatches\":[{\"match\":{\"text\":\"hit\"},\"start\":5000,\"end\":5003}]"));
            let mut found: Scan = (scan_block(data, &(o), &(e), None, true))?;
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
            let mut got: String = (utf8(&(live)))?;
            assert!((emitted == got.len()));
            assert!((got == (utf8(&(buf)))?));
            assert!((std_text_count(&(got), "\\u0000".to_owned()) == 5000));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2436
/// P1: -C/-B/--passthru on an explicit binary file stop at the first NUL
#[test]
fn test_binary_tests_2436() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String = (t_fresh("b2_bgrep_v016_binctx"))?;
            defer!(t_cleanup(&(root)));
            assert!(
                (stream_binary_miss(&((t_binary(&(root), "nul_first.bin", "", 1, "match\n"))?)))?
            );
            assert!((stream_binary_miss(&((t_binary(&(root), "a_nul.bin", "a", 1, "match\n"))?)))?);
            assert!(
                (stream_binary_miss(
                    &((t_binary(&(root), "lines_nul.bin", "x\nx\n", 1, "\nmatch\n"))?)
                ))?
            );
            assert!(
                (stream_binary_hit(&((t_binary(&(root), "match_nul.bin", "match", 1, "\n"))?)))?
            );
            assert!(
                (stream_binary_hit(
                    &((t_binary(&(root), "match_x_nul.bin", "match\nx\n", 1, "\n"))?)
                ))?
            );
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2448
/// P0: multi-file --null-data -m 1 clears scratch between files (no cross-file leak)
#[test]
fn test_binary_tests_2448() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String = (t_fresh("b2_bgrep_v016_nd_multi"))?;
            defer!(t_cleanup(&(root)));
            let mut f1: String = t_host_join(&(root), "f1.bin");
            let mut f2: String = t_host_join(&(root), "f2.bin");
            let mut b1: Vec<u8> = ("hit_one").as_bytes().to_vec();
            (b1).push(0u8);
            let mut tail1: Vec<u8> = ("LEAK_FROM_F1").as_bytes().to_vec();
            (b1).extend_from_slice(&((tail1).as_slice()));
            (std_sys_Fs_write(&(f1), &(b1)))?;
            let mut b2: Vec<u8> = ("clean_second").as_bytes().to_vec();
            (b2).push(0u8);
            (std_sys_Fs_write(&(f2), &(b2)))?;
            let mut opts: Options = (t_opts(
                &([
                    "--null-data".to_owned(),
                    "-m".to_owned(),
                    "1".to_owned(),
                    "hit_one|LEAK_FROM_F1|clean_second".to_owned(),
                ]),
            ))?;
            let mut e: Engine = (Engine_new(&(opts)))?;
            let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut h1: FileHit = (search_file(
                (f1).as_bytes(),
                &(opts),
                &(e),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h1.matched && (h1.matched_lines == 1)));
            assert!(((scratch).len() == 0));
            (sink).clear();
            let mut h2: FileHit = (search_file(
                (f2).as_bytes(),
                &(opts),
                &(e),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h2.matched && (h2.matched_lines == 1)));
            let mut out2: String = String::from_utf8_lossy(&((sink).as_slice())).into_owned();
            assert!((out2).contains("clean_second"));
            assert!(!((out2).contains("LEAK_FROM_F1")));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2480
/// P1: -q --passthru/-C/-B on explicit binary matches rg 16.0.0 (rc=0)
#[test]
fn test_binary_tests_2480() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String = (t_fresh("b2_bgrep_v016_binq"))?;
            defer!(t_cleanup(&(root)));
            let mut p: String = (t_binary(&(root), "nul_m.bin", "", 1, "match\n"))?;
            let (h1, o1) = (t_search(
                &(p),
                &(["-q".to_owned(), "--passthru".to_owned(), "match".to_owned()]),
                PathOrigin::Explicit,
            ))?;
            assert!((h1.matched && (o1.len() == 0)));
            let (h2, o2) = (t_search(
                &(p),
                &([
                    "-q".to_owned(),
                    "-C".to_owned(),
                    "2".to_owned(),
                    "match".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h2.matched && (o2.len() == 0)));
            let (h3, o3) = (t_search(
                &(p),
                &([
                    "-q".to_owned(),
                    "-B".to_owned(),
                    "2".to_owned(),
                    "match".to_owned(),
                ]),
                PathOrigin::Explicit,
            ))?;
            assert!((h3.matched && (o3.len() == 0)));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2495
pub fn named_put(mut root: &str, mut name: &[u8], mut body: &[u8]) -> Result<Bytes, Errno> {
    Ok({
        let mut dir: std_os_DirFd = (std_os_DirFd_open_dir(root))?;
        defer!(std_os_DirFd_close_quiet(dir.clone()));
        let mut fd: std_os_Fd = ((dir).open_at_bytes(
            name,
            ((sys::O_WRONLY | sys::O_CREAT) | sys::O_TRUNC),
            420u32,
        ))?;
        defer!(std_os_close_quiet(fd.clone()));
        (std_os_write_all(fd.clone(), body))?;
        let mut path: Bytes = path_bytes((root).as_bytes());
        (path).push(47u8);
        (path).extend_from_slice(name);
        path.clone()
    })
}

// apps/bgrep/binary_tests.blood:2508
pub fn named_needles(mut out: &mut Bytes, mut lo: usize, mut hi: usize) -> () {
    for i in lo..hi {
        (*out).extend_from_slice(("needle ").as_bytes());
        (*out).push_u64(i);
        (*out).push(NL);
    }
}

// apps/bgrep/binary_tests.blood:2517
pub fn named_late() -> Bytes {
    let mut b: Bytes = Vec::<u8>::new();
    named_needles(&mut (b), 1, 10001);
    (b).extend_from_slice(b"nul \x00 here\n");
    named_needles(&mut (b), 10001, 10101);
    b.clone()
}

// apps/bgrep/binary_tests.blood:2527
pub fn named_nul_at(mut at: usize, mut word: &[u8]) -> Bytes {
    let mut fill: usize = (at - 7);
    let mut b: Bytes = Vec::<u8>::with_capacity((at + 64));
    while (((b).len() + 64) <= fill) {
        for _k in 0..63 {
            (b).push(122u8);
        }
        (b).push(NL);
    }
    let mut rest: usize = (fill - (b).len());
    if (rest > 0) {
        for _k in 0..(rest - 1) {
            (b).push(122u8);
        }
        (b).push(NL);
    };
    (b).extend_from_slice(word);
    (b).extend_from_slice(b" \x00 tail\n");
    for _k in 0..3 {
        (b).extend_from_slice(b"needle after\n");
    }
    b.clone()
}

// apps/bgrep/binary_tests.blood:2546
pub fn named_notice(mut at: usize) -> Bytes {
    let mut b: Bytes = Vec::<u8>::new();
    (b).extend_from_slice(("binary file matches (found \"\\0\" byte around offset ").as_bytes());
    (b).push_u64(at);
    (b).extend_from_slice((")\n").as_bytes());
    b.clone()
}

// apps/bgrep/binary_tests.blood:2555
pub fn named_opts(mut mmap: MmapMode) -> Options {
    let mut o: Options = Options_new();
    o.mode = Mode::Lines;
    o.with_filename = false;
    o.line_number = false;
    o.color = std_sys_ColorMode::Never;
    o.query = "needle".to_owned();
    o.patterns = vec!["needle".to_owned()];
    o.mmap = mmap;
    o.clone()
}

// apps/bgrep/binary_tests.blood:2568
pub fn named_search(mut path: &[u8], mut opts: &Options) -> Result<Bytes, Many> {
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

// apps/bgrep/binary_tests.blood:2578
pub fn named_hit(mut path: &[u8], mut opts: &Options) -> Result<(FileHit, Bytes), Many> {
    Ok({
        let mut e: Engine = (Engine_new(&(*opts)))?;
        let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
        let mut sink: Bytes = Vec::<u8>::new();
        let mut ctx: Ctx = Ctx_new((*opts).before, (*opts).after);
        let mut hit: FileHit = (search_file(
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
        (hit, sink.clone())
    })
}

// apps/bgrep/binary_tests.blood:2588
pub fn named_padded(mut body: &[u8], mut size: usize) -> Bytes {
    let mut b: Bytes = Vec::<u8>::with_capacity(size);
    (b).extend_from_slice(body);
    while (((b).len() + 64) <= size) {
        for _k in 0..63 {
            (b).push(122u8);
        }
        (b).push(NL);
    }
    if ((b).len() < size) {
        while (((b).len() + 1) < size) {
            (b).push(122u8);
        }
        (b).push(NL);
    };
    b.clone()
}

// apps/bgrep/binary_tests.blood:2604
pub fn named_late2() -> Bytes {
    let mut b: Bytes = Vec::<u8>::new();
    named_needles(&mut (b), 1, 10001);
    (b).extend_from_slice(b"needle \x00 nul\n");
    named_needles(&mut (b), 10001, 10101);
    b.clone()
}

// apps/bgrep/binary_tests.blood:2613
pub fn named_lines64(mut out: &mut Bytes, mut fill: u8, mut count: usize) -> () {
    for _i in 0..count {
        for _k in 0..63 {
            (*out).push(fill);
        }
        (*out).push(NL);
    }
}

// apps/bgrep/binary_tests.blood:2620
/// homebrew-tap #36: a mapped named file with a NUL past 64 KiB prints every match, like rg
#[test]
fn test_binary_tests_2620() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_n36_late".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut body: Bytes = named_late();
            let mut late: Bytes = (named_put(&(root), b"late.txt", &((body).as_slice())))?;
            let mut want_map: Bytes = Vec::<u8>::new();
            named_needles(&mut (want_map), 1, 10101);
            let mut got_map: Bytes =
                (named_search(&((late).as_slice()), &(named_opts(MmapMode::Always))))?;
            assert!(std_bytes_eq(
                &((got_map).as_slice()),
                &((want_map).as_slice())
            ));
            let mut want_read: Bytes = Vec::<u8>::new();
            named_needles(&mut (want_read), 1, 5554);
            let mut notice: Bytes = named_notice(118898);
            (want_read).extend_from_slice(&((notice).as_slice()));
            let mut got_read: Bytes =
                (named_search(&((late).as_slice()), &(named_opts(MmapMode::Never))))?;
            assert!(std_bytes_eq(
                &((got_read).as_slice()),
                &((want_read).as_slice())
            ));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2645
/// homebrew-tap #36: the mapped check ends at 64 KiB: a NUL at 65535 is binary, at 65536 is text
#[test]
fn test_binary_tests_2645() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_n36_edge".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut body_last: Bytes = named_nul_at(65535, b"filler");
            let mut at_last: Bytes =
                (named_put(&(root), b"at65535.txt", &((body_last).as_slice())))?;
            let mut body_past: Bytes = named_nul_at(65536, b"filler");
            let mut past: Bytes = (named_put(&(root), b"at65536.txt", &((body_past).as_slice())))?;
            let mut got_last: Bytes =
                (named_search(&((at_last).as_slice()), &(named_opts(MmapMode::Always))))?;
            let mut notice_last: Bytes = named_notice(65535);
            assert!(std_bytes_eq(
                &((got_last).as_slice()),
                &((notice_last).as_slice())
            ));
            let mut got_past: Bytes =
                (named_search(&((past).as_slice()), &(named_opts(MmapMode::Always))))?;
            let mut want_past: &[u8] = b"needle after\nneedle after\nneedle after\n";
            assert!(std_bytes_eq(&((got_past).as_slice()), want_past));
            let mut got_read: Bytes =
                (named_search(&((past).as_slice()), &(named_opts(MmapMode::Never))))?;
            let mut notice_past: Bytes = named_notice(65536);
            assert!(std_bytes_eq(
                &((got_read).as_slice()),
                &((notice_past).as_slice())
            ));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2670
/// homebrew-tap #36: a mapped file stops at the first printed line holding a NUL, match or context
#[test]
fn test_binary_tests_2670() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_n36_printed".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut body2: Bytes = Vec::<u8>::new();
            named_needles(&mut (body2), 1, 10001);
            (body2).extend_from_slice(b"needle \x00 nul\n");
            named_needles(&mut (body2), 10001, 10101);
            let mut late2: Bytes = (named_put(&(root), b"late2.txt", &((body2).as_slice())))?;
            let mut want: Bytes = Vec::<u8>::new();
            named_needles(&mut (want), 1, 10001);
            let mut notice2: Bytes = named_notice(118901);
            (want).extend_from_slice(&((notice2).as_slice()));
            let mut got: Bytes =
                (named_search(&((late2).as_slice()), &(named_opts(MmapMode::Always))))?;
            assert!(std_bytes_eq(&((got).as_slice()), &((want).as_slice())));
            let mut body: Bytes = named_late();
            let mut late: Bytes = (named_put(&(root), b"late.txt", &((body).as_slice())))?;
            let mut ctx_opts: Options = named_opts(MmapMode::Always);
            ctx_opts.after = 1;
            let mut want_ctx: Bytes = Vec::<u8>::new();
            named_needles(&mut (want_ctx), 1, 10001);
            let mut notice: Bytes = named_notice(118898);
            (want_ctx).extend_from_slice(&((notice).as_slice()));
            let mut got_ctx: Bytes = (named_search(&((late).as_slice()), &(ctx_opts)))?;
            assert!(std_bytes_eq(
                &((got_ctx).as_slice()),
                &((want_ctx).as_slice())
            ));
            let mut inv_opts: Options = named_opts(MmapMode::Always);
            inv_opts.invert = true;
            let mut got_inv: Bytes = (named_search(&((late).as_slice()), &(inv_opts)))?;
            assert!(std_bytes_eq(
                &((got_inv).as_slice()),
                &((notice).as_slice())
            ));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2707
/// homebrew-tap #36: a NUL past 64 KiB keeps ripgrep's verdict at and past 2 MiB
#[test]
fn test_binary_tests_2707() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_n36_huge".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut late: Bytes = named_late();
            let mut want_map: Bytes = Vec::<u8>::new();
            named_needles(&mut (want_map), 1, 10101);
            let mut want_read: Bytes = Vec::<u8>::new();
            named_needles(&mut (want_read), 1, 5554);
            let mut notice: Bytes = named_notice(118898);
            (want_read).extend_from_slice(&((notice).as_slice()));
            let mut sizes: &[usize] = &([(HUGE - 1), HUGE, ((3 * HUGE) / 2)]);
            for i in 0..sizes.len() {
                let mut body: Bytes = named_padded(&((late).as_slice()), (sizes)[i]);
                let mut path: Bytes = (named_put(&(root), b"cliff.txt", &((body).as_slice())))?;
                let mut got_map: Bytes =
                    (named_search(&((path).as_slice()), &(named_opts(MmapMode::Always))))?;
                assert!(std_bytes_eq(
                    &((got_map).as_slice()),
                    &((want_map).as_slice())
                ));
                let mut got_read: Bytes =
                    (named_search(&((path).as_slice()), &(named_opts(MmapMode::Never))))?;
                assert!(std_bytes_eq(
                    &((got_read).as_slice()),
                    &((want_read).as_slice())
                ));
            }
            let mut late2: Bytes = named_late2();
            let mut body2: Bytes = named_padded(&((late2).as_slice()), HUGE);
            let mut path2: Bytes = (named_put(&(root), b"cliff2.txt", &((body2).as_slice())))?;
            let mut want2: Bytes = Vec::<u8>::new();
            named_needles(&mut (want2), 1, 10001);
            let mut notice2: Bytes = named_notice(118901);
            (want2).extend_from_slice(&((notice2).as_slice()));
            let mut got2: Bytes =
                (named_search(&((path2).as_slice()), &(named_opts(MmapMode::Always))))?;
            assert!(std_bytes_eq(&((got2).as_slice()), &((want2).as_slice())));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2742
/// homebrew-tap #36: -U on a mapped file stops at the NUL line and never prints a raw NUL
#[test]
fn test_binary_tests_2742() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_n36_multi".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut body: Bytes = named_late2();
            let mut late2: Bytes = (named_put(&(root), b"late2.txt", &((body).as_slice())))?;
            let mut o: Options = named_opts(MmapMode::Always);
            o.multiline = true;
            let mut want: Bytes = Vec::<u8>::new();
            named_needles(&mut (want), 1, 10001);
            let mut notice: Bytes = named_notice(118901);
            (want).extend_from_slice(&((notice).as_slice()));
            let mut got: Bytes = (named_search(&((late2).as_slice()), &(o)))?;
            assert!(std_bytes_eq(&((got).as_slice()), &((want).as_slice())));
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2759
/// homebrew-tap #36: a UTF-8 BOM file's read buffer starts past the stripped mark
#[test]
fn test_binary_tests_2759() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_n36_bom".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut b: Bytes = Vec::<u8>::new();
            (b).extend_from_slice(b"\xEF\xBB\xBF");
            named_lines64(&mut (b), 121u8, 1023);
            for _k in 0..61 {
                (b).push(120u8);
            }
            (b).extend_from_slice(b"zz\n");
            named_lines64(&mut (b), 121u8, 1);
            (b).extend_from_slice(b"yy \x00 yy\nneedle tail\n");
            let mut path: Bytes = (named_put(&(root), b"bomroll.txt", &((b).as_slice())))?;
            let mut modes: &[MmapMode] = &([MmapMode::Never, MmapMode::Always]);
            for i in 0..modes.len() {
                let mut zz: Options = named_opts((modes)[i]);
                zz.query = "zz".to_owned();
                zz.patterns = vec!["zz".to_owned()];
                zz.line_regexp = true;
                let (hit_zz, got_zz) = (named_hit(&((path).as_slice()), &(zz)))?;
                assert!((!(hit_zz.matched) && ((got_zz).len() == 0)));
                let mut got: Bytes =
                    (named_search(&((path).as_slice()), &(named_opts((modes)[i]))))?;
                let mut notice: Bytes = named_notice(65603);
                assert!(std_bytes_eq(&((got).as_slice()), &((notice).as_slice())));
            }
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:2790
pub fn walked_mmap_body(mut prefix: &[u8], mut suffix: &[u8]) -> Bytes {
    let mut b: Bytes = Vec::<u8>::with_capacity(((prefix.len() + 70001) + suffix.len()));
    (b).extend_from_slice(prefix);
    for _i in 0..70000 {
        (b).push(120u8);
    }
    (b).push(NL);
    (b).extend_from_slice(suffix);
    b.clone()
}

// apps/bgrep/binary_tests.blood:2800
pub fn walked_opts(mut args: &[String], mut mmap: MmapMode) -> Result<Options, Fault> {
    Ok({
        let mut o: Options = (argv_opts(&(args)))?;
        o.with_filename = false;
        o.line_number = false;
        o.color = std_sys_ColorMode::Never;
        o.mmap = mmap;
        o.clone()
    })
}

// apps/bgrep/binary_tests.blood:2810
pub fn walked_search(
    mut path: &[u8],
    mut opts: &Options,
    mut origin: PathOrigin,
) -> Result<(FileHit, Bytes), Many> {
    Ok({
        let mut e: Engine = (Engine_new(&(*opts)))?;
        let mut scratch: Bytes = Vec::<u8>::with_capacity(READ_BLOCK);
        let mut sink: Bytes = Vec::<u8>::new();
        let mut ctx: Ctx = Ctx_new((*opts).before, (*opts).after);
        if let Shape::Context = (file_shape(&(*opts))) {
            Ctx_begin_file(&mut (ctx));
        };
        let mut hit: FileHit = (search_file(
            path,
            &(*opts),
            &(e),
            false,
            origin,
            &mut (scratch),
            &mut (sink),
            &mut (ctx),
            SinkMode::Buffer,
        ))?;
        (hit, sink.clone())
    })
}

// apps/bgrep/binary_tests.blood:2820
/// walked files under --mmap follow ripgrep late-NUL semantics
#[test]
fn test_binary_tests_2820() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_walk_mmap".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut nonmatch_body: Bytes = walked_mmap_body(b"hit1\n", b"hit2\n\0\nhit3\n");
            let mut nonmatch: Bytes =
                (named_put(&(root), b"nonmatch.txt", &((nonmatch_body).as_slice())))?;
            let (nm_hit, nm_out_b) = (walked_search(
                &((nonmatch).as_slice()),
                &((walked_opts(&(["hit".to_owned()]), MmapMode::Always))?),
                PathOrigin::Walked,
            ))?;
            let mut nm_out: String = String::from_utf8_lossy(&((nm_out_b).as_slice())).into_owned();
            assert!((nm_hit.matched && (nm_hit.matched_lines == 3)));
            assert!((nm_out == "hit1\nhit2\nhit3\n"));
            let (nmb_hit, nmb_out_b) = (walked_search(
                &((nonmatch).as_slice()),
                &((walked_opts(
                    &(["--binary".to_owned(), "hit".to_owned()]),
                    MmapMode::Always,
                ))?),
                PathOrigin::Walked,
            ))?;
            let mut nmb_out: String =
                String::from_utf8_lossy(&((nmb_out_b).as_slice())).into_owned();
            assert!((nmb_hit.matched && (nmb_out == "hit1\nhit2\nhit3\n")));
            let (nmr_hit, nmr_out_b) = (walked_search(
                &((nonmatch).as_slice()),
                &((walked_opts(&(["hit".to_owned()]), MmapMode::Never))?),
                PathOrigin::Walked,
            ))?;
            let mut nmr_out: String =
                String::from_utf8_lossy(&((nmr_out_b).as_slice())).into_owned();
            assert!((nmr_hit.matched && (nmr_out).contains("hit1\n")));
            assert!((nmr_out).contains("WARNING: stopped searching binary file after match"));
            assert!((!((nmr_out).contains("hit2")) && !((nmr_out).contains("hit3"))));
            let mut only_nul_body: Bytes = walked_mmap_body(b"", b"hit2\0bad\nhit3\n");
            let mut only_nul: Bytes = (named_put(
                &(root),
                b"only_match_nul.txt",
                &((only_nul_body).as_slice()),
            ))?;
            let (onn_hit, onn_out_b) = (walked_search(
                &((only_nul).as_slice()),
                &((walked_opts(&(["hit".to_owned()]), MmapMode::Always))?),
                PathOrigin::Walked,
            ))?;
            assert!((!(onn_hit.matched) && ((onn_out_b).len() == 0)));
            let (onb_hit, onb_out_b) = (walked_search(
                &((only_nul).as_slice()),
                &((walked_opts(
                    &(["--binary".to_owned(), "hit".to_owned()]),
                    MmapMode::Always,
                ))?),
                PathOrigin::Walked,
            ))?;
            let mut onb_out: String =
                String::from_utf8_lossy(&((onb_out_b).as_slice())).into_owned();
            assert!((onb_hit.matched && (onb_out).contains("binary file matches")));
            let mut after_body: Bytes = walked_mmap_body(b"hit1\n", b"hit2\0bad\nhit3\n");
            let mut after_nul: Bytes =
                (named_put(&(root), b"after_hit_nul.txt", &((after_body).as_slice())))?;
            let (anh_hit, anh_out_b) = (walked_search(
                &((after_nul).as_slice()),
                &((walked_opts(&(["hit".to_owned()]), MmapMode::Always))?),
                PathOrigin::Walked,
            ))?;
            let mut anh_out: String =
                String::from_utf8_lossy(&((anh_out_b).as_slice())).into_owned();
            assert!((anh_hit.matched && (anh_out).contains("hit1\n")));
            assert!((anh_out).contains("WARNING: stopped searching binary file after match (found \"\\0\" byte around offset 70010)"));
            assert!((!((anh_out).contains("hit2")) && !((anh_out).contains("hit3"))));
            let (anb_hit, anb_out_b) = (walked_search(
                &((after_nul).as_slice()),
                &((walked_opts(
                    &(["--binary".to_owned(), "hit".to_owned()]),
                    MmapMode::Always,
                ))?),
                PathOrigin::Walked,
            ))?;
            let mut anb_out: String =
                String::from_utf8_lossy(&((anb_out_b).as_slice())).into_owned();
            assert!((anb_hit.matched && (anb_out).contains("hit1\n")));
            assert!(
                (anb_out).contains("binary file matches (found \"\\0\" byte around offset 70010)")
            );
            assert!((!((anb_out).contains("hit2")) && !((anb_out).contains("hit3"))));
            let mut b1_body: Bytes = walked_mmap_body(b"", b"ctx_before\nhit2\0bad\n");
            let mut b1: Bytes =
                (named_put(&(root), b"only_match_nul_b1.txt", &((b1_body).as_slice())))?;
            let mut b1_opts: Options = (walked_opts(
                &(["-B".to_owned(), "1".to_owned(), "hit".to_owned()]),
                MmapMode::Always,
            ))?;
            let (b1_hit, b1_out_b) =
                (walked_search(&((b1).as_slice()), &(b1_opts), PathOrigin::Walked))?;
            let mut b1_out: String = String::from_utf8_lossy(&((b1_out_b).as_slice())).into_owned();
            assert!((!(b1_hit.matched) && (b1_out).contains("ctx_before")));
            assert!((!((b1_out).contains("WARNING")) && !((b1_out).contains("binary"))));
            let mut bom_body: Bytes = walked_mmap_body(b"\xEF\xBB\xBFhit1\n", b"hit2\n\0\nhit3\n");
            let mut bom_path: Bytes =
                (named_put(&(root), b"bom_nonmatch.txt", &((bom_body).as_slice())))?;
            let (bom_hit, bom_out_b) = (walked_search(
                &((bom_path).as_slice()),
                &((walked_opts(&(["hit".to_owned()]), MmapMode::Always))?),
                PathOrigin::Walked,
            ))?;
            let mut bom_out: String =
                String::from_utf8_lossy(&((bom_out_b).as_slice())).into_owned();
            assert!((bom_hit.matched && (bom_out).contains("hit1")));
            assert!((bom_out).contains("WARNING: stopped searching binary file after match"));
            assert!(!((bom_out).contains("hit3")));
            let (aj_hit, aj_out_b) = (walked_search(
                &((after_nul).as_slice()),
                &((walked_opts(&(["--json".to_owned(), "hit".to_owned()]), MmapMode::Always))?),
                PathOrigin::Walked,
            ))?;
            let mut aj_out: String = String::from_utf8_lossy(&((aj_out_b).as_slice())).into_owned();
            assert!((aj_hit.matched && (aj_out).contains("hit1")));
            assert!((aj_out).contains("\"binary_offset\":70010"));
            assert!(!((aj_out).contains("hit2")));
            let (oj_hit, oj_out_b) = (walked_search(
                &((only_nul).as_slice()),
                &((walked_opts(&(["--json".to_owned(), "hit".to_owned()]), MmapMode::Always))?),
                PathOrigin::Walked,
            ))?;
            assert!((!(oj_hit.matched) && ((oj_out_b).len() == 0)));
            let (obj_hit, obj_out_b) = (walked_search(
                &((only_nul).as_slice()),
                &((walked_opts(
                    &(["--binary".to_owned(), "--json".to_owned(), "hit".to_owned()]),
                    MmapMode::Always,
                ))?),
                PathOrigin::Walked,
            ))?;
            let mut obj_out: String =
                String::from_utf8_lossy(&((obj_out_b).as_slice())).into_owned();
            assert!((obj_hit.matched && (obj_out).contains("hit2")));
            assert!((obj_out).contains("\"binary_offset\":70005"));
            let mut walk_nm: String = t_host_join(&(root), "walk_nm");
            (std_sys_Fs_make_dir_all(&(walk_nm)))?;
            let _ = (named_put(&(walk_nm), b"nonmatch.txt", &((nonmatch_body).as_slice())))?;
            let mut sub_nm: String = t_host_join(&(walk_nm), "sub");
            (std_sys_Fs_make_dir_all(&(sub_nm)))?;
            let _ = (named_put(&(sub_nm), b"dummy.txt", b"nothing\n"))?;
            let mut walk_after: String = t_host_join(&(root), "walk_after");
            (std_sys_Fs_make_dir_all(&(walk_after)))?;
            let _ = (named_put(
                &(walk_after),
                b"after_hit_nul.txt",
                &((after_body).as_slice()),
            ))?;
            let mut sub_after: String = t_host_join(&(walk_after), "sub");
            (std_sys_Fs_make_dir_all(&(sub_after)))?;
            let _ = (named_put(&(sub_after), b"dummy.txt", b"nothing\n"))?;
            let (w1_nm, _, _, w1_nm_out) = (run_par_dir(
                &(walk_nm),
                &((walked_opts(&(["hit".to_owned()]), MmapMode::Always))?),
                false,
                1,
            ))?;
            assert!(
                (((w1_nm && (w1_nm_out).contains("hit1")) && (w1_nm_out).contains("hit2"))
                    && (w1_nm_out).contains("hit3"))
            );
            assert!((!((w1_nm_out).contains("WARNING")) && !((w1_nm_out).contains("binary file"))));
            let mut w2_opts: Options =
                (argv_opts(&(["--sort".to_owned(), "path".to_owned(), "hit".to_owned()])))?;
            w2_opts.mmap = MmapMode::Always;
            let (w2_nm, _, _, w2_nm_out) = (run_par_dir(&(walk_nm), &(w2_opts), false, 2))?;
            assert!(
                (((w2_nm && (w2_nm_out).contains("hit1")) && (w2_nm_out).contains("hit2"))
                    && (w2_nm_out).contains("hit3"))
            );
            assert!((!((w2_nm_out).contains("WARNING")) && !((w2_nm_out).contains("binary file"))));
            let (u2_nm, _, _, u2_nm_out) = (run_par_dir(
                &(walk_nm),
                &((walked_opts(&(["hit".to_owned()]), MmapMode::Always))?),
                false,
                2,
            ))?;
            assert!(
                (((u2_nm && (u2_nm_out).contains("hit1")) && (u2_nm_out).contains("hit2"))
                    && (u2_nm_out).contains("hit3"))
            );
            assert!((!((u2_nm_out).contains("WARNING")) && !((u2_nm_out).contains("binary file"))));
            let (w1_ah, _, _, w1_ah_out) = (run_par_dir(
                &(walk_after),
                &((walked_opts(&(["hit".to_owned()]), MmapMode::Always))?),
                false,
                1,
            ))?;
            assert!((w1_ah && (w1_ah_out).contains("hit1")));
            assert!((w1_ah_out).contains("WARNING: stopped searching binary file after match (found \"\\0\" byte around offset 70010)"));
            assert!((!((w1_ah_out).contains("hit2")) && !((w1_ah_out).contains("hit3"))));
            let mut w2_ah_opts: Options =
                (argv_opts(&(["--sort".to_owned(), "path".to_owned(), "hit".to_owned()])))?;
            w2_ah_opts.mmap = MmapMode::Always;
            let (w2_ah, _, _, w2_ah_out) = (run_par_dir(&(walk_after), &(w2_ah_opts), false, 2))?;
            assert!((w2_ah && (w2_ah_out).contains("hit1")));
            assert!((w2_ah_out).contains("WARNING: stopped searching binary file after match (found \"\\0\" byte around offset 70010)"));
            assert!((!((w2_ah_out).contains("hit2")) && !((w2_ah_out).contains("hit3"))));
            let (u2_ah, _, _, u2_ah_out) = (run_par_dir(
                &(walk_after),
                &((walked_opts(&(["hit".to_owned()]), MmapMode::Always))?),
                false,
                2,
            ))?;
            assert!((u2_ah && (u2_ah_out).contains("hit1")));
            assert!((u2_ah_out).contains("WARNING: stopped searching binary file after match (found \"\\0\" byte around offset 70010)"));
            assert!((!((u2_ah_out).contains("hit2")) && !((u2_ah_out).contains("hit3"))));
            let (b1j_hit, b1j_out_b) = (walked_search(
                &((b1).as_slice()),
                &((walked_opts(
                    &([
                        "--json".to_owned(),
                        "-B".to_owned(),
                        "1".to_owned(),
                        "hit".to_owned(),
                    ]),
                    MmapMode::Always,
                ))?),
                PathOrigin::Walked,
            ))?;
            let mut b1j_out: String =
                String::from_utf8_lossy(&((b1j_out_b).as_slice())).into_owned();
            assert!(!(b1j_hit.matched));
            assert!(
                (((b1j_out).contains("\"type\":\"begin\"")
                    && (b1j_out).contains("\"type\":\"context\""))
                    && (b1j_out).contains("\"type\":\"end\""))
            );
            assert!((b1j_out).contains("\"binary_offset\":70016"));
            assert!(
                ((b1j_out).contains("\"searches_with_match\":0")
                    && (b1j_out).contains("\"bytes_searched\":70016"))
            );
            assert!(((b1j_hit.searched == 70016) && (b1j_hit.bytes_printed > 0)));
            let mut pt_body: Bytes = walked_mmap_body(b"", b"bad\0line\nhit2\n");
            let mut pt_path: Bytes =
                (named_put(&(root), b"passthru_nul.txt", &((pt_body).as_slice())))?;
            let (pt_hit, pt_out_b) = (walked_search(
                &((pt_path).as_slice()),
                &((walked_opts(
                    &([
                        "--json".to_owned(),
                        "--passthru".to_owned(),
                        "hit".to_owned(),
                    ]),
                    MmapMode::Always,
                ))?),
                PathOrigin::Walked,
            ))?;
            let mut pt_out: String = String::from_utf8_lossy(&((pt_out_b).as_slice())).into_owned();
            assert!(!(pt_hit.matched));
            assert!(
                ((pt_out).contains("\"type\":\"begin\"") && (pt_out).contains("\"type\":\"end\""))
            );
            assert!(
                (((pt_out).contains("\"binary_offset\":70004")
                    && (pt_out).contains("\"searches_with_match\":0"))
                    && (pt_out).contains("\"bytes_searched\":70004"))
            );
            assert!(((pt_hit.searched == 70004) && (pt_hit.bytes_printed > 0)));
            let mut ab1_body: Bytes = walked_mmap_body(b"hit1\n", b"ctx_before\nhit2\0bad\n");
            let mut ab1: Bytes =
                (named_put(&(root), b"after_hit_nul_b1.txt", &((ab1_body).as_slice())))?;
            let (ab1_hit, ab1_out_b) = (walked_search(
                &((ab1).as_slice()),
                &((walked_opts(
                    &([
                        "--json".to_owned(),
                        "-B".to_owned(),
                        "1".to_owned(),
                        "hit".to_owned(),
                    ]),
                    MmapMode::Always,
                ))?),
                PathOrigin::Walked,
            ))?;
            let mut ab1_out: String =
                String::from_utf8_lossy(&((ab1_out_b).as_slice())).into_owned();
            assert!((ab1_hit.matched && (ab1_hit.searched == 70021)));
            assert!(
                ((ab1_out).contains("\"bytes_searched\":70021")
                    && (ab1_out).contains("\"binary_offset\":70021"))
            );
            assert!(!((ab1_out).contains("hit2")));
            assert!((ab1_out).contains(&(format!("\"bytes_printed\":{}", ab1_hit.bytes_printed))));
            let mut end_at: usize = std_bytes_find(
                &((ab1_out_b).as_slice()),
                0usize,
                (ab1_out_b).len(),
                b"{\"type\":\"end\"",
            );
            assert!(((end_at > 0) && (ab1_hit.bytes_printed == end_at)));
            let (ons_hit, _ons_out) = (walked_search(
                &((only_nul).as_slice()),
                &((walked_opts(
                    &(["--stats".to_owned(), "hit".to_owned()]),
                    MmapMode::Always,
                ))?),
                PathOrigin::Walked,
            ))?;
            assert!((ons_hit.searched == 70005));
            let (ahs_hit, _ahs_out) = (walked_search(
                &((after_nul).as_slice()),
                &((walked_opts(
                    &(["--stats".to_owned(), "hit".to_owned()]),
                    MmapMode::Always,
                ))?),
                PathOrigin::Walked,
            ))?;
            assert!((ahs_hit.searched == 70010));
            let mut huge_dir: String = t_host_join(&(root), "walk_huge_nul");
            (std_sys_Fs_make_dir_all(&(huge_dir)))?;
            let mut huge_sub: String = t_host_join(&(huge_dir), "sub");
            (std_sys_Fs_make_dir_all(&(huge_sub)))?;
            let _ = (named_put(&(huge_sub), b"dummy.txt", b"nothing\n"))?;
            let mut huge_body: Bytes = Vec::<u8>::with_capacity((HUGE + 4096usize));
            (huge_body).extend_from_slice(("hit_start\n").as_bytes());
            let mut huge_x: Vec<u8> = vec![120u8; HUGE];
            (huge_body).extend_from_slice(&((huge_x).as_slice()));
            (huge_body).extend_from_slice(("\n\0\n").as_bytes());
            let mut huge_tail: String = "hit_tail_0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789abcdefghij\n".to_owned();
            for _i in 0..500 {
                (huge_body).extend_from_slice((huge_tail).as_bytes());
            }
            (huge_body).extend_from_slice(("hit_end\n").as_bytes());
            let _ = (named_put(&(huge_dir), b"huge_mm.txt", &((huge_body).as_slice())))?;
            let mut huge_opts: Options =
                (argv_opts(&(["--sort".to_owned(), "path".to_owned(), "hit".to_owned()])))?;
            huge_opts.mmap = MmapMode::Always;
            let (huge_m, _, _, huge_out) = (run_par_dir(&(huge_dir), &(huge_opts), false, 2))?;
            assert!(
                (((huge_m && (huge_out).contains("hit_start"))
                    && (huge_out).contains("hit_tail_0123"))
                    && (huge_out).contains("hit_end"))
            );
            assert!(
                (!((huge_out).contains("WARNING:"))
                    && !((huge_out).contains("binary file matches")))
            );
            let mut huge_start_at: usize = (std_text_find(&(huge_out), "hit_start".to_owned()))?;
            let mut huge_end_at: usize = (std_text_find(&(huge_out), "hit_end".to_owned()))?;
            assert!((huge_start_at < huge_end_at));
            let mut huge_dir2: String = t_host_join(&(root), "walk_huge_stop");
            (std_sys_Fs_make_dir_all(&(huge_dir2)))?;
            let mut huge_sub2: String = t_host_join(&(huge_dir2), "sub");
            (std_sys_Fs_make_dir_all(&(huge_sub2)))?;
            let _ = (named_put(&(huge_sub2), b"dummy.txt", b"nothing\n"))?;
            let mut huge_stop_body: Bytes = Vec::<u8>::with_capacity((HUGE + 64usize));
            (huge_stop_body).extend_from_slice(("hit_before\n").as_bytes());
            (huge_stop_body).extend_from_slice(&((huge_x).as_slice()));
            (huge_stop_body).extend_from_slice(("\nhit_nul\0bad\nhit_after\n").as_bytes());
            let _ = (named_put(
                &(huge_dir2),
                b"huge_stop.txt",
                &((huge_stop_body).as_slice()),
            ))?;
            let mut huge_stop_opts: Options =
                (argv_opts(&(["--sort".to_owned(), "path".to_owned(), "hit".to_owned()])))?;
            huge_stop_opts.mmap = MmapMode::Always;
            let (huge_stop_m, _, _, huge_stop_out) =
                (run_par_dir(&(huge_dir2), &(huge_stop_opts), false, 2))?;
            assert!((huge_stop_m && (huge_stop_out).contains("hit_before")));
            assert!((huge_stop_out).contains("WARNING: stopped searching binary file after match"));
            assert!(
                (!((huge_stop_out).contains("hit_nul"))
                    && !((huge_stop_out).contains("hit_after")))
            );
        }
    };
    Ok(())
}

// apps/bgrep/binary_tests.blood:3014
/// read_append with zero cap preserves buffers and file offset and caps zero-spare reads
#[test]
fn test_binary_tests_3014() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc");
        {
            let mut payload: &[u8] =
                b"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdefXYZ";
            let mut tf: std_fs_ops_TempFile =
                (std_fs_ops_TempFile_create("b2_bgrep_read_append_zero".to_owned()))?;
            let mut path: String = (tf).path();
            let mut w_err: Option<IoError> = match (|| -> Result<_, IoError> {
                Ok({
                    ((tf).write_all(payload))?;
                    None
                })
            })() {
                Ok(value) => value,
                Err(e) => Some(e.clone()),
            };
            if let Some(e) = (w_err.clone()) {
                std_fs_ops_TempFile_remove(tf.clone());
                return Err(e.clone().into());
            };
            defer!(std_os_unlink_quiet(path.to_owned()));
            (std_fs_ops_TempFile_close(tf.clone()))?;
            let mut fd: std_os_Fd = (std_os_open(path.to_owned(), sys::O_RDONLY, 0u32))?;
            defer!(std_os_close_quiet(fd.clone()));
            let mut fresh: Bytes = Vec::<u8>::new();
            assert!(((read_append(&(fd), &mut (fresh), 0usize, 0usize))? == 0usize));
            assert!((((fresh).len() == 0usize) && ((fresh).capacity() == 0usize)));
            assert!((((fd).lseek(0i64, sys::SEEK_CUR))? == 0usize));
            let mut full: Bytes = Vec::<u8>::with_capacity(4usize);
            (full).extend_from_slice(b"PRE:");
            while ((full).len() < (full).capacity()) {
                (full).push(46u8);
            }
            let mut full_len0: usize = (full).len();
            let mut full_cap0: usize = (full).capacity();
            assert!(((full_len0 == full_cap0) && (full_cap0 >= 4usize)));
            assert!(((read_append(&(fd), &mut (full), 0usize, 0usize))? == 0usize));
            assert!((((full).len() == full_len0) && ((full).capacity() == full_cap0)));
            assert!((((fd).lseek(0i64, sys::SEEK_CUR))? == 0usize));
            let mut spare_buf: Bytes = Vec::<u8>::with_capacity(16usize);
            let mut spare_cap0: usize = (spare_buf).capacity();
            assert!(((read_append(&(fd), &mut (spare_buf), 0usize, 0usize))? == 0usize));
            assert!((((spare_buf).len() == 0usize) && ((spare_buf).capacity() == spare_cap0)));
            assert!((((fd).lseek(0i64, sys::SEEK_CUR))? == 0usize));
            let mut one: Bytes = Vec::<u8>::new();
            assert!(((read_append(&(fd), &mut (one), 0usize, 1usize))? == 1usize));
            assert!((((one).len() == 1usize) && (((one).as_slice())[0] == 48u8)));
            assert!((((fd).lseek(0i64, sys::SEEK_CUR))? == 1usize));
            assert!(((read_append(&(fd), &mut (full), 0usize, 1usize))? == 1usize));
            assert!(
                (((full).len() == (full_len0 + 1usize))
                    && (((full).as_slice())[full_len0] == 49u8))
            );
            assert!(std_bytes_eq(&(&(full)[0usize..4usize]), b"PRE:"));
            assert!((((fd).lseek(0i64, sys::SEEK_CUR))? == 2usize));
            assert!(((read_append(&(fd), &mut (fresh), 0usize, 0usize))? == 0usize));
            assert!((((fresh).len() == 0usize) && ((fresh).capacity() == 0usize)));
            assert!((((fd).lseek(0i64, sys::SEEK_CUR))? == 2usize));
            let mut reserved: Bytes = Vec::<u8>::new();
            assert!(((read_append(&(fd), &mut (reserved), 16usize, 0usize))? == 0usize));
            assert!(((reserved).len() == 0usize));
            assert!((((fd).lseek(0i64, sys::SEEK_CUR))? == 2usize));
        }
    };
    Ok(())
}
