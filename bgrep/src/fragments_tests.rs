// Ported from apps/bgrep/fragments_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/fragments_tests.blood:3
pub fn fragment_matches_data(mut plan: FragmentPlan, mut data: &[u8]) -> bool {
    let mut n: usize = (plan.count as usize);
    if plan.is_and {
        for i in 0..n {
            if ((partition_bits32(data, ((plan.reqs)[i]).desc) & ((plan.reqs)[i]).bit) == 0u32) {
                return false;
            };
        }
        true
    } else {
        for i in 0..n {
            if ((partition_bits32(data, ((plan.reqs)[i]).desc) & ((plan.reqs)[i]).bit) != 0u32) {
                return true;
            };
        }
        false
    }
}

// apps/bgrep/fragments_tests.blood:18
pub fn test_plan(mut args: &Vec<String>) -> Result<Option<FragmentPlan>, Many> {
    Ok({
        let mut opts = (parse_argv(&((*args).as_slice())))?;
        fragment_plan_opts(&((Engine_new(&(opts)))?), query_no_unicode(&(opts)))
    })
}

// apps/bgrep/fragments_tests.blood:23
/// a required trigram survives every byte alignment and either arm of a choice
#[test]
fn test_fragments_tests_23() -> Result<(), TestError> {
    let Some(plan) = ((test_plan(&(vec!["foo|bar".to_owned()])))?) else {
        assert!(false);
        return Ok(());
    };
    let mut data = Vec::<u8>::new();
    for _i in 0..130 {
        (data).push(b'x');
        let mut pos = (data).len();
        (data).extend_from_slice(b"foo");
        assert!(fragment_matches_data(plan, &((data).as_slice())));
        (data).truncate(pos);
        (data).extend_from_slice(b"bar");
        assert!(fragment_matches_data(plan, &((data).as_slice())));
        (data).truncate(pos);
    }
    assert!(!(fragment_matches_data(plan, b"nothing here")));
    Ok(())
}

// apps/bgrep/fragments_tests.blood:39
/// fragment selection uses required literals, inner suffixes, folds, and refuses unsafe/nullable arms
#[test]
fn test_fragments_tests_39() -> Result<(), TestError> {
    assert!(matches!(
        (test_plan(&(vec!["foo[0-9]+".to_owned()])))?,
        Some(_)
    ));
    assert!(matches!(
        (test_plan(&(vec!["-F".to_owned(), "a.b".to_owned()])))?,
        Some(_)
    ));
    assert!(matches!(
        (test_plan(
            &(vec![
                "-F".to_owned(),
                "-e".to_owned(),
                "foo".to_owned(),
                "-e".to_owned(),
                "ba".to_owned()
            ])
        ))?,
        None
    ));
    assert!(matches!((test_plan(&(vec!["foo|b?".to_owned()])))?, None));
    assert!(matches!((test_plan(&(vec!["a.*b".to_owned()])))?, None));
    assert!(matches!((test_plan(&(vec!["[a-z]+".to_owned()])))?, None));
    let Some(susp) = ((test_plan(&(vec!["[A-Z]+_SUSPEND".to_owned()])))?) else {
        assert!(false);
        return Ok(());
    };
    assert!(fragment_matches_data(susp, b"PM_SUSPEND_MEM"));
    assert!(!(fragment_matches_data(susp, b"just ordinary c code")));
    let Some(crbug) = ((test_plan(
        &(vec!["(?i)\\bTODO\\((?:crbug\\.com/\\d+|[a-zA-Z][\\w.-]*)\\)".to_owned()]),
    ))?) else {
        assert!(false);
        return Ok(());
    };
    assert!(fragment_matches_data(crbug, b"// ToDo(crbug.com/12345)"));
    assert!(fragment_matches_data(crbug, b"// todo(alice)"));
    assert!(!(fragment_matches_data(crbug, b"// nothing to do here")));
    let Some(alt3) = ((test_plan(&(vec!["ERROR|WARN|FATAL".to_owned()])))?) else {
        assert!(false);
        return Ok(());
    };
    assert!(fragment_matches_data(alt3, b"x ERROR y"));
    assert!(fragment_matches_data(alt3, b"x WARN y"));
    assert!(fragment_matches_data(alt3, b"x FATAL y"));
    assert!(!(fragment_matches_data(alt3, b"all good info")));
    let Some(kelv) = ((test_plan(&(vec!["(?i)kelvin".to_owned()])))?) else {
        assert!(false);
        return Ok(());
    };
    assert!(fragment_matches_data(kelv, ("Kelvin").as_bytes()));
    assert!(fragment_matches_data(kelv, b"KELVIN"));
    let Some(step) = ((test_plan(&(vec!["-i".to_owned(), "ſtep".to_owned()])))?) else {
        assert!(false);
        return Ok(());
    };
    assert!(fragment_matches_data(step, ("ſtep").as_bytes()));
    assert!(fragment_matches_data(step, b"STEP"));
    assert!(matches!((test_plan(&(vec!["(?i)sks".to_owned()])))?, None));
    assert!(matches!(
        (test_plan(&(vec!["-i".to_owned(), "ks".to_owned()])))?,
        None
    ));
    Ok(())
}

