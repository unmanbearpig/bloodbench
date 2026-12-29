// Ported from apps/bgrep/compression_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/compression_tests.blood:5
pub fn archive_write_gz(
    mut root: &str,
    mut name: &str,
    mut body: &[u8],
) -> Result<String, IoError> {
    Ok({
        let mut p: String = t_host_join(root, name);
        (std_sys_Fs_write(&(p), &(std_compress_gzip_compress(body))))?;
        (p).to_owned()
    })
}

// apps/bgrep/compression_tests.blood:12
pub fn archive_write_zst(
    mut root: &str,
    mut name: &str,
    mut body: &[u8],
) -> Result<String, IoError> {
    Ok({
        let mut p: String = t_host_join(root, name);
        (std_sys_Fs_write(&(p), &(std_compress_zstd_compress(body))))?;
        (p).to_owned()
    })
}

// apps/bgrep/compression_tests.blood:19
pub fn archive_json_path(mut path: &str) -> String {
    let mut b: Bytes = Vec::<u8>::new();
    (b).extend_from_slice(("\"path\":{\"text\":").as_bytes());
    std_json_push_str(&mut (b), path.to_owned());
    (b).extend_from_slice(("}").as_bytes());
    String::from_utf8_lossy(&((b).as_slice())).into_owned()
}

// apps/bgrep/compression_tests.blood:28
pub fn compress_with(
    mut tool: &str,
    mut flags: &[String],
    mut src: &str,
    mut out_path: &str,
) -> bool {
    let mut cmd: std_sys_Command = std_sys_command(tool);
    for a in (flags).iter().cloned() {
        std_sys_arg(&mut (cmd), &(a));
    }
    std_sys_arg(&mut (cmd), "--");
    std_sys_arg(&mut (cmd), src);
    cmd.stdout = std_sys_Stream::File {
        path: (out_path).to_owned(),
    };
    cmd.stderr = std_sys_Stream::Null;
    match (|| -> Result<_, IoError> {
        Ok({
            let mut out = (std_sys_Process_run_status(cmd.clone()))?;
            match out.status {
                std_sys_Exit::Code { code: code } => {
                    assert!((code == 0));
                    true
                }
                _ => {
                    assert!(false);
                    false
                }
            }
        })
    })() {
        Ok(value) => value,
        Err(IoError {
            kind: std_sys_IoKind::NotFound,
            ..
        }) => false,
        Err(IoError { .. }) => {
            assert!(false);
            false
        }
    }
}