// apps/bgrep/fragments_tests.blood:74
/// a fragment partition records other windows and includes the final trigram
#[test]
fn test_fragments_tests_74() -> Result<(), TestError> {
    let Some(first) = ((test_plan(&(vec!["TODO".to_owned()])))?) else {
        assert!(false);
        return Ok(());
    };
    let Some(next) = ((test_plan(&(vec!["TOP".to_owned()])))?) else {
        assert!(false);
        return Ok(());
    };
    let mut bits = partition_bits32(b"xxTOOTOP", ((next.reqs)[0]).desc);
    assert!(((bits & ((next.reqs)[0]).bit) != 0u32));
    assert!(!(fragment_matches_data(first, b"xxTOOTOP")));
    assert!((partition_bits32(b"TO", ((next.reqs)[0]).desc) == 0u32));
    Ok(())
}

// apps/bgrep/fragments_tests.blood:83
/// folded trigram partition survives every byte alignment across 64-byte SIMD boundaries
#[test]
fn test_fragments_tests_83() -> Result<(), TestError> {
    let Some(plan) = ((test_plan(
        &(vec!["(?i)\\bTODO\\((?:crbug\\.com/\\d+|[a-zA-Z][\\w.-]*)\\)".to_owned()]),
    ))?) else {
        assert!(false);
        return Ok(());
    };
    let mut data = Vec::<u8>::new();
    for _i in 0..140 {
        (data).push(b'z');
        let mut pos = (data).len();
        (data).extend_from_slice(b"tOdO(crbug.com/1)");
        assert!(fragment_matches_data(plan, &((data).as_slice())));
        (data).truncate(pos);
    }
    assert!(
        !(fragment_matches_data(
            plan,
            b"zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"
        ))
    );
    Ok(())
}

// apps/bgrep/fragments_tests.blood:96
/// per-row integrity tag catches single-bit corruption in every byte of a 64-byte row
#[test]
fn test_fragments_tests_96() -> Result<(), TestError> {
    let mut row = Vec::<u8>::with_capacity(ROW_V2);
    let mut bits: [u32; 8] = [
        0x11u32, 0x22u32, 0x33u32, 0x44u32, 0x55u32, 0x66u32, 0x77u32, 0x88u32,
    ];
    push_row_v2(
        &mut (row),
        12345usize,
        999_000_000_123usize,
        999_000_000_456usize,
        4096u32,
        0x00FFu16,
        bits,
    );
    assert!(((row).len() == ROW_V2));
    assert!(row_tag_ok(&((row).as_slice()), 0));
    for byte_i in 0..ROW_V2 {
        let mut corrupted = Vec::<u8>::with_capacity(ROW_V2);
        (corrupted).extend_from_slice(&((row).as_slice()));
        let mut sl: &mut [u8] = {
            let end = (byte_i + 1);
            &mut (corrupted)[byte_i..end]
        };
        (sl)[0] = ((sl)[0] ^ 1u8);
        assert!(!(row_tag_ok(&((corrupted).as_slice()), 0)));
    }
    Ok(())
}

// apps/bgrep/fragments_tests.blood:111
/// multi-slot resolver packs 4 benchmark patterns into 8 slots with zero eviction and evicts cleanly on 9th
#[test]
fn test_fragments_tests_111() -> Result<(), TestError> {
    let Some(p1) = ((test_plan(&(vec!["TODO".to_owned()])))?) else {
        assert!(false);
        return Ok(());
    };
    let Some(p2) = ((test_plan(
        &(vec!["(?i)\\bTODO\\((?:crbug\\.com/\\d+|[a-zA-Z][\\w.-]*)\\)".to_owned()]),
    ))?) else {
        assert!(false);
        return Ok(());
    };
    let Some(p3) = ((test_plan(&(vec!["[A-Z]+_SUSPEND".to_owned()])))?) else {
        assert!(false);
        return Ok(());
    };
    let Some(p4) = ((test_plan(&(vec!["ERROR|WARN|FATAL".to_owned()])))?) else {
        assert!(false);
        return Ok(());
    };
    let Some(p5) = ((test_plan(&(vec!["XYZ123".to_owned()])))?) else {
        assert!(false);
        return Ok(());
    };
    let mut c = FragmentCache {
        path: "".to_owned(),
        root: DevIno { dev: 1, ino: 1 },
        plan: p1,
        before: 100,
        written: 0,
        header_before: 0,
        row_count: 0,
        table_len: 0,
        table_mask: 0,
        rows_off: 0,
        dir_section_off: 0,
        dir_snap_ok: false,
        dir_filter_sig: 0,
        dir_has_loaded: false,
        dir_count: 0,
        dir_table_len: 0,
        dir_table_mask: 0,
        dir_blob_off: 0,
        dir_blob_end: 0,
        active_slot_count: 0u32,
        active_descs: [0u32; 8],
        evicted_mask: 0u16,
        has_loaded: false,
    };
    resolve_plan_slots(&mut (c));
    assert!((c.evicted_mask == 0u16));
    c.plan = p2;
    resolve_plan_slots(&mut (c));
    assert!((c.evicted_mask == 0u16));
    c.plan = p3;
    resolve_plan_slots(&mut (c));
    assert!((c.evicted_mask == 0u16));
    c.plan = p4;
    resolve_plan_slots(&mut (c));
    assert!((c.evicted_mask == 0u16));
    assert!((c.active_slot_count == 8u32));
    c.plan = p5;
    resolve_plan_slots(&mut (c));
    assert!(((c.active_slot_count == 8u32) && (c.evicted_mask != 0u16)));
    Ok(())
}

// apps/bgrep/fragments_tests.blood:135
/// FragmentAccum matches whole-file partition_bits32 across line-bounded chunks
#[test]
fn test_fragments_tests_135() -> Result<(), TestError> {
    let Some(p) = ((test_plan(&(vec!["[A-Z]+_SUSPEND".to_owned()])))?) else {
        assert!(false);
        return Ok(());
    };
    let mut c = FragmentCache {
        path: "".to_owned(),
        root: DevIno { dev: 1, ino: 1 },
        plan: p,
        before: 100,
        written: 0,
        header_before: 0,
        row_count: 0,
        table_len: 0,
        table_mask: 0,
        rows_off: 0,
        dir_section_off: 0,
        dir_snap_ok: false,
        dir_filter_sig: 0,
        dir_has_loaded: false,
        dir_count: 0,
        dir_table_len: 0,
        dir_table_mask: 0,
        dir_blob_off: 0,
        dir_blob_end: 0,
        active_slot_count: 0u32,
        active_descs: [0u32; 8],
        evicted_mask: 0u16,
        has_loaded: false,
    };
    resolve_plan_slots(&mut (c));
    let mut acc = FragmentAccum_begin(&(c), b"", 0);
    FragmentAccum_feed(&mut (acc), &(c), b"alpha line one\n");
    FragmentAccum_feed(&mut (acc), &(c), b"PM_SUSPEND_MEM\n");
    FragmentAccum_feed(&mut (acc), &(c), b"omega trailing\n");
    let mut whole: &[u8] = b"alpha line one\nPM_SUSPEND_MEM\nomega trailing\n";
    for i in 0..(c.plan.count as usize) {
        let mut s: usize = (((c.plan.reqs)[i]).slot as usize);
        assert!(((acc.bits)[s] == partition_bits32(whole, ((c.plan.reqs)[i]).desc)));
    }
    Ok(())
}