// apps/bgrep/compression_tests.blood:48
pub fn archive_zip_seq(
    mut paths: &Vec<String>,
    mut argv: &[String],
) -> Result<(bool, String), Many> {
    Ok({
        let mut opts: Options = (t_opts(&(argv)))?;
        let mut e: Engine = (Engine_new(&(opts)))?;
        let mut color: bool = matches!(opts.color, std_sys_ColorMode::Always);
        let mut sink: Bytes = Vec::<u8>::new();
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
        let mut matched: bool = false;
        for i in 0..(*paths).len() {
            let mut hit: FileHit = (search_compressed_path(
                ((*paths)[i]).as_bytes(),
                &(opts),
                &(e),
                color,
                file_shape(&(opts)),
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

// apps/bgrep/compression_tests.blood:63
pub fn count_nuls(mut s: &str) -> usize {
    let mut n: usize = 0;
    for i in 0..(*s).len() {
        if ((s).as_bytes()[i] == 0u8) {
            n = (n + 1);
        };
    }
    n
}

// apps/bgrep/compression_tests.blood:70
pub fn search_archive_dir(
    mut root: &str,
    mut argv: &[String],
) -> Result<(bool, bool, String), Many> {
    Ok({
        let (res, out) = (t_walk_result(root, &(argv)))?;
        (res.matched, res.had_error, out.to_owned())
    })
}

// apps/bgrep/compression_tests.blood:78
pub fn archive_dir_at(
    mut root: &str,
    mut argv: &[String],
    mut workers: usize,
) -> Result<(ParDirOutcome, Totals, String), Many> {
    Ok({
        let mut opts: Options = (t_opts(&(argv)))?;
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
        let mut sink: Bytes = Vec::<u8>::with_capacity(4096);
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
        let mut excludes: Vec<walk_Glob> = walk_excludes(&(opts.globs));
        let mut out: ParDirOutcome = (par_search_dir(
            (root).as_bytes(),
            RootPrefix::Keep,
            &(None),
            &((excludes).as_slice()),
            &(opts),
            &(e),
            false,
            workers,
            SinkMode::Buffer,
            &mut (totals),
            &mut (sink),
            &mut (ctx),
        ))?;
        (
            out,
            totals,
            String::from_utf8_lossy(&((sink).as_slice())).into_owned(),
        )
    })
}

// apps/bgrep/compression_tests.blood:93
pub fn archive_lines_eq(mut a: &str, mut b: &str) -> bool {
    let mut x: Vec<String> = (a).split("\n").map(str::to_owned).collect::<Vec<_>>();
    let mut y: Vec<String> = (b).split("\n").map(str::to_owned).collect::<Vec<_>>();
    (x).sort_by(|p, q| (p).cmp(q));
    (y).sort_by(|p, q| (p).cmp(q));
    if ((x).len() != (y).len()) {
        return false;
    };
    for i in 0..(x).len() {
        if ((x)[i] != (y)[i]) {
            return false;
        };
    }
    true
}

// apps/bgrep/compression_tests.blood:104
pub fn archive_write_both(mut root: &str, mut name: &str, mut body: &[u8]) -> Result<(), IoError> {
    Ok({
        let mut _g: String = (archive_write_gz(root, &(format!("{}.gz", name)), body))?;
        let mut _z: String = (archive_write_zst(root, &(format!("{}.zst", name)), body))?;
        ();
    })
}

// apps/bgrep/compression_tests.blood:110
/// -z and --search-zip parse in every spelling, and --no-search-zip turns it back off
#[test]
fn test_compression_tests_110() -> Result<(), TestError> {
    assert!(((t_opts(&(["-z".to_owned(), "needle".to_owned()])))?).search_zip);
    assert!(((t_opts(&(["--search-zip".to_owned(), "needle".to_owned()])))?).search_zip);
    assert!(!(((t_opts(&(["needle".to_owned()])))?).search_zip));
    assert!(
        !(((t_opts(
            &([
                "-z".to_owned(),
                "--no-search-zip".to_owned(),
                "needle".to_owned()
            ])
        ))?)
        .search_zip)
    );
    assert!(
        ((t_opts(
            &([
                "--no-search-zip".to_owned(),
                "-z".to_owned(),
                "needle".to_owned()
            ])
        ))?)
        .search_zip
    );
    assert!((help_text()).contains("--search-zip"));
    assert!((VERSION_TEXT == format!("bgrep {}", VERSION_TRIPLE)));
    Ok(())
}

// apps/bgrep/compression_tests.blood:121
/// -z decodes gzip and zstd into the plain slice search (explicit roots)
#[test]
fn test_compression_tests_121() -> Result<(), TestError> {
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zw-exp".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut body: Vec<u8> = ("needle in gz\nsecond needle line\nplain\n")
                .as_bytes()
                .to_vec();
            let mut gz: String = (archive_write_gz(&(root), "a.txt.gz", &((body).as_slice())))?;
            let mut zst: String = (archive_write_zst(&(root), "a.txt.zst", &((body).as_slice())))?;
            let (hg, outg) = (t_zip(&(gz), &(["-z".to_owned(), "needle".to_owned()])))?;
            assert!((hg.matched && (hg.matched_lines == 2)));
            assert!((outg == format!("{}:needle in gz\n{}:second needle line\n", gz, gz)));
            let (hz, outz) = (t_zip(&(zst), &(["-z".to_owned(), "needle".to_owned()])))?;
            assert!((hz.matched && (hz.matched_lines == 2)));
            assert!((outz == format!("{}:needle in gz\n{}:second needle line\n", zst, zst)));
            let (hc, outc) = (t_zip(
                &(gz),
                &(["-z".to_owned(), "-c".to_owned(), "needle".to_owned()]),
            ))?;
            assert!((hc.matched && (outc == format!("{}:2\n", gz))));
            let (hl, outl) = (t_zip(
                &(gz),
                &(["-z".to_owned(), "-l".to_owned(), "needle".to_owned()]),
            ))?;
            assert!((hl.matched && (outl == format!("{}\n", gz))));
            let (hj, outj) = (t_zip(
                &(gz),
                &(["-z".to_owned(), "--json".to_owned(), "needle".to_owned()]),
            ))?;
            assert!((hj.matched && (hj.matches == 2)));
            assert!((outj).contains(&(archive_json_path(&(gz)))));
            assert!((outj).contains("needle in gz"));
            assert!((outj).contains("\"type\":\"match\""));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:151
/// -z walks a directory: plain files pass through, gzip and zstd decode, -l and --json agree
#[test]
fn test_compression_tests_151() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zw-dir".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut plain: String = (t_text(&(root), "b_plain.txt", "needle plain\n"))?;
            let mut src: String = (t_text(&(root), "a_src.txt", "needle compressed\n"))?;
            let mut comp_body: Vec<u8> = ("needle compressed\n").as_bytes().to_vec();
            let mut gz: String =
                (archive_write_gz(&(root), "c_gz.txt.gz", &((comp_body).as_slice())))?;
            let mut zst: String =
                (archive_write_zst(&(root), "d_zst.txt.zst", &((comp_body).as_slice())))?;
            let (matched, bad, out) = (search_archive_dir(
                &(root),
                &([
                    "-z".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((matched && !(bad)));
            assert!(
                (out == format!(
                    "{}:needle compressed\n{}:needle plain\n{}:needle compressed\n{}:needle compressed\n",
                    src, plain, gz, zst
                ))
            );
            let (_m1, _b1, out_l) = (search_archive_dir(
                &(root),
                &([
                    "-z".to_owned(),
                    "-l".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((out_l == format!("{}\n{}\n{}\n{}\n", src, plain, gz, zst)));
            let (_m2, _b2, out_c) = (search_archive_dir(
                &(root),
                &([
                    "-z".to_owned(),
                    "-c".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((out_c == format!("{}:1\n{}:1\n{}:1\n{}:1\n", src, plain, gz, zst)));
            let (_m3, _b3, out_j) = (search_archive_dir(
                &(root),
                &([
                    "-z".to_owned(),
                    "--json".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((out_j).contains(&(archive_json_path(&(gz)))));
            assert!((out_j).contains("\"text\":\"needle compressed\\n\""));
            let (_m4, _b4, out_off) = (search_archive_dir(
                &(root),
                &([
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                    "-g".to_owned(),
                    "*.txt".to_owned(),
                ]),
            ))?;
            assert!((out_off == format!("{}:needle compressed\n{}:needle plain\n", src, plain)));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:183
/// -z fans a flat archive tree across workers with identical output and counts (issue #11)
#[test]
fn test_compression_tests_183() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zw-par".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut k: usize = 0;
            while (k < 8) {
                let mut body: Vec<u8> =
                    (format!("needle one {}\nfiller {}\nneedle two {}\n", k, k, k))
                        .as_bytes()
                        .to_vec();
                (archive_write_both(&(root), &(format!("w{}", k)), &((body).as_slice())))?;
                k += 1;
            }
            let mut zo: Options = (t_opts(&(["-z".to_owned(), "needle".to_owned()])))?;
            let mut po: Options = (t_opts(&(["needle".to_owned()])))?;
            assert!((walk_batch_files(&(zo), PAR_BATCH_FILES) == PAR_ZIP_BATCH_FILES));
            assert!((walk_batch_files(&(zo), SORT_BATCH_FILES) == PAR_ZIP_BATCH_FILES));
            assert!((walk_batch_files(&(po), PAR_BATCH_FILES) == PAR_BATCH_FILES));
            assert!((walk_batch_files(&(po), SORT_BATCH_FILES) == SORT_BATCH_FILES));
            assert!(((16usize / PAR_ZIP_BATCH_FILES) >= 8usize));
            let (s1, st1, sout1) = (archive_dir_at(
                &(root),
                &([
                    "-z".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
                1,
            ))?;
            let (s8, st8, sout8) = (archive_dir_at(
                &(root),
                &([
                    "-z".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
                8,
            ))?;
            assert!((((s1.matched && !(s1.had_error)) && s8.matched) && !(s8.had_error)));
            assert!((sout8 == sout1));
            assert!(((st1.searches == 16) && (st8.searches == 16)));
            assert!(((st1.matched_files == 16) && (st8.matched_files == 16)));
            assert!(((st1.lines == 32) && (st8.lines == 32)));
            assert!(((st1.bytes > 0) && (st1.bytes == st8.bytes)));
            assert!((st1.matches == st8.matches));
            assert!((st1.bytes_printed == st8.bytes_printed));
            let (u1, ut1, uout1) =
                (archive_dir_at(&(root), &(["-z".to_owned(), "needle".to_owned()]), 1))?;
            let (u8, ut8, uout8) =
                (archive_dir_at(&(root), &(["-z".to_owned(), "needle".to_owned()]), 8))?;
            assert!((((u1.matched && !(u1.had_error)) && u8.matched) && !(u8.had_error)));
            assert!(archive_lines_eq(&(uout1), &(uout8)));
            assert!(((ut1.searches == ut8.searches) && (ut1.matched_files == ut8.matched_files)));
            assert!(
                (((ut1.lines == ut8.lines) && (ut1.bytes == ut8.bytes))
                    && (ut1.matches == ut8.matches))
            );
            assert!((ut1.bytes_printed == ut8.bytes_printed));
            let (l1, _lt1, lout1) = (archive_dir_at(
                &(root),
                &([
                    "-z".to_owned(),
                    "-l".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
                1,
            ))?;
            let (l8, _lt8, lout8) = (archive_dir_at(
                &(root),
                &([
                    "-z".to_owned(),
                    "-l".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
                8,
            ))?;
            assert!(((l1.matched && l8.matched) && (lout8 == lout1)));
            assert!((std_text_count(&(lout1), "\n".to_owned()) == 16));
            let (c1, ct1, cout1) = (archive_dir_at(
                &(root),
                &([
                    "-z".to_owned(),
                    "-c".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
                1,
            ))?;
            let (c8, ct8, cout8) = (archive_dir_at(
                &(root),
                &([
                    "-z".to_owned(),
                    "-c".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
                8,
            ))?;
            assert!(((c1.matched && c8.matched) && (cout8 == cout1)));
            assert!((std_text_count(&(cout1), "\n".to_owned()) == 16));
            assert!(((ct1.lines == 32) && (ct8.lines == 32)));
            let (_m1, mt1, mout1) = (archive_dir_at(
                &(root),
                &([
                    "-z".to_owned(),
                    "-m".to_owned(),
                    "1".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
                1,
            ))?;
            let (_m8, mt8, mout8) = (archive_dir_at(
                &(root),
                &([
                    "-z".to_owned(),
                    "-m".to_owned(),
                    "1".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
                8,
            ))?;
            assert!((((mout8 == mout1) && (mt1.lines == 16)) && (mt8.lines == 16)));
            let (q1, _qt1, qout1) = (archive_dir_at(
                &(root),
                &([
                    "-z".to_owned(),
                    "-q".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
                1,
            ))?;
            let (q8, _qt8, qout8) = (archive_dir_at(
                &(root),
                &([
                    "-z".to_owned(),
                    "-q".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
                8,
            ))?;
            assert!((((q1.matched && q8.matched) && !(q1.had_error)) && !(q8.had_error)));
            assert!(((qout1 == "") && (qout8 == "")));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:252
/// -z multi-file worker parity keeps the walked binary NUL rule (issue #11)
#[test]
fn test_compression_tests_252() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zw-par-bin".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut body: Vec<u8> = ("needle before\n").as_bytes().to_vec();
            (body).push(0u8);
            let mut tail: Vec<u8> = ("needle after\nmore\n").as_bytes().to_vec();
            (body).extend_from_slice(&((tail).as_slice()));
            (archive_write_both(&(root), "bin", &((body).as_slice())))?;
            let mut plain: Vec<u8> = ("needle text\n").as_bytes().to_vec();
            (archive_write_both(&(root), "txt", &((plain).as_slice())))?;
            let (b1, bt1, bout1) = (archive_dir_at(
                &(root),
                &([
                    "-z".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
                1,
            ))?;
            let (b8, bt8, bout8) = (archive_dir_at(
                &(root),
                &([
                    "-z".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
                8,
            ))?;
            assert!((((b1.matched && b8.matched) && !(b1.had_error)) && !(b8.had_error)));
            assert!((bout8 == bout1));
            assert!(((bt1.searches == bt8.searches) && (bt1.matched_files == bt8.matched_files)));
            assert!(
                (((bt1.lines == bt8.lines) && (bt1.bytes == bt8.bytes))
                    && (bt1.matches == bt8.matches))
            );
            assert!((bout1).contains("needle before"));
            assert!(!((bout1).contains("needle after")));
            let (_u1, _ut1, uout1) =
                (archive_dir_at(&(root), &(["-z".to_owned(), "needle".to_owned()]), 1))?;
            let (_u8, _ut8, uout8) =
                (archive_dir_at(&(root), &(["-z".to_owned(), "needle".to_owned()]), 8))?;
            assert!(archive_lines_eq(&(uout1), &(uout8)));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:282
/// -z reports a corrupt gzip on stderr and exits 2, and a walk gets a clean reason
#[test]
fn test_compression_tests_282() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemStdio,std.sys.SystemEnv,std.os.Libc,std.tasks.Tasks.Deterministic,std.sys.Clock.Live",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zw-bad".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut bad: String = (t_text(&(root), "bad.txt.gz", "this is not gzip data\n"))?;
            let mut zopts: Options = (t_opts(&(["-z".to_owned(), "needle".to_owned()])))?;
            let mut zeng: Engine = (Engine_new(&(zopts)))?;
            let mut zsink: Bytes = Vec::<u8>::new();
            let mut zctx: Ctx = Ctx_new(0, 0);
            let mut code: i32 = match (|| -> Result<_, Many> {
                Ok({
                    let _h = (search_compressed_path(
                        (bad).as_bytes(),
                        &(zopts),
                        &(zeng),
                        false,
                        Shape::Plain,
                        &mut (zsink),
                        &mut (zctx),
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
            assert!(is_zip_err(code));
            assert!((zip_err_message(code) == "not a valid compressed file"));
            assert!(
                (fmt_errno_msg((bad).as_bytes(), code)
                    == format!("bgrep: {}: not a valid compressed file", bad))
            );
            let mut res: RunResult = (run_with_args(
                &(["-z".to_owned(), "needle".to_owned(), (bad).to_owned()]),
                &(vec![]),
            ))?;
            assert!((res.had_error && !(res.matched)));
            assert!(
                (exit_code_for(RunResult {
                    matched: res.matched,
                    had_error: res.had_error,
                    quiet: false
                }) == 2u8)
            );
            let mut ok: String = (t_text(&(root), "ok.txt", "needle fine\n"))?;
            let (matched, had_error, out) = (search_archive_dir(
                &(root),
                &([
                    "-z".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((matched && had_error));
            assert!((out == format!("{}:needle fine\n", ok)));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:319
/// -z walks and reads bzip2 files through the tool fallback
#[test]
fn test_compression_tests_319() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zw-bz2".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut src: String = (t_text(&(root), "src.txt", "needle bz2\n"))?;
            let mut bz: String = t_host_join(&(root), "a.txt.bz2");
            let mut made: bool = compress_with(
                "bzip2",
                &(["-z".to_owned(), "-c".to_owned()]),
                &(src),
                &(bz),
            );
            if made {
                let (hit, out) = (t_zip(&(bz), &(["-z".to_owned(), "needle".to_owned()])))?;
                assert!((hit.matched && (out == format!("{}:needle bz2\n", bz))));
                let (matched, had_error, out_w) = (search_archive_dir(
                    &(root),
                    &([
                        "-z".to_owned(),
                        "--sort".to_owned(),
                        "path".to_owned(),
                        "needle".to_owned(),
                    ]),
                ))?;
                assert!((matched && !(had_error)));
                assert!((out_w == format!("{}:needle bz2\n{}:needle bz2\n", bz, src)));
            };
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:340
/// -z starts a fresh -A/-B/-C window for every explicit compressed file
#[test]
fn test_compression_tests_340() -> Result<(), TestError> {
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zw-ctx".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut b1: Vec<u8> = ("m1 needle\nm2\nm3\n").as_bytes().to_vec();
            let mut b2: Vec<u8> = ("m4\nneedle late\nm6\n").as_bytes().to_vec();
            let mut g1: String = (archive_write_gz(&(root), "a.txt.gz", &((b1).as_slice())))?;
            let mut g2: String = (archive_write_gz(&(root), "b.txt.gz", &((b2).as_slice())))?;
            let (m, out) = (archive_zip_seq(
                &(vec![(g1).to_owned(), (g2).to_owned()]),
                &([
                    "-z".to_owned(),
                    "-C".to_owned(),
                    "1".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!(m);
            assert!(
                (out == format!(
                    "{}:m1 needle\n{}-m2\n--\n{}-m4\n{}:needle late\n{}-m6\n",
                    g1, g1, g2, g2, g2
                ))
            );
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:358
/// -z runs the real NUL check on decoded bytes instead of dumping them
#[test]
fn test_compression_tests_358() -> Result<(), TestError> {
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zw-bin".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut head: Vec<u8> = ("BM\n").as_bytes().to_vec();
            let mut tail: Vec<u8> = ("xyz\n").as_bytes().to_vec();
            let mut body: Vec<u8> = Vec::<u8>::new();
            (body).extend_from_slice(&((head).as_slice()));
            (body).push(0u8);
            (body).extend_from_slice(&((tail).as_slice()));
            let mut gz: String = (archive_write_gz(&(root), "bin.txt.gz", &((body).as_slice())))?;
            let (hb, outb) = (t_zip(&(gz), &(["-z".to_owned(), "BM".to_owned()])))?;
            assert!(hb.matched);
            assert!((outb).contains("binary file matches (found \"\\0\" byte around offset 3)"));
            assert!((count_nuls(&(outb)) == 0));
            assert!(!((outb).contains("xyz")));
            let (ha, outa) = (t_zip(
                &(gz),
                &(["-z".to_owned(), "-a".to_owned(), "BM".to_owned()]),
            ))?;
            assert!((ha.matched && (outa).contains("BM")));
            let (hm, outm) = (t_zip(&(gz), &(["-z".to_owned(), "needle".to_owned()])))?;
            assert!((!(hm.matched) && (outm.len() == 0)));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:389
/// -z counts and records every match after a NUL in the decoded stream
#[test]
fn test_compression_tests_389() -> Result<(), TestError> {
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zw-nul-count".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut src: String = std_path_join(&(root), "zero.txt");
            let mut body: Vec<u8> = Vec::<u8>::with_capacity(64);
            let mut z: usize = 0;
            while (z < 8) {
                (body).push(0u8);
                z = (z + 1);
            }
            let mut two: Vec<u8> = ("needle\nneedle\n").as_bytes().to_vec();
            (body).extend_from_slice(&((two).as_slice()));
            (std_sys_Fs_write(&(src), &(body)))?;
            let mut gz: String = std_path_join(&(root), "zero.txt.gz");
            assert!(compress_with("gzip", &(["-c".to_owned()]), &(src), &(gz)));
            let (hc, outc) = (t_zip(
                &(gz),
                &(["-z".to_owned(), "-c".to_owned(), "needle".to_owned()]),
            ))?;
            assert!((hc.matched && (hc.matched_lines == 2)));
            assert!((outc == format!("{}:2\n", gz)));
            let (hcm, outcm) = (t_zip(
                &(gz),
                &([
                    "-z".to_owned(),
                    "--count-matches".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((hcm.matched && (outcm == format!("{}:2\n", gz))));
            let (hl, outl) = (t_zip(
                &(gz),
                &(["-z".to_owned(), "-l".to_owned(), "needle".to_owned()]),
            ))?;
            assert!((hl.matched && (outl == format!("{}\n", gz))));
            let (hj, outj) = (t_zip(
                &(gz),
                &(["-z".to_owned(), "--json".to_owned(), "needle".to_owned()]),
            ))?;
            assert!(((hj.matched && (hj.matched_lines == 2)) && (hj.matches == 2)));
            assert!((outj).contains("\"binary_offset\":0"));
            assert!((outj).contains("\"type\":\"match\""));
            let (hd, outd) = (t_zip(&(gz), &(["-z".to_owned(), "needle".to_owned()])))?;
            assert!((hd.matched && (count_nuls(&(outd)) == 0)));
            assert!((outd).contains("binary file matches (found \"\\0\" byte around offset 0)"));
            let mut many: String = std_path_join(&(root), "many.txt");
            let mut big: Vec<u8> = Vec::<u8>::with_capacity(4096);
            let mut i: usize = 0;
            while (i < 8) {
                (big).push(0u8);
                i = (i + 1);
            }
            let mut line: Vec<u8> = ("needle\n").as_bytes().to_vec();
            let mut j: usize = 0;
            while (j < 199) {
                (big).extend_from_slice(&((line).as_slice()));
                j = (j + 1);
            }
            (std_sys_Fs_write(&(many), &(big)))?;
            let mut mgz: String = std_path_join(&(root), "many.txt.gz");
            assert!(compress_with("gzip", &(["-c".to_owned()]), &(many), &(mgz)));
            let (hm, outm) = (t_zip(
                &(mgz),
                &(["-z".to_owned(), "-c".to_owned(), "needle".to_owned()]),
            ))?;
            assert!((hm.matched && (outm == format!("{}:199\n", mgz))));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:439
pub fn compressed_write(mut root: &str, mut name: &str, mut body: &str) -> Result<String, IoError> {
    Ok({
        let mut p: String = std_path_join(root, name);
        (std_sys_Fs_write(&(p), &((body).as_bytes().to_vec())))?;
        (p).to_owned()
    })
}

// apps/bgrep/compression_tests.blood:446
pub fn compressed_write_bytes(
    mut root: &str,
    mut name: &str,
    mut bytes: &Vec<u8>,
) -> Result<String, IoError> {
    Ok({
        let mut p: String = std_path_join(root, name);
        (std_sys_Fs_write(&(p), &(*bytes)))?;
        (p).to_owned()
    })
}

// apps/bgrep/compression_tests.blood:453
pub fn compressed_needle_body(mut size: usize) -> Vec<u8> {
    let mut line: String = "needle line with some padding text\n".to_owned();
    let mut block: Vec<u8> = Vec::<u8>::with_capacity(4096usize);
    while ((block).len() < 4096usize) {
        for i in 0..line.len() {
            (block).push((line).as_bytes()[i]);
        }
    }
    let mut body: Vec<u8> = Vec::<u8>::with_capacity(size);
    while ((body).len() < size) {
        let mut room: usize = (size - (body).len());
        if (room >= (block).len()) {
            (body).extend_from_slice(&((block).as_slice()));
        } else {
            (body).extend_from_slice(&(&((block).as_slice())[0..room]));
        };
    }
    body.clone()
}

// apps/bgrep/compression_tests.blood:471
/// v016 -z streams a large gzip and a zero bomb in O(1) memory
#[test]
fn test_compression_tests_471() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-z16-mem".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut big: String = (compressed_write_bytes(
                &(root),
                "big.txt",
                &(compressed_needle_body(8_388_608usize)),
            ))?;
            let mut big_gz: String = std_path_join(&(root), "big.txt.gz");
            assert!(compress_with(
                "gzip",
                &(["-c".to_owned()]),
                &(big),
                &(big_gz)
            ));
            let mut h0: usize = std_perf_heap_bytes();
            let (hit, _out) = (t_zip(
                &(big_gz),
                &(["-z".to_owned(), "-c".to_owned(), "needle".to_owned()]),
            ))?;
            let mut h1: usize = std_perf_heap_bytes();
            assert!(hit.matched);
            assert!((hit.matched_lines > 200_000usize));
            assert!(((if (h1 >= h0) { (h1 - h0) } else { 0usize }) < 4_194_304usize));
            let mut zeros: Bytes = (8_388_608usize).zeroed();
            let mut bomb: String =
                (compressed_write_bytes(&(root), "bomb.bin", &((zeros).into_vec())))?;
            let mut bomb_gz: String = std_path_join(&(root), "bomb.bin.gz");
            assert!(compress_with(
                "gzip",
                &(["-c".to_owned()]),
                &(bomb),
                &(bomb_gz)
            ));
            let mut b0: usize = std_perf_heap_bytes();
            let (bhit, bout) = (t_zip(&(bomb_gz), &(["-z".to_owned(), "needle".to_owned()])))?;
            let mut b1: usize = std_perf_heap_bytes();
            assert!((!(bhit.matched) && (bout.len() == 0)));
            assert!(((if (b1 >= b0) { (b1 - b0) } else { 0usize }) < 2_097_152usize));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:503
/// v016 -z emits matches decoded before a late truncation or CRC failure, and -l still lists
#[test]
fn test_compression_tests_503() -> Result<(), TestError> {
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-z16-late".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut body: Vec<u8> = compressed_needle_body(262_144usize);
            let mut src: String = (compressed_write_bytes(&(root), "src.txt", &(body)))?;
            let mut full: String = std_path_join(&(root), "full.txt.gz");
            assert!(compress_with("gzip", &(["-c".to_owned()]), &(src), &(full)));
            let mut gz: Vec<u8> = (std_sys_Fs_read(full.to_owned()))?;
            assert!(((gz).len() > 8usize));
            let mut cut: Vec<u8> = Vec::<u8>::with_capacity(((gz).len() - 4usize));
            (cut).extend_from_slice(&(&((gz).as_slice())[0..((gz).len() - 4usize)]));
            let mut trunc: String = (compressed_write_bytes(&(root), "trunc.txt.gz", &(cut)))?;
            let mut tsink: Bytes = Vec::<u8>::new();
            let mut tctx: Ctx = Ctx_new(0, 0);
            let mut topts: Options = (t_opts(&(["-z".to_owned(), "needle".to_owned()])))?;
            let mut teng: Engine = (Engine_new(&(topts)))?;
            match (|| -> Result<_, Many> {
                Ok({
                    let mut _h: FileHit = (search_compressed_path(
                        (trunc).as_bytes(),
                        &(topts),
                        &(teng),
                        false,
                        file_shape(&(topts)),
                        &mut (tsink),
                        &mut (tctx),
                        SinkMode::Buffer,
                    ))?;
                })
            })() {
                Ok(value) => value,
                Err(Many::Errno(Errno { code: code })) => {
                    assert!(is_zip_err(code))
                }
                Err(Many::NotFound(NotFound {})) => {
                    assert!(false)
                }
                Err(e) => unreachable!("{e:?}"),
            };
            assert!(((tsink).len() > 0usize));
            assert!(std_text_contains(
                &(String::from_utf8_lossy(&((tsink).as_slice())).into_owned()),
                "needle line with some padding text\n".to_owned()
            ));
            let mut lsink: Bytes = Vec::<u8>::new();
            let mut lctx: Ctx = Ctx_new(0, 0);
            let mut lopts: Options =
                (t_opts(&(["-z".to_owned(), "-l".to_owned(), "needle".to_owned()])))?;
            let mut leng: Engine = (Engine_new(&(lopts)))?;
            let mut lpath: String = match (|| -> Result<_, Many> {
                Ok({
                    let mut lh: FileHit = (search_compressed_path(
                        (trunc).as_bytes(),
                        &(lopts),
                        &(leng),
                        false,
                        file_shape(&(lopts)),
                        &mut (lsink),
                        &mut (lctx),
                        SinkMode::Buffer,
                    ))?;
                    assert!(lh.matched);
                    "ok".to_owned()
                })
            })() {
                Ok(value) => value,
                Err(Many::Errno(Errno { code: code })) => {
                    if is_zip_err(code) {
                        "ok".to_owned()
                    } else {
                        "bad".to_owned()
                    }
                }
                Err(Many::NotFound(NotFound {})) => "missing".to_owned(),
                Err(e) => unreachable!("{e:?}"),
            };
            assert!((lpath == "ok"));
            assert!(
                (String::from_utf8_lossy(&((lsink).as_slice())).into_owned()
                    == format!("{}\n", trunc))
            );
            let mut bad: Vec<u8> = Vec::<u8>::with_capacity((gz).len());
            (bad).extend_from_slice(&((gz).as_slice()));
            *bad.last_mut().unwrap() = ((bad)[((bad).len() - 1usize)] ^ 0xffu8);
            let mut badpath: String = (compressed_write_bytes(&(root), "badcrc.txt.gz", &(bad)))?;
            let mut bsink: Bytes = Vec::<u8>::new();
            let mut bctx: Ctx = Ctx_new(0, 0);
            let mut bopts: Options = (t_opts(&(["-z".to_owned(), "needle".to_owned()])))?;
            let mut beng: Engine = (Engine_new(&(bopts)))?;
            match (|| -> Result<_, Many> {
                Ok({
                    let mut _h: FileHit = (search_compressed_path(
                        (badpath).as_bytes(),
                        &(bopts),
                        &(beng),
                        false,
                        file_shape(&(bopts)),
                        &mut (bsink),
                        &mut (bctx),
                        SinkMode::Buffer,
                    ))?;
                })
            })() {
                Ok(value) => value,
                Err(Many::Errno(Errno { code: code })) => {
                    assert!(is_zip_err(code))
                }
                Err(Many::NotFound(NotFound {})) => {
                    assert!(false)
                }
                Err(e) => unreachable!("{e:?}"),
            };
            assert!(((bsink).len() > 0usize));
            assert!(std_text_contains(
                &(String::from_utf8_lossy(&((bsink).as_slice())).into_owned()),
                "needle line with some padding text\n".to_owned()
            ));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:569
/// v016 -z sniffs magic, so uppercase and extensionless compressed files decode in a walk
#[test]
fn test_compression_tests_569() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-z16-magic".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut src: String = (compressed_write(&(root), "src.txt", "needle magic\n"))?;
            let mut upper: String = std_path_join(&(root), "B.GZ");
            let mut plain: String = std_path_join(&(root), "noext");
            let mut xz: String = std_path_join(&(root), "C.XZ");
            assert!(compress_with(
                "gzip",
                &(["-c".to_owned()]),
                &(src),
                &(upper)
            ));
            assert!(compress_with(
                "gzip",
                &(["-c".to_owned()]),
                &(src),
                &(plain)
            ));
            let mut have_xz: bool = compress_with("xz", &(["-c".to_owned()]), &(src), &(xz));
            assert!(zip_file_is_compressed((upper).as_bytes()));
            assert!(zip_file_is_compressed((plain).as_bytes()));
            let (matched, had_error, out) = (search_archive_dir(
                &(root),
                &([
                    "-z".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((matched && !(had_error)));
            assert!((out).contains(&(format!("{}:needle magic\n", upper))));
            assert!((out).contains(&(format!("{}:needle magic\n", plain))));
            if have_xz {
                assert!(zip_file_is_compressed((xz).as_bytes()));
                assert!((out).contains(&(format!("{}:needle magic\n", xz))));
            };
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:596
/// v016 -z tolerates zero padding after a complete gzip member
#[test]
fn test_compression_tests_596() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-z16-pad".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut src: String = (compressed_write(&(root), "pad.txt", "needle padded\n"))?;
            let mut gz: String = std_path_join(&(root), "pad.txt.gz");
            assert!(compress_with("gzip", &(["-c".to_owned()]), &(src), &(gz)));
            let mut raw: Vec<u8> = (std_sys_Fs_read(gz.to_owned()))?;
            let mut padded: Vec<u8> = Vec::<u8>::with_capacity(((raw).len() + 4usize));
            (padded).extend_from_slice(&((raw).as_slice()));
            (padded).push(0u8);
            (padded).push(0u8);
            (padded).push(0u8);
            let mut padpath: String = (compressed_write_bytes(&(root), "pad2.txt.gz", &(padded)))?;
            let (hit, out) = (t_zip(&(padpath), &(["-z".to_owned(), "needle".to_owned()])))?;
            assert!((hit.matched && (out == format!("{}:needle padded\n", padpath))));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:616
/// v016 -z applies -E and BOM transcoding to the decoded bytes
#[test]
fn test_compression_tests_616() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-z16-enc".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut text: String = "needle utf16 line\n".to_owned();
            let mut le: Vec<u8> = Vec::<u8>::with_capacity(((text.len() * 2usize) + 2usize));
            (le).push(0xffu8);
            (le).push(0xfeu8);
            for i in 0..text.len() {
                (le).push((text).as_bytes()[i]);
                (le).push(0u8);
            }
            let mut be: Vec<u8> = Vec::<u8>::with_capacity(((text.len() * 2usize) + 2usize));
            (be).push(0xfeu8);
            (be).push(0xffu8);
            for i in 0..text.len() {
                (be).push(0u8);
                (be).push((text).as_bytes()[i]);
            }
            let mut le_src: String = (compressed_write_bytes(&(root), "le.txt", &(le)))?;
            let mut be_src: String = (compressed_write_bytes(&(root), "be.txt", &(be)))?;
            let mut le_gz: String = std_path_join(&(root), "le.txt.gz");
            let mut be_gz: String = std_path_join(&(root), "be.txt.gz");
            assert!(compress_with(
                "gzip",
                &(["-c".to_owned()]),
                &(le_src),
                &(le_gz)
            ));
            assert!(compress_with(
                "gzip",
                &(["-c".to_owned()]),
                &(be_src),
                &(be_gz)
            ));
            let (hle, ole) = (t_zip(
                &(le_gz),
                &([
                    "-z".to_owned(),
                    "-E".to_owned(),
                    "auto".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((hle.matched && (ole).contains("needle utf16 line")));
            let (hbe, obe) = (t_zip(
                &(be_gz),
                &([
                    "-z".to_owned(),
                    "-E".to_owned(),
                    "auto".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((hbe.matched && (obe).contains("needle utf16 line")));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:642
/// v016 -z decodes bzip2 and xz inside a directory walk and on stdin
#[test]
fn test_compression_tests_642() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-z16-tools".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut src: String = (compressed_write(&(root), "a_src.txt", "needle tool walk\n"))?;
            let mut bz: String = std_path_join(&(root), "b.txt.bz2");
            let mut xx: String = std_path_join(&(root), "c.txt.xz");
            let mut have_bz: bool = compress_with(
                "bzip2",
                &(["-z".to_owned(), "-c".to_owned()]),
                &(src),
                &(bz),
            );
            let mut have_xz: bool = compress_with("xz", &(["-c".to_owned()]), &(src), &(xx));
            if (have_bz || have_xz) {
                let (matched, had_error, out) = (search_archive_dir(
                    &(root),
                    &([
                        "-z".to_owned(),
                        "--sort".to_owned(),
                        "path".to_owned(),
                        "needle".to_owned(),
                    ]),
                ))?;
                assert!((matched && !(had_error)));
                assert!((out).contains(&(format!("{}:needle tool walk\n", src))));
                if have_bz {
                    assert!((out).contains(&(format!("{}:needle tool walk\n", bz))));
                };
                if have_xz {
                    assert!((out).contains(&(format!("{}:needle tool walk\n", xx))));
                };
            };
            if have_bz {
                let mut bytes: Vec<u8> = (std_sys_Fs_read(bz.to_owned()))?;
                let mut sink: Bytes = Vec::<u8>::new();
                let mut ctx: Ctx = Ctx_new(0, 0);
                let mut opts: Options = (t_opts(&(["-z".to_owned(), "needle".to_owned()])))?;
                let mut head: Vec<u8> = Vec::<u8>::with_capacity(4usize);
                for i in 0..4usize {
                    (head).push(((bytes).as_slice())[i]);
                }
                let mut h: FileHit = (search_compressed_stdin(
                    ("<stdin>").as_bytes(),
                    &(opts),
                    &((Engine_new(&(opts)))?),
                    false,
                    file_shape(&(opts)),
                    (bytes),
                    &((head).as_slice()),
                    &mut (sink),
                    &mut (ctx),
                    SinkMode::Buffer,
                ))?;
                assert!(h.matched);
                assert!(std_text_contains(
                    &(String::from_utf8_lossy(&((sink).as_slice())).into_owned()),
                    "needle tool walk\n".to_owned()
                ));
            };
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:675
/// v016 -z --null-data and -U feed the decoded bytes through the plain record/multiline paths
#[test]
fn test_compression_tests_675() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-z16-record".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut rec: Vec<u8> = ("alpha\0beta\nneedle here\0gamma needle\0")
                .as_bytes()
                .to_vec();
            let mut recpath: String = (compressed_write_bytes(&(root), "rec.bin", &(rec)))?;
            let mut rec_gz: String = std_path_join(&(root), "rec.bin.gz");
            assert!(compress_with(
                "gzip",
                &(["-c".to_owned()]),
                &(recpath),
                &(rec_gz)
            ));
            let (hr, or) = (t_zip(
                &(rec_gz),
                &([
                    "-z".to_owned(),
                    "--null-data".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            assert!((hr.matched && (hr.matched_lines == 2usize)));
            assert!((or).contains("beta\nneedle here"));
            assert!((or).contains("gamma needle"));
            let mut ml: String = (compressed_write(&(root), "ml.txt", "first\nsecond\nthird\n"))?;
            let mut ml_gz: String = std_path_join(&(root), "ml.txt.gz");
            assert!(compress_with("gzip", &(["-c".to_owned()]), &(ml), &(ml_gz)));
            let (hm, om) = (t_zip(
                &(ml_gz),
                &(["-z".to_owned(), "-U".to_owned(), "first\nsecond".to_owned()]),
            ))?;
            assert!(hm.matched);
            assert!((om).contains("first"));
            assert!((om).contains("second"));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:701
/// v016 -z explicit binary scans NULs whole for -c/--json and hides post-NUL lines otherwise
#[test]
fn test_compression_tests_701() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-z16-nul".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut body: Vec<u8> = ("\0\0needle\n").as_bytes().to_vec();
            let mut src: String = (compressed_write_bytes(&(root), "nul.bin", &(body)))?;
            let mut gz: String = std_path_join(&(root), "nul.bin.gz");
            assert!(compress_with("gzip", &(["-c".to_owned()]), &(src), &(gz)));
            let (hd, od) = (t_zip(&(gz), &(["-z".to_owned(), "needle".to_owned()])))?;
            assert!(hd.matched);
            assert!((count_nuls(&(od)) == 0usize));
            assert!(!((od).contains("needle\n")));
            assert!((od).contains("binary file matches (found \"\\0\" byte around offset 0)"));
            let (hc, oc) = (t_zip(
                &(gz),
                &(["-z".to_owned(), "-c".to_owned(), "needle".to_owned()]),
            ))?;
            assert!(
                ((hc.matched && (hc.matched_lines == 1usize)) && (oc == format!("{}:1\n", gz)))
            );
            let (hj, oj) = (t_zip(
                &(gz),
                &(["-z".to_owned(), "--json".to_owned(), "needle".to_owned()]),
            ))?;
            assert!((hj.matched && (hj.matches == 1usize)));
            assert!((oj).contains("\"binary_offset\":0"));
            assert!((oj).contains("\"bytes_searched\":9"));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:729
pub const ZL_LINES: usize = 29_972;

// apps/bgrep/compression_tests.blood:730
pub const ZL_BODY: usize = 1_049_020;

// apps/bgrep/compression_tests.blood:734
pub const ZL_COPIES: usize = 130;

// apps/bgrep/compression_tests.blood:738
pub fn large_archive_concat(
    mut root: &str,
    mut name: &str,
    mut one: &str,
    mut copies: usize,
) -> Result<String, IoError> {
    Ok({
        let mut unit: Vec<u8> = (std_sys_Fs_read(one.to_owned()))?;
        let mut all: Vec<u8> = Vec::<u8>::with_capacity(((unit).len() * copies));
        for _i in 0..copies {
            (all).extend_from_slice(&((unit).as_slice()));
        }
        (compressed_write_bytes(root, name, &(all)))?
    })
}

// apps/bgrep/compression_tests.blood:745
/// zlarge -z streams a tool archive past the capture ceiling on every path in bounded memory
#[test]
fn test_compression_tests_745() -> Result<(), TestError> {
    if (std_os_target_os() == 2u8) {
        return Ok(());
    };
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zlarge".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut src: String =
                (compressed_write_bytes(&(root), "unit.txt", &(compressed_needle_body(ZL_BODY))))?;
            let mut one: String = std_path_join(&(root), "unit.xz");
            if compress_with("xz", &(["-c".to_owned(), "-1".to_owned()]), &(src), &(one)) {
                let mut sub: String = std_path_join(&(root), "walk");
                (std_sys_Fs_create_dir(sub.to_owned()))?;
                let mut big: String =
                    (large_archive_concat(&(sub), "big.log.xz", &(one), ZL_COPIES))?;
                let mut want: usize = (ZL_LINES * ZL_COPIES);
                let mut h0: usize = std_perf_heap_bytes();
                let (hit, out) = (t_zip(
                    &(big),
                    &(["-z".to_owned(), "-c".to_owned(), "needle".to_owned()]),
                ))?;
                let mut h1: usize = std_perf_heap_bytes();
                assert!((hit.matched && (hit.matched_lines == want)));
                assert!((out == format!("{}:{}\n", big, want)));
                assert!(((if (h1 >= h0) { (h1 - h0) } else { 0usize }) < 4_194_304usize));
                let (matched, had_error, wout) = (search_archive_dir(
                    &(sub),
                    &(["-z".to_owned(), "-c".to_owned(), "needle".to_owned()]),
                ))?;
                assert!((matched && !(had_error)));
                assert!((wout == format!("{}:{}\n", big, want)));
                let mut bytes: Vec<u8> = (std_sys_Fs_read(big.to_owned()))?;
                let mut head: Vec<u8> = Vec::<u8>::with_capacity(8usize);
                (head).extend_from_slice(&(&((bytes).as_slice())[0..8]));
                let mut sink: Bytes = Vec::<u8>::new();
                let mut ctx: Ctx = Ctx_new(0, 0);
                let mut opts: Options =
                    (t_opts(&(["-z".to_owned(), "-c".to_owned(), "needle".to_owned()])))?;
                let mut sh: FileHit = (search_compressed_stdin(
                    ("<stdin>").as_bytes(),
                    &(opts),
                    &((Engine_new(&(opts)))?),
                    false,
                    file_shape(&(opts)),
                    (bytes),
                    &((head).as_slice()),
                    &mut (sink),
                    &mut (ctx),
                    SinkMode::Buffer,
                ))?;
                assert!((sh.matched_lines == want));
            };
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:788
pub fn large_archive_cut_search(
    mut root: &str,
    mut unit: &str,
    mut name: &str,
    mut cutname: &str,
) -> Result<(i32, usize), Many> {
    Ok({
        let mut whole: String = (large_archive_concat(root, name, unit, 4usize))?;
        let mut all: Vec<u8> = (std_sys_Fs_read(whole.to_owned()))?;
        let mut keep: usize = (((all).len() * 5usize) / 8usize);
        let mut cut: Vec<u8> = Vec::<u8>::with_capacity(keep);
        (cut).extend_from_slice(&(&((all).as_slice())[0..keep]));
        let mut cutpath: String = (compressed_write_bytes(root, cutname, &(cut)))?;
        let mut sink: Bytes = Vec::<u8>::new();
        let mut ctx: Ctx = Ctx_new(0, 0);
        let mut opts: Options = (t_opts(&(["-z".to_owned(), "needle".to_owned()])))?;
        let mut code: i32 = match (|| -> Result<_, Many> {
            Ok({
                let mut _h: FileHit = (search_compressed_path(
                    (cutpath).as_bytes(),
                    &(opts),
                    &((Engine_new(&(opts)))?),
                    false,
                    file_shape(&(opts)),
                    &mut (sink),
                    &mut (ctx),
                    SinkMode::Buffer,
                ))?;
                0
            })
        })() {
            Ok(value) => value,
            Err(Many::Errno(Errno { code: code })) => code,
            Err(Many::NotFound(NotFound {})) => -(1),
            Err(Many::rx_Refused(rx_Refused { .. })) => -(1),
            Err(e) => unreachable!("{e:?}"),
        };
        (
            code,
            std_text_count(
                &(String::from_utf8_lossy(&((sink).as_slice())).into_owned()),
                "\n".to_owned(),
            ),
        )
    })
}

// apps/bgrep/compression_tests.blood:809
/// zlarge -z reports the prefix of a truncated tool archive and refuses it as a tool failure
#[test]
fn test_compression_tests_809() -> Result<(), TestError> {
    if (std_os_target_os() == 2u8) {
        return Ok(());
    };
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zlarge-cut".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut src: String =
                (compressed_write_bytes(&(root), "unit.txt", &(compressed_needle_body(ZL_BODY))))?;
            let mut one: String = std_path_join(&(root), "unit.xz");
            if compress_with("xz", &(["-c".to_owned(), "-1".to_owned()]), &(src), &(one)) {
                let (code, lines) =
                    (large_archive_cut_search(&(root), &(one), "many.xz", "cut.xz"))?;
                assert!((code == zip_err_code(DecompressError::ToolFailed)));
                assert!(((lines >= (2usize * ZL_LINES)) && (lines < (4usize * ZL_LINES))));
            };
            let mut one_bz: String = std_path_join(&(root), "unit.bz2");
            if compress_with(
                "bzip2",
                &(["-z".to_owned(), "-c".to_owned()]),
                &(src),
                &(one_bz),
            ) {
                let (code, lines) =
                    (large_archive_cut_search(&(root), &(one_bz), "many.bz2", "cut.bz2"))?;
                assert!((code == zip_err_code(DecompressError::ToolFailed)));
                assert!(((lines >= (2usize * ZL_LINES)) && (lines < (4usize * ZL_LINES))));
            };
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:834
/// zlarge a tool stream stopped early is killed and reaped
#[test]
fn test_compression_tests_834() -> Result<(), TestError> {
    if (std_os_target_os() == 2u8) {
        return Ok(());
    };
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zlarge-stop".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut src: String =
                (compressed_write_bytes(&(root), "unit.txt", &(compressed_needle_body(ZL_BODY))))?;
            let mut one: String = std_path_join(&(root), "unit.xz");
            if compress_with("xz", &(["-c".to_owned(), "-1".to_owned()]), &(src), &(one)) {
                let mut big: String = (large_archive_concat(&(root), "stop.xz", &(one), 16usize))?;
                let mut fd = (std_os_open(big.to_owned(), 0, 0))?;

                let mut head: Vec<u8> = ("").as_bytes().to_vec();
                (head).extend_from_slice(&(XZ_MAGIC));
                let mut s: DecompressStream =
                    (stream_from_fd((fd).borrow(), &((head).as_slice()), &((big).to_owned()), 0))?;
                let mut out: Vec<u8> = vec![];
                let mut first: Option<usize> = (stream_next(&mut (s), &mut (out), STREAM_CHUNK))?;
                assert!(matches!(first, Some(_)));
                let mut pid: i32 = s.tool.pid;
                assert!((pid > 0));
                zip_stream_close(&mut (s));
                assert!(((s.tool.pid == 0) && (s.tool.pipe == -(1))));
                let mut gone: bool = {
                    let _layers = layer("std.sys.ProcSys");
                    { (std_sys_ProcSys_kill(pid, 0) != 0) }
                };
                assert!(gone);
                zip_stream_close(&mut (s));
            };
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:866
pub fn large_archive_noise(mut n: usize) -> Vec<u8> {
    let mut hex: String = "0123456789abcdef".to_owned();
    let mut out: Vec<u8> = Vec::<u8>::with_capacity(n);
    let mut rng: std_rand_Rng = std_rand_seeded(0x9e3779b97f4a7c15usize);
    let mut line: usize = 0;
    let mut tag: Vec<u8> = ("needle ").as_bytes().to_vec();
    while (((out).len() + 64usize) <= n) {
        line += 1usize;
        if ((line % 97usize) == 0usize) {
            (out).extend_from_slice(&((tag).as_slice()));
            for _i in 0..56usize {
                (out).push(0x2eu8);
            }
        } else {
            let mut word: usize = 0usize;
            for i in 0..63usize {
                let mut shift: usize = ((i & 15usize) * 4usize);
                if (shift == 0usize) {
                    word = (rng).next();
                };
                (out).push((hex).as_bytes()[((word >> shift) & 15usize)]);
            }
        };
        (out).push(0x0au8);
    }
    out.clone()
}

// apps/bgrep/compression_tests.blood:890
/// zlarge -z decodes a zstd --long archive whose matches reach past 8 MiB
#[test]
fn test_compression_tests_890() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zlarge-long".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut unit: Vec<u8> = large_archive_noise(12_582_912usize);
            let mut per: usize = std_text_count(
                &(String::from_utf8_lossy(&((unit).as_slice())).into_owned()),
                "needle".to_owned(),
            );
            let mut twice: Vec<u8> = Vec::<u8>::with_capacity(((unit).len() * 2usize));
            (twice).extend_from_slice(&((unit).as_slice()));
            (twice).extend_from_slice(&((unit).as_slice()));
            let mut src: String = (compressed_write_bytes(&(root), "twice.txt", &(twice)))?;
            let mut zst: String = std_path_join(&(root), "twice.txt.zst");
            if compress_with(
                "zstd",
                &([
                    "-q".to_owned(),
                    "-1".to_owned(),
                    "--long=27".to_owned(),
                    "-c".to_owned(),
                ]),
                &(src),
                &(zst),
            ) {
                let mut packed: Vec<u8> = (std_sys_Fs_read(zst.to_owned()))?;
                assert!(((packed).len() < (((unit).len() * 3usize) / 2usize)));
                let (hit, out) = (t_zip(
                    &(zst),
                    &(["-z".to_owned(), "-c".to_owned(), "needle".to_owned()]),
                ))?;
                assert!((hit.matched_lines == (2usize * per)));
                assert!((out == format!("{}:{}\n", zst, (2usize * per))));
            };
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:917
pub const ZL_F_DUPFD: i32 = 0;

// apps/bgrep/compression_tests.blood:923
pub fn large_archive_decode_on_stdin(
    mut kind: Compression,
    mut archive: &str,
) -> Result<String, Errno> {
    Ok({
        if (std_os_target_os() == 2u8) {
            return Ok("required".to_owned());
        };
        let mut saved: i32 = match (|| -> Result<_, Errno> {
            Ok({ (std_os_Libc_fcntl(0, F_DUPFD_CLOEXEC, 3))? })
        })() {
            Ok(value) => value,
            Err(Errno { .. }) => -(1),
        };
        let mut fd = (std_os_open(archive.to_owned(), 0, 0))?;

        if (saved >= 0) {
            std_sys_close_raw(0);
        };
        let mut low: i32 = (std_os_Libc_fcntl(((fd).borrow()).raw_fd(), ZL_F_DUPFD, 0))?;
        let mut text: String = if (low != 0) {
            "raced".to_owned()
        } else {
            match (|| -> Result<_, Many> {
                Ok({
                    let mut child: ToolChild = {
                        let _layers = layer("std.sys.ProcSys");
                        { (spawn_tool(kind, 0))? }
                    };
                    let mut s: DecompressStream = tool_stream(kind, child, 0);
                    let mut out: Vec<u8> = vec![];
                    let mut _n: usize = (stream_read_all(&mut (s), &mut (out)))?;
                    String::from_utf8_lossy(&((out).as_slice())).into_owned()
                })
            })() {
                Ok(value) => value,
                Err(Many::DecompressError(DecompressError::ToolMissing)) => "missing".to_owned(),
                Err(Many::DecompressError(DecompressError::ToolFailed)) => "failed".to_owned(),
                Err(Many::DecompressError(DecompressError::ToolRequired)) => "required".to_owned(),
                Err(Many::DecompressError(DecompressError::BadMagic)) => "bad".to_owned(),
                Err(Many::DecompressError(DecompressError::Corrupt)) => "corrupt".to_owned(),
                Err(Many::DecompressError(DecompressError::ChecksumMismatch)) => {
                    "checksum".to_owned()
                }
                Err(Many::DecompressError(DecompressError::Truncated)) => "truncated".to_owned(),
                Err(Many::DecompressError(DecompressError::OutputTooLarge)) => "large".to_owned(),
                Err(Many::Errno(Errno { .. })) => "errno".to_owned(),
                Err(e) => unreachable!("{e:?}"),
            }
        };
        std_sys_close_raw(low);
        if (saved >= 0) {
            let mut _back: i32 = (std_os_Libc_fcntl(saved, ZL_F_DUPFD, 0))?;
            std_sys_close_raw(saved);
        };
        text.to_owned()
    })
}

// apps/bgrep/compression_tests.blood:957
/// zlarge a tool archive opened on a closed stdio descriptor still reaches the tool
#[test]
fn test_compression_tests_957() -> Result<(), TestError> {
    if (std_os_target_os() == 2u8) {
        return Ok(());
    };
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zlarge-fd0".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut want: String = "alpha\nneedle on fd zero\nomega\n".to_owned();
            let mut src: String = (compressed_write(&(root), "low.txt", &(want)))?;
            let mut xz: String = std_path_join(&(root), "low.txt.xz");
            if compress_with("xz", &(["-c".to_owned()]), &(src), &(xz)) {
                let mut got: String = (large_archive_decode_on_stdin(Compression::Xz, &(xz)))?;
                assert!(((got == want) || (got == "raced")));
            };
            let mut bz: String = std_path_join(&(root), "low.txt.bz2");
            if compress_with(
                "bzip2",
                &(["-z".to_owned(), "-c".to_owned()]),
                &(src),
                &(bz),
            ) {
                let mut got: String = (large_archive_decode_on_stdin(Compression::Bzip2, &(bz)))?;
                assert!(((got == want) || (got == "raced")));
            };
            let mut lz: String = std_path_join(&(root), "low.txt.lz4");
            if compress_with("lz4", &(["-q".to_owned(), "-c".to_owned()]), &(src), &(lz)) {
                let mut got: String = (large_archive_decode_on_stdin(Compression::Lz4, &(lz)))?;
                assert!(((got == want) || (got == "raced")));
            };
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:986
/// zlarge -z decodes a .Z archive through uncompress on stdin
#[test]
fn test_compression_tests_986() -> Result<(), TestError> {
    if (std_os_target_os() == 2u8) {
        return Ok(());
    };
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.Tasks.Deterministic",
        );
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zlarge-dotz".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut src: String =
                (compressed_write(&(root), "s.txt", "alpha\nneedle dot z\nomega\n"))?;
            let mut sub: String = std_path_join(&(root), "walk");
            (std_sys_Fs_create_dir(sub.to_owned()))?;
            let mut zp: String = std_path_join(&(sub), "s.txt.Z");
            if compress_with("compress", &(["-c".to_owned()]), &(src), &(zp)) {
                let (hit, out) = (t_zip(&(zp), &(["-z".to_owned(), "needle".to_owned()])))?;
                assert!((hit.matched && (out == format!("{}:needle dot z\n", zp))));
                let (matched, had_error, wout) =
                    (search_archive_dir(&(sub), &(["-z".to_owned(), "needle".to_owned()])))?;
                assert!(((matched && !(had_error)) && (wout == format!("{}:needle dot z\n", zp))));
            };
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1007
pub const BIG_LEN: usize = 1_320_000;

// apps/bgrep/compression_tests.blood:1008
pub const ZSTD_HELLO: [u8;24] = *b"\x28\xb5\x2f\xfd\x04\x58\x59\x00\x00\x68\x65\x6c\x6c\x6f\x20\x7a\x73\x74\x64\x0a\x6c\x57\xf9\x51";

// apps/bgrep/compression_tests.blood:1010
pub const ZSTD_MULTI: [u8;65] = *b"\x28\xb5\x2f\xfd\x04\x58\x59\x00\x00\x68\x65\x6c\x6c\x6f\x20\x7a\x73\x74\x64\x0a\x6c\x57\xf9\x51\x50\x2a\x4d\x18\x07\x00\x00\x00\x73\x6b\x69\x70\x20\x6d\x65\x28\xb5\x2f\xfd\x04\x58\x69\x00\x00\x73\x65\x63\x6f\x6e\x64\x20\x66\x72\x61\x6d\x65\x0a\x9e\x39\x73\xab";

// apps/bgrep/compression_tests.blood:1012
pub const ZSTD_CORRUPT: [u8;24] = *b"\x28\xb5\x2f\xfd\x04\x58\x59\x00\x00\x68\x65\x6c\x93\x6f\x20\x7a\x73\x74\x64\x0a\x6c\x57\xf9\x51";

// apps/bgrep/compression_tests.blood:1014
pub const ZSTD_TRUNC: [u8; 20] =
    *b"\x28\xb5\x2f\xfd\x04\x58\x59\x00\x00\x68\x65\x6c\x6c\x6f\x20\x7a\x73\x74\x64\x0a";

// apps/bgrep/compression_tests.blood:1016
pub const GZIP_HELLO: [u8;31] = *b"\x1f\x8b\x08\x00\x00\x00\x00\x00\x00\x03\xcb\x48\xcd\xc9\xc9\x57\x48\xaf\xca\x2c\xe0\x02\x00\x39\x7c\x63\x56\x0b\x00\x00\x00";

// apps/bgrep/compression_tests.blood:1018
pub const GZIP_MULTI: [u8;59] = *b"\x1f\x8b\x08\x00\x00\x00\x00\x00\x00\x03\x4b\xcb\x2c\x2a\x2e\x51\x48\xaf\xe2\x02\x00\x8b\xa5\x68\x24\x09\x00\x00\x00\x1f\x8b\x08\x00\x00\x00\x00\x00\x00\x03\x2b\x4e\x4d\xce\xcf\x4b\x51\x48\xaf\xe2\x02\x00\x0c\xbc\x79\x4d\x0a\x00\x00\x00";

// apps/bgrep/compression_tests.blood:1020
pub const GZIP_CORRUPT: [u8;31] = *b"\x1f\x8b\x08\x00\x00\x00\x00\x00\x00\x03\xcb\x48\xcd\xc9\xc9\x57\x48\xaf\xca\x2c\xe0\x02\x00\x39\x7c\x63\xa9\x0b\x00\x00\x00";

// apps/bgrep/compression_tests.blood:1022
pub const BZIP2_HELLO: [u8;55] = *b"\x42\x5a\x68\x39\x31\x41\x59\x26\x53\x59\xab\x6b\xa1\xf1\x00\x00\x02\xd9\x80\x00\x10\x40\x00\x10\x00\x12\x64\xc0\x10\x20\x00\x31\x00\xd3\x4d\x04\x00\x1e\xa3\xef\x4e\x51\xa2\x07\x8b\xb9\x22\x9c\x28\x48\x55\xb5\xd0\xf8\x80";

// apps/bgrep/compression_tests.blood:1024
pub const XZ_HELLO: [u8;76] = *b"\xfd\x37\x7a\x58\x5a\x00\x00\x04\xe6\xd6\xb4\x46\x04\xc0\x0d\x09\x21\x01\x16\x00\x00\x00\x00\x00\x00\x00\x00\x00\x5f\x4f\x33\xe4\x01\x00\x08\x68\x65\x6c\x6c\x6f\x20\x78\x7a\x0a\x00\x00\x00\x00\xc1\x49\x3a\xfa\x63\x52\x14\x5a\x00\x01\x29\x09\x64\x92\x1c\x1d\x1f\xb6\xf3\x7d\x01\x00\x00\x00\x00\x04\x59\x5a";

// apps/bgrep/compression_tests.blood:1026
pub const LZ4_TEST_HEADER: [u8; 16] =
    *b"\x04\x22\x4d\x18\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00";

// apps/bgrep/compression_tests.blood:1028
pub const ZSTD_BIG: [u8;175] = *b"\x28\xb5\x2f\xfd\x04\x58\x5c\x01\x00\x14\x02\x62\x67\x72\x65\x70\x20\x64\x65\x63\x6f\x6d\x70\x72\x65\x73\x73\x65\x73\x20\x74\x68\x69\x73\x20\x6c\x6f\x67\x20\x6c\x69\x6e\x65\x0a\x01\x00\xe1\xfe\x27\xb9\x7a\x02\x4c\x00\x00\x08\x69\x01\x00\xfc\xff\x39\x10\x02\x4c\x00\x00\x08\x6f\x01\x00\xfc\xff\x39\x10\x02\x4c\x00\x00\x08\x69\x01\x00\xfc\xff\x39\x10\x02\x4c\x00\x00\x08\x73\x01\x00\xfc\xff\x39\x10\x02\x4c\x00\x00\x08\x65\x01\x00\xfc\xff\x39\x10\x02\x4c\x00\x00\x08\x6f\x01\x00\xfc\xff\x39\x10\x02\x4c\x00\x00\x08\x20\x01\x00\xfc\xff\x39\x10\x02\x4c\x00\x00\x08\x67\x01\x00\xfc\xff\x39\x10\x02\x4c\x00\x00\x08\x6e\x01\x00\xfc\xff\x39\x10\x02\x45\x00\x00\x08\x67\x01\x00\x3c\x84\x07\x42\xc1\x3a\x2f\x5a";

// apps/bgrep/compression_tests.blood:1030
pub const GZIP_BIG: [u8;3904] = *b"\x1f\x8b\x08\x00\x00\x00\x00\x00\x00\x03\xed\xca\xc1\x0d\x80\x20\x10\x00\xb0\xbf\x53\xdc\x6c\xe8\x45\x49\x50\x08\xb8\x7f\x5c\xc1\x01\xda\x77\xcb\x39\x73\xc4\x91\x7b\xbf\xc7\xcc\xb5\x72\xc5\x7b\xd5\x15\xad\x9f\xd1\xea\x93\x5b\x11\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\x10\x04\x41\xf8\x17\x3e\x57\x7b\x81\x86\x40\x24\x14\x00";

// apps/bgrep/compression_tests.blood:1032
pub fn vec_of(mut v: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = vec![];
    (out).extend_from_slice(v);
    out.clone()
}

// apps/bgrep/compression_tests.blood:1038
pub fn text_of(mut v: &Vec<u8>) -> String {
    String::from_utf8_lossy(&((*v).as_slice())).into_owned()
}

// apps/bgrep/compression_tests.blood:1042
pub fn fault_code(mut e: DecompressError) -> usize {
    match e {
        DecompressError::BadMagic => 1,
        DecompressError::Corrupt => 2,
        DecompressError::ChecksumMismatch => 3,
        DecompressError::Truncated => 4,
        DecompressError::OutputTooLarge => 5,
        DecompressError::ToolMissing => 6,
        DecompressError::ToolFailed => 7,
        DecompressError::ToolRequired => 8,
    }
}

// apps/bgrep/compression_tests.blood:1055
/// bgrep detects every compression by magic and by suffix
#[test]
fn test_compression_tests_1055() -> Result<(), TestError> {
    assert!(matches!(
        detect_compression(&(GZIP_HELLO), b"x"),
        Compression::Gzip
    ));
    assert!((name_is_compressed(b"archive.Z") && !(name_is_compressed(b"plain.z"))));
    assert!(matches!(
        detect_compression(b"plain", b"plain.z"),
        Compression::None
    ));
    assert!(matches!(
        detect_compression(b"plain", b"archive.Z"),
        Compression::Compress
    ));
    assert!(matches!(
        detect_compression(&(ZSTD_HELLO), b"x"),
        Compression::Zstd
    ));
    assert!(matches!(
        detect_compression(&(ZSTD_MULTI), b"x"),
        Compression::Zstd
    ));
    let mut skippable: [u8; 8] = [0x50, 0x2a, 0x4d, 0x18, 0x00, 0x00, 0x00, 0x00];
    assert!(matches!(
        detect_compression(&(skippable), b"x"),
        Compression::Zstd
    ));
    assert!(matches!(
        detect_compression(&(BZIP2_HELLO), b"x"),
        Compression::Bzip2
    ));
    assert!(matches!(
        detect_compression(&(XZ_HELLO), b"x"),
        Compression::Xz
    ));
    assert!(matches!(
        detect_compression(&(LZ4_TEST_HEADER), b"x"),
        Compression::Lz4
    ));
    assert!(matches!(
        detect_compression(b"\x1f\x9d", b"x"),
        Compression::Compress
    ));
    assert!(matches!(
        detect_compression(b"plain text", b"notes.txt"),
        Compression::None
    ));
    assert!(matches!(
        detect_compression(&(&(GZIP_HELLO)[0..0]), b"a.gz"),
        Compression::Gzip
    ));
    assert!(matches!(
        detect_compression(&(&(GZIP_HELLO)[0..0]), b"a.zst"),
        Compression::Zstd
    ));
    assert!(matches!(
        detect_compression(&(&(GZIP_HELLO)[0..0]), b"a.zstd"),
        Compression::Zstd
    ));
    assert!(matches!(
        detect_compression(&(&(GZIP_HELLO)[0..0]), b"a.bz2"),
        Compression::Bzip2
    ));
    assert!(matches!(
        detect_compression(&(&(GZIP_HELLO)[0..0]), b"a.xz"),
        Compression::Xz
    ));
    assert!(matches!(
        detect_compression(&(&(GZIP_HELLO)[0..0]), b"a.lz4"),
        Compression::Lz4
    ));
    assert!(matches!(
        detect_compression(&(&(GZIP_HELLO)[0..0]), b"a.Z"),
        Compression::Compress
    ));
    Ok(())
}

// apps/bgrep/compression_tests.blood:1078
/// bgrep decompresses gzip and zstd in process
#[test]
fn test_compression_tests_1078() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let mut got = (decompress_bytes(vec_of(&(GZIP_HELLO)), &(GZIP_HELLO), "a.gz", 0))?;
            assert!((text_of(&(got)) == "hello gzip\n"));
            let mut got2 = (decompress_bytes(vec_of(&(ZSTD_HELLO)), &(ZSTD_HELLO), "a.zst", 0))?;
            assert!((text_of(&(got2)) == "hello zstd\n"));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1087
/// bgrep decodes concatenated gzip members and zstd frames with a skippable frame
#[test]
fn test_compression_tests_1087() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let mut got = (decompress_bytes(vec_of(&(GZIP_MULTI)), &(GZIP_MULTI), "a.gz", 0))?;
            assert!((text_of(&(got)) == "first gz\nsecond gz\n"));
            let mut got2 = (decompress_bytes(vec_of(&(ZSTD_MULTI)), &(ZSTD_MULTI), "a.zst", 0))?;
            assert!((text_of(&(got2)) == "hello zstd\nsecond frame\n"));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1096
/// bgrep decompresses a large gzip and zstd payload with bounded staging
#[test]
fn test_compression_tests_1096() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let mut gz = (decompress_bytes(vec_of(&(GZIP_BIG)), &(GZIP_BIG), "big.gz", 0))?;
            assert!(((gz).len() == BIG_LEN));
            let mut zs = (decompress_bytes(vec_of(&(ZSTD_BIG)), &(ZSTD_BIG), "big.zst", 0))?;
            assert!(((zs).len() == BIG_LEN));
            for i in 0..64 {
                assert!(((gz)[i] == (zs)[i]));
            }
            assert!(((gz)[0] == b'b'));
            assert!(((gz)[(BIG_LEN - 1)] == b'\n'));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1110
/// bgrep passes plain bytes through
#[test]
fn test_compression_tests_1110() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let mut plain: Vec<u8> = b"plain text line\n".to_vec();
            let mut got = (decompress_bytes(plain.clone(), b"plain text line\n", "notes.txt", 0))?;
            assert!((text_of(&(got)) == "plain text line\n"));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1120
pub fn decode_code(
    mut bytes: Vec<u8>,
    mut head: &[u8],
    mut path: &str,
    mut max_out: usize,
) -> (Vec<u8>, usize) {
    let mut out: Vec<u8> = vec![];
    let mut code: usize = match (|| -> Result<_, DecompressError> {
        Ok({
            let mut got = (decompress_bytes(bytes.clone(), head, path, max_out))?;
            (out).extend_from_slice(&((got).as_slice()));
            0
        })
    })() {
        Ok(value) => value,
        Err(e) => fault_code(e.clone()),
    };
    (out.clone(), code)
}

// apps/bgrep/compression_tests.blood:1132
/// bgrep refuses corrupt, truncated and oversized compressed input
#[test]
fn test_compression_tests_1132() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let (_, c1) = decode_code(vec_of(&(GZIP_CORRUPT)), &(GZIP_CORRUPT), "bad.gz", 0);
            assert!((c1 == 3));
            let (_, c2) = decode_code(vec_of(&(ZSTD_CORRUPT)), &(ZSTD_CORRUPT), "bad.zst", 0);
            assert!(((c2 == 2) || (c2 == 3)));
            let (_, c3) = decode_code(
                vec_of(&(&(GZIP_HELLO)[0..14])),
                &(&(GZIP_HELLO)[0..14]),
                "cut.gz",
                0,
            );
            assert!((c3 == 4));
            let (_, c4) = decode_code(vec_of(&(ZSTD_TRUNC)), &(ZSTD_TRUNC), "cut.zst", 0);
            assert!((c4 == 4));
            let (_, c5) = decode_code(vec_of(&(GZIP_BIG)), &(GZIP_BIG), "bomb.gz", 1_000);
            assert!((c5 == 5));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1147
/// bgrep refuses tool-only formats held in memory
#[test]
fn test_compression_tests_1147() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let (_, code) = decode_code(vec_of(&(BZIP2_HELLO)), &(BZIP2_HELLO), "a.bz2", 0);
            assert!((code == 8));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1154
/// bgrep streams gzip from a descriptor in bounded chunks
#[test]
fn test_compression_tests_1154() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc,std.sys.SystemProcess");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zgz".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut base: String = std_test_TempDir_path(dir.clone());
            let mut path: String = std_path_join(&(base), "big.gz");
            (std_sys_Fs_write(&(path), &(vec_of(&(GZIP_BIG)))))?;
            let mut fd = (std_os_open(path.to_owned(), 0, 0))?;

            let mut borrowed = (fd).borrow();
            let mut s = (stream_from_fd(borrowed, &(GZIP_BIG), &(path), 0))?;
            let mut out: Vec<u8> = vec![];
            let mut total: usize = 0;
            loop {
                (out).clear();
                match (stream_next(&mut (s), &mut (out), 4_096))? {
                    Some(n) => {
                        assert!(((n > 0) && (n <= 4_096)));
                        total += n;
                    }
                    None => break,
                };
            }
            assert!((total == BIG_LEN));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1181
/// bgrep streams zstd from a descriptor in bounded chunks
#[test]
fn test_compression_tests_1181() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc,std.sys.SystemProcess");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zzs".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut base: String = std_test_TempDir_path(dir.clone());
            let mut path: String = std_path_join(&(base), "big.zst");
            (std_sys_Fs_write(&(path), &(vec_of(&(ZSTD_BIG)))))?;
            let mut fd = (std_os_open(path.to_owned(), 0, 0))?;

            let mut borrowed = (fd).borrow();
            let mut s = (stream_from_fd(borrowed, &(ZSTD_BIG), &(path), 0))?;
            let mut out: Vec<u8> = vec![];
            let mut total: usize = 0;
            loop {
                (out).clear();
                match (stream_next(&mut (s), &mut (out), 65_536))? {
                    Some(n) => total += n,
                    None => break,
                };
            }
            assert!((total == BIG_LEN));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1205
/// bgrep streams a plain file through unchanged
#[test]
fn test_compression_tests_1205() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc,std.sys.SystemProcess");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-plain".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut base: String = std_test_TempDir_path(dir.clone());
            let mut path: String = std_path_join(&(base), "notes.txt");
            let mut plain: Vec<u8> = b"plain text line\n".to_vec();
            (std_sys_Fs_write(&(path), &(plain)))?;
            let mut fd = (std_os_open(path.to_owned(), 0, 0))?;

            let mut borrowed = (fd).borrow();
            let mut s = (stream_from_fd(borrowed, b"plain text line\n", &(path), 0))?;
            let mut out: Vec<u8> = vec![];
            let mut _total: usize = (stream_read_all(&mut (s), &mut (out)))?;
            assert!((text_of(&(out)) == "plain text line\n"));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1224
pub fn tool_text(mut fixture: &[u8], mut head: &[u8], mut path: &str) -> Result<String, Many> {
    Ok({
        let mut bytes = vec_of(fixture);
        (std_sys_Fs_write(path, &(bytes)))?;
        let mut fd = (std_os_open(path.to_owned(), 0, 0))?;

        let mut s = (stream_from_fd((fd).borrow(), head, path, 0))?;
        let mut out: Vec<u8> = vec![];
        let mut result: String = match (|| -> Result<_, Many> {
            Ok({
                let mut _total: usize = (stream_read_all(&mut (s), &mut (out)))?;
                text_of(&(out))
            })
        })() {
            Ok(value) => value,
            Err(Many::DecompressError(DecompressError::ToolMissing)) => "missing".to_owned(),
            Err(Many::DecompressError(DecompressError::ToolFailed)) => "failed".to_owned(),
            Err(Many::DecompressError(DecompressError::ToolRequired)) => "required".to_owned(),
            Err(Many::DecompressError(DecompressError::BadMagic)) => "bad".to_owned(),
            Err(Many::DecompressError(DecompressError::Corrupt)) => "corrupt".to_owned(),
            Err(Many::DecompressError(DecompressError::ChecksumMismatch)) => "checksum".to_owned(),
            Err(Many::DecompressError(DecompressError::Truncated)) => "truncated".to_owned(),
            Err(Many::DecompressError(DecompressError::OutputTooLarge)) => "large".to_owned(),
            Err(Many::Errno(Errno { .. })) => "errno".to_owned(),
            Err(e) => unreachable!("{e:?}"),
        };
        result.to_owned()
    })
}

// apps/bgrep/compression_tests.blood:1248
/// bgrep runs bzip2 and xz fallbacks when their tools exist
#[test]
fn test_compression_tests_1248() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc,std.sys.SystemProcess");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-tools".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut base: String = std_test_TempDir_path(dir.clone());
            let mut bz_path: String = std_path_join(&(base), "a.bz2");
            let mut bz_text: String = match (|| -> Result<_, Many> {
                Ok({ (tool_text(&(BZIP2_HELLO), &(BZIP2_HELLO), &(bz_path)))? })
            })() {
                Ok(value) => value,
                Err(Many::DecompressError(DecompressError::ToolMissing)) => "missing".to_owned(),
                Err(Many::DecompressError(DecompressError::ToolFailed)) => "failed".to_owned(),
                Err(Many::DecompressError(DecompressError::ToolRequired)) => "required".to_owned(),
                Err(Many::DecompressError(DecompressError::BadMagic)) => "bad".to_owned(),
                Err(Many::DecompressError(DecompressError::Corrupt)) => "corrupt".to_owned(),
                Err(Many::DecompressError(DecompressError::ChecksumMismatch)) => {
                    "checksum".to_owned()
                }
                Err(Many::DecompressError(DecompressError::Truncated)) => "truncated".to_owned(),
                Err(Many::DecompressError(DecompressError::OutputTooLarge)) => "large".to_owned(),
                Err(Many::IoError(IoError { .. })) => "io".to_owned(),
                Err(Many::Errno(Errno { .. })) => "errno".to_owned(),
                Err(e) => unreachable!("{e:?}"),
            };
            assert!(((bz_text == "hello bzip2\n") || (bz_text == "missing")));
            let mut xz_path: String = std_path_join(&(base), "a.xz");
            let mut xz_text: String = match (|| -> Result<_, Many> {
                Ok({ (tool_text(&(XZ_HELLO), &(XZ_HELLO), &(xz_path)))? })
            })() {
                Ok(value) => value,
                Err(Many::DecompressError(DecompressError::ToolMissing)) => "missing".to_owned(),
                Err(Many::DecompressError(DecompressError::ToolFailed)) => "failed".to_owned(),
                Err(Many::DecompressError(DecompressError::ToolRequired)) => "required".to_owned(),
                Err(Many::DecompressError(DecompressError::BadMagic)) => "bad".to_owned(),
                Err(Many::DecompressError(DecompressError::Corrupt)) => "corrupt".to_owned(),
                Err(Many::DecompressError(DecompressError::ChecksumMismatch)) => {
                    "checksum".to_owned()
                }
                Err(Many::DecompressError(DecompressError::Truncated)) => "truncated".to_owned(),
                Err(Many::DecompressError(DecompressError::OutputTooLarge)) => "large".to_owned(),
                Err(Many::IoError(IoError { .. })) => "io".to_owned(),
                Err(Many::Errno(Errno { .. })) => "errno".to_owned(),
                Err(e) => unreachable!("{e:?}"),
            };
            assert!(((xz_text == "hello xz\n") || (xz_text == "missing")));
            let mut lz_path: String = std_path_join(&(base), "a.lz4");
            let mut lz_text: String = match (|| -> Result<_, Many> {
                Ok({ (tool_text(&(LZ4_TEST_HEADER), &(LZ4_TEST_HEADER), &(lz_path)))? })
            })() {
                Ok(value) => value,
                Err(Many::DecompressError(DecompressError::ToolMissing)) => "missing".to_owned(),
                Err(Many::DecompressError(DecompressError::ToolFailed)) => "failed".to_owned(),
                Err(Many::DecompressError(DecompressError::ToolRequired)) => "required".to_owned(),
                Err(Many::DecompressError(DecompressError::BadMagic)) => "bad".to_owned(),
                Err(Many::DecompressError(DecompressError::Corrupt)) => "corrupt".to_owned(),
                Err(Many::DecompressError(DecompressError::ChecksumMismatch)) => {
                    "checksum".to_owned()
                }
                Err(Many::DecompressError(DecompressError::Truncated)) => "truncated".to_owned(),
                Err(Many::DecompressError(DecompressError::OutputTooLarge)) => "large".to_owned(),
                Err(Many::IoError(IoError { .. })) => "io".to_owned(),
                Err(Many::Errno(Errno { .. })) => "errno".to_owned(),
                Err(e) => unreachable!("{e:?}"),
            };
            assert!((((lz_text == "missing") || (lz_text == "failed")) || (lz_text == "io")));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1296
pub fn bits_put(
    mut out: &mut Vec<u8>,
    mut acc0: usize,
    mut nb0: usize,
    mut value: usize,
    mut n: usize,
) -> (usize, usize) {
    let mut acc: usize = acc0;
    let mut nb: usize = nb0;
    for k in 0..n {
        acc |= (((value >> k) & 1usize) << nb);
        nb += 1;
        if (nb == 8) {
            (*out).push((acc as u8));
            acc = 0;
            nb = 0;
        };
    }
    (acc, nb)
}

// apps/bgrep/compression_tests.blood:1314
pub fn literal_gz(mut count: usize) -> Vec<u8> {
    let mut out: Vec<u8> = vec![];
    let mut head: [u8; 10] = [0x1f, 0x8b, 0x08, 0, 0, 0, 0, 0, 0, 0x03];
    (out).extend_from_slice(&(head));
    let mut acc: usize = 0;
    let mut nb: usize = 0;
    let mut pair = bits_put(&mut (out), acc, nb, (1usize | (1usize << 1)), 3);
    acc = pair.0;
    nb = pair.1;
    let mut reversed: usize = 0x89;
    let mut payload: Vec<u8> = vec![];
    for _i in 0..count {
        (payload).push(97u8);
    }
    let mut crc: u32 = std_hash_crc32((payload).as_slice());
    for _i in 0..count {
        let mut next = bits_put(&mut (out), acc, nb, reversed, 8);
        acc = next.0;
        nb = next.1;
    }
    let mut end = bits_put(&mut (out), acc, nb, 0usize, 7);
    acc = end.0;
    nb = end.1;
    if (nb > 0) {
        (out).push((acc as u8));
    };
    let mut tail: [u8; 8] = [
        (crc as u8),
        ((crc >> 8) as u8),
        ((crc >> 16) as u8),
        ((crc >> 24) as u8),
        ((count & 0xff) as u8),
        (((count >> 8) & 0xff) as u8),
        (((count >> 16) & 0xff) as u8),
        (((count >> 24) & 0xff) as u8),
    ];
    (out).extend_from_slice(&(tail));
    out.clone()
}

// apps/bgrep/compression_tests.blood:1351
/// bgrep streams small gzip members under a tiny step cap without losing a byte
#[test]
fn test_compression_tests_1351() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc,std.sys.SystemProcess");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-tiny".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut base: String = std_test_TempDir_path(dir.clone());
            let mut path: String = std_path_join(&(base), "tiny.gz");
            let mut encoded: Vec<u8> = vec![];
            (encoded).extend_from_slice(&(GZIP_HELLO));
            (encoded).extend_from_slice(&(GZIP_MULTI));
            (std_sys_Fs_write(&(path), &(encoded)))?;
            let mut fd = (std_os_open(path.to_owned(), 0, 0))?;

            let mut s = (stream_from_fd((fd).borrow(), &(GZIP_HELLO), &(path), 0))?;
            let mut want: String = "hello gzip\nfirst gz\nsecond gz\n".to_owned();
            let mut got: Vec<u8> = vec![];
            let mut steps: usize = 0;
            loop {
                let mut chunk: Vec<u8> = vec![];
                match (stream_next(&mut (s), &mut (chunk), 8))? {
                    Some(n) => {
                        assert!(((n > 0) && (n <= 8)));
                        (got).extend_from_slice(&((chunk).as_slice()));
                        steps += 1;
                    }
                    None => break,
                };
            }
            assert!((steps > 0));
            assert!(((got).len() == want.len()));
            for i in 0..(got).len() {
                assert!(((got)[i] == (want).as_bytes()[i]));
            }
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1384
/// bgrep keeps the gzip decoder's staged input bounded across many reads
#[test]
fn test_compression_tests_1384() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc,std.sys.SystemProcess");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-staged".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut base: String = std_test_TempDir_path(dir.clone());
            let mut path: String = std_path_join(&(base), "literal.gz");
            let mut encoded: Vec<u8> = literal_gz(262_144);
            assert!(((encoded).len() > (3 * STREAM_CHUNK)));
            (std_sys_Fs_write(&(path), &(encoded)))?;
            let mut fd = (std_os_open(path.to_owned(), 0, 0))?;

            let mut s = (stream_from_fd((fd).borrow(), &(GZIP_HELLO), &(path), 0))?;
            let mut total: usize = 0;
            let mut peak: usize = 0;
            loop {
                let mut chunk: Vec<u8> = vec![];
                match (stream_next(&mut (s), &mut (chunk), 4_096))? {
                    Some(n) => {
                        assert!(((n > 0) && (n <= 4_096)));
                        total += n;
                        let mut staged: usize = (s.gz).staged_input();
                        if (staged > peak) {
                            peak = staged;
                        };
                    }
                    None => break,
                };
            }
            assert!((total == 262_144));
            assert!((peak <= (2 * STREAM_CHUNK)));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1416
pub fn bzip2_into(mut raw: &str, mut out_path: &str) -> bool {
    compress_with(
        "bzip2",
        &(["-z".to_owned(), "-c".to_owned()]),
        raw,
        out_path,
    )
}

// apps/bgrep/compression_tests.blood:1420
/// bgrep fallback tools keep non UTF-8 bytes byte exact, cap output, and take a path with --
#[test]
fn test_compression_tests_1420() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc,std.sys.SystemProcess");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-bytes".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut base: String = std_test_TempDir_path(dir.clone());
            let mut raw_path: String = std_path_join(&(base), "raw.bin");
            let mut payload: [u8; 4] = [0xff, 0xfe, 0x00, 0x80];
            let mut raw: Vec<u8> = vec![];
            (raw).extend_from_slice(&(payload));
            (std_sys_Fs_write(&(raw_path), &(raw)))?;
            let mut bz_path: String = std_path_join(&(base), "raw.bin.bz2");
            let mut dash_name: String = "-f.bz2".to_owned();
            let mut dash_path: String = std_path_join(&(base), &(dash_name));
            let mut have: bool = bzip2_into(&(raw_path), &(bz_path));
            let mut have_dash: bool = bzip2_into(&(raw_path), &(dash_path));
            if have {
                let mut fd = (std_os_open(bz_path.to_owned(), 0, 0))?;

                let mut s =
                    (stream_from_fd((fd).borrow(), &(BZIP2_HELLO), &((bz_path).to_owned()), 0))?;
                let mut out: Vec<u8> = vec![];
                let mut _total: usize = (stream_read_all(&mut (s), &mut (out)))?;
                assert!(((out).len() == 4));
                for i in 0..4 {
                    assert!(((out)[i] == (payload)[i]));
                }
                let mut fd_cap = (std_os_open(bz_path.to_owned(), 0, 0))?;
                defer!(std_os_close_quiet(fd_cap.clone()));
                let mut capped = match (|| -> Result<_, Many> {
                    Ok({
                        let mut s2 = (stream_from_fd(
                            (fd_cap).borrow(),
                            &(BZIP2_HELLO),
                            &((bz_path).to_owned()),
                            2,
                        ))?;
                        let mut out2: Vec<u8> = vec![];
                        let _ = (stream_read_all(&mut (s2), &mut (out2)))?;
                        0usize
                    })
                })() {
                    Ok(value) => value,
                    Err(Many::DecompressError(DecompressError::OutputTooLarge)) => 5usize,
                    Err(e) => return Err(e.into()),
                };
                assert!((capped == 5));
            };
            if have_dash {
                let mut cmd: std_sys_Command = tool_command(Compression::Bzip2, &(dash_name));
                std_sys_in_dir(&mut (cmd), base.to_owned());
                cmd.stderr = std_sys_Stream::Null;
                let mut output: std_sys_BytesOutput = (std_sys_run_bytes(cmd.clone(), 0))?;
                assert!(((output.stdout).len() == 4));
                for i in 0..4 {
                    assert!(((output.stdout)[i] == (payload)[i]));
                }
            };
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1470
/// bgrep pure Blood gzip and zstd throughput stays far above a megabyte per second
#[test]
fn test_compression_tests_1470() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            let mut start = std_perf_now_ns();
            let mut total: usize = 0;
            for _round in 0..8 {
                let mut gz = (decompress_bytes(vec_of(&(GZIP_BIG)), &(GZIP_BIG), "big.gz", 0))?;
                total += (gz).len();
                let mut zs = (decompress_bytes(vec_of(&(ZSTD_BIG)), &(ZSTD_BIG), "big.zst", 0))?;
                total += (zs).len();
            }
            let mut elapsed = (std_perf_now_ns() - start);
            assert!((total == (BIG_LEN * 16)));
            assert!((elapsed > 0));
            assert!((elapsed < 8_000_000_000));
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1487
/// -z with --null-data and -U caps decompressed output at ZIP_WHOLE_MAX_BYTES with OutputTooLarge
#[test]
fn test_compression_tests_1487() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.sys.SystemProcess,std.sys.SystemEnv,std.os.Libc");
        {
            let mut dir = (std_test_TempDir_with_prefix("bgrep-zipcap".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(dir.clone()));
            let mut root: String = std_test_TempDir_path(dir.clone());
            let mut zeros: Vec<u8> = vec![0u8; 1_048_576usize];
            let mut frame: Vec<u8> = std_compress_zstd_compress((zeros).as_slice());
            let mut bomb: Bytes = Vec::<u8>::with_capacity(((frame).len() * 130usize));
            for _i in 0..130usize {
                (bomb).extend_from_slice(&((frame).as_slice()));
            }
            let mut zst: String = t_host_join(&(root), "bomb.zst");
            (std_sys_Fs_write(&(zst), &((bomb).into_vec())))?;
            let mut want_code: i32 = zip_err_code(DecompressError::OutputTooLarge);
            for flag in (["--null-data".to_owned(), "-U".to_owned()])
                .iter()
                .cloned()
            {
                let mut opts: Options =
                    (t_opts(&(["-z".to_owned(), (flag).to_owned(), "zz\\nqq".to_owned()])))?;
                let mut eng: Engine = (Engine_new(&(opts)))?;
                let mut sink: Bytes = Vec::<u8>::new();
                let mut ctx: Ctx = Ctx_new(0, 0);
                let mut code: i32 = match (|| -> Result<_, Many> {
                    Ok({
                        let _ = (search_compressed_path(
                            (zst).as_bytes(),
                            &(opts),
                            &(eng),
                            false,
                            file_shape(&(opts)),
                            &mut (sink),
                            &mut (ctx),
                            SinkMode::Buffer,
                        ))?;
                        0i32
                    })
                })() {
                    Ok(value) => value,
                    Err(Many::Errno(Errno { code: code })) => code,
                    Err(Many::NotFound(NotFound {})) => -(2i32),
                    Err(e) => unreachable!("{e:?}"),
                };
                assert!((code == want_code));
                assert!((zip_err_message(code) == "decompressed output exceeds the size cap"));
            }
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1520
/// walked -z -q uses the directory entry name for compression suffix detection
#[test]
fn test_compression_tests_1520() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.Host,std.os.Libc");
        {
            let mut td: std_test_TempDir =
                (std_test_TempDir_with_prefix("b2_bgrep_zq_bad".to_owned()))?;
            defer!(std_test_TempDir_close_quiet(td.clone()));
            let mut root: String = std_test_TempDir_path(td.clone());
            let mut bad: String = t_host_join(&(root), "bad.gz");
            (std_sys_Fs_write(
                &(bad),
                &(("needle in plain text pretending to be gz\n")
                    .as_bytes()
                    .to_vec()),
            ))?;
            let mut opts: Options = (t_opts(
                &([
                    "-z".to_owned(),
                    "-q".to_owned(),
                    "needle".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            let mut eng: Engine = (Engine_new(&(opts)))?;
            let mut out: Bytes = Vec::<u8>::new();
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir(&(root)))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            let mut names: Bytes = Vec::<u8>::new();
            (names).extend_from_slice(("bad.gz").as_bytes());
            (names).push(0u8);
            let mut fcfg: WalkFileCfg = WalkFileCfg {
                color: false,
                shape: file_shape(&(opts)),
                early_64k: false,
                sink_mode: SinkMode::Buffer,
                expect_reg: false,
                trust_short: false,
                allow_mmap: false,
            };
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut log: FragmentLog = FragmentLog {
                rows: Vec::<u8>::new(),
                dir_rows: Vec::<u8>::new(),
                dirty: false,
            };
            match search_walked_in_dir(
                &(dir),
                &(names),
                0,
                6,
                b"",
                &(opts),
                &(eng),
                fcfg,
                b"",
                &mut (scratch),
                &mut (out),
                &mut (ctx),
                &mut (log),
            ) {
                WalkFileStep::Done { res: res } => match res.clone() {
                    Err(code) => {
                        assert!((code != 0i32))
                    }
                    Ok(_) => {
                        assert!(false)
                    }
                },
                WalkFileStep::Huge { fd: hfd, .. } => {
                    std_os_close_quiet(hfd.clone());
                    assert!(false);
                }
            };
        }
    };
    Ok(())
}

// apps/bgrep/compression_tests.blood:1551
/// w33dec: detect_compression distinguishes LZ4 and Zstd after skippable frames
#[test]
fn test_compression_tests_1551() -> Result<(), TestError> {
    let mut skip_lz4: [u8; 12] = [
        0x50, 0x2a, 0x4d, 0x18, 0x00, 0x00, 0x00, 0x00, 0x04, 0x22, 0x4d, 0x18,
    ];
    assert!(matches!(
        detect_compression(&(skip_lz4), b"x"),
        Compression::Lz4
    ));
    let mut skip2_lz4: [u8; 22] = [
        0x51, 0x2a, 0x4d, 0x18, 0x02, 0x00, 0x00, 0x00, 0xaa, 0xbb, 0x5f, 0x2a, 0x4d, 0x18, 0x00,
        0x00, 0x00, 0x00, 0x04, 0x22, 0x4d, 0x18,
    ];
    assert!(matches!(
        detect_compression(&(skip2_lz4), b"x.zst"),
        Compression::Lz4
    ));
    let mut skip_zstd: [u8; 12] = [
        0x50, 0x2a, 0x4d, 0x18, 0x00, 0x00, 0x00, 0x00, 0x28, 0xb5, 0x2f, 0xfd,
    ];
    assert!(matches!(
        detect_compression(&(skip_zstd), b"x.lz4"),
        Compression::Zstd
    ));
    let mut skip_long: [u8; 12] = [
        0x50, 0x2a, 0x4d, 0x18, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
    ];
    assert!(matches!(
        detect_compression(&(skip_long), b"data.lz4"),
        Compression::Lz4
    ));
    assert!(matches!(
        detect_compression(&(skip_long), b"data.LZ4"),
        Compression::Lz4
    ));
    assert!(matches!(
        detect_compression(&(skip_long), b"data.bin"),
        Compression::Zstd
    ));
    let mut skip_only: [u8; 8] = [0x50, 0x2a, 0x4d, 0x18, 0x00, 0x00, 0x00, 0x00];
    assert!(matches!(
        detect_compression(&(skip_only), b"x"),
        Compression::Zstd
    ));
    Ok(())
}