// apps/bgrep/fragments_tests.blood:156
/// cache switches follow command-line order
#[test]
fn test_fragments_tests_156() -> Result<(), TestError> {
    let mut off: Vec<String> = vec![
        "--cache".to_owned(),
        "--no-cache".to_owned(),
        "foo".to_owned(),
    ];
    let mut on: Vec<String> = vec![
        "--no-cache".to_owned(),
        "--cache".to_owned(),
        "foo".to_owned(),
    ];
    assert!((((parse_argv(&((off).as_slice())))?).cache == Some(false)));
    assert!((((parse_argv(&((on).as_slice())))?).cache == Some(true)));
    Ok(())
}

// apps/bgrep/fragments_tests.blood:163
/// an opted-in walk saves mapped file and directory hits and rejects stale ones
#[test]
fn test_fragments_tests_163() -> Result<(), TestError> {
    if (std_os_target_os() >= 2) {
        return Ok(());
    };
    {
        let _layers = layer(
            "std.sys.SystemFs,std.os.Libc,std.sys.Clock.Live,std.sys.Env.Test,std.sys.Stdio.Null,std.tasks.Tasks.Deterministic,walk.DarwinBulkSys,",
        );
        {
            let mut tmp = (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_mapped".to_owned()))?;
            defer!(t_cleanup(&(tmp)));
            std_sys_Env_Test_set("BGREP_CACHE_DIR".to_owned(), format!("{}/cache", tmp));
            let mut root = format!("{}/root", tmp);
            let mut sub = format!("{}/sub", root);
            (std_sys_Fs_make_dir_all(&(sub)))?;
            let mut path = (t_text(&(sub), "a", "bar\n"))?;
            let mut opts = (t_opts(
                &([
                    "--cache".to_owned(),
                    "--no-ignore".to_owned(),
                    "foo".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            let mut engine = (Engine_new(&(opts)))?;
            let mut now = (std_time_wall_ns() as usize);
            std_sys_Clock_sleep(std_time_nanos(
                ((1_000_000_000 - (now % 1_000_000_000)) + 10_000_000),
            ));
            let (cold, empty) = open_fragments(&(opts), &(engine));
            defer!({
                let _ = std_ReadMap_close(empty.clone());
                ();
            });
            assert!(matches!(cold, Some(_)));
            assert!(((empty).len() == 0));
            opts.fragments = cold.clone();
            let mut totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sink = Vec::<u8>::new();
            let mut ctx = Ctx_new(0, 0);
            let mut result = (par_search_dir_cached(
                (root).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(opts),
                &(engine),
                false,
                2,
                SinkMode::Buffer,
                &(std_ReadMap_view_of(&empty)),
                &mut (totals),
                &mut (sink),
                &mut (ctx),
            ))?;
            assert!((!(result.had_error) && !(result.matched)));
            std_sys_Env_Test_set("BGREP_CACHE".to_owned(), "1".to_owned());
            let mut env_opts = (t_opts(
                &([
                    "--no-ignore".to_owned(),
                    "foo".to_owned(),
                    (root).to_owned(),
                ]),
            ))?;
            let (warm, mapped) = open_fragments(&(env_opts), &(engine));
            defer!({
                let _ = std_ReadMap_close(mapped.clone());
                ();
            });
            let Some(c) = (warm.clone()) else {
                assert!(false);
                return Ok(());
            };
            assert!((c.has_loaded && (c.row_count == 1)));
            assert!((c.dir_has_loaded && (c.dir_count == 1)));
            let mut bytes = std_ReadMap_view_of(&mapped);
            let mut dir = (std_os_DirFd_open_dir(&(sub)))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            let mut names = Vec::<u8>::new();
            let mut subs: Vec<walk_RawDirItem> = vec![];
            let mut files: Vec<walk_RawDirItem> = vec![];
            assert!(probe_dir_snap(
                &(c),
                &(bytes),
                &(dir),
                c.dir_filter_sig,
                &mut (names),
                &mut (subs),
                &mut (files)
            ));
            assert!((((files).len() == 1) && ((subs).len() == 0)));
            let mut off = (((files)[0]).off as usize);
            let mut len = (((files)[0]).len as usize);
            assert!((&((names).as_slice())[off..(off + len)]).eq(b"a"));
            assert!(matches!(
                probe_fragments(&(c), &(bytes), &(dir), &(names), off, len),
                FragmentProbe::Skip
            ));
            let mut fd = (std_os_open(path.to_owned(), sys::O_RDWR, 0))?;

            assert!((((fd).pwrite(b"foo", 0))? == 3));
            assert!(
                !(matches!(
                    probe_fragments(&(c), &(bytes), &(dir), &(names), off, len),
                    FragmentProbe::Skip
                ))
            );
            assert!(probe_dir_snap(
                &(c),
                &(bytes),
                &(dir),
                c.dir_filter_sig,
                &mut (names),
                &mut (subs),
                &mut (files)
            ));
            let _ = (t_text(&(sub), "b", "foo\n"))?;
            assert!(
                !(probe_dir_snap(
                    &(c),
                    &(bytes),
                    &(dir),
                    c.dir_filter_sig,
                    &mut (names),
                    &mut (subs),
                    &mut (files)
                ))
            );
            std_sys_Env_Test_set("BGREP_NO_CACHE".to_owned(), "1".to_owned());
            let (disabled, unused) = open_fragments(&(opts), &(engine));
            defer!({
                let _ = std_ReadMap_close(unused.clone());
                ();
            });
            assert!(
                (if let None = (disabled.clone())
                    && ((unused).len() == 0)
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

// apps/bgrep/fragments_tests.blood:233
/// DirSnap filter signature stamps parent ignores and worktree excludes from relative roots
#[test]
fn test_fragments_tests_233() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,EmptyEnv");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_dsig".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut sub: String = std_path_join(&(root), "sub");
            (std_sys_Fs_make_dir_all(&(sub)))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(root), ".git/info"))))?;
            (std_sys_Fs_write(&(std_path_join(&(root), ".gitignore")), &(text("a\n"))))?;
            let mut opts: Options = (argv_opts(&(["foo".to_owned()])))?;
            let mut never: usize = 0xFFFF_FFFF_FFFF_FFFFusize;
            let (ok_rel, s_rel) =
                compute_dir_filter_sig_at(&(opts), b"sub", (root).as_bytes(), never);
            let (ok_dot, s_dot) = compute_dir_filter_sig_at(&(opts), b".", (sub).as_bytes(), never);
            let (ok_abs, s_abs) = compute_dir_filter_sig_at(&(opts), (sub).as_bytes(), b"", never);
            assert!(((((ok_rel && ok_dot) && ok_abs) && (s_rel == s_abs)) && (s_dot == s_abs)));
            let mut ci: Options = (argv_opts(
                &([
                    "--ignore-file-case-insensitive".to_owned(),
                    "foo".to_owned(),
                ]),
            ))?;
            let (ok_ci, s_ci) = compute_dir_filter_sig_at(&(ci), (sub).as_bytes(), b"", never);
            assert!((ok_ci && (s_ci != s_abs)));
            let mut raw_root: Vec<u8> = vec![47u8, 116u8, 109u8, 112u8, 47u8, 0xFFu8];
            let (ok_raw, _) =
                compute_dir_filter_sig_at(&(opts), &((raw_root).as_slice()), b"", never);
            assert!(!(ok_raw));
            let (ok_nocwd, _) = compute_dir_filter_sig_at(&(opts), b"sub", b"", never);
            assert!(!(ok_nocwd));
            (std_sys_Fs_write(&(std_path_join(&(root), ".gitignore")), &(text("a\nb\n"))))?;
            let (ok2, s2) = compute_dir_filter_sig_at(&(opts), b"sub", (root).as_bytes(), never);
            let (_, s2_dot) = compute_dir_filter_sig_at(&(opts), b".", (sub).as_bytes(), never);
            assert!(((ok2 && (s2 != s_rel)) && (s2_dot == s2)));
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".git/info/exclude")),
                &(text("x\n")),
            ))?;
            let (_, s3) = compute_dir_filter_sig_at(&(opts), b".", (sub).as_bytes(), never);
            assert!((s3 != s2));
            (std_sys_Fs_make_dir_all(&(std_path_join(&(sub), ".git"))))?;
            let (_, s4) = compute_dir_filter_sig_at(&(opts), b".", (sub).as_bytes(), never);
            assert!((s4 != s3));
            let mut main_git: String = std_path_join(&(root), "main/.git");
            (std_sys_Fs_make_dir_all(&(std_path_join(&(main_git), "info"))))?;
            (std_sys_Fs_make_dir_all(&(std_path_join(&(main_git), "worktrees/wt"))))?;
            (std_sys_Fs_write(
                &(std_path_join(&(main_git), "worktrees/wt/commondir")),
                &(text("../..\n")),
            ))?;
            let mut wt: String = std_path_join(&(root), "wt");
            (std_sys_Fs_make_dir_all(&(wt)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(wt), ".git")),
                &(text(&(format!("gitdir: {}/worktrees/wt\n", main_git)))),
            ))?;
            let (ok_w1, w1) = compute_dir_filter_sig_at(&(opts), b".", (wt).as_bytes(), never);
            (std_sys_Fs_write(
                &(std_path_join(&(main_git), "info/exclude")),
                &(text("secret\n")),
            ))?;
            let (ok_w2, w2) = compute_dir_filter_sig_at(&(opts), b".", (wt).as_bytes(), never);
            assert!(((ok_w1 && ok_w2) && (w1 != w2)));
            let mut np: Options =
                (argv_opts(&(["--no-ignore-parent".to_owned(), "foo".to_owned()])))?;
            let (_, n1) = compute_dir_filter_sig_at(&(np), b"sub", (root).as_bytes(), never);
            (std_sys_Fs_write(
                &(std_path_join(&(root), ".gitignore")),
                &(text("a\nb\nc\n")),
            ))?;
            let (_, n2) = compute_dir_filter_sig_at(&(np), b"sub", (root).as_bytes(), never);
            assert!((n1 == n2));
        }
    };
    Ok(())
}

// apps/bgrep/fragments_tests.blood:296
/// the cache directory keeps at most CACHE_MAX_FILES generations and drops pre-v2 files
#[test]
fn test_fragments_tests_296() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc");
        {
            let mut dir: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_prune".to_owned()))?;
            defer!(t_cleanup(&(dir)));
            for i in 0..40 {
                (std_sys_Fs_write(&(format!("{}/fragments-1-{}.v2.bin", dir, i)), &(text("x"))))?;
            }
            (std_sys_Fs_write(&(format!("{}/fragments-1-900.bin", dir)), &(text("old"))))?;
            (std_sys_Fs_write(&(format!("{}/unrelated.bin", dir)), &(text("keep"))))?;
            (std_sys_Fs_make_dir_all(&(format!("{}/fragments-dir.v2.bin", dir))))?;
            let mut keep: String = format!("{}/fragments-1-7.v2.bin", dir);
            prune_cache_dir(&(dir), &(keep));
            let mut gens: usize = 0;
            for ent in ((std_sys_Fs_list(&(dir)))?).iter().cloned() {
                if let std_sys_FileKind::File = (ent.kind)
                    && (ent.name).ends_with(".v2.bin")
                {
                    gens += 1;
                };
            }
            assert!((gens == CACHE_MAX_FILES));
            assert!((std_sys_Fs_exists(&(keep)))?);
            assert!(!((std_sys_Fs_exists(&(format!("{}/fragments-1-900.bin", dir))))?));
            assert!(
                ((std_sys_Fs_exists(&(format!("{}/unrelated.bin", dir))))?
                    && (std_sys_Fs_exists(&(format!("{}/fragments-dir.v2.bin", dir))))?)
            );
            prune_cache_dir(&(dir), &(keep));
            let mut again: usize = 0;
            for ent in ((std_sys_Fs_list(&(dir)))?).iter().cloned() {
                if let std_sys_FileKind::File = (ent.kind)
                    && (ent.name).ends_with(".v2.bin")
                {
                    again += 1;
                };
            }
            assert!((again == CACHE_MAX_FILES));
        }
    };
    Ok(())
}

// apps/bgrep/fragments_tests.blood:326
pub fn make_dir_snap_blob(
    mut ino: usize,
    mut mtime: usize,
    mut ctime: usize,
    mut dig_sig: usize,
    mut n_subs: u32,
    mut n_files: u32,
    mut payload: &[u8],
) -> Bytes {
    let mut out: Bytes =
        Vec::<u8>::with_capacity((((DIR_HEADER + 4) + DIR_REC_HDR) + payload.len()));
    for _i in 0..DIR_HEADER {
        (out).push(0u8);
    }
    (out).push_u32_le(1u32);
    let mut names_len: u32 = (payload.len() as u32);
    let mut tag: u32 = compute_dir_tag(
        ino, mtime, ctime, dig_sig, n_subs, n_files, names_len, payload,
    );
    (out).push_u64_le(ino);
    (out).push_u64_le(mtime);
    (out).push_u64_le(ctime);
    (out).push_u64_le(dig_sig);
    (out).push_u32_le(n_subs);
    (out).push_u32_le(n_files);
    (out).push_u32_le(names_len);
    (out).push_u32_le(tag);
    (out).extend_from_slice(payload);
    out.clone()
}

// apps/bgrep/fragments_tests.blood:346
pub fn make_dir_snap_cache(
    mut dev: usize,
    mut ino: usize,
    mut cutoff: usize,
    mut blob_end: usize,
    mut plan: FragmentPlan,
    mut loaded: bool,
) -> FragmentCache {
    FragmentCache {
        path: "".to_owned(),
        root: DevIno { dev: dev, ino: ino },
        plan: plan,
        before: cutoff,
        written: cutoff,
        header_before: cutoff,
        row_count: 0,
        table_len: 0,
        table_mask: 0,
        rows_off: 0,
        dir_section_off: 0,
        dir_snap_ok: true,
        dir_filter_sig: 0,
        dir_has_loaded: loaded,
        dir_count: 1,
        dir_table_len: 1,
        dir_table_mask: 0,
        dir_blob_off: (DIR_HEADER + 4),
        dir_blob_end: blob_end,
        active_slot_count: 0u32,
        active_descs: [0u32; 8],
        evicted_mask: 0u16,
        has_loaded: false,
    }
}

// apps/bgrep/fragments_tests.blood:357
pub fn seed_stale_dir_items(
    mut subs: &mut Vec<walk_RawDirItem>,
    mut files: &mut Vec<walk_RawDirItem>,
) -> () {
    (*subs).clear();
    (*files).clear();
    (*subs).push(walk_RawDirItem {
        off: 0u32,
        len: 1u32,
        kind: std_sys_FileKind::Dir,
        hidden: false,
        ino: 0usize,
        meta: BulkMeta {
            present: false,
            size: 0,
            disk: 0,
            mtime_ns: 0,
            mode: 0,
        },
    });
    (*files).push(walk_RawDirItem {
        off: 0u32,
        len: 1u32,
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
    });
}

// apps/bgrep/fragments_tests.blood:364
/// probe_dir_snap clears pre-populated subs and kept_files on every false return
#[test]
fn test_fragments_tests_364() -> Result<(), TestError> {
    if !(std_os_linux()) && !(std_os_macos()) {
        return Ok(());
    };
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc");
        {
            let Some(plan) = ((test_plan(&(vec!["TODO".to_owned()])))?) else {
                assert!(false);
                return Ok(());
            };
            let mut tmp: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_snap_clr".to_owned()))?;
            defer!(t_cleanup(&(tmp)));
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir(&(tmp)))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            let mut st = (((dir).borrow()).fstat())?;
            let mut dev: usize = std_sys_stat_dev(st);
            let mut ino: usize = std_sys_stat_ino(st);
            let Some(mtime) = (stamp(&(std_sys_stat_mtime(st)))) else {
                assert!(false);
                return Ok(());
            };
            let Some(ctime) = (stamp(&(std_sys_stat_ctime(st)))) else {
                assert!(false);
                return Ok(());
            };
            let mut cutoff: usize = ((if (mtime > ctime) { mtime } else { ctime }) + 1);
            let mut sig: usize = 0x1234_5678usize;
            let mut names: Bytes = Vec::<u8>::new();
            let mut subs: Vec<walk_RawDirItem> = vec![];
            let mut files: Vec<walk_RawDirItem> = vec![];
            let mut good: Bytes =
                make_dir_snap_blob(ino, mtime, ctime, sig, 1u32, 1u32, b"sub\x00file\x00");
            let mut c_good: FragmentCache =
                make_dir_snap_cache(dev, ino, cutoff, (good).len(), plan, true);
            seed_stale_dir_items(&mut (subs), &mut (files));
            assert!(probe_dir_snap(
                &(c_good),
                &((good).as_slice()),
                &(dir),
                sig,
                &mut (names),
                &mut (subs),
                &mut (files)
            ));
            assert!(
                ((((subs).len() == 1) && ((files).len() == 1))
                    && std_bytes_eq(&((names).as_slice()), b"sub\x00file\x00"))
            );
            let mut c_off: FragmentCache =
                make_dir_snap_cache(dev, ino, cutoff, (good).len(), plan, false);
            seed_stale_dir_items(&mut (subs), &mut (files));
            assert!(
                !(probe_dir_snap(
                    &(c_off),
                    &((good).as_slice()),
                    &(dir),
                    sig,
                    &mut (names),
                    &mut (subs),
                    &mut (files)
                ))
            );
            assert!((((subs).len() == 0) && ((files).len() == 0)));
            seed_stale_dir_items(&mut (subs), &mut (files));
            assert!(
                !(probe_dir_snap(
                    &(c_good),
                    &((good).as_slice()),
                    &(dir),
                    (sig + 1),
                    &mut (names),
                    &mut (subs),
                    &mut (files)
                ))
            );
            assert!((((subs).len() == 0) && ((files).len() == 0)));
            let mut bad_sub: Bytes =
                make_dir_snap_blob(ino, mtime, ctime, sig, 2u32, 1u32, b"ok\x00no_nul");
            let mut c_bs: FragmentCache =
                make_dir_snap_cache(dev, ino, cutoff, (bad_sub).len(), plan, true);
            seed_stale_dir_items(&mut (subs), &mut (files));
            assert!(
                !(probe_dir_snap(
                    &(c_bs),
                    &((bad_sub).as_slice()),
                    &(dir),
                    sig,
                    &mut (names),
                    &mut (subs),
                    &mut (files)
                ))
            );
            assert!((((subs).len() == 0) && ((files).len() == 0)));
            let mut bad_file: Bytes =
                make_dir_snap_blob(ino, mtime, ctime, sig, 1u32, 2u32, b"ok\x00a\x00\x00");
            let mut c_bf: FragmentCache =
                make_dir_snap_cache(dev, ino, cutoff, (bad_file).len(), plan, true);
            seed_stale_dir_items(&mut (subs), &mut (files));
            assert!(
                !(probe_dir_snap(
                    &(c_bf),
                    &((bad_file).as_slice()),
                    &(dir),
                    sig,
                    &mut (names),
                    &mut (subs),
                    &mut (files)
                ))
            );
            assert!((((subs).len() == 0) && ((files).len() == 0)));
            let mut trunc_file: Bytes =
                make_dir_snap_blob(ino, mtime, ctime, sig, 1u32, 1u32, b"ok\x00");
            let mut c_tf: FragmentCache =
                make_dir_snap_cache(dev, ino, cutoff, (trunc_file).len(), plan, true);
            seed_stale_dir_items(&mut (subs), &mut (files));
            assert!(
                !(probe_dir_snap(
                    &(c_tf),
                    &((trunc_file).as_slice()),
                    &(dir),
                    sig,
                    &mut (names),
                    &mut (subs),
                    &mut (files)
                ))
            );
            assert!((((subs).len() == 0) && ((files).len() == 0)));
            let mut trailing: Bytes =
                make_dir_snap_blob(ino, mtime, ctime, sig, 1u32, 1u32, b"ok\x00a\x00extra");
            let mut c_tr: FragmentCache =
                make_dir_snap_cache(dev, ino, cutoff, (trailing).len(), plan, true);
            seed_stale_dir_items(&mut (subs), &mut (files));
            assert!(
                !(probe_dir_snap(
                    &(c_tr),
                    &((trailing).as_slice()),
                    &(dir),
                    sig,
                    &mut (names),
                    &mut (subs),
                    &mut (files)
                ))
            );
            assert!((((subs).len() == 0) && ((files).len() == 0)));
        }
    };
    Ok(())
}
