// Ported from apps/bgrep/matching_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/matching_tests.blood:5
pub fn entry_allowed(mut e: &walk_Entry, mut globs: &Vec<walk_Glob>) -> bool {
    if !(matches!((*e).kind, std_sys_FileKind::File)) {
        return false;
    };
    ((((*e).depth == 0) || ((*globs).len() == 0))
        || walk_allowed(&(*globs), &((*e).rel), walk_EntryKind::File))
}

// apps/bgrep/matching_tests.blood:11
pub fn collect_files(
    mut root: &str,
    mut opts: &Options,
    mut gitignore: walk_GitIgnorePolicy,
    mut out: &mut Vec<String>,
) -> Option<String> {
    let mut w: walk_Walk =
        walk_Walk_new(&(walk_opts(&(vec![(root).to_owned()]), &(*opts), gitignore)));
    {
        loop {
            match walk_Walk_next(&mut (w)) {
                Some(e) => {
                    if entry_allowed(&(e), &((*opts).globs)) {
                        (*out).push((e.path).to_owned());
                    }
                }
                None => break,
            };
        }
    };
    w.bad.clone()
}

// apps/bgrep/matching_tests.blood:22
pub fn text(mut s: &str) -> Vec<u8> {
    (s).as_bytes().to_vec()
}

// apps/bgrep/matching_tests.blood:27
pub fn t_win_deny_read(mut path: &str) -> Result<(), IoError> {
    Ok({
        let mut cmd: std_sys_Command = std_sys_command("icacls");
        std_sys_arg(&mut (cmd), path);
        std_sys_arg(&mut (cmd), "/deny");
        std_sys_arg(&mut (cmd), "*S-1-1-0:(R)");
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

// apps/bgrep/matching_tests.blood:39
pub fn t_win_restore_read(mut path: &str) -> () {
    let mut cmd: std_sys_Command = std_sys_command("icacls");
    std_sys_arg(&mut (cmd), path);
    std_sys_arg(&mut (cmd), "/remove:d");
    std_sys_arg(&mut (cmd), "*S-1-1-0");
    let _ = match (|| -> Result<_, IoError> {
        Ok({
            let _ = (std_sys_run_batch([cmd.clone()], 1))?;
            true
        })
    })() {
        Ok(value) => value,
        Err(IoError { .. }) => false,
    };
}

// apps/bgrep/matching_tests.blood:48
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum LoadTag {
    Binary { at: usize },
    Whole,
    Huge,
    Failed { code: i32 },
}

// apps/bgrep/matching_tests.blood:50
pub fn close_load(mut load: Load) -> LoadTag {
    match load.clone() {
        Load::Binary { at: at, .. } => LoadTag::Binary { at: at },
        Load::Whole => LoadTag::Whole,
        Load::Huge { fd: fd, size: _ } => {
            std_os_close_quiet(fd.clone());
            LoadTag::Huge
        }
        Load::HugeBom { fd: fd, .. } => {
            std_os_close_quiet(fd.clone());
            LoadTag::Huge
        }
        Load::Failed { code: code } => LoadTag::Failed { code: code },
    }
}

// apps/bgrep/matching_tests.blood:60
pub fn scan_literal(
    mut data: &[u8],
    mut needle: &[u8],
    mut flags: MatchFlags,
    mut limit: Option<usize>,
) -> Scan {
    let mut s: CollectSink = CollectSink_new();
    drive_literal_with(data, needle, &(None), flags, limit, &mut (s));
    Scan {
        lines: s.lines.clone(),
        binary: false,
    }
}

// apps/bgrep/matching_tests.blood:66
pub fn scan_alternation_plan(
    mut data: &[u8],
    mut plan: &AltPlan,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
) -> Scan {
    let mut s: CollectSink = CollectSink_new();
    drive_alternation_plan(data, &(*plan), flags, limit, &mut (s));
    Scan {
        lines: s.lines.clone(),
        binary: false,
    }
}

// apps/bgrep/matching_tests.blood:72
pub fn count_alternation_plan(
    mut data: &[u8],
    mut plan: &AltPlan,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
) -> usize {
    let mut s: CountSink = CountSink { count: 0 };
    drive_alternation_plan(data, &(*plan), flags, limit, &mut (s));
    s.count
}

// apps/bgrep/matching_tests.blood:78
pub fn literal_hints(mut query: &str) -> Result<Vec<String>, rx_Refused> {
    Ok({ ((rx_analyze(query))?).lead_literals.clone() })
}

// apps/bgrep/matching_tests.blood:82
pub fn scan_regex_prefix(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut hint: &[u8],
    mut anchored: bool,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
) -> Scan {
    let mut s: CollectSink = CollectSink_new();
    let mut slice: LineSlice = if anchored {
        LineSlice::Anchored
    } else if flags.word {
        LineSlice::FullLine
    } else {
        LineSlice::Tail
    };
    drive_regex_prefix(
        data,
        &(*m),
        &(*ascii_m),
        &(None),
        hint,
        slice,
        flags,
        limit,
        &mut (s),
        &(None),
    );
    Scan {
        lines: s.lines.clone(),
        binary: false,
    }
}

// apps/bgrep/matching_tests.blood:89
pub fn scan_regex_prefilter(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut pf: rx_Prefilter,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
) -> Scan {
    let mut s: CollectSink = CollectSink_new();
    drive_regex_prefilter(
        data,
        &(*m),
        &(*ascii_m),
        &(None),
        pf,
        flags,
        limit,
        &mut (s),
    );
    Scan {
        lines: s.lines.clone(),
        binary: false,
    }
}

// apps/bgrep/matching_tests.blood:95
pub fn scan_regex_all(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
) -> Scan {
    let mut s: CollectSink = CollectSink_new();
    drive_regex_all(data, &(*m), &(*ascii_m), &(None), flags, limit, &mut (s));
    Scan {
        lines: s.lines.clone(),
        binary: false,
    }
}

// apps/bgrep/matching_tests.blood:101
pub fn scan_regex_lines(
    mut data: &[u8],
    mut m: &rx_Matcher,
    mut ascii_m: &Option<rx_Matcher>,
    mut hints: &Vec<Vec<u8>>,
    mut hint_plan: &Option<AltPlan>,
    mut tail_ok: bool,
    mut flags: MatchFlags,
    mut limit: Option<usize>,
) -> Scan {
    let mut s: CollectSink = CollectSink_new();
    drive_regex_lines(
        data,
        &(*m),
        &(*ascii_m),
        &(None),
        &(*hints),
        &(*hint_plan),
        tail_ok,
        flags,
        limit,
        &mut (s),
    );
    Scan {
        lines: s.lines.clone(),
        binary: false,
    }
}

// apps/bgrep/matching_tests.blood:108
pub fn search_whole(
    mut path: &str,
    mut opts: &Options,
    mut e: &Engine,
    mut color: bool,
    mut scratch: &Bytes,
    mut sink: &mut Bytes,
    mut ctx: &mut Ctx,
    mut paint: &Paint,
    mut shape: Shape,
) -> Result<FileHit, Many> {
    Ok({
        (search_slice(
            (path).as_bytes(),
            &(*opts),
            &(*e),
            color,
            &((*scratch).as_slice()),
            BinaryCheck::Needed,
            &mut (*sink),
            &mut (*ctx),
            &(*paint),
            shape,
        ))?
    })
}

// apps/bgrep/matching_tests.blood:112
pub fn lit_scan(mut data: &[u8], mut needle: &[u8], mut fold: bool) -> Scan {
    let mut none: Option<usize> = None;
    let mut out: Vec<LineMatch> = Vec::<LineMatch>::new();
    if is_binary(data) {
        return Scan {
            lines: out.clone(),
            binary: true,
        };
    };
    scan_literal(
        data,
        needle,
        MatchFlags {
            fold: fold,
            word: false,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        none,
    )
}

// apps/bgrep/matching_tests.blood:120
pub fn t_fmt(mut color: bool, mut show_path: bool, mut show_line: bool) -> Format {
    Format {
        color: color,
        show_path: show_path,
        show_line: show_line,
        null_sep: false,
        show_col: false,
        show_offset: false,
        max_columns: None,
        crlf: false,
        term: NL,
        trim: false,
        max_columns_preview: false,
        colors: ColorSpecs_default(),
        hyperlink: HyperlinkFormat::None,
    }
}

// apps/bgrep/matching_tests.blood:124
pub fn t_paint(
    mut path: &str,
    mut field_sep: &str,
    mut color: bool,
    mut json: bool,
    mut only_matching: bool,
    mut show_path: bool,
    mut show_line: bool,
) -> Paint {
    Paint {
        path: path_bytes((path).as_bytes()),
        field_sep: (field_sep).to_owned(),
        fmt: t_fmt(color, show_path, show_line),
        json: json,
        only_matching: only_matching,
        heading: false,
        replace: None,
        raw_path: Vec::<u8>::new(),
        ctx_field_sep: "-".to_owned(),
        vimgrep: false,
        ctx_sep_on: true,
        ctx_sep: "--".to_owned(),
        with_filename: false,
        invert: false,
        word: false,
        ignore_case: false,
        fixed: false,
        no_unicode: false,
        query: "".to_owned(),
        patterns: Vec::<String>::new(),
    }
}

// apps/bgrep/matching_tests.blood:128
pub fn t_empty_engine() -> Engine {
    Engine::Literal {
        needle: Vec::<u8>::new(),
        fold: false,
        fold_needle: None,
        probe: None,
        has_nl: false,
    }
}

// apps/bgrep/matching_tests.blood:132
pub fn human_of(mut data: &[u8], mut scan: &Scan, mut sep: &str) -> Bytes {
    let mut out: Bytes = Vec::<u8>::with_capacity(256);
    render_human(
        &mut (out),
        ("a.txt").as_bytes(),
        data,
        &(*scan),
        1,
        0,
        sep,
        t_fmt(false, true, true),
        &(None),
        &(t_empty_engine()),
    );
    out.clone()
}

// apps/bgrep/matching_tests.blood:139
pub fn json_of(mut data: &[u8], mut scan: &Scan) -> Bytes {
    let mut out: Bytes = Vec::<u8>::with_capacity(512);
    json_begin(&mut (out), ("a.txt").as_bytes());
    render_json_matches(
        &mut (out),
        ("a.txt").as_bytes(),
        true,
        data,
        &(*scan),
        1,
        0,
        &(None),
        &(t_empty_engine()),
    );
    json_end_stats(
        &mut (out),
        ("a.txt").as_bytes(),
        data.len(),
        ((*scan).lines).len(),
        submatch_total(&(*scan)),
        None,
        0,
        0,
        true,
    );
    out.clone()
}

// apps/bgrep/matching_tests.blood:148
pub fn context_of(
    mut data: &[u8],
    mut scan: &Scan,
    mut before: usize,
    mut after: usize,
    mut last_line: usize,
) -> Result<Bytes, NotFound> {
    Ok({
        let mut out: Bytes = Vec::<u8>::with_capacity(256);
        let mut ctx: Ctx = Ctx_new(before, after);
        Ctx_begin_file(&mut (ctx));
        let mut paint: Paint = t_paint("a.txt", ":", false, false, false, true, true);
        (feed_lines(
            &mut (ctx),
            &mut (out),
            &(paint),
            &(t_empty_engine()),
            data,
            &(*scan),
            1,
            0,
            last_line,
        ))?;
        (Ctx_finish_with(&mut (ctx), &mut (out), &(paint), &(t_empty_engine())))?;
        out.clone()
    })
}

// apps/bgrep/matching_tests.blood:158
/// scan reports one line per hit with relative submatches and byte offsets
#[test]
fn test_matching_tests_158() -> Result<(), TestError> {
    let mut data: Vec<u8> = text("zero\nfoo bar foo\nfoo\n");
    let mut needle: Vec<u8> = text("foo");
    let mut got: Scan = lit_scan(&((data).as_slice()), &((needle).as_slice()), false);
    assert!(((got.lines).len() == 2));
    assert!((((got.lines)[0]).number == 2));
    assert!((((got.lines)[0]).start == 5));
    assert!(((((got.lines)[0]).matches).len() == 2));
    assert!((((((got.lines)[0]).matches)[1]).start == 8));
    assert!((((got.lines)[1]).number == 3));
    assert!((submatch_total(&(got)) == 3));
    Ok(())
}

// apps/bgrep/matching_tests.blood:171
/// scan folds ASCII case only when asked
#[test]
fn test_matching_tests_171() -> Result<(), TestError> {
    let mut data: Vec<u8> = text("Foo fOO FOO\n");
    let mut needle: Vec<u8> = text("foo");
    assert!((((lit_scan(&((data).as_slice()), &((needle).as_slice()), false)).lines).len() == 0));
    let mut folded: Scan = lit_scan(&((data).as_slice()), &((needle).as_slice()), true);
    assert!(((folded.lines).len() == 1));
    assert!(((((folded.lines)[0]).matches).len() == 3));
    Ok(())
}

// apps/bgrep/matching_tests.blood:180
/// scan handles empty files and a last line without a newline
#[test]
fn test_matching_tests_180() -> Result<(), TestError> {
    let mut empty: Vec<u8> = vec![];
    let mut needle_x: Vec<u8> = text("x");
    assert!(
        (((lit_scan(&((empty).as_slice()), &((needle_x).as_slice()), false)).lines).len() == 0)
    );
    let mut data: Vec<u8> = text("foo\nbar");
    let mut needle_bar: Vec<u8> = text("bar");
    let mut got: Scan = lit_scan(&((data).as_slice()), &((needle_bar).as_slice()), false);
    assert!(((got.lines).len() == 1));
    assert!((((got.lines)[0]).number == 2));
    assert!((((got.lines)[0]).start == 4));
    assert!((((got.lines)[0]).text_end == 7));
    assert!((((got.lines)[0]).full_end == 7));
    Ok(())
}

// apps/bgrep/matching_tests.blood:194
/// scan counts the lines a skipped file body passed
#[test]
fn test_matching_tests_194() -> Result<(), TestError> {
    let mut data: Vec<u8> = text("a\nb\nc\nd\ne\ntarget\nf\n");
    let mut needle: Vec<u8> = text("target");
    let mut got: Scan = lit_scan(&((data).as_slice()), &((needle).as_slice()), false);
    assert!(((got.lines).len() == 1));
    assert!((((got.lines)[0]).number == 6));
    assert!((((got.lines)[0]).start == 10));
    assert!((((got.lines)[0]).text_end == 16));
    Ok(())
}

// apps/bgrep/matching_tests.blood:204
/// scan reports one line per hit even when the needle appears twice on it
#[test]
fn test_matching_tests_204() -> Result<(), TestError> {
    let mut data: Vec<u8> = text("x\nfn a fn b fn c\nfn d\n");
    let mut needle: Vec<u8> = text("fn ");
    let mut got: Scan = lit_scan(&((data).as_slice()), &((needle).as_slice()), false);
    assert!(((got.lines).len() == 2));
    assert!(((((got.lines)[0]).matches).len() == 3));
    assert!((((((got.lines)[0]).matches)[2]).start == 10));
    assert!((((got.lines)[1]).number == 3));
    assert!((submatch_total(&(got)) == 4));
    Ok(())
}

// apps/bgrep/matching_tests.blood:215
/// an empty line matches a regex like any other line
#[test]
fn test_matching_tests_215() -> Result<(), TestError> {
    let mut star: Scan = (regex_scan("\n\nx\n", ".*"))?;
    assert!(((star.lines).len() == 3));
    assert!(((((star.lines)[0]).number == 1) && (((star.lines)[0]).start == 0)));
    assert!((((star.lines)[1]).number == 2));
    assert!((((star.lines)[2]).number == 3));
    let mut empty: Scan = (regex_scan("\n\nx\n", "^$"))?;
    assert!(((empty.lines).len() >= 2));
    assert!((((empty.lines)[0]).number == 1));
    assert!(
        ((((((empty.lines)[0]).matches)[0]).start == 0)
            && (((((empty.lines)[0]).matches)[0]).end == 0))
    );
    assert!((((empty.lines)[1]).number == 2));
    Ok(())
}

// apps/bgrep/matching_tests.blood:228
/// a metacharacter inside a class does not hide an alternation
#[test]
fn test_matching_tests_228() -> Result<(), TestError> {
    let mut paren: Vec<String> = (literal_hints("a[(]b|c"))?;
    assert!(((((paren).len() == 2) && ((paren)[0] == "a(b")) && ((paren)[1] == "c")));
    let mut bracket: Vec<String> = (literal_hints("a[\\[]b|c"))?;
    assert!(((((bracket).len() == 2) && ((bracket)[0] == "a[b")) && ((bracket)[1] == "c")));
    let mut got: Scan = (regex_scan("c\na[(]b\n", "a[(]b|c"))?;
    assert!(((got.lines).len() == 1));
    assert!((((got.lines)[0]).number == 1));
    assert!((((((got.lines)[0]).matches)[0]).start == 0));
    Ok(())
}

// apps/bgrep/matching_tests.blood:239
/// an inline (?i) keeps the case-sensitive prefilter out of the way
#[test]
fn test_matching_tests_239() -> Result<(), TestError> {
    assert!((((literal_hints("foo(?i)|bar"))?).len() == 0));
    assert!(((literal_hints("foo(?i:bar)"))? == vec!["foo".to_owned()]));
    assert!(((literal_hints("fn [a-z_]+\\("))? == vec!["fn ".to_owned()]));
    let mut got: Scan = (regex_scan("BAR\nbar\nfoo\n", "foo(?i)|bar"))?;
    assert!(((got.lines).len() == 3));
    assert!((((got.lines)[0]).number == 1));
    Ok(())
}

// apps/bgrep/matching_tests.blood:248
/// invert matches every line the pattern does not
#[test]
fn test_matching_tests_248() -> Result<(), TestError> {
    let mut data: Vec<u8> = text("foo\nbar\n\nbaz");
    let mut needle: Vec<u8> = text("foo");
    let mut none: Option<usize> = None;
    let mut found: Scan = lit_scan(&((data).as_slice()), &((needle).as_slice()), false);
    let mut got: Scan = invert(&((data).as_slice()), &(found), none);
    assert!(((got.lines).len() == 3));
    assert!(((((got.lines)[0]).number == 2) && ((((got.lines)[0]).matches).len() == 0)));
    assert!((((got.lines)[1]).number == 3));
    assert!((((got.lines)[2]).number == 4));
    assert!((((got.lines)[2]).full_end == (data).len()));
    let mut empty_data: Vec<u8> = vec![];
    let mut empty_found: Scan = lit_scan(&((empty_data).as_slice()), &((needle).as_slice()), false);
    assert!((((invert(&((empty_data).as_slice()), &(empty_found), none)).lines).len() == 0));
    Ok(())
}

// apps/bgrep/matching_tests.blood:264
/// word matching keeps only matches whose word edges are bounded
#[test]
fn test_matching_tests_264() -> Result<(), TestError> {
    let mut data: Vec<u8> = text("foo foobar x_foo _foo_ -foo- a-foo-b foo-foo\n");
    let mut needle: Vec<u8> = text("foo");
    let mut none: Option<usize> = None;
    let mut loose: Scan = lit_scan(&((data).as_slice()), &((needle).as_slice()), false);
    let mut strict: Scan = scan_literal(
        &((data).as_slice()),
        &((needle).as_slice()),
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        none,
    );
    assert!((submatch_total(&(loose)) == 8));
    assert!((submatch_total(&(strict)) == 5));
    assert!(((strict.lines).len() == 1));
    assert!(!(word_ok(&((data).as_slice()), 4, 7)));
    assert!(word_ok(&((data).as_slice()), 0, 3));
    Ok(())
}

// apps/bgrep/matching_tests.blood:277
/// a max-count budget stops at the Nth matching line but keeps its submatches
#[test]
fn test_matching_tests_277() -> Result<(), TestError> {
    let mut data: Vec<u8> = text("foo foo foo\nbar\nfoo\nbaz\n");
    let mut needle: Vec<u8> = text("foo");
    let mut one: Option<usize> = Some(1);
    let mut got: Scan = scan_literal(
        &((data).as_slice()),
        &((needle).as_slice()),
        MatchFlags {
            fold: false,
            word: false,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        one,
    );
    assert!(((got.lines).len() == 1));
    assert!((((got.lines)[0]).number == 1));
    assert!(((((got.lines)[0]).matches).len() == 3));
    let mut zero: Option<usize> = Some(0);
    assert!(
        (((scan_literal(
            &((data).as_slice()),
            &((needle).as_slice()),
            MatchFlags {
                fold: false,
                word: false,
                spans: false,
                pike_spans: false,
                crlf: false,
                ascii_fold: false,
                anchor_hit: usize::MAX
            },
            zero
        ))
        .lines)
            .len()
            == 0)
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:290
pub fn regex_scan(mut s: &str, mut p: &str) -> Result<Scan, Many> {
    Ok({
        (regex_scan_flags(
            s,
            p,
            MatchFlags {
                fold: false,
                word: false,
                spans: true,
                pike_spans: false,
                crlf: false,
                ascii_fold: false,
                anchor_hit: usize::MAX,
            },
        ))?
    })
}

// apps/bgrep/matching_tests.blood:295
pub fn refused(mut p: &str) -> bool {
    match (|| -> Result<_, rx_Refused> {
        Ok({
            (rx_Matcher_compile_with_unicode(
                p,
                &(rx_ascii()),
                rx_CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(rx_Refused {
            from: _,
            to: _,
            why: _,
        }) => true,
    }
}

// apps/bgrep/matching_tests.blood:301
/// regex scans find exact byte spans for a class pattern
#[test]
fn test_matching_tests_301() -> Result<(), TestError> {
    let mut got: Scan = (regex_scan("fn foo(x)\nfn _bar_(\nstruct S {}\n", "fn [a-z_]+\\("))?;
    assert!(((got.lines).len() == 2));
    assert!((((got.lines)[0]).number == 1));
    assert!(((((got.lines)[0]).matches).len() == 1));
    assert!((((((got.lines)[0]).matches)[0]).start == 0));
    assert!((((((got.lines)[0]).matches)[0]).end == 7));
    assert!((((got.lines)[1]).number == 2));
    assert!((((((got.lines)[1]).matches)[0]).start == 0));
    assert!((((((got.lines)[1]).matches)[0]).end == 9));
    Ok(())
}

// apps/bgrep/matching_tests.blood:313
/// regex alternation matches either branch
#[test]
fn test_matching_tests_313() -> Result<(), TestError> {
    let mut got: Scan = (regex_scan("struct S {}\nenum E {}\nfn structish()\n", "struct|enum"))?;
    assert!(((got.lines).len() == 3));
    assert!((((((got.lines)[0]).matches)[0]).start == 0));
    assert!((((((got.lines)[0]).matches)[0]).end == 6));
    assert!((((((got.lines)[1]).matches)[0]).start == 0));
    assert!((((((got.lines)[1]).matches)[0]).end == 4));
    assert!((((((got.lines)[2]).matches)[0]).start == 3));
    assert!((((((got.lines)[2]).matches)[0]).end == 9));
    Ok(())
}

// apps/bgrep/matching_tests.blood:324
/// line anchors keep ^ at line starts and $ at line ends
#[test]
fn test_matching_tests_324() -> Result<(), TestError> {
    let mut data: String = "fn a\nx fn b\nfn c;\n".to_owned();
    let mut start: Scan = (regex_scan(&(data), "^fn "))?;
    assert!(((start.lines).len() == 2));
    assert!((((start.lines)[0]).number == 1));
    assert!((((start.lines)[1]).number == 3));
    assert!((((((start.lines)[1]).matches)[0]).start == 0));
    assert!((((((start.lines)[1]).matches)[0]).end == 3));
    let mut finish: Scan = (regex_scan(&(data), ";$"))?;
    assert!(((finish.lines).len() == 1));
    assert!((((finish.lines)[0]).number == 3));
    assert!((((((finish.lines)[0]).matches)[0]).start == 4));
    assert!((((((finish.lines)[0]).matches)[0]).end == 5));
    Ok(())
}

// apps/bgrep/matching_tests.blood:339
/// fixed strings treat regex syntax literally
#[test]
fn test_matching_tests_339() -> Result<(), TestError> {
    let mut data: Vec<u8> = text("x[abc]z\nabc\n");
    let mut needle: Vec<u8> = text("[abc]");
    let mut got: Scan = lit_scan(&((data).as_slice()), &((needle).as_slice()), false);
    assert!(((got.lines).len() == 1));
    assert!((((((got.lines)[0]).matches)[0]).start == 1));
    assert!((((((got.lines)[0]).matches)[0]).end == 6));
    Ok(())
}

// apps/bgrep/matching_tests.blood:348
/// unsupported regex syntax is refused instead of mismatched
#[test]
fn test_matching_tests_348() -> Result<(), TestError> {
    assert!(refused("(?<=a)b"));
    assert!(refused("(a)\\1"));
    let mut emoji: Options = (argv_opts(&(["\\p{NotAProperty}".to_owned()])))?;
    assert!(match (|| -> Result<_, rx_Refused> {
        Ok({
            let _ = (Engine_new(&(emoji)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(rx_Refused { .. }) => {
            true
        }
    });
    assert!(!(refused("a*?")));
    assert!(!(refused("fn [a-z_]+\\(")));
    assert!(
        ((whole_out(
            "\"one\" and \"two\"\n",
            &((argv_opts(&(["-o".to_owned(), "\".*?\"".to_owned()])))?)
        ))? == "a.txt:1:\"one\"\na.txt:1:\"two\"\n")
    );
    assert!(
        ((whole_out(
            "axb ayb\n",
            &((argv_opts(&(["-o".to_owned(), "a.+?b".to_owned()])))?)
        ))? == "a.txt:1:axb\na.txt:1:ayb\n")
    );
    assert!(
        ((whole_out(
            "aab ab\n",
            &((argv_opts(&(["-o".to_owned(), "a*?b".to_owned()])))?)
        ))? == "a.txt:1:aab\na.txt:1:ab\n")
    );
    assert!(
        ((whole_out(
            "ab\n",
            &((argv_opts(&(["-o".to_owned(), "a*?".to_owned()])))?)
        ))? == "a.txt:1:\na.txt:1:\na.txt:1:\n")
    );
    assert!(
        ((whole_out(
            "\"x\" \"y\"\n",
            &((argv_opts(&(["-o".to_owned(), "(?U)\".*\"".to_owned()])))?)
        ))? == "a.txt:1:\"x\"\na.txt:1:\"y\"\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:363
/// regex reports every non-overlapping match on a line
#[test]
fn test_matching_tests_363() -> Result<(), TestError> {
    let mut got: Scan = (regex_scan("fn a( fn b(\n", "fn [a-z_]+\\("))?;
    assert!(((got.lines).len() == 1));
    assert!(((((got.lines)[0]).matches).len() == 2));
    assert!((((((got.lines)[0]).matches)[0]).start == 0));
    assert!((((((got.lines)[0]).matches)[0]).end == 5));
    assert!((((((got.lines)[0]).matches)[1]).start == 6));
    assert!((((((got.lines)[(((1 - 1) + 1) - 1)]).matches)[1]).end == 11));
    Ok(())
}

// apps/bgrep/matching_tests.blood:374
pub fn whole_out(mut s: &str, mut opts: &Options) -> Result<String, Many> {
    Ok({
        let mut data: Vec<u8> = text(s);
        let mut scratch: Bytes = Vec::<u8>::with_capacity(((*s).len() + 1));
        (scratch).extend_from_slice(&((data).as_slice()));
        let mut e: Engine = (Engine_new(&(*opts)))?;
        let mut sink: Bytes = Vec::<u8>::with_capacity(256);
        let mut ctx: Ctx = Ctx_new((*opts).before, (*opts).after);
        let mut paint: Paint =
            make_paint(("a.txt").as_bytes(), &(*opts), false, file_shape(&(*opts)));
        let mut _hit: FileHit = (search_whole(
            "a.txt",
            &(*opts),
            &(e),
            false,
            &(scratch),
            &mut (sink),
            &mut (ctx),
            &(paint),
            file_shape(&(*opts)),
        ))?;
        (utf8(&(sink)))?
    })
}

// apps/bgrep/matching_tests.blood:387
pub fn fixed_query(mut query: &str) -> Options {
    let mut o: Options = Options_new();
    o.query = (query).to_owned();
    o.fixed = true;
    o.clone()
}

// apps/bgrep/matching_tests.blood:395
pub fn regex_scan_flags(mut s: &str, mut p: &str, mut flags: MatchFlags) -> Result<Scan, Many> {
    Ok({
        let mut data: Vec<u8> = text(s);
        let mut o: Options = Options_new();
        o.query = (p).to_owned();
        o.ignore_case = flags.fold;
        o.word = flags.word;
        let mut e: Engine = (Engine_new(&(o)))?;
        let mut none: Option<usize> = None;
        (scan_block(&((data).as_slice()), &(o), &(e), none, flags.spans))?
    })
}

// apps/bgrep/matching_tests.blood:406
/// -i folds the required-literal filter too
#[test]
fn test_matching_tests_406() -> Result<(), TestError> {
    let mut o: Options = Options_new();
    o.query = "fn main\\(req\\)".to_owned();
    o.ignore_case = true;
    assert!(((whole_out("FN MAIN(REQ)\nFN MAIN(OTHER)\n", &(o)))? == "a.txt:1:FN MAIN(REQ)\n"));
    Ok(())
}

// apps/bgrep/matching_tests.blood:413
/// word matching steps whole scalars and keeps ^ at the line start
#[test]
fn test_matching_tests_413() -> Result<(), TestError> {
    let mut uni_word: Scan = (regex_scan_flags(
        "éx\n",
        ".",
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
    ))?;
    assert!(((uni_word.lines).len() == 0));
    let mut wide: Scan = (regex_scan_flags(
        "—x\n",
        ".",
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
    ))?;
    assert!(((wide.lines).len() == 1));
    assert!(((((wide.lines)[0]).matches).len() == 1));
    assert!((((((wide.lines)[0]).matches)[0]).start == 3));
    assert!((((((wide.lines)[0]).matches)[0]).end == 4));
    let mut anchored: Scan = (regex_scan_flags(
        "abc ab\n",
        "^.{2}",
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
    ))?;
    assert!(((anchored.lines).len() == 0));
    let mut once: Scan = (regex_scan_flags(
        "foo foo\n",
        "^foo",
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
    ))?;
    assert!(((once.lines).len() == 1));
    assert!(((((once.lines)[0]).matches).len() == 1));
    Ok(())
}

// apps/bgrep/matching_tests.blood:430
/// a literal probes two distinct rare bytes, never one byte twice
#[test]
fn test_matching_tests_430() -> Result<(), TestError> {
    let mut needle: Vec<u8> = text("\"status\":500");
    let (k1, k2) = std_bytes_find_pair_offsets(&((needle).as_slice()));
    assert!(((needle)[k1] != (needle)[k2]));
    let mut data: Vec<u8> = text("{\"status\":200}\n{\"status\":500}\n{\"status\":500}\n");
    assert!(
        (std_bytes_find(
            &((data).as_slice()),
            0,
            (data).len(),
            &((needle).as_slice())
        ) == 16)
    );
    let mut got: Scan = lit_scan(&((data).as_slice()), &((needle).as_slice()), false);
    assert!(((got.lines).len() == 2));
    assert!((((got.lines)[0]).number == 2));
    assert!(((((got.lines)[0]).matches).len() == 1));
    assert!((((((got.lines)[0]).matches)[0]).start == 1));
    assert!((((((got.lines)[0]).matches)[0]).end == 13));
    let mut missing: Vec<u8> = text("\"status\":501");
    assert!(
        (std_bytes_find(
            &((data).as_slice()),
            0,
            (data).len(),
            &((missing).as_slice())
        ) == (data).len())
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:446
/// the distinct-pair scan finds a needle past its first mask block
#[test]
fn test_matching_tests_446() -> Result<(), TestError> {
    let mut data: Vec<u8> = vec![120u8; 300];
    (data).push(10u8);
    let mut tail: Vec<u8> = text("\"status\":500\n");
    (data).extend_from_slice(&((tail).as_slice()));
    let mut needle: Vec<u8> = text("\"status\":500");
    assert!(
        (std_bytes_find(
            &((data).as_slice()),
            0,
            (data).len(),
            &((needle).as_slice())
        ) == 301)
    );
    let mut got: Scan = lit_scan(&((data).as_slice()), &((needle).as_slice()), false);
    assert!(((got.lines).len() == 1));
    assert!((((got.lines)[0]).number == 2));
    let mut big: Vec<u8> = vec![120u8; 700000];
    let mut hit: Vec<u8> = text("nn{\"status\":500}\n");
    (big).extend_from_slice(&((hit).as_slice()));
    let mut found: Vec<u8> = text("{\"status\":500}");
    assert!((std_bytes_find(&((big).as_slice()), 0, (big).len(), &((found).as_slice())) == 700002));
    let mut counted: Scan = lit_scan(&((big).as_slice()), &((found).as_slice()), false);
    assert!(((counted.lines).len() == 1));
    assert!((((counted.lines)[0]).number == 1));
    Ok(())
}

// apps/bgrep/matching_tests.blood:467
/// a needle of one repeated byte still matches once per run
#[test]
fn test_matching_tests_467() -> Result<(), TestError> {
    let mut data: Vec<u8> = text("xxaaaaxx\n");
    let mut needle: Vec<u8> = text("aaaa");
    assert!(matches!(lit_probe_fold(&((needle).as_slice())), None));
    let mut got: Scan = lit_scan(&((data).as_slice()), &((needle).as_slice()), false);
    assert!(((got.lines).len() == 1));
    assert!((((((got.lines)[0]).matches)[0]).start == 2));
    assert!((((((got.lines)[0]).matches)[0]).end == 6));
    let mut once: Vec<u8> = text("xa\n");
    let mut single: Vec<u8> = text("a");
    assert!((((lit_scan(&((once).as_slice()), &((single).as_slice()), false)).lines).len() == 1));
    Ok(())
}

// apps/bgrep/matching_tests.blood:480
/// an eight-way alternation is swept once and reports every branch
#[test]
fn test_matching_tests_480() -> Result<(), TestError> {
    let mut got: Scan = (regex_scan(
        "INFO ok\nWARN low\nERROR bad\nFATAL dead\nPANIC now\nTIMEOUT slow\nREFUSED no\nCORRUPT bits\nDENIED sure\nplain\n",
        "ERR|WARN|FATAL|PANIC|TIMEOUT|REFUSED|CORRUPT|DENIED",
    ))?;
    assert!(((got.lines).len() == 8));
    assert!((((got.lines)[0]).number == 2));
    assert!((((((got.lines)[0]).matches)[0]).start == 0));
    assert!((((((got.lines)[0]).matches)[0]).end == 4));
    assert!((((got.lines)[4]).number == 6));
    assert!((((((got.lines)[4]).matches)[0]).end == 7));
    assert!((((got.lines)[7]).number == 9));
    Ok(())
}

// apps/bgrep/matching_tests.blood:491
/// an alternation takes the leftmost-first branch at one start
#[test]
fn test_matching_tests_491() -> Result<(), TestError> {
    let mut got: Scan = (regex_scan("foobar\nfoo\n", "foo|foobar"))?;
    assert!(((got.lines).len() == 2));
    assert!(((((got.lines)[0]).matches).len() == 1));
    assert!((((((got.lines)[0]).matches)[0]).end == 3));
    assert!((((((got.lines)[1]).matches)[0]).end == 3));
    let mut rev: Scan = (regex_scan("foobar\nfoo\n", "foobar|foo"))?;
    assert!((((((rev.lines)[0]).matches)[0]).end == 6));
    assert!((((((rev.lines)[1]).matches)[0]).end == 3));
    Ok(())
}

// apps/bgrep/matching_tests.blood:502
/// one line reports every branch occurrence
#[test]
fn test_matching_tests_502() -> Result<(), TestError> {
    let mut got: Scan = (regex_scan("WARN then ERR\n", "ERR|WARN"))?;
    assert!(((got.lines).len() == 1));
    assert!(((((got.lines)[0]).matches).len() == 2));
    assert!((((((got.lines)[0]).matches)[0]).start == 0));
    assert!((((((got.lines)[0]).matches)[0]).end == 4));
    assert!((((((got.lines)[0]).matches)[1]).start == 10));
    assert!((((((got.lines)[0]).matches)[1]).end == 13));
    Ok(())
}

// apps/bgrep/matching_tests.blood:512
/// an alternation folds both cases under -i
#[test]
fn test_matching_tests_512() -> Result<(), TestError> {
    let mut got: Scan = (regex_scan_flags(
        "warn\nWARN\nError\nok\n",
        "err|warn",
        MatchFlags {
            fold: true,
            word: false,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
    ))?;
    assert!(((got.lines).len() == 3));
    assert!((((got.lines)[0]).number == 1));
    assert!((((((got.lines)[0]).matches)[0]).end == 4));
    assert!((((got.lines)[2]).number == 3));
    assert!((((((got.lines)[2]).matches)[0]).end == 3));
    Ok(())
}

// apps/bgrep/matching_tests.blood:521
/// an alternation drops a branch whose edge sits inside a word
#[test]
fn test_matching_tests_521() -> Result<(), TestError> {
    let mut got: Scan = (regex_scan_flags(
        "error\nwarned\nthe warn\nERROR\n",
        "err|warn",
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
    ))?;
    assert!(((got.lines).len() == 1));
    assert!((((got.lines)[0]).number == 3));
    assert!((((((got.lines)[0]).matches)[0]).start == 4));
    Ok(())
}

// apps/bgrep/matching_tests.blood:528
/// an alternation sweeps past its first mask block
#[test]
fn test_matching_tests_528() -> Result<(), TestError> {
    let mut s: String = String::with_capacity(200);
    let mut i: usize = 0;
    while (i < 10) {
        s.push_str("0123456789");
        i = (i + 1);
    }
    s.push_str("\nWARN here\n");
    let mut got: Scan = (regex_scan(&(s), "ERR|WARN"))?;
    assert!(((got.lines).len() == 1));
    assert!((((got.lines)[0]).number == 2));
    assert!((((((got.lines)[0]).matches)[0]).start == 0));
    Ok(())
}

// apps/bgrep/matching_tests.blood:542
/// an alternation stops at its max-count budget
#[test]
fn test_matching_tests_542() -> Result<(), TestError> {
    let mut o: Options = Options_new();
    o.query = "ERR|WARN".to_owned();
    o.limit = Some(1);
    assert!(((whole_out("WARN one\nERR two\nWARN three\n", &(o)))? == "a.txt:1:WARN one\n"));
    Ok(())
}

// apps/bgrep/matching_tests.blood:549
/// a pair sitting at the end of a block is still found
#[test]
fn test_matching_tests_549() -> Result<(), TestError> {
    let mut data: Vec<u8> = vec![120u8; 320000];
    let mut needle: Vec<u8> = text("needle");
    (data)[0] = 110u8;
    (data)[1] = 101u8;
    (data)[2] = 101u8;
    (data)[3] = 100u8;
    (data)[4] = 108u8;
    (data)[5] = 101u8;
    (data)[32000] = 110u8;
    (data)[32001] = 101u8;
    (data)[32002] = 101u8;
    (data)[32003] = 100u8;
    (data)[32004] = 108u8;
    (data)[32005] = 101u8;
    assert!(
        (std_bytes_find(
            &((data).as_slice()),
            0,
            (data).len(),
            &((needle).as_slice())
        ) == 0)
    );
    assert!(
        (std_bytes_find(
            &((data).as_slice()),
            6,
            (data).len(),
            &((needle).as_slice())
        ) == 32000)
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:568
/// streamed -m -A matches whole-file when post-limit lines also match across a chunk boundary
#[test]
fn test_matching_tests_568() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_mctx".to_owned()))?;
            let mut path: String = std_path_join(&(root), "big.log");
            let mut filler: Vec<u8> = vec![120u8; 63];
            (filler).push(10u8);
            let mut hit_line: Vec<u8> = text("hit here");
            for _i in 0..55 {
                (hit_line).push(32u8);
            }
            (hit_line).push(10u8);
            let mut body: Vec<u8> = Vec::<u8>::with_capacity(5000000);
            for _i in 0..65663 {
                (body).extend_from_slice(&((filler).as_slice()));
            }
            (body).extend_from_slice(&((hit_line).as_slice()));
            let mut ctx_hits: Vec<u8> = text("hit here c1\nhit here c2\nhit here c3\n");
            (body).extend_from_slice(&((ctx_hits).as_slice()));
            while ((body).len() < 4500000) {
                (body).extend_from_slice(&((filler).as_slice()));
            }
            (std_sys_Fs_write(&(path), &(body)))?;
            let mut opts: Options = fixed_query("hit here");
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
            assert!((hit.matched_lines == 3));
            assert!((streamed).contains(":65664:hit here"));
            assert!((streamed).contains(":65665:hit here c1"));
            assert!((streamed).contains(":65666:hit here c2"));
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
            assert!((whole.matched_lines == 3));
            (std_os_remove_all(root.to_owned()))?;
        }
    };
    Ok(())
}

// apps/bgrep/matching_tests.blood:611
/// read_lean loops on short head reads until 8 KiB or true EOF
#[test]
fn test_matching_tests_611() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_short".to_owned()))?;
            let mut big: String = std_path_join(&(root), "big.txt");
            let mut body: Vec<u8> = vec![65u8; 12000];
            (body)[11999] = 90u8;
            (std_sys_Fs_write(&(big), &(body)))?;
            let mut into: Bytes = Vec::<u8>::with_capacity(64);
            let mut load: Load = read_lean_step(
                (big).as_bytes(),
                &mut (into),
                100,
                ReadPolicy {
                    binary: BinaryScan::Check,
                    encoding: Encoding::Auto,
                    known_size: None,
                    expect_reg: false,
                },
            );
            assert!(matches!(close_load(load.clone()), LoadTag::Whole));
            assert!(((into).len() == 12000));
            assert!((((into).as_slice())[11999] == 90u8));
            let mut small: String = std_path_join(&(root), "small.txt");
            let mut sbody: Vec<u8> = vec![66u8; 250];
            (sbody)[249] = 89u8;
            (std_sys_Fs_write(&(small), &(sbody)))?;
            let mut sload: Load = read_lean_step(
                (small).as_bytes(),
                &mut (into),
                100,
                ReadPolicy {
                    binary: BinaryScan::Check,
                    encoding: Encoding::Auto,
                    known_size: None,
                    expect_reg: false,
                },
            );
            assert!(matches!(close_load(sload.clone()), LoadTag::Whole));
            assert!(((into).len() == 250));
            assert!((((into).as_slice())[249] == 89u8));
            let mut bin: String = std_path_join(&(root), "late.bin");
            let mut bbody: Vec<u8> = vec![67u8; 20000];
            (bbody)[5000] = 0u8;
            (std_sys_Fs_write(&(bin), &(bbody)))?;
            let mut bload: Load = read_lean_step(
                (bin).as_bytes(),
                &mut (into),
                1000,
                ReadPolicy {
                    binary: BinaryScan::Check,
                    encoding: Encoding::Auto,
                    known_size: None,
                    expect_reg: false,
                },
            );
            assert!(matches!(close_load(bload.clone()), LoadTag::Binary { .. }));
            assert!(((into).len() == 8192));
            (std_os_remove_all(root.to_owned()))?;
        }
    };
    Ok(())
}

// apps/bgrep/matching_tests.blood:643
pub fn root_is(mut o: &Options, mut i: usize, mut want: &str) -> bool {
    std_bytes_eq(&((((*o).roots)[i]).as_slice()), (want).as_bytes())
}

// apps/bgrep/matching_tests.blood:648
pub fn whole_out_color(mut s: &str, mut opts: &Options, mut color: bool) -> Result<String, Many> {
    Ok({
        let mut data: Vec<u8> = text(s);
        let mut scratch: Bytes = Vec::<u8>::with_capacity(((*s).len() + 1));
        (scratch).extend_from_slice(&((data).as_slice()));
        let mut e: Engine = (Engine_new(&(*opts)))?;
        let mut sink: Bytes = Vec::<u8>::with_capacity(256);
        let mut ctx: Ctx = Ctx_new((*opts).before, (*opts).after);
        let mut paint: Paint =
            make_paint(("a.txt").as_bytes(), &(*opts), color, file_shape(&(*opts)));
        let mut _hit: FileHit = (search_whole(
            "a.txt",
            &(*opts),
            &(e),
            color,
            &(scratch),
            &mut (sink),
            &mut (ctx),
            &(paint),
            file_shape(&(*opts)),
        ))?;
        (utf8(&(sink)))?
    })
}

// apps/bgrep/matching_tests.blood:677
pub fn bgrep_env_map(mut pairs: &[(String, String)]) -> std_sys_EnvMap {
    ((std_sys_EnvMap_from_in(FragFold::Exact, pairs)).ok())
        .unwrap_or_else(|| std_sys_EnvMap_empty_in(FragFold::Exact))
}

// apps/bgrep/matching_tests.blood:681
pub fn bgrep_env_map_xtermenv() -> std_sys_EnvMap {
    bgrep_env_map(&([("TERM".to_owned(), "xterm-256color".to_owned())]))
}

// apps/bgrep/matching_tests.blood:691
pub fn bgrep_env_map_envnocolor() -> std_sys_EnvMap {
    bgrep_env_map(
        &([
            ("NO_COLOR".to_owned(), "1".to_owned()),
            ("TERM".to_owned(), "xterm-256color".to_owned()),
        ]),
    )
}

// apps/bgrep/matching_tests.blood:701
pub fn bgrep_env_map_envnocolorempty() -> std_sys_EnvMap {
    bgrep_env_map(
        &([
            ("NO_COLOR".to_owned(), "".to_owned()),
            ("TERM".to_owned(), "xterm-256color".to_owned()),
        ]),
    )
}

// apps/bgrep/matching_tests.blood:711
pub fn bgrep_env_map_envclicolorzero() -> std_sys_EnvMap {
    bgrep_env_map(
        &([
            ("CLICOLOR".to_owned(), "0".to_owned()),
            ("TERM".to_owned(), "xterm-256color".to_owned()),
        ]),
    )
}

// apps/bgrep/matching_tests.blood:721
pub fn bgrep_env_map_envclicolorforce() -> std_sys_EnvMap {
    bgrep_env_map(
        &([
            ("CLICOLOR_FORCE".to_owned(), "1".to_owned()),
            ("TERM".to_owned(), "xterm-256color".to_owned()),
        ]),
    )
}

// apps/bgrep/matching_tests.blood:731
/// inner-literal prefilter matches exact spans, -o, -w, -v, -m, CRLF, and early short anchors
#[test]
fn test_matching_tests_731() -> Result<(), TestError> {
    let mut body: String =
        "|---|---|---|\n12-2026-01-01 and 2025-12-31\r\nno date 99-99-99\n2024-02-29".to_owned();
    let mut o_plain: Options = (argv_opts(&(["[0-9]{4}-[0-9]{2}-[0-9]{2}".to_owned()])))?;
    assert!(
        ((whole_out(&(body), &(o_plain)))?
            == "a.txt:2:12-2026-01-01 and 2025-12-31\r\na.txt:4:2024-02-29\n")
    );
    let mut o_only: Options =
        (argv_opts(&(["-o".to_owned(), "[0-9]{4}-[0-9]{2}-[0-9]{2}".to_owned()])))?;
    assert!(
        ((whole_out(&(body), &(o_only)))?
            == "a.txt:2:2026-01-01\na.txt:2:2025-12-31\na.txt:4:2024-02-29\n")
    );
    let mut o_inv: Options =
        (argv_opts(&(["-v".to_owned(), "[0-9]{4}-[0-9]{2}-[0-9]{2}".to_owned()])))?;
    assert!(
        ((whole_out(&(body), &(o_inv)))? == "a.txt:1:|---|---|---|\na.txt:3:no date 99-99-99\n")
    );
    let mut o_lim: Options = (argv_opts(
        &([
            "-m".to_owned(),
            "1".to_owned(),
            "-o".to_owned(),
            "[0-9]{4}-[0-9]{2}-[0-9]{2}".to_owned(),
        ]),
    ))?;
    assert!(((whole_out(&(body), &(o_lim)))? == "a.txt:2:2026-01-01\na.txt:2:2025-12-31\n"));
    let mut o_cnt: Options = (argv_opts(
        &([
            "-c".to_owned(),
            "-o".to_owned(),
            "[0-9]{4}-[0-9]{2}-[0-9]{2}".to_owned(),
        ]),
    ))?;
    assert!(((whole_out(&(body), &(o_cnt)))? == "a.txt:3\n"));
    let mut o_word: Options = (argv_opts(
        &([
            "-w".to_owned(),
            "-o".to_owned(),
            "[0-9]{4}-[0-9]{2}-[0-9]{2}".to_owned(),
        ]),
    ))?;
    assert!(
        ((whole_out("x2026-01-01 2026-01-02 2026-01-03y\n", &(o_word)))? == "a.txt:1:2026-01-02\n")
    );
    let mut emails: String =
        "@inline\nfn f() {}\nfoo@bar\nfoo@bar x@y.z\ncafé a_1@b2.io end\n".to_owned();
    let mut e_only: Options = (argv_opts(&(["-o".to_owned(), "\\w+@\\w+\\.\\w+".to_owned()])))?;
    assert!(((whole_out(&(emails), &(e_only)))? == "a.txt:4:x@y.z\na.txt:5:a_1@b2.io\n"));
    let mut uuids: String =
        "fn go() -> u64 { 1 - 2 }\nlet id = \"deadbeef-cafe\";\n1234567-1234\n".to_owned();
    let mut u_only: Options =
        (argv_opts(&(["-o".to_owned(), "[a-f0-9]{8}-[a-f0-9]{4}".to_owned()])))?;
    assert!(((whole_out(&(uuids), &(u_only)))? == "a.txt:2:deadbeef-cafe\n"));
    let mut fold_in: String = "nope\n123FOO456\n789foo012\n".to_owned();
    let mut f_only: Options = (argv_opts(
        &([
            "-i".to_owned(),
            "-o".to_owned(),
            "[0-9]+foo[0-9]+".to_owned(),
        ]),
    ))?;
    assert!(((whole_out(&(fold_in), &(f_only)))? == "a.txt:2:123FOO456\na.txt:3:789foo012\n"));
    let mut opt_in: String = "2026-12\n2026x-12\n2026y-12\n".to_owned();
    let mut opt_o: Options = (argv_opts(&(["-o".to_owned(), "[0-9]{4}x?-[0-9]{2}".to_owned()])))?;
    assert!(((whole_out(&(opt_in), &(opt_o)))? == "a.txt:1:2026-12\na.txt:2:2026x-12\n"));
    let mut bad: Vec<u8> = text("2026-12-07 ");
    (bad).push(0xffu8);
    (bad).push(10u8);
    let mut m: rx_Matcher = (rx_Matcher_compile_with_unicode(
        "[0-9]{4}-[0-9]{2}-[0-9]{2}",
        &(rx_ascii()),
        rx_CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut none: Option<usize> = None;
    assert!(
        (((scan_regex_prefilter(
            &((bad).as_slice()),
            &(m),
            &(None),
            m.prefilter,
            MatchFlags {
                fold: false,
                word: false,
                spans: false,
                pike_spans: false,
                crlf: false,
                ascii_fold: false,
                anchor_hit: usize::MAX
            },
            none
        ))
        .lines)
            .len()
            == 1)
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:782
/// inner-literal prefilter scans past 256-byte SIMD block boundaries
#[test]
fn test_matching_tests_782() -> Result<(), TestError> {
    let mut buf_s: Bytes = Vec::<u8>::with_capacity(1200);
    for _i in 0..300 {
        (buf_s).push(120u8);
    }
    (buf_s).extend_from_slice(("\n2026-12-07\n").as_bytes());
    for _i in 0..300 {
        (buf_s).extend_from_slice(("-> ").as_bytes());
    }
    (buf_s).extend_from_slice(("\n0123abcd-ef45\n").as_bytes());
    for _i in 0..300 {
        (buf_s).extend_from_slice(("@tag ").as_bytes());
    }
    (buf_s).extend_from_slice(("\nhi user@example.org\n").as_bytes());
    let mut data: String = (utf8(&(buf_s)))?;
    assert!(
        ((whole_out(
            &(data),
            &((argv_opts(&(["-o".to_owned(), "[0-9]{4}-[0-9]{2}-[0-9]{2}".to_owned()])))?)
        ))? == "a.txt:2:2026-12-07\n")
    );
    assert!(
        ((whole_out(
            &(data),
            &((argv_opts(&(["-o".to_owned(), "[a-f0-9]{8}-[a-f0-9]{4}".to_owned()])))?)
        ))? == "a.txt:4:0123abcd-ef45\n")
    );
    assert!(
        ((whole_out(
            &(data),
            &((argv_opts(&(["-o".to_owned(), "\\w+@\\w+\\.\\w+".to_owned()])))?)
        ))? == "a.txt:6:user@example.org\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:797
/// find_fold distinct-pair search matches across 256-byte blocks, mixed case, digits, and UTF-8
#[test]
fn test_matching_tests_797() -> Result<(), TestError> {
    let mut b: Bytes = Vec::<u8>::with_capacity(800);
    for _i in 0..270 {
        (b).extend_from_slice(("café ").as_bytes());
    }
    (b).extend_from_slice(("WaRnInG: ok\n").as_bytes());
    for _i in 0..70 {
        (b).push(119u8);
    }
    (b).extend_from_slice(("status:500\nAAA\n").as_bytes());
    let mut d: &[u8] = (b).as_slice();
    let mut n1: Vec<u8> = text("warning");
    let mut p1: usize = find_fold(d, 0, d.len(), &((n1).as_slice()));
    assert!(((p1 < d.len()) && ((d)[p1] == 87u8)));
    let mut n2: Vec<u8> = text("STATUS:500");
    let mut p2: usize = find_fold(d, 0, d.len(), &((n2).as_slice()));
    assert!(((p2 < d.len()) && ((d)[p2] == 115u8)));
    let mut n3: Vec<u8> = text("aaa");
    let mut p3: usize = find_fold(d, 0, d.len(), &((n3).as_slice()));
    assert!(((p3 < d.len()) && ((d)[p3] == 65u8)));
    Ok(())
}

// apps/bgrep/matching_tests.blood:815
/// adaptive multi-literal alternation matches past INFO-heavy UTF-8 blocks and shared first bytes
#[test]
fn test_matching_tests_815() -> Result<(), TestError> {
    let mut b: Bytes = Vec::<u8>::with_capacity(4096);
    for _i in 0..24 {
        (b).extend_from_slice(
            ("{\"ts\":\"2026-12-07T12:00:00Z\",\"level\":\"INFO\",\"msg\":\"café — ok\"}\n")
                .as_bytes(),
        );
    }
    (b).extend_from_slice(("{\"level\":\"FATAL\",\"msg\":\"REFUSED\"}\n").as_bytes());
    (b).extend_from_slice(("{\"level\":\"WARN\",\"msg\":\"DENIED\"}\n").as_bytes());
    let mut data: String = (utf8(&(b)))?;
    let mut o_only: Options = (argv_opts(
        &([
            "-o".to_owned(),
            "ERR|WARN|FATAL|PANIC|TIMEOUT|REFUSED|CORRUPT|DENIED".to_owned(),
        ]),
    ))?;
    assert!(
        ((whole_out(&(data), &(o_only)))?
            == "a.txt:25:FATAL\na.txt:25:REFUSED\na.txt:26:WARN\na.txt:26:DENIED\n")
    );
    let mut o_cnt: Options = (argv_opts(
        &([
            "-c".to_owned(),
            "ERR|WARN|FATAL|PANIC|TIMEOUT|REFUSED|CORRUPT|DENIED".to_owned(),
        ]),
    ))?;
    assert!(((whole_out(&(data), &(o_cnt)))? == "a.txt:2\n"));
    let mut shared: Options =
        (argv_opts(&(["-o".to_owned(), "FALL|FELL|FILL|FOLL|FULL|BALL".to_owned()])))?;
    assert!(
        ((whole_out("ok FULL and FALL and BALL\n", &(shared)))?
            == "a.txt:1:FULL\na.txt:1:FALL\na.txt:1:BALL\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:833
pub fn scans_equal(mut a: &Scan, mut b: &Scan, mut check_spans: bool) -> bool {
    if (((*a).binary != (*b).binary) || (((*a).lines).len() != ((*b).lines).len())) {
        return false;
    };
    for i in 0..((*a).lines).len() {
        let mut la: LineMatch = ((*a).lines)[i].clone();
        let mut lb: LineMatch = ((*b).lines)[i].clone();
        if ((((la.number != lb.number) || (la.start != lb.start)) || (la.text_end != lb.text_end))
            || (la.full_end != lb.full_end))
        {
            return false;
        };
        if check_spans {
            if ((la.matches).len() != (lb.matches).len()) {
                return false;
            };
            for k in 0..(la.matches).len() {
                if ((((la.matches)[k]).start != ((lb.matches)[k]).start)
                    || (((la.matches)[k]).end != ((lb.matches)[k]).end))
                {
                    return false;
                };
            }
        };
    }
    true
}

// apps/bgrep/matching_tests.blood:853
/// P0-2, P0-3, and class/repeat patterns never suffer string-scraped false negatives
#[test]
fn test_matching_tests_853() -> Result<(), TestError> {
    assert!(
        ((whole_out("aA\na41\n", &((argv_opts(&(["a\\x41".to_owned()])))?)))? == "a.txt:1:aA\n")
    );
    assert!(
        ((whole_out(
            "aA\na41\n",
            &((argv_opts(&(["-o".to_owned(), "a\\x41".to_owned()])))?)
        ))? == "a.txt:1:aA\n")
    );
    assert!(
        ((whole_out(
            "foo\nfoo(xbar)\nbar\n",
            &((argv_opts(&(["foo([^)]+bar)?".to_owned()])))?)
        ))? == "a.txt:1:foo\na.txt:2:foo(xbar)\n")
    );
    assert!(
        ((whole_out(
            "foo\nfoo(xbar)\n",
            &((argv_opts(&(["-o".to_owned(), "foo([^)]+bar)?".to_owned()])))?)
        ))? == "a.txt:1:foo\na.txt:2:foo(xbar\n")
    );
    assert!(
        ((whole_out("[\na\nb\n", &((argv_opts(&(["[a\\[]".to_owned()])))?)))?
            == "a.txt:1:[\na.txt:2:a\n")
    );
    assert!(
        ((whole_out(
            "a\naa\naaa\nb\n",
            &((argv_opts(&(["-o".to_owned(), "a{1,2}".to_owned()])))?)
        ))? == "a.txt:1:a\na.txt:2:aa\na.txt:3:aa\na.txt:3:a\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:865
/// P1-12: -w alternation picks the longest word-valid branch instead of skipping shorter valid ones
#[test]
fn test_matching_tests_865() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "foo-bar\n",
            &((argv_opts(&(["-w".to_owned(), "foo|foo-".to_owned()])))?)
        ))? == "a.txt:1:foo-bar\n")
    );
    assert!(
        ((whole_out(
            "foo-bar\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "foo|foo-".to_owned()])))?)
        ))? == "a.txt:1:foo\n")
    );
    assert!(
        ((whole_out(
            "foo-bar\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "foo-|foo".to_owned()])))?)
        ))? == "a.txt:1:foo\n")
    );
    assert!(
        ((whole_out(
            "foo- bar\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "foo|foo-".to_owned()])))?)
        ))? == "a.txt:1:foo\n")
    );
    assert!(
        ((whole_out(
            "foo- bar\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "foo-|foo".to_owned()])))?)
        ))? == "a.txt:1:foo-\n")
    );
    assert!(
        ((whole_out(
            "xfoo-bar\n",
            &((argv_opts(&(["-w".to_owned(), "foo|foo-".to_owned()])))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "foo-bar\n",
            &((argv_opts(
                &([
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "foo|foo-|bar|baz|qux|quux".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:foo\na.txt:1:bar\n")
    );
    assert!(
        ((whole_out(
            "foo- bar\n",
            &((argv_opts(
                &([
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "foo|foo-|bar|baz|qux|quux".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:foo\na.txt:1:bar\n")
    );
    assert!(
        ((whole_out(
            "foo- bar\n",
            &((argv_opts(
                &([
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "foo-|foo|bar|baz|qux|quux".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:foo-\na.txt:1:bar\n")
    );
    assert!(
        ((whole_out(
            "foo-nope\n",
            &((argv_opts(
                &([
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "foo|foo-|bar|baz|qux|quux".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:foo\n")
    );
    assert!(
        ((whole_out(
            "FOO-bar\n",
            &((argv_opts(
                &([
                    "-i".to_owned(),
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "foo|foo-".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:FOO\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:882
/// smart-case decodes hex escapes \\xHH and \\x{H+} instead of checking hex digit case
#[test]
fn test_matching_tests_882() -> Result<(), TestError> {
    assert!(((argv_opts(&(["-S".to_owned(), "\\x6A".to_owned()])))?).ignore_case);
    assert!(((argv_opts(&(["-S".to_owned(), "\\x{6A}".to_owned()])))?).ignore_case);
    assert!(!(((argv_opts(&(["-S".to_owned(), "\\x4A".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "\\x4a".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "\\x{4A}".to_owned()])))?).ignore_case));
    assert!(
        !(((argv_opts(&(["-S".to_owned(), "-F".to_owned(), "\\x6A".to_owned()])))?).ignore_case)
    );
    assert!(!(((argv_opts(&(["-S".to_owned(), "\\x4G".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "\\x{6G}".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "\\x{4g}".to_owned()])))?).ignore_case));
    let mut bad_hex: Options = (argv_opts(&(["-S".to_owned(), "\\x{4g}".to_owned()])))?;
    assert!(match (|| -> Result<_, rx_Refused> {
        Ok({
            let _ = (Engine_new(&(bad_hex)))?;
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
            "jA\nja\n",
            &((argv_opts(&(["-S".to_owned(), "\\x6Aa".to_owned()])))?)
        ))? == "a.txt:1:jA\na.txt:2:ja\n")
    );
    assert!(
        ((whole_out(
            "JA\nJa\n",
            &((argv_opts(&(["-S".to_owned(), "\\x4Aa".to_owned()])))?)
        ))? == "a.txt:2:Ja\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:901
/// folded next_byte_hit, after_fold, and AltPlan set_range -> mode 2 promotion across 256B+ blocks
#[test]
fn test_matching_tests_901() -> Result<(), TestError> {
    let mut mq: rx_Matcher = (rx_Matcher_compile_with_unicode(
        "(?i)[0-9]+q[0-9]+",
        &(rx_ascii()),
        rx_CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    match mq.prefilter {
        rx_Prefilter::Byte { anchor: anchor, .. } => {
            assert!(anchor.fold)
        }
        _ => {
            assert!(false)
        }
    };
    let mut ma: rx_Matcher = (rx_Matcher_compile_with_unicode(
        "(?i)[0-9]+@[0-9]+z",
        &(rx_ascii()),
        rx_CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    match ma.prefilter {
        rx_Prefilter::Byte {
            has_after: has_after,
            after_fold: after_fold,
            ..
        } => {
            assert!((has_after && after_fold))
        }
        _ => {
            assert!(false)
        }
    };
    let mut b: Bytes = Vec::<u8>::with_capacity(1400);
    for _i in 0..300 {
        (b).push(120u8);
    }
    (b).extend_from_slice(("\n9Q8\n").as_bytes());
    for _i in 0..270 {
        (b).extend_from_slice(("a@b ").as_bytes());
    }
    (b).extend_from_slice(("\n1@2Z\n3@4z\n5@6w\n").as_bytes());
    let mut d: &[u8] = (b).as_slice();
    let mut none: Option<usize> = None;
    let mut fl: MatchFlags = MatchFlags {
        fold: true,
        word: false,
        spans: true,
        pike_spans: false,
        crlf: false,
        ascii_fold: false,
        anchor_hit: usize::MAX,
    };
    assert!(scans_equal(
        &(scan_regex_prefilter(d, &(mq), &(None), mq.prefilter, fl, none)),
        &(scan_regex_all(d, &(mq), &(None), fl, none)),
        true
    ));
    assert!(scans_equal(
        &(scan_regex_prefilter(d, &(ma), &(None), ma.prefilter, fl, none)),
        &(scan_regex_all(d, &(ma), &(None), fl, none)),
        true
    ));
    assert!((((scan_regex_prefilter(d, &(mq), &(None), mq.prefilter, fl, none)).lines).len() == 1));
    assert!((((scan_regex_prefilter(d, &(ma), &(None), ma.prefilter, fl, none)).lines).len() == 2));
    let mut p2: AltPlan = AltPlan_build(
        &(vec![
            text("QA"),
            text("QB"),
            text("QC"),
            text("QD"),
            text("RA"),
            text("RB"),
        ]),
        false,
    );
    match p2.set_range {
        Some(sr) => {
            assert!(!(sr.has_rng2))
        }
        None => {
            assert!(false)
        }
    };
    let mut p3: AltPlan = AltPlan_build(
        &(vec![
            text("ERR"),
            text("WARN"),
            text("FATAL"),
            text("PANIC"),
            text("TIMEOUT"),
            text("REFUSED"),
            text("CORRUPT"),
            text("DENIED"),
        ]),
        false,
    );
    match p3.set_range {
        Some(sr) => {
            assert!(sr.has_rng2)
        }
        None => {
            assert!(false)
        }
    };
    let mut flood: Bytes = Vec::<u8>::with_capacity(6000);
    for _i in 0..1600 {
        (flood).extend_from_slice(("RC ").as_bytes());
    }
    (flood).extend_from_slice(("\nhit QA and RB\n").as_bytes());
    let mut fd: &[u8] = (flood).as_slice();
    let mut r2: Scan = scan_alternation_plan(
        fd,
        &(p2),
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        none,
    );
    assert!((((r2.lines).len() == 1) && ((((r2.lines)[0]).matches).len() == 2)));
    let mut flood3: Bytes = Vec::<u8>::with_capacity(6000);
    for _i in 0..80 {
        (flood3).extend_from_slice(
            ("INFO AAA BBB CCC DDD EEE FFF GGG HHH III JJJ KKK LLL MMM NNN OOO\n").as_bytes(),
        );
    }
    (flood3).extend_from_slice(("end FATAL and DENIED!\n").as_bytes());
    let mut fd3: &[u8] = (flood3).as_slice();
    let mut r3: Scan = scan_alternation_plan(
        fd3,
        &(p3),
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        none,
    );
    assert!((((r3.lines).len() == 1) && ((((r3.lines)[0]).matches).len() == 2)));
    Ok(())
}

// apps/bgrep/matching_tests.blood:956
/// differential: scan_regex_prefilter and Engine match scan_regex_all on 256B+ haystacks
#[test]
fn test_matching_tests_956() -> Result<(), TestError> {
    let mut hb: Bytes = Vec::<u8>::with_capacity(4096);
    for _i in 0..64 {
        (hb).push(97u8);
    }
    (hb).extend_from_slice(("\naA a41 foo foo(xbar) foo(x)bar foo-bar foo- bar\r\n").as_bytes());
    for _i in 0..90 {
        (hb).extend_from_slice(("café -> @tag ").as_bytes());
    }
    (hb).extend_from_slice(("\n12-2026-01-01 x2026-01-02y 2025-12-31\n").as_bytes());
    for _i in 0..120 {
        (hb).extend_from_slice(("INFO RC ").as_bytes());
    }
    (hb).extend_from_slice(
        ("\nuser@example.org a@b 9Q8 1q2 7@8Z 7@8z 123FOO456 789foo012\n").as_bytes(),
    );
    (hb).extend_from_slice(
        ("deadbeef-cafe xdeadbeef-cafey QA RB FATAL DENIED J j [ a aa aaa").as_bytes(),
    );
    let mut data: &[u8] = (hb).as_slice();
    let mut pats: [String; 12] = [
        "a\\x41".to_owned(),
        "foo([^)]+bar)?".to_owned(),
        "foo|foo-".to_owned(),
        "foo-|foo".to_owned(),
        "foo|foo-|bar|baz|qux|quux".to_owned(),
        "[0-9]{4}-[0-9]{2}-[0-9]{2}".to_owned(),
        "\\w+@\\w+\\.\\w+".to_owned(),
        "[a-f0-9]{8}-[a-f0-9]{4}".to_owned(),
        "[0-9]+foo[0-9]+".to_owned(),
        "[0-9]+q[0-9]+".to_owned(),
        "[0-9]+@[0-9]+z".to_owned(),
        "ERR|WARN|FATAL|PANIC|TIMEOUT|REFUSED|CORRUPT|DENIED".to_owned(),
    ];
    let mut none: Option<usize> = None;
    for pi in 0..12 {
        let mut pat: String = (pats)[pi].clone();
        for fi in 0..2 {
            let mut fold: bool = (fi == 1);
            for wi in 0..2 {
                let mut word: bool = (wi == 1);
                let mut m: rx_Matcher = if fold {
                    (rx_Matcher_compile_with_unicode(
                        &(format!("(?i){}", pat)),
                        &(rx_ascii()),
                        rx_CompileOptions {
                            word: word,
                            unicode: true,
                            ucp: false,
                            budget: BudgetMode::ConstBounded,
                            longest: false,
                            dialect: Dialect::Default,
                        },
                    ))?
                } else {
                    (rx_Matcher_compile_with_unicode(
                        &(pat),
                        &(rx_ascii()),
                        rx_CompileOptions {
                            word: word,
                            unicode: true,
                            ucp: false,
                            budget: BudgetMode::ConstBounded,
                            longest: false,
                            dialect: Dialect::Default,
                        },
                    ))?
                };
                for si in 0..2 {
                    let mut spans: bool = (si == 1);
                    let mut flags: MatchFlags = MatchFlags {
                        fold: fold,
                        word: word,
                        spans: spans,
                        pike_spans: false,
                        crlf: false,
                        ascii_fold: false,
                        anchor_hit: usize::MAX,
                    };
                    let mut oracle_dfa: Scan = scan_regex_all(data, &(m), &(None), flags, none);
                    let mut pf_got: Scan =
                        scan_regex_prefilter(data, &(m), &(None), m.prefilter, flags, none);
                    assert!(scans_equal(&(pf_got), &(oracle_dfa), spans));
                    let mut o: Options = Options_new();
                    o.query = (pat).to_owned();
                    o.ignore_case = fold;
                    o.word = word;
                    let mut eng: Engine = (Engine_new(&(o)))?;
                    let mut eng_got: Scan = (scan_block(data, &(o), &(eng), none, spans))?;
                    let mut lf_flags: MatchFlags = MatchFlags {
                        fold: fold,
                        word: word,
                        spans: spans,
                        pike_spans: (spans && pattern_needs_pike_spans(&(pat))),
                        crlf: false,
                        ascii_fold: false,
                        anchor_hit: usize::MAX,
                    };
                    let mut oracle_lf: Scan = scan_regex_all(data, &(m), &(None), lf_flags, none);
                    assert!(scans_equal(&(eng_got), &(oracle_lf), spans));
                }
            }
        }
    }
    Ok(())
}

// apps/bgrep/matching_tests.blood:1009
/// non-literal regex -w keeps longest word-valid match when longest fails right edge
#[test]
fn test_matching_tests_1009() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "foo-bar\n",
            &((argv_opts(&(["-w".to_owned(), "foo|foo-?".to_owned()])))?)
        ))? == "a.txt:1:foo-bar\n")
    );
    assert!(
        ((whole_out(
            "foo-bar\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "foo|foo-?".to_owned()])))?)
        ))? == "a.txt:1:foo\n")
    );
    assert!(
        ((whole_out(
            "foo-bar\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "foo-?|foo".to_owned()])))?)
        ))? == "a.txt:1:foo\n")
    );
    assert!(
        ((whole_out(
            "foo-\n",
            &((argv_opts(&(["-w".to_owned(), "foo|foo-?".to_owned()])))?)
        ))? == "a.txt:1:foo-\n")
    );
    assert!(
        ((whole_out(
            "foo-\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "foo|foo-?".to_owned()])))?)
        ))? == "a.txt:1:foo\n")
    );
    assert!(
        ((whole_out(
            "foo-\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "foo-?|foo".to_owned()])))?)
        ))? == "a.txt:1:foo-\n")
    );
    assert!(
        ((whole_out(
            "foo-baz foo\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "foo|foo-?".to_owned()])))?)
        ))? == "a.txt:1:foo\na.txt:1:foo\n")
    );
    assert!(
        ((whole_out(
            "abc-def\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "[a-z]+-?".to_owned()])))?)
        ))? == "a.txt:1:abc\na.txt:1:def\n")
    );
    assert!(
        ((whole_out(
            "aaa-b\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "a+|a+-".to_owned()])))?)
        ))? == "a.txt:1:aaa\n")
    );
    assert!(
        ((whole_out(
            "foo(xbarz\n",
            &((argv_opts(
                &([
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "foo([^)]+bar)?".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:foo\n")
    );
    assert!(
        ((whole_out(
            "a-b-c\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "a|a-|a-b|a-b-".to_owned()])))?)
        ))? == "a.txt:1:a\n")
    );
    assert!(
        ((whole_out(
            "a-b-c\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "a-b-|a-b|a-|a".to_owned()])))?)
        ))? == "a.txt:1:a-b\n")
    );
    assert!(
        ((whole_out(
            "foo-bar foo\n",
            &((argv_opts(&(["-w".to_owned(), "-o".to_owned(), "^foo-?".to_owned()])))?)
        ))? == "a.txt:1:foo\n")
    );
    assert!(
        ((whole_out(
            "xfoo-bar\n",
            &((argv_opts(&(["-w".to_owned(), "foo|foo-?".to_owned()])))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "FOO-bar\n",
            &((argv_opts(
                &([
                    "-i".to_owned(),
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "foo|foo-?".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:FOO\n")
    );
    let mut no_spans: Scan = (regex_scan_flags(
        "foo-bar\n",
        "foo|foo-?",
        MatchFlags {
            fold: false,
            word: true,
            spans: false,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
    ))?;
    assert!((((no_spans.lines).len() == 1) && ((((no_spans.lines)[0]).matches).len() == 0)));
    let mut empty_ok: Scan = (regex_scan_flags(
        "-bar\n",
        "-?",
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
    ))?;
    assert!(
        (((((empty_ok.lines).len() == 1) && ((((empty_ok.lines)[0]).matches).len() == 1))
            && (((((empty_ok.lines)[0]).matches)[0]).start == 0))
            && (((((empty_ok.lines)[0]).matches)[0]).end == 0))
    );
    let mut empty_no: Scan = (regex_scan_flags(
        "ab\n",
        "a*",
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
    ))?;
    assert!(((empty_no.lines).len() == 0));
    Ok(())
}

// apps/bgrep/matching_tests.blood:1033
/// AltPlan skips empty needles without out-of-bounds read in alt_at
#[test]
fn test_matching_tests_1033() -> Result<(), TestError> {
    let mut none: Option<usize> = None;
    let mut plan: AltPlan = AltPlan_build(
        &(vec![
            text(""),
            text("foo"),
            text("foo-"),
            text("bar"),
            text("baz"),
        ]),
        false,
    );
    assert!(!(plan.each));
    let mut data: Vec<u8> = text("foo-bar foo- baz\n");
    let mut r_plain: Scan = scan_alternation_plan(
        &((data).as_slice()),
        &(plan),
        MatchFlags {
            fold: false,
            word: false,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        none,
    );
    assert!((((r_plain.lines).len() == 1) && ((((r_plain.lines)[0]).matches).len() == 4)));
    let mut r_word: Scan = scan_alternation_plan(
        &((data).as_slice()),
        &(plan),
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        none,
    );
    assert!((((r_word.lines).len() == 1) && ((((r_word.lines)[0]).matches).len() == 4)));
    assert!(
        ((((((r_word.lines)[0]).matches)[0]).start == 0)
            && (((((r_word.lines)[0]).matches)[0]).end == 3))
    );
    assert!(
        ((((((r_word.lines)[0]).matches)[1]).start == 4)
            && (((((r_word.lines)[0]).matches)[1]).end == 7))
    );
    assert!(
        ((((((r_word.lines)[0]).matches)[2]).start == 8)
            && (((((r_word.lines)[0]).matches)[2]).end == 11))
    );
    assert!(
        ((((((r_word.lines)[0]).matches)[3]).start == 13)
            && (((((r_word.lines)[0]).matches)[3]).end == 16))
    );
    let mut plan_fold: AltPlan = AltPlan_build(
        &(vec![
            text(""),
            text("foo"),
            text("foo-"),
            text("bar"),
            text("baz"),
        ]),
        true,
    );
    let mut df: Vec<u8> = text("FOO-bar FOO- BAZ\n");
    let mut r_fold: Scan = scan_alternation_plan(
        &((df).as_slice()),
        &(plan_fold),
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
    assert!((((r_fold.lines).len() == 1) && ((((r_fold.lines)[0]).matches).len() == 4)));
    let mut all_empty: AltPlan = AltPlan_build(&(vec![text(""), text("")]), false);
    assert!(
        (((scan_alternation_plan(
            &((data).as_slice()),
            &(all_empty),
            MatchFlags {
                fold: false,
                word: false,
                spans: true,
                pike_spans: false,
                crlf: false,
                ascii_fold: false,
                anchor_hit: usize::MAX
            },
            none
        ))
        .lines)
            .len()
            == 0)
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:1054
pub fn spy_bad() -> IoError {
    std_sys_io(std_sys_IoKind::Invalid, "")
}

// apps/bgrep/matching_tests.blood:1055
pub fn spy_inc(mut c: &std_sync_Shared<std_sync_Mutex<[usize; 4]>>, mut i: usize) -> () {
    std_sync_Shared_with_mutex((*c).clone(), |a| (*a)[i] = ((*a)[i] + 1));
}

// apps/bgrep/matching_tests.blood:1056
pub fn spy_fmt(mut c: &std_sync_Shared<std_sync_Mutex<[usize; 4]>>) -> String {
    let mut a: [usize; 4] = [0usize, 0usize, 0usize, 0usize];
    std_sync_Shared_with_mutex((*c).clone(), |x| a = [(*x)[0], (*x)[1], (*x)[2], (*x)[3]]);
    format!("{},{},{},{}", (a)[0], (a)[1], (a)[2], (a)[3])
}

// apps/bgrep/matching_tests.blood:1062
pub fn build_spy_memfs() -> std_test_MemFs {
    let mut fs: std_test_MemFs = std_test_MemFs_new();
    let _ = match (|| -> Result<_, IoError> {
        Ok({
            for d in ([
                "/r/.git".to_owned(),
                "/r/a".to_owned(),
                "/r/b/sub".to_owned(),
                "/r/empty".to_owned(),
                "/a".to_owned(),
                "/b/dir".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_test_MemFs_make_dir_all(&mut (fs), d.to_owned()))?;
            }
            (std_test_MemFs_write(&mut (fs), "/r/.gitignore".to_owned(), text("*.tmp\n")))?;
            (std_test_MemFs_write(&mut (fs), "/r/a/.gitignore".to_owned(), text("drop.txt\n")))?;
            for f in ([
                "/r/a/drop.txt".to_owned(),
                "/r/a/keep.txt".to_owned(),
                "/r/b/z.txt".to_owned(),
                "/r/b/a.txt".to_owned(),
                "/r/b/skip.tmp".to_owned(),
                "/r/b/sub/m.txt".to_owned(),
                "/b/real.txt".to_owned(),
                "/b/dir/inner.txt".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (std_test_MemFs_write(&mut (fs), f.to_owned(), text("needle\n")))?;
            }
            for ln in ([
                ("/b/link2".to_owned(), "real.txt".to_owned()),
                ("/a/chain".to_owned(), "../b/link2".to_owned()),
                ("/link_dir".to_owned(), "/b/dir".to_owned()),
                ("/b/dir/nested_file".to_owned(), "/b/real.txt".to_owned()),
                ("/b/dir/nested_cycle".to_owned(), "/b".to_owned()),
                ("/broken".to_owned(), "/missing".to_owned()),
                ("/loop_a".to_owned(), "/loop_b".to_owned()),
                ("/loop_b".to_owned(), "/loop_a".to_owned()),
            ])
            .iter()
            .cloned()
            {
                (std_test_MemFs_symlink(&mut (fs), ln.0.to_owned(), ln.1.to_owned()))?;
            }
            true
        })
    })() {
        Ok(value) => value,
        Err(IoError { .. }) => false,
    };
    fs.clone()
}

// apps/bgrep/matching_tests.blood:1134
pub fn run_seq_dir(
    mut root: &str,
    mut opts: &Options,
    mut color: bool,
) -> Result<(bool, bool, Totals, String), Many> {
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
        let mut scratch: Bytes = Vec::<u8>::with_capacity(4096);
        let mut sink: Bytes = Vec::<u8>::with_capacity(4096);
        let mut ctx: Ctx = Ctx_new((*opts).before, (*opts).after);
        let mut st_run: RunResult = RunResult {
            matched: false,
            had_error: false,
            quiet: (*opts).quiet,
        };
        let mut wo: walk_Options = {
            let _layers = layer("EmptyEnv");
            {
                walk_opts(
                    &(vec![(root).to_owned()]),
                    &(*opts),
                    walk_GitIgnorePolicy::RepoOnly,
                )
            }
        };
        let mut w: walk_Walk = walk_Walk_new(&(wo));
        {
            loop {
                let mut next_ev: Option<walk_Entry> = walk_Walk_next(&mut (w));
                if let Some(_) = (w.bad.clone()) {
                    st_run.had_error = true;
                    w.bad = None;
                };
                let mut ev: walk_Entry = match next_ev.clone() {
                    Some(x) => x.clone(),
                    None => break,
                };
                if !(entry_allowed(&(ev), &((*opts).globs))) {
                    continue;
                };
                if (search_one_seq(
                    (ev.path).as_bytes(),
                    &(*opts),
                    &(e),
                    color,
                    PathOrigin::Walked,
                    &mut (totals),
                    &mut (st_run),
                    &mut (scratch),
                    &mut (sink),
                    &mut (ctx),
                    SinkMode::Buffer,
                ))? {
                    st_run.matched = true;
                    if (*opts).quiet {
                        break;
                    };
                };
            }
        };
        if let Some(_) = (w.bad.clone()) {
            st_run.had_error = true;
            w.bad = None;
        };
        (st_run.matched, st_run.had_error, totals, (utf8(&(sink)))?)
    })
}

// apps/bgrep/matching_tests.blood:1167
pub fn run_par_dir(
    mut root: &str,
    mut opts: &Options,
    mut color: bool,
    mut workers: usize,
) -> Result<(bool, bool, Totals, String), Many> {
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
            color,
            workers,
            SinkMode::Buffer,
            &mut (totals),
            &mut (sink),
            &mut (ctx),
        ))?;
        (out.matched, out.had_error, totals, (utf8(&(sink)))?)
    })
}

// apps/bgrep/matching_tests.blood:1177
pub fn totals_eq(mut a: Totals, mut b: Totals) -> bool {
    (((((a.searches == b.searches) && (a.matched_files == b.matched_files))
        && (a.bytes == b.bytes))
        && (a.lines == b.lines))
        && (a.matches == b.matches))
}

// apps/bgrep/matching_tests.blood:1181
pub fn par_parity_ok(mut root: &str, mut argv: &Vec<String>) -> Result<bool, Many> {
    Ok({
        let mut opts: Options = (parse_argv(&((*argv).as_slice())))?;
        if let SortMode::None = (opts.sort_mode) {
            opts.sort_mode = SortMode::Path;
        };
        let mut color: bool = matches!(opts.color, std_sys_ColorMode::Always);
        let (m1, err1, t1, o1): (bool, bool, Totals, String) = (run_seq_dir(root, &(opts), color))?;
        let mut widths: [usize; 4] = [1, 2, 4, 8];
        for k in 0..4 {
            let mut w: usize = (widths)[k];
            let (mw, errw, tw, ow): (bool, bool, Totals, String) =
                (run_par_dir(root, &(opts), color, w))?;
            let mut out_same: bool = if opts.json {
                ((strip_json_elapsed(&(ow)))? == (strip_json_elapsed(&(o1)))?)
            } else {
                (ow == o1)
            };
            if ((mw != m1) || !(out_same)) {
                return Ok(false);
            };
            if !(opts.quiet) && (errw != err1) {
                return Ok(false);
            };
            if !(opts.quiet) {
                if !(opts.json)
                    && ((matches!(opts.mode, Mode::List))
                        || (matches!(opts.mode, Mode::FilesWithoutMatch)))
                {
                    if ((((tw.searches != t1.searches) || (tw.matched_files != t1.matched_files))
                        || (tw.lines != t1.lines))
                        || (t1.bytes > tw.bytes))
                    {
                        return Ok(false);
                    };
                } else if !(totals_eq(tw, t1)) {
                    return Ok(false);
                };
            };
        }
        true
    })
}

// apps/bgrep/matching_tests.blood:1204
pub fn window_out_for(
    mut data: &[u8],
    mut opts: &Options,
    mut color: bool,
    mut workers: usize,
) -> Result<(StreamState, String), Many> {
    Ok({
        let mut e: Engine = (Engine_new(&(*opts)))?;
        let mut shape: Shape = file_shape(&(*opts));
        let mut st: StreamState = StreamState {
            base: 0,
            line_no: 1,
            remaining: file_limit(&(*opts)),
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
        let mut sink: Bytes = Vec::<u8>::with_capacity(4096);
        if (workers == 1) {
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut paint: Paint = make_paint(("big.log").as_bytes(), &(*opts), color, shape);
            (stream_part(
                ("big.log").as_bytes(),
                &(*opts),
                &(e),
                &mut (st),
                &mut (sink),
                &mut (ctx),
                &(paint),
                shape,
                data,
            ))?;
        } else {
            for part in ((stream_window_par(
                ("big.log").as_bytes(),
                &(*opts),
                &(e),
                workers,
                &mut (st),
                &mut (sink),
                HeadingGap::First,
                color,
                shape,
                data,
            ))?)
            .iter()
            .cloned()
            {
                if ((part).len() > 0) {
                    (sink).extend_from_slice(&((part).as_slice()));
                };
            }
        };
        if !(matches!(shape, Shape::Quiet)) {
            if (*opts).json {
                if st.started {
                    json_end_stats(
                        &mut (sink),
                        ("big.log").as_bytes(),
                        hit_search(st, data.len()),
                        st.matched_lines,
                        st.matches,
                        None,
                        0,
                        0,
                        true,
                    );
                };
            } else if let Mode::Count = ((*opts).mode) {
                if (st.matched_lines > 0) {
                    push_count(
                        &mut (sink),
                        ("big.log").as_bytes(),
                        count_value_for(&(*opts), st.matched_lines, st.matches),
                        &(*opts),
                        false,
                    );
                };
            } else if let Mode::List = ((*opts).mode) {
                if (st.matched_lines > 0) {
                    push_path(&mut (sink), ("big.log").as_bytes(), &(*opts), false);
                };
            };
        };
        (st, (utf8(&(sink)))?)
    })
}

// apps/bgrep/matching_tests.blood:1228
pub fn huge_file_run(
    mut path: &str,
    mut argv: &Vec<String>,
    mut threads: usize,
) -> Result<(FileHit, String), Many> {
    Ok({
        let mut opts: Options = (parse_argv(&((*argv).as_slice())))?;
        opts.threads = threads;
        let mut e: Engine = (Engine_new(&(opts)))?;
        let mut color: bool = matches!(opts.color, std_sys_ColorMode::Always);
        let mut shape: Shape = file_shape(&(opts));
        let mut carry: Bytes = Vec::<u8>::new();
        let mut load: Load = read_lean(
            (path).as_bytes(),
            &mut (carry),
            ReadPolicy {
                binary: BinaryScan::Check,
                encoding: Encoding::Auto,
                known_size: None,
                expect_reg: false,
            },
        );
        let mut sink: Bytes = Vec::<u8>::with_capacity(4096);
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
        let mut paint: Paint = make_paint((path).as_bytes(), &(opts), color, file_shape(&(opts)));
        match load.clone() {
            Load::Huge { fd: fd, size: size } => {
                let mut hit: FileHit = (search_huge(
                    (path).as_bytes(),
                    &(opts),
                    &(e),
                    fd.clone(),
                    size,
                    PathOrigin::Walked,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint),
                    shape,
                    SinkMode::Buffer,
                ))?;
                (hit, (utf8(&(sink)))?)
            }
            Load::HugeBom { fd: fd, .. } => {
                std_os_close_quiet(fd.clone());
                return Err(NotFound {}.into());
            }
            Load::Binary { .. } | Load::Whole | Load::Failed { .. } => {
                return Err(NotFound {}.into());
            }
        }
    })
}

// apps/bgrep/matching_tests.blood:1251
pub fn strip_json_elapsed(mut s: &str) -> Result<String, Malformed> {
    Ok({
        let mut needle: String = "\"elapsed\":{".to_owned();
        let mut out: Bytes = Vec::<u8>::with_capacity((*s).len());
        let mut i: usize = 0;
        while (i < (*s).len()) {
            let mut hit: usize = std_bytes_find((s).as_bytes(), i, (*s).len(), (needle).as_bytes());
            if (hit >= (*s).len()) {
                (out).extend_from_slice((&(s)[i..(*s).len()]).as_bytes());
                break;
            };
            (out).extend_from_slice((&(s)[i..(hit + needle.len())]).as_bytes());
            let mut close: usize =
                std_bytes_find_byte(&(s), (hit + needle.len()), (*s).len(), 125u8);
            if (close >= (*s).len()) {
                (out).extend_from_slice((&(s)[(hit + needle.len())..(*s).len()]).as_bytes());
                break;
            };
            (out).push(125u8);
            i = (close + 1);
        }
        (utf8(&(out)))?
    })
}

// apps/bgrep/matching_tests.blood:1275
pub fn valid_json_stream(mut out: &str) -> bool {
    let mut lines: Vec<String> = (out).split("\n").map(str::to_owned).collect::<Vec<_>>();
    let mut non_empty: Vec<String> = Vec::<String>::new();
    for i in 0..(lines).len() {
        if (((lines)[i]).len() > 0) {
            (non_empty).push(((lines)[i]).to_owned());
        };
    }
    if ((non_empty).len() < 3) {
        return false;
    };
    if !(((non_empty)[0]).contains("\"type\":\"begin\"")) {
        return false;
    };
    if !(((non_empty)[((non_empty).len() - 1)]).contains("\"type\":\"end\"")) {
        return false;
    };
    for i in 0..(non_empty).len() {
        let mut ok: bool = match (|| -> Result<_, std_json_Bad> {
            Ok({
                let _: std_json_Value = (std_json_decode((non_empty)[i].clone()))?;
                true
            })
        })() {
            Ok(value) => value,
            Err(_) => false,
        };
        if !(ok) {
            return false;
        };
    }
    true
}

// apps/bgrep/matching_tests.blood:1296
/// read_lean_at and read_lean_step clear into on Load.Failed
#[test]
fn test_matching_tests_1296() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc");
        {
            let mut tmp_root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_lean_dir".to_owned()))?;
            defer!({
                let _ = match (|| -> Result<_, IoError> {
                    Ok({
                        (std_sys_Fs_remove_tree(&(tmp_root)))?;
                        true
                    })
                })() {
                    Ok(value) => value,
                    Err(IoError { .. }) => false,
                };
                ();
            });
            let mut tmp_dir: std_os_DirFd = (std_os_DirFd_open_dir(&(tmp_root)))?;
            defer!(std_os_DirFd_close_quiet(tmp_dir.clone()));
            let mut buf: Bytes = Vec::<u8>::new();
            (buf).extend_from_slice(("stale").as_bytes());
            let mut dot_cstr: Bytes = walk_new_cstr(".");
            let mut load: Load = read_lean_in_dir(
                &(tmp_dir),
                &(dot_cstr),
                0,
                1,
                &mut (buf),
                ReadPolicy {
                    binary: BinaryScan::Check,
                    encoding: Encoding::Auto,
                    known_size: None,
                    expect_reg: false,
                },
            );
            assert!(
                (if let LoadTag::Failed { .. } = (close_load(load.clone()))
                    && ((buf).len() == 0)
                {
                    true
                } else {
                    false
                })
            );
            let mut buf2: Bytes = Vec::<u8>::new();
            (buf2).extend_from_slice(("stale").as_bytes());
            let mut load2: Load = read_lean_step(
                (tmp_root).as_bytes(),
                &mut (buf2),
                64,
                ReadPolicy {
                    binary: BinaryScan::Check,
                    encoding: Encoding::Auto,
                    known_size: None,
                    expect_reg: false,
                },
            );
            assert!(
                (if let LoadTag::Failed { .. } = (close_load(load2.clone()))
                    && ((buf2).len() == 0)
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

// apps/bgrep/matching_tests.blood:1315
/// default Unicode regex matches mixed UTF-8 emails, digits, spaces, and respects (?-u)
#[test]
fn test_matching_tests_1315() -> Result<(), TestError> {
    let mut sample: String = "café@résumé.fr\nnaïve@über.de\nиван@пример.рф\n太郎@日本.jp\nplain@example.com\nfoo²@bar.io\n".to_owned();
    let mut uni: String = (whole_out(
        &(sample),
        &((argv_opts(&(["-o".to_owned(), "\\w+@\\w+\\.\\w+".to_owned()])))?),
    ))?;
    assert!(
        (uni == "a.txt:1:café@résumé.fr\na.txt:2:naïve@über.de\na.txt:3:иван@пример.рф\na.txt:4:太郎@日本.jp\na.txt:5:plain@example.com\n")
    );
    let mut asc: String = (whole_out(
        &(sample),
        &((argv_opts(&(["-o".to_owned(), "(?-u)\\w+@\\w+\\.\\w+".to_owned()])))?),
    ))?;
    assert!((asc == "a.txt:5:plain@example.com\n"));
    match (Engine_new(&((argv_opts(&(["\\w+@\\w+\\.\\w+".to_owned()])))?)))? {
        Engine::Regex {
            matcher: matcher,
            ascii_matcher: ascii_matcher,
            ..
        } => {
            assert!(!(matcher.fast));
            assert!(matches!(ascii_matcher, Some(_)));
        }
        _ => {
            assert!(false)
        }
    };
    match (Engine_new(&((argv_opts(&(["(?-u)\\w+@\\w+\\.\\w+".to_owned()])))?)))? {
        Engine::Regex {
            matcher: matcher,
            ascii_matcher: ascii_matcher,
            ..
        } => {
            assert!(matcher.fast);
            assert!(matches!(ascii_matcher, None));
        }
        _ => {
            assert!(false)
        }
    };
    assert!(
        ((whole_out(
            "num=٠١٢٣\nnum=42\n",
            &((argv_opts(&(["-o".to_owned(), "\\d+".to_owned()])))?)
        ))? == "a.txt:1:٠١٢٣\na.txt:2:42\n")
    );
    assert!(
        ((whole_out(
            "num=٠١٢٣\nnum=42\n",
            &((argv_opts(&(["-o".to_owned(), "(?-u)\\d+".to_owned()])))?)
        ))? == "a.txt:2:42\n")
    );
    assert!(
        ((whole_out(
            "a\u{00a0}b\nc\u{3000}d\ne f\n",
            &((argv_opts(&(["-c".to_owned(), "\\s".to_owned()])))?)
        ))? == "a.txt:3\n")
    );
    assert!(
        ((whole_out(
            "a\u{00a0}b\nc\u{3000}d\ne f\n",
            &((argv_opts(&(["-c".to_owned(), "(?-u)\\s".to_owned()])))?)
        ))? == "a.txt:1\n")
    );
    assert!(
        ((whole_out(
            "status\nplain\n",
            &((argv_opts(&(["-i".to_owned(), "ſ".to_owned()])))?)
        ))? == "a.txt:1:status\n")
    );
    assert!(
        ((whole_out(
            "status\nplain\n",
            &((argv_opts(&(["-i".to_owned(), "(?u)ſ".to_owned()])))?)
        ))? == "a.txt:1:status\n")
    );
    assert!(
        ((whole_out(
            "hi αβγ world\nplain\nΣωκράτης!\n",
            &((argv_opts(&(["-o".to_owned(), "\\p{Greek}+".to_owned()])))?)
        ))? == "a.txt:1:αβγ\na.txt:3:Σωκράτης\n")
    );
    let mut bo1: Options = (argv_opts(&(["\\p{NotAProperty}".to_owned()])))?;
    let mut bo2: Options = (argv_opts(&(["(?-u)\\p{Lu}".to_owned()])))?;
    let mut bad_prop: bool = match (|| -> Result<_, rx_Refused> {
        Ok({
            let _ = (Engine_new(&(bo1)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(rx_Refused { .. }) => true,
    };
    let mut bad_prop_u: bool = match (|| -> Result<_, rx_Refused> {
        Ok({
            let _ = (Engine_new(&(bo2)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(rx_Refused { .. }) => true,
    };
    assert!((bad_prop && bad_prop_u));
    Ok(())
}

// apps/bgrep/matching_tests.blood:1354
/// Unicode -i folding (long-s, kelvin, Greek sigma, accented Latin), -w boundaries, and -S smart-case
#[test]
fn test_matching_tests_1354() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "ſtep\nstep\nSTEP\n",
            &((argv_opts(&(["-i".to_owned(), "-o".to_owned(), "s".to_owned()])))?)
        ))? == "a.txt:1:ſ\na.txt:2:s\na.txt:3:S\n")
    );
    assert!(
        ((whole_out(
            "300K\n300k\n300K\n",
            &((argv_opts(
                &([
                    "-F".to_owned(),
                    "-i".to_owned(),
                    "-o".to_owned(),
                    "k".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:K\na.txt:2:k\na.txt:3:K\n")
    );
    assert!(
        ((whole_out(
            "CAFÉ\ncafé\ncafe\n",
            &((argv_opts(&(["-i".to_owned(), "café".to_owned()])))?)
        ))? == "a.txt:1:CAFÉ\na.txt:2:café\n")
    );
    assert!(
        ((whole_out(
            "Σ\nσ\nς\nα\n",
            &((argv_opts(&(["-i".to_owned(), "σ".to_owned()])))?)
        ))? == "a.txt:1:Σ\na.txt:2:σ\na.txt:3:ς\n")
    );
    assert!(
        ((whole_out(
            "ſtatus\nstatus\nother\n",
            &((argv_opts(&(["-i".to_owned(), "status".to_owned()])))?)
        ))? == "a.txt:1:ſtatus\na.txt:2:status\n")
    );
    assert!(
        ((whole_out(
            "ſafe\nCAFÉ\nnope\n",
            &((argv_opts(
                &([
                    "-F".to_owned(),
                    "-i".to_owned(),
                    "-e".to_owned(),
                    "safe".to_owned(),
                    "-e".to_owned(),
                    "café".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:ſafe\na.txt:2:CAFÉ\n")
    );
    assert!(
        ((whole_out(
            "ſtatus9\nstatus1\n",
            &((argv_opts(&(["-i".to_owned(), "status\\d+".to_owned()])))?)
        ))? == "a.txt:1:ſtatus9\na.txt:2:status1\n")
    );
    assert!(
        ((whole_out(
            "ſ\nS\ns\n",
            &((argv_opts(&(["-i".to_owned(), "(?-u)s".to_owned()])))?)
        ))? == "a.txt:2:S\na.txt:3:s\n")
    );
    assert!(
        ((whole_out(
            "café\ncaf!\n",
            &((argv_opts(&(["-w".to_owned(), "caf".to_owned()])))?)
        ))? == "a.txt:2:caf!\n")
    );
    assert!(
        ((whole_out(
            "café!\ncaféx\n",
            &((argv_opts(&(["-w".to_owned(), "café".to_owned()])))?)
        ))? == "a.txt:1:café!\n")
    );
    assert!(
        ((whole_out(
            "fooé\nfoo—\n",
            &((argv_opts(&(["-F".to_owned(), "-w".to_owned(), "foo".to_owned()])))?)
        ))? == "a.txt:2:foo—\n")
    );
    assert!(
        ((whole_out(
            "CAFÉ!\nCAFÉя\n",
            &((argv_opts(&(["-i".to_owned(), "-w".to_owned(), "café".to_owned()])))?)
        ))? == "a.txt:1:CAFÉ!\n")
    );
    assert!(!(((argv_opts(&(["-S".to_owned(), "É".to_owned()])))?).ignore_case));
    assert!(((argv_opts(&(["-S".to_owned(), "é".to_owned()])))?).ignore_case);
    assert!(((argv_opts(&(["-S".to_owned(), "ſ".to_owned()])))?).ignore_case);
    assert!(!(((argv_opts(&(["-S".to_owned(), "K".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "\\x{00C9}".to_owned()])))?).ignore_case));
    assert!(((argv_opts(&(["-S".to_owned(), "\\x{00E9}".to_owned()])))?).ignore_case);
    Ok(())
}

// apps/bgrep/matching_tests.blood:1381
/// ASCII skip: folded long-s and kelvin repeats still find pure-ASCII lines
#[test]
fn test_matching_tests_1381() -> Result<(), TestError> {
    assert!(!(((rx_analyze("\\n"))?).required_non_ascii_atom));
    assert!(!(((rx_analyze_options("ſ{2}", true))?).required_non_ascii_atom));
    assert!(!(((rx_analyze_options("K{2}", true))?).required_non_ascii_atom));
    assert!(((argv_opts(&(["-S".to_owned(), "ſ{2}".to_owned()])))?).ignore_case);
    assert!(!(((argv_opts(&(["-S".to_owned(), "K{2}".to_owned()])))?).ignore_case));
    let mut e_long_s: Engine =
        (Engine_new(&((argv_opts(&(["-i".to_owned(), "ſ{2}".to_owned()])))?)))?;
    assert!(matches!(
        e_long_s,
        Engine::Regex {
            whole_buf_ok: true,
            non_ascii_req: false,
            ..
        }
    ));
    let mut e_kelvin: Engine =
        (Engine_new(&((argv_opts(&(["-i".to_owned(), "K{2}".to_owned()])))?)))?;
    assert!(matches!(
        e_kelvin,
        Engine::Regex {
            whole_buf_ok: true,
            non_ascii_req: false,
            ..
        }
    ));
    let mut e_han: Engine = (Engine_new(&((argv_opts(&(["\\p{Han}{2}".to_owned()])))?)))?;
    assert!(matches!(
        e_han,
        Engine::Regex {
            whole_buf_ok: true,
            non_ascii_req: true,
            ..
        }
    ));
    assert!(
        ((whole_out(
            "miss\nplain\n",
            &((argv_opts(&(["-i".to_owned(), "ſ{2}".to_owned()])))?)
        ))? == "a.txt:1:miss\n")
    );
    assert!(
        ((whole_out(
            "MISS\nplain\n",
            &((argv_opts(&(["-i".to_owned(), "ſ{2}".to_owned()])))?)
        ))? == "a.txt:1:MISS\n")
    );
    assert!(
        ((whole_out(
            "BOOKKEEPER\nplain\n",
            &((argv_opts(&(["-i".to_owned(), "K{2}".to_owned()])))?)
        ))? == "a.txt:1:BOOKKEEPER\n")
    );
    assert!(
        ((whole_out("miss\nplain\n", &((argv_opts(&(["(?i)ſ{2}".to_owned()])))?)))?
            == "a.txt:1:miss\n")
    );
    assert!(
        ((whole_out(
            "miss\nplain\n",
            &((argv_opts(&(["-S".to_owned(), "ſ{2}".to_owned()])))?)
        ))? == "a.txt:1:miss\n")
    );
    assert!(
        ((whole_out(
            "miss\nplain\n",
            &((argv_opts(&(["-i".to_owned(), "(?:ſ){2}".to_owned()])))?)
        ))? == "a.txt:1:miss\n")
    );
    assert!(
        ((whole_out(
            "MISS\nplain\n",
            &((argv_opts(&(["-i".to_owned(), "[ſ]{2}".to_owned()])))?)
        ))? == "a.txt:1:MISS\n")
    );
    assert!(
        ((whole_out(
            "plain ascii\n漢字\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "\\p{Han}{2}".to_owned()])))?)
        ))? == "漢字\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:1406
/// std.bytes.is_ascii matches byte-by-byte across lengths 0..100 and every high-byte position
#[test]
fn test_matching_tests_1406() -> Result<(), TestError> {
    let mut b: Bytes = Vec::<u8>::new();
    assert!(std_bytes_is_ascii(&((b).as_slice())));
    for n in 1..80 {
        (b).clear();
        for i in 0..n {
            (b).push((((i % 95) + 32) as u8));
        }
        assert!(std_bytes_is_ascii(&((b).as_slice())));
        let mut dirty: Vec<u8> = Vec::<u8>::with_capacity(n);
        for i in 0..n {
            (dirty).push(((b).as_slice())[i]);
        }
        (dirty)[0] = 0x80u8;
        assert!(!(std_bytes_is_ascii(&((dirty).as_slice()))));
        (dirty)[0] = 65u8;
        (dirty)[(n - 1)] = 0xFFu8;
        assert!(!(std_bytes_is_ascii(&((dirty).as_slice()))));
        (dirty)[(n - 1)] = 65u8;
        (dirty)[(n / 2)] = 0xC3u8;
        assert!(!(std_bytes_is_ascii(&((dirty).as_slice()))));
    }
    Ok(())
}

// apps/bgrep/matching_tests.blood:1426
/// zero-alloc count_block matches scan_block across -c, -l, -q, -v, -m, -w, -i, alt, regex, and UTF-8
#[test]
fn test_matching_tests_1426() -> Result<(), TestError> {
    let mut corpus: String = "fn alpha() {}\nfn beta() {}\nlet x = 1\nCAFÉ fn gamma()\nſtep café@résumé.fr\nstruct Foo\nenum Bar\ntrail no newline".to_owned();
    let mut data: Vec<u8> = (corpus).as_bytes().to_vec();
    let mut dv: &[u8] = (data).as_slice();
    let mut queries: Vec<Vec<String>> = vec![
        vec!["fn ".to_owned()],
        vec!["-w".to_owned(), "fn".to_owned()],
        vec!["-i".to_owned(), "café".to_owned()],
        vec!["-i".to_owned(), "s".to_owned()],
        vec!["fn [a-z_]+\\(".to_owned()],
        vec!["\\w+@\\w+\\.\\w+".to_owned()],
        vec!["(?-u)\\w+@\\w+\\.\\w+".to_owned()],
        vec!["struct|enum|trait|layer".to_owned()],
        vec!["struct|enum".to_owned()],
        vec!["".to_owned()],
        vec!["absent_xyz".to_owned()],
        vec!["-v".to_owned(), "fn ".to_owned()],
        vec!["-v".to_owned(), "absent_xyz".to_owned()],
        vec!["-v".to_owned(), "\\w+@\\w+\\.\\w+".to_owned()],
        vec![
            "-F".to_owned(),
            "-i".to_owned(),
            "-e".to_owned(),
            "step".to_owned(),
            "-e".to_owned(),
            "café".to_owned(),
        ],
    ];
    let mut limits: [Option<usize>; 4] = [None, Some(0), Some(1), Some(2)];
    for qi in 0..(queries).len() {
        let mut o: Options = (argv_opts(&(((queries)[qi]).clone())))?;
        let mut e: Engine = (Engine_new(&(o)))?;
        for li in 0..4 {
            let mut got: usize = (count_block(dv, &(o), &(e), (limits)[li]))?;
            let mut exp: usize = (((scan_block(dv, &(o), &(e), (limits)[li], false))?).lines).len();
            assert!((got == exp));
        }
    }
    let mut empty_o: Options = (argv_opts(&(["-c".to_owned(), "-v".to_owned(), "fn".to_owned()])))?;
    let mut empty_buf: Vec<u8> = ("").as_bytes().to_vec();
    let mut empty_eng: Engine = (Engine_new(&(empty_o)))?;
    assert!(((count_block(&((empty_buf).as_slice()), &(empty_o), &(empty_eng), None))? == 0));
    assert!(
        ((whole_out(
            "foo foo\nfoo\n",
            &((argv_opts(&(["-c".to_owned(), "-o".to_owned(), "foo".to_owned()])))?)
        ))? == "a.txt:3\n")
    );
    assert!(
        ((whole_out(
            "foo foo\nfoo\n",
            &((argv_opts(&(["-c".to_owned(), "foo".to_owned()])))?)
        ))? == "a.txt:2\n")
    );
    assert!(
        ((whole_out(
            "foo foo\nfoo\n",
            &((argv_opts(&(["-l".to_owned(), "foo".to_owned()])))?)
        ))? == "a.txt\n")
    );
    assert!(
        ((whole_out(
            "foo foo\nfoo\n",
            &((argv_opts(&(["-l".to_owned(), "-o".to_owned(), "foo".to_owned()])))?)
        ))? == "a.txt\n")
    );
    assert!(
        ((whole_out(
            "foo foo\nfoo\n",
            &((argv_opts(&(["-q".to_owned(), "foo".to_owned()])))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "a\nb\nc\n",
            &((argv_opts(
                &([
                    "-c".to_owned(),
                    "-v".to_owned(),
                    "-m".to_owned(),
                    "2".to_owned(),
                    "a".to_owned()
                ])
            ))?)
        ))? == "a.txt:2\n")
    );
    let mut big_txt: Bytes = Vec::<u8>::new();
    for i in 0..400 {
        if ((i % 10) == 0) {
            (big_txt).extend_from_slice(("fn hit_one() { café@résumé.fr }\n").as_bytes());
        } else if ((i % 7) == 0) {
            (big_txt).extend_from_slice(("ſtep struct Item\n").as_bytes());
        } else {
            (big_txt).extend_from_slice(("plain filler line 12345\n").as_bytes());
        };
    }
    let mut bv: &[u8] = (big_txt).as_slice();
    let mut win_cases: Vec<Vec<String>> = vec![
        vec!["-c".to_owned(), "fn ".to_owned()],
        vec!["-c".to_owned(), "fn [a-z_]+\\(".to_owned()],
        vec!["-c".to_owned(), "\\w+@\\w+\\.\\w+".to_owned()],
        vec!["-c".to_owned(), "(?-u)\\w+@\\w+\\.\\w+".to_owned()],
        vec!["-c".to_owned(), "-i".to_owned(), "step".to_owned()],
        vec!["-c".to_owned(), "-v".to_owned(), "fn ".to_owned()],
        vec!["-l".to_owned(), "\\w+@\\w+\\.\\w+".to_owned()],
        vec!["-q".to_owned(), "-i".to_owned(), "step".to_owned()],
    ];
    {
        let _layers = layer("std.tasks.Tasks.Deterministic");
        {
            for ci in 0..(win_cases).len() {
                let mut wo: Options = (argv_opts(&(((win_cases)[ci]).clone())))?;
                let (s1, o1) = (window_out_for(bv, &(wo), false, 1))?;
                let (s4, o4) = (window_out_for(bv, &(wo), false, 4))?;
                assert!(((s4.matched_lines == s1.matched_lines) && (o4 == o1)));
            }
        }
    };
    Ok(())
}

// apps/bgrep/matching_tests.blood:1501
/// multi-needle -i Unicode fold preserves exact overlapping spans and scales linearly
#[test]
fn test_matching_tests_1501() -> Result<(), TestError> {
    let mut sample: String =
        "ſtep ſtop Kelvin K CAFÉ cafés ſ\nplain line\nSTep kELVIN café\n".to_owned();
    let mut o_spans: Options = (argv_opts(
        &([
            "-i".to_owned(),
            "-o".to_owned(),
            "-e".to_owned(),
            "cafés".to_owned(),
            "-e".to_owned(),
            "café".to_owned(),
            "-e".to_owned(),
            "kelvin".to_owned(),
            "-e".to_owned(),
            "k".to_owned(),
            "-e".to_owned(),
            "step".to_owned(),
            "-e".to_owned(),
            "st".to_owned(),
            "-e".to_owned(),
            "s".to_owned(),
        ]),
    ))?;
    assert!(
        ((whole_out(&(sample), &(o_spans)))?
            == "a.txt:1:ſtep\na.txt:1:ſt\na.txt:1:Kelvin\na.txt:1:K\na.txt:1:CAFÉ\na.txt:1:cafés\na.txt:1:ſ\na.txt:3:STep\na.txt:3:kELVIN\na.txt:3:café\n")
    );
    let mut o_short: Options = (argv_opts(
        &([
            "-i".to_owned(),
            "-o".to_owned(),
            "-e".to_owned(),
            "s".to_owned(),
            "-e".to_owned(),
            "st".to_owned(),
            "-e".to_owned(),
            "step".to_owned(),
            "-e".to_owned(),
            "k".to_owned(),
            "-e".to_owned(),
            "kelvin".to_owned(),
            "-e".to_owned(),
            "café".to_owned(),
            "-e".to_owned(),
            "cafés".to_owned(),
        ]),
    ))?;
    assert!(
        ((whole_out("ſtep Kelvin cafés\n", &(o_short)))?
            == "a.txt:1:ſ\na.txt:1:K\na.txt:1:café\na.txt:1:s\n")
    );
    let mut o_word: Options = (argv_opts(
        &([
            "-i".to_owned(),
            "-w".to_owned(),
            "-o".to_owned(),
            "-e".to_owned(),
            "s".to_owned(),
            "-e".to_owned(),
            "st".to_owned(),
            "-e".to_owned(),
            "step".to_owned(),
            "-e".to_owned(),
            "k".to_owned(),
            "-e".to_owned(),
            "café".to_owned(),
        ]),
    ))?;
    assert!(
        ((whole_out(&(sample), &(o_word)))?
            == "a.txt:1:ſtep\na.txt:1:K\na.txt:1:CAFÉ\na.txt:1:ſ\na.txt:3:STep\na.txt:3:café\n")
    );
    let mut dv: Vec<u8> = text(&(sample));
    let mut e_spans: Engine = (Engine_new(&(o_spans)))?;
    assert!(((count_block(&((dv).as_slice()), &(o_spans), &(e_spans), None))? == 2));
    assert!(((count_block(&((dv).as_slice()), &(o_spans), &(e_spans), Some(1)))? == 1));
    let mut o_word_nomatch: Options = (argv_opts(
        &([
            "-i".to_owned(),
            "-w".to_owned(),
            "-e".to_owned(),
            "st".to_owned(),
            "-e".to_owned(),
            "kel".to_owned(),
        ]),
    ))?;
    let mut e_wnm: Engine = (Engine_new(&(o_word_nomatch)))?;
    assert!(((count_block(&((dv).as_slice()), &(o_word_nomatch), &(e_wnm), None))? == 0));
    let mut small_b: Bytes = Vec::<u8>::with_capacity(12000);
    (small_b).extend_from_slice(("café header\n").as_bytes());
    for _i in 0..300 {
        (small_b).extend_from_slice(("row ſs alpha beta gamma delta 012345\n").as_bytes());
    }
    let mut big_b: Bytes = Vec::<u8>::with_capacity(96000);
    (big_b).extend_from_slice(("café header\n").as_bytes());
    for _i in 0..2400 {
        (big_b).extend_from_slice(("row ſs alpha beta gamma delta 012345\n").as_bytes());
    }
    let mut q_opts: Options = (argv_opts(
        &([
            "-i".to_owned(),
            "-e".to_owned(),
            "ss".to_owned(),
            "-e".to_owned(),
            "kkkkkk".to_owned(),
            "-e".to_owned(),
            "ſkſkſk".to_owned(),
        ]),
    ))?;
    let mut q_eng: Engine = (Engine_new(&(q_opts)))?;
    let mut sv: &[u8] = (small_b).as_slice();
    let mut bv: &[u8] = (big_b).as_slice();
    let mut t0: usize = std_perf_now_ns();
    let mut c_small: usize = (count_block(sv, &(q_opts), &(q_eng), None))?;
    let mut s_small: usize = (((scan_block(sv, &(q_opts), &(q_eng), None, true))?).lines).len();
    let mut dt_small: usize = (std_perf_now_ns() - t0);
    let mut t1: usize = std_perf_now_ns();
    let mut c_big: usize = (count_block(bv, &(q_opts), &(q_eng), None))?;
    let mut s_big: usize = (((scan_block(bv, &(q_opts), &(q_eng), None, true))?).lines).len();
    let mut dt_big: usize = (std_perf_now_ns() - t1);
    assert!(((c_small == 300) && (s_small == 300)));
    assert!(((c_big == 2400) && (s_big == 2400)));
    let mut base_ns: usize = if (dt_small > 100000) {
        dt_small
    } else {
        100000
    };
    assert!((dt_big < (base_ns * 28)));
    Ok(())
}

// apps/bgrep/matching_tests.blood:1550
/// AltPlan PairSet covers mixed-case 8-way crypto, no-range pairs, folded pairs, and >8 set8 fallback
#[test]
fn test_matching_tests_1550() -> Result<(), TestError> {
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
    let mut pc: AltPlan = AltPlan_build(&(crypto), false);
    assert!(matches!(pc.set_range, None));
    match pc.pair_set {
        Some(ps) => {
            assert!(((ps.has_fast && ps.has_pair) && (ps.n_set <= 6u8)))
        }
        None => {
            assert!(false)
        }
    };
    let mut hay: Bytes = Vec::<u8>::with_capacity(2400);
    for _i in 0..160 {
        (hay).extend_from_slice(("Option Vec Axxf Bxx2 ").as_bytes());
    }
    (hay).extend_from_slice(("\nuse Ed25519 and Hkdf\n").as_bytes());
    for _i in 0..90 {
        (hay).extend_from_slice(("Result Some None ").as_bytes());
    }
    (hay).extend_from_slice(("\ntail X25519 Sha256").as_bytes());
    let mut sc: Scan = scan_alternation_plan(
        &((hay).as_slice()),
        &(pc),
        MatchFlags {
            fold: false,
            word: true,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        none,
    );
    assert!(
        ((((sc.lines).len() == 2) && ((((sc.lines)[0]).matches).len() == 2))
            && ((((sc.lines)[1]).matches).len() == 2))
    );
    assert!(
        (count_alternation_plan(
            &((hay).as_slice()),
            &(pc),
            MatchFlags {
                fold: false,
                word: true,
                spans: false,
                pike_spans: false,
                crlf: false,
                ascii_fold: false,
                anchor_hit: usize::MAX
            },
            none
        ) == 2)
    );
    let mut pcf: AltPlan = AltPlan_build(&(crypto), true);
    assert!(matches!(pcf.pair_set, Some(_)));
    let mut fhay: Bytes = Vec::<u8>::with_capacity(1200);
    for _i in 0..80 {
        (fhay).extend_from_slice(("plain ascii padding ").as_bytes());
    }
    (fhay).extend_from_slice(("\nhalfconn and chacha\n").as_bytes());
    let mut scf: Scan = scan_alternation_plan(
        &((fhay).as_slice()),
        &(pcf),
        MatchFlags {
            fold: true,
            word: false,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        none,
    );
    assert!((((scf.lines).len() == 1) && ((((scf.lines)[0]).matches).len() == 2)));
    let mut mix: AltPlan = AltPlan_build(
        &(vec![
            text("0!"),
            text("1~"),
            text("A0"),
            text("B~"),
            text("~A"),
            text("!z"),
        ]),
        false,
    );
    match mix.pair_set {
        Some(ps) => {
            assert!((!(ps.has_fast) && ps.has_pair))
        }
        None => {
            assert!(false)
        }
    };
    let mut mhay: Bytes = Vec::<u8>::with_capacity(900);
    for _i in 0..100 {
        (mhay).extend_from_slice(("0a 1b Aa ").as_bytes());
    }
    (mhay).extend_from_slice(("\nhit ~A end\n").as_bytes());
    assert!(
        (((scan_alternation_plan(
            &((mhay).as_slice()),
            &(mix),
            MatchFlags {
                fold: false,
                word: false,
                spans: false,
                pike_spans: false,
                crlf: false,
                ascii_fold: false,
                anchor_hit: usize::MAX
            },
            none
        ))
        .lines)
            .len()
            == 1)
    );
    let mut plain: Vec<u8> = text("plain ascii");
    let mut utf8_ok: Vec<u8> = text("café → dash — ok");
    let mut long_s: Vec<u8> = vec![0xC5u8, 0xBFu8];
    let mut kelvin: Vec<u8> = vec![0x61u8, 0xE2u8, 0x84u8, 0xAAu8, 0x62u8];
    assert!(!(data_has_ascii_fold_twin(&((plain).as_slice()))));
    assert!(!(data_has_ascii_fold_twin(&((utf8_ok).as_slice()))));
    assert!(data_has_ascii_fold_twin(&((long_s).as_slice())));
    assert!(data_has_ascii_fold_twin(&((kelvin).as_slice())));
    Ok(())
}

// apps/bgrep/matching_tests.blood:1601
pub fn wants_par_argv(mut argv: &Vec<String>) -> Result<bool, Many> {
    Ok({
        let mut o: Options = (parse_argv(&((*argv).as_slice())))?;
        engine_wants_par(&(o), &((Engine_new(&(o)))?))
    })
}

// apps/bgrep/matching_tests.blood:1606
/// engine_wants_par skips fast SIMD literals/alternations and fans out complex regexes
#[test]
fn test_matching_tests_1606() -> Result<(), TestError> {
    assert!(!((wants_par_argv(&(vec!["status:500".to_owned()])))?));
    assert!(
        !((wants_par_argv(
            &(vec!["HalfConn|ChaCha|Poly1305|X25519|Ed25519|Sha256|Hkdf|AesGcm".to_owned()])
        ))?)
    );
    assert!(!((wants_par_argv(&(vec!["status:5[0-9]{2}".to_owned()])))?));
    assert!((wants_par_argv(&(vec!["--json".to_owned(), "status:500".to_owned()])))?);
    assert!((wants_par_argv(&(vec!["-v".to_owned(), "status:500".to_owned()])))?);
    assert!(
        (wants_par_argv(
            &(vec!["[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}".to_owned()])
        ))?
    );
    assert!(!((wants_par_argv(&(vec!["caf\\w+".to_owned()])))?));
    assert!(!((wants_par_argv(&(vec!["-o".to_owned(), "caf\\w+".to_owned()])))?));
    assert!((wants_par_argv(&(vec!["-o".to_owned(), "[0-9]{4,}".to_owned()])))?);
    Ok(())
}

// apps/bgrep/matching_tests.blood:1618
/// leading (?i) hoisting preserves case semantics, fold twins, and engine_wants_par
#[test]
fn test_matching_tests_1618() -> Result<(), TestError> {
    let mut none: Option<usize> = None;
    assert!(!((wants_par_argv(&(vec!["(?i)caf\\w+".to_owned()])))?));
    assert!(
        !((wants_par_argv(
            &(vec![
                "-i".to_owned(),
                "HalfConn|ChaCha|Poly1305|X25519|Ed25519|Sha256|Hkdf|AesGcm".to_owned()
            ])
        ))?)
    );
    assert!(!((wants_par_argv(&(vec!["-i".to_owned(), "status".to_owned()])))?));
    let mut o1: Options = (argv_opts(&(["(?i)caf\\w+".to_owned()])))?;
    let mut d1: Vec<u8> = text("plain\nCAFÉ\ncafé_nord\n");
    let mut s1: Scan = (scan_block(
        &((d1).as_slice()),
        &(o1),
        &((Engine_new(&(o1)))?),
        none,
        false,
    ))?;
    assert!(((s1.lines).len() == 2));
    let mut o2: Options = (argv_opts(&(["(?i)foo(?-i)bar".to_owned()])))?;
    let mut d2: Vec<u8> = text("FOObar\nFOOBAR\n");
    let mut s2: Scan = (scan_block(
        &((d2).as_slice()),
        &(o2),
        &((Engine_new(&(o2)))?),
        none,
        false,
    ))?;
    assert!((((s2.lines).len() == 1) && (((s2.lines)[0]).number == 1)));
    let mut o3: Options = (argv_opts(&(["(?i)status[0-9]+".to_owned()])))?;
    let mut d3: Vec<u8> = text("ſTATUS500\n");
    let mut s3: Scan = (scan_block(
        &((d3).as_slice()),
        &(o3),
        &((Engine_new(&(o3)))?),
        none,
        false,
    ))?;
    assert!(((s3.lines).len() == 1));
    let mut o4: Options = (argv_opts(&(["(?i)foo|bar".to_owned()])))?;
    let mut d4: Vec<u8> = text("FOO\nbAr\n");
    let mut s4: Scan = (scan_block(
        &((d4).as_slice()),
        &(o4),
        &((Engine_new(&(o4)))?),
        none,
        false,
    ))?;
    assert!(((s4.lines).len() == 2));
    Ok(())
}

// apps/bgrep/matching_tests.blood:1641
/// P1-5c: alt_at enforces Unicode word boundaries for >= 4-way alternations
#[test]
fn test_matching_tests_1641() -> Result<(), TestError> {
    assert!(
        ((whole_out(
            "café\ncaf!\nécaf\n—caf\n",
            &((argv_opts(&(["-w".to_owned(), "caf|tea|milk|oat".to_owned()])))?)
        ))? == "a.txt:2:caf!\na.txt:4:—caf\n")
    );
    assert!(
        ((whole_out(
            "CAFÉ\nCAF!\nÉCAF\n—CAF\n",
            &((argv_opts(&(["-iw".to_owned(), "caf|tea|milk|oat".to_owned()])))?)
        ))? == "a.txt:2:CAF!\na.txt:4:—CAF\n")
    );
    assert!(
        ((whole_out(
            "fooé\nfoo_\nfoo—\n",
            &((argv_opts(&(["-w".to_owned(), "foo|foobar|baz|qux|quux".to_owned()])))?)
        ))? == "a.txt:3:foo—\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:1647
/// Ctx fixed ring buffer bounds slots to before + 1 and reuses storage across files
#[test]
fn test_matching_tests_1647() -> Result<(), TestError> {
    let mut ctx: Ctx = Ctx_new(2, 1);
    let mut paint: Paint = t_paint("f.txt", ":", false, false, false, true, true);
    let mut out: Bytes = Vec::<u8>::new();
    let mut line_b: Vec<u8> = text("plain\n");
    let mut hit_b: Vec<u8> = text("MATCH\n");
    Ctx_begin_file(&mut (ctx));
    for i in 1..201 {
        let mut is_hit: bool = ((i == 50) || (i == 150));
        let mut subs: Vec<Submatch> = if is_hit {
            vec![Submatch { start: 0, end: 5 }]
        } else {
            Vec::<Submatch>::new()
        };
        (Ctx_push_with(
            &mut (ctx),
            &mut (out),
            &(paint),
            &(t_empty_engine()),
            i,
            ((i - 1) * 6),
            &(if is_hit {
                (hit_b).as_slice()
            } else {
                (line_b).as_slice()
            }),
            is_hit,
            &(subs),
        ))?;
    }
    (Ctx_finish_with(&mut (ctx), &mut (out), &(paint), &(t_empty_engine())))?;
    assert!(((ctx.ring).len() == 3));
    assert!(((ctx.count == 0) && (ctx.match_in_ring == 0)));
    let mut rendered: String = (utf8(&(out)))?;
    assert!((rendered).contains("f.txt-48-plain\nf.txt-49-plain\nf.txt:50:MATCH\nf.txt-51-plain\n--\nf.txt-148-plain\nf.txt-149-plain\nf.txt:150:MATCH\nf.txt-151-plain\n"));
    Ctx_begin_file(&mut (ctx));
    assert!((((ctx.ring).len() == 3) && (ctx.count == 0)));
    Ok(())
}

// apps/bgrep/matching_tests.blood:1668
/// non-ASCII -i literal SIMD anchor matches exact Unicode simple case folding
#[test]
fn test_matching_tests_1668() -> Result<(), TestError> {
    let mut folds: Vec<rx_Fold> = rx_simple_folds();
    for i in 0..(folds).len() {
        let mut f: rx_Fold = (folds)[i];
        assert!(((fold_u32((f.plain as u32)) as usize) == f.folded));
    }
    let mut cafe_b: Vec<u8> = text("café");
    let mut fn_opt: Option<FoldNeedle> = build_fold_needle(&((cafe_b).as_slice()));
    assert!(matches!(fn_opt, Some(_)));
    if let Some(fn_cafe) = (fn_opt.clone()) {
        assert!(
            ((fn_cafe.has_anchor && (fn_cafe.anchor_b0 >= 128u8))
                && ((fn_cafe.exact_val).len() == 5))
        );
    };
    assert!(
        ((whole_out(
            "CAFÉ\ncafé\nCafÉ\ncafe\nrésumé\n",
            &((argv_opts(&(["-F".to_owned(), "-i".to_owned(), "café".to_owned()])))?)
        ))? == "a.txt:1:CAFÉ\na.txt:2:café\na.txt:3:CafÉ\n")
    );
    assert!(
        ((whole_out(
            "cafécafÉ\n",
            &((argv_opts(
                &([
                    "-F".to_owned(),
                    "-i".to_owned(),
                    "-o".to_owned(),
                    "café".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:café\na.txt:1:cafÉ\n")
    );
    assert!(
        ((whole_out(
            "xCAFÉ CAFÉ!\n",
            &((argv_opts(
                &([
                    "-F".to_owned(),
                    "-i".to_owned(),
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "café".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:CAFÉ\n")
    );
    let mut big_uni: Bytes = Vec::<u8>::with_capacity(420);
    for _i in 0..45 {
        (big_uni).extend_from_slice(("résumé ").as_bytes());
    }
    (big_uni).extend_from_slice(("CafÉ\n").as_bytes());
    assert!(
        ((whole_out(
            &((utf8(&(big_uni)))?),
            &((argv_opts(
                &([
                    "-F".to_owned(),
                    "-i".to_owned(),
                    "-o".to_owned(),
                    "café".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:CafÉ\n")
    );
    assert!(
        ((whole_out(
            "ß\nẞ\nss\nSS\n",
            &((argv_opts(&(["-F".to_owned(), "-i".to_owned(), "ß".to_owned()])))?)
        ))? == "a.txt:1:ß\na.txt:2:ẞ\n")
    );
    assert!(
        ((whole_out(
            "İ\ni\nI\nı\n",
            &((argv_opts(&(["-F".to_owned(), "-i".to_owned(), "İ".to_owned()])))?)
        ))? == "a.txt:1:İ\n")
    );
    assert!(
        ((whole_out(
            "μ\nΜ\nµ\nm\n",
            &((argv_opts(&(["-F".to_owned(), "-i".to_owned(), "μ".to_owned()])))?)
        ))? == "a.txt:1:μ\na.txt:2:Μ\na.txt:3:µ\n")
    );
    assert!(
        ((whole_out(
            "σ\nς\nΣ\ns\n",
            &((argv_opts(&(["-F".to_owned(), "-i".to_owned(), "σ".to_owned()])))?)
        ))? == "a.txt:1:σ\na.txt:2:ς\na.txt:3:Σ\n")
    );
    assert!(
        ((whole_out(
            "å\nÅ\nÅ\na\n",
            &((argv_opts(&(["-F".to_owned(), "-i".to_owned(), "å".to_owned()])))?)
        ))? == "a.txt:1:å\na.txt:2:Å\na.txt:3:Å\n")
    );
    assert!(
        ((whole_out(
            "ω\nΩ\nΩ\nw\n",
            &((argv_opts(&(["-F".to_owned(), "-i".to_owned(), "ω".to_owned()])))?)
        ))? == "a.txt:1:ω\na.txt:2:Ω\na.txt:3:Ω\n")
    );
    assert!(
        ((whole_out(
            "RÉSUMÉ\nréſumé\nresume\n",
            &((argv_opts(&(["-F".to_owned(), "-i".to_owned(), "résumé".to_owned()])))?)
        ))? == "a.txt:1:RÉSUMÉ\na.txt:2:réſumé\n")
    );
    assert!(
        ((whole_out(
            "skafé\nſKafÉ\nſkafe\n",
            &((argv_opts(&(["-F".to_owned(), "-i".to_owned(), "skafé".to_owned()])))?)
        ))? == "a.txt:1:skafé\na.txt:2:ſKafÉ\n")
    );
    let mut cross: Vec<u8> = vec![
        0xD0u8, 0x8Fu8, 10u8, 0xD1u8, 0xAFu8, 10u8, 0xD0u8, 0xAFu8, 10u8,
    ];
    let mut o_ya: Options = (argv_opts(&(["-F".to_owned(), "-i".to_owned(), "я".to_owned()])))?;
    let mut e_ya: Engine = (Engine_new(&(o_ya)))?;
    assert!(((count_block(&((cross).as_slice()), &(o_ya), &(e_ya), None))? == 1));
    let _ = (cross).len();
    Ok(())
}

// apps/bgrep/matching_tests.blood:1709
/// parenthesized alternation prefix hints accelerate (foo|bar)[0-9]{2,5} soundly
#[test]
fn test_matching_tests_1709() -> Result<(), TestError> {
    assert!(((literal_hints("(foo|bar)[0-9]{2,5}"))? == vec!["foo".to_owned(), "bar".to_owned()]));
    assert!(
        ((literal_hints("(?:foo|bar|baz)\\d+"))?
            == vec!["foo".to_owned(), "bar".to_owned(), "baz".to_owned()])
    );
    assert!(((literal_hints("^(foo|bar)x"))? == vec!["foox".to_owned(), "barx".to_owned()]));
    assert!(((literal_hints("(foo|bar[a|b])[0-9]+"))? == vec!["foo".to_owned(), "bar".to_owned()]));
    assert!((((literal_hints("(foo|bar)?[0-9]+"))?).len() == 0));
    assert!((((literal_hints("(foo|bar)*[0-9]+"))?).len() == 0));
    assert!((((literal_hints("(foo|bar){0,3}[0-9]+"))?).len() == 0));
    assert!(matches!((rx_analyze("(foo|bar){,3}[0-9]+")), Err(_)));
    assert!((((literal_hints("(|foo)[0-9]+"))?).len() == 0));
    assert!((((literal_hints("(?i:foo|bar)[0-9]+"))?).len() == 0));
    assert!(((literal_hints("(^foo|bar)[0-9]+"))? == vec!["foo".to_owned(), "bar".to_owned()]));
    let mut sample: String = "no hit foo1\nprefix foo42 end\nbar99999\nqux12\nbaz77\n".to_owned();
    assert!(
        ((whole_out(
            &(sample),
            &((argv_opts(&(["-o".to_owned(), "(foo|bar)[0-9]{2,5}".to_owned()])))?)
        ))? == "a.txt:2:foo42\na.txt:3:bar99999\n")
    );
    assert!(
        ((whole_out(
            &(sample),
            &((argv_opts(&(["-c".to_owned(), "(foo|bar)[0-9]{2,5}".to_owned()])))?)
        ))? == "a.txt:2\n")
    );
    assert!(
        ((whole_out(
            &(sample),
            &((argv_opts(&(["-o".to_owned(), "(foo|bar|baz|qux)[0-9]{2,5}".to_owned()])))?)
        ))? == "a.txt:2:foo42\na.txt:3:bar99999\na.txt:4:qux12\na.txt:5:baz77\n")
    );
    assert!(
        ((whole_out(
            &(sample),
            &((argv_opts(
                &([
                    "-o".to_owned(),
                    "(foo|bar|baz|qux|zap|wob)[0-9]{2,5}".to_owned()
                ])
            ))?)
        ))? == "a.txt:2:foo42\na.txt:3:bar99999\na.txt:4:qux12\na.txt:5:baz77\n")
    );
    assert!(
        ((whole_out(
            "xxx foo99\nfoo99\nbar88\n",
            &((argv_opts(&(["^(foo|bar)[0-9]{2}".to_owned()])))?)
        ))? == "a.txt:2:foo99\na.txt:3:bar88\n")
    );
    assert!(
        ((whole_out(
            "foo42\nxxx foo42\nxxx bar99\nxxx foo42 bar7\n",
            &((argv_opts(&(["-o".to_owned(), "(^foo|bar)[0-9]+".to_owned()])))?)
        ))? == "a.txt:1:foo42\na.txt:3:bar99\na.txt:4:bar7\n")
    );
    assert!(
        ((whole_out(
            "foo\nxxx foo\nxxx bar\n",
            &((argv_opts(&(["-o".to_owned(), "^foo|bar".to_owned()])))?)
        ))? == "a.txt:1:foo\na.txt:3:bar\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:1734
/// smart-case disables folding for uppercase properties (\\p{Lu}, \\p{Lt}, \\P{Lu}) via regex.analyze
#[test]
fn test_matching_tests_1734() -> Result<(), TestError> {
    assert!(!(((argv_opts(&(["-S".to_owned(), "[\\p{Lu}]".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "[\\p{Lt}]".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "[\\P{Lu}]".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "[]\\p{Lu}]".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "[^]\\p{Lu}]".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "foo[\\p{Lu}]".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "foo\\p{Lu}".to_owned()])))?).ignore_case));
    assert!(((argv_opts(&(["-S".to_owned(), "[\\p{Ll}]".to_owned()])))?).ignore_case);
    assert!(!(((argv_opts(&(["-S".to_owned(), "[\\p{Uppercase}]".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "[[:upper:]]".to_owned()])))?).ignore_case));
    assert!(((argv_opts(&(["-S".to_owned(), "[[:lower:]]".to_owned()])))?).ignore_case);
    assert!(
        ((whole_out(
            "abc\nABC\né\nÉ\n",
            &((argv_opts(&(["-S".to_owned(), "[\\p{Uppercase}]".to_owned()])))?)
        ))? == "a.txt:2:ABC\na.txt:4:É\n")
    );
    assert!(
        ((whole_out(
            "abc\nABC\n",
            &((argv_opts(&(["-S".to_owned(), "[[:upper:]]".to_owned()])))?)
        ))? == "a.txt:2:ABC\n")
    );
    assert!(
        ((whole_out(
            "abc\nABC\n",
            &((argv_opts(&(["-s".to_owned(), "[[:lower:]]".to_owned()])))?)
        ))? == "a.txt:1:abc\n")
    );
    assert!(
        ((whole_out(
            "abc\nABC\n",
            &((argv_opts(&(["-S".to_owned(), "[[:lower:]]".to_owned()])))?)
        ))? == "a.txt:1:abc\na.txt:2:ABC\n")
    );
    let mut bad_px: Options = (argv_opts(&(["[[:bogus:]]".to_owned()])))?;
    assert!(match (|| -> Result<_, rx_Refused> {
        Ok({
            let _ = (Engine_new(&(bad_px)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(rx_Refused { .. }) => {
            true
        }
    });
    let mut sample: String = "abc\nABC\né\nÉ\n".to_owned();
    assert!(
        ((whole_out(
            &(sample),
            &((argv_opts(&(["-S".to_owned(), "[\\p{Lu}]".to_owned()])))?)
        ))? == "a.txt:2:ABC\na.txt:4:É\n")
    );
    assert!(
        ((whole_out(
            "abc\n",
            &((argv_opts(&(["-S".to_owned(), "[\\p{Lu}]".to_owned()])))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "ABC\n",
            &((argv_opts(&(["-S".to_owned(), "[\\p{Lu}]".to_owned()])))?)
        ))? == "a.txt:1:ABC\n")
    );
    assert!(
        ((whole_out(
            &(sample),
            &((argv_opts(&(["-S".to_owned(), "-c".to_owned(), "[\\p{Lu}]".to_owned()])))?)
        ))? == "a.txt:2\n")
    );
    assert!(
        ((whole_out(
            "fooA\nFOOA\nfooa\nFOOa\n",
            &((argv_opts(&(["-S".to_owned(), "foo\\p{Lu}".to_owned()])))?)
        ))? == "a.txt:1:fooA\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:1763
/// smart-case matches rg 16.0.0 on inline (?i:...) uppercase literals
#[test]
fn test_matching_tests_1763() -> Result<(), TestError> {
    assert!(!(((argv_opts(&(["-S".to_owned(), "(?i:FOO)bar".to_owned()])))?).ignore_case));
    assert!(((argv_opts(&(["-S".to_owned(), "(?i)[\\p{Lu}]".to_owned()])))?).ignore_case);
    assert!(!(((argv_opts(&(["-S".to_owned(), "(?i:foo)Bar".to_owned()])))?).ignore_case));
    assert!(!(((argv_opts(&(["-S".to_owned(), "(?i:a(?-i:B))".to_owned()])))?).ignore_case));
    assert!(
        ((whole_out(
            "foobar\nFOObar\nFOOBAR\nfooBAR\n",
            &((argv_opts(&(["-S".to_owned(), "(?i:FOO)bar".to_owned()])))?)
        ))? == "a.txt:1:foobar\na.txt:2:FOObar\n")
    );
    assert!(
        ((whole_out(
            "fooBar\nFOOBar\nfoobar\n",
            &((argv_opts(&(["-S".to_owned(), "(?i:foo)Bar".to_owned()])))?)
        ))? == "a.txt:1:fooBar\na.txt:2:FOOBar\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:1772
/// AST lead_literals avoids false tail-slice hits on \\b/\\B and supports anchored groups & multi -e
#[test]
fn test_matching_tests_1772() -> Result<(), TestError> {
    assert!(((literal_hints("\\bcafé\\b"))? == vec!["café".to_owned()]));
    assert!(
        ((whole_out(
            "xcafé\ncafé\nxx café!\ncaféx\n",
            &((argv_opts(&(["\\bcafé\\b".to_owned()])))?)
        ))? == "a.txt:2:café\na.txt:3:xx café!\n")
    );
    assert!(
        ((whole_out(
            "xcafé café\n",
            &((argv_opts(&(["-o".to_owned(), "\\bcafé\\b".to_owned()])))?)
        ))? == "a.txt:1:café\n")
    );
    assert!(
        ((whole_out(
            "xcafé\ncafé\n",
            &((argv_opts(&(["-c".to_owned(), "\\bcafé\\b".to_owned()])))?)
        ))? == "a.txt:1\n")
    );
    assert!(
        ((whole_out("foo\nxfoo\n", &((argv_opts(&(["\\Bfoo".to_owned()])))?)))?
            == "a.txt:2:xfoo\n")
    );
    assert!(
        ((whole_out("xfoo\nfoo\n", &((argv_opts(&(["(^foo)".to_owned()])))?)))? == "a.txt:2:foo\n")
    );
    assert!(
        ((whole_out(
            "foo1\nbarz\nbaz9\n",
            &((argv_opts(
                &([
                    "-e".to_owned(),
                    "foo[0-9]+".to_owned(),
                    "-e".to_owned(),
                    "bar[a-z]+".to_owned()
                ])
            ))?)
        ))? == "a.txt:1:foo1\na.txt:2:barz\n")
    );
    let mut long_a: String =
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1".to_owned();
    let mut long_b: String =
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa2".to_owned();
    let mut long_x: String =
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa3".to_owned();
    assert!(
        ((whole_out(
            &(format!("{}\n{}\n", long_x, long_a)),
            &((argv_opts(&([format!("{}|{}", long_a, long_b)])))?)
        ))? == format!("a.txt:2:{}\n", long_a))
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:1792
pub fn usage_msg(mut argv: &Vec<String>) -> String {
    match (|| -> Result<_, Fault> {
        Ok({
            let _ = (parse_argv(&((*argv).as_slice())))?;
            "<ok>".to_owned()
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { msg: msg }) => msg.to_owned(),
        Err(Fault::Help) => "<help>".to_owned(),
        Err(Fault::Version) => "<version>".to_owned(),
        Err(Fault::TypeList) => "<type-list>".to_owned(),
    }
}

// apps/bgrep/matching_tests.blood:1804
/// -q with error and match returns exit code 0, matching rg 15.2.0
#[test]
fn test_matching_tests_1804() -> Result<(), TestError> {
    assert!(
        (exit_code_for(RunResult {
            matched: true,
            had_error: true,
            quiet: true
        }) == 0u8)
    );
    assert!(
        (exit_code_for(RunResult {
            matched: false,
            had_error: true,
            quiet: true
        }) == 2u8)
    );
    assert!(
        (exit_code_for(RunResult {
            matched: false,
            had_error: false,
            quiet: true
        }) == 1u8)
    );
    assert!(
        (exit_code_for(RunResult {
            matched: true,
            had_error: true,
            quiet: false
        }) == 2u8)
    );
    assert!(
        (exit_code_for(RunResult {
            matched: true,
            had_error: false,
            quiet: false
        }) == 0u8)
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:1812
pub fn t_make_dir_link(mut target: &str, mut link: &str) -> Result<(), IoError> {
    Ok({
        (std_test_make_dir_link(link.to_owned(), target.to_owned()))?;
    })
}

// apps/bgrep/matching_tests.blood:1816
pub fn t_try_make_file_link(mut target: &str, mut link: &str) -> Result<bool, IoError> {
    Ok({ (std_test_try_make_file_link(link.to_owned(), target.to_owned()))? })
}

// apps/bgrep/matching_tests.blood:1820
/// regression: lazy DFA presence keeps exact PikeVM lazy spans and -w/-r
#[test]
fn test_matching_tests_1820() -> Result<(), TestError> {
    let mut sample_v: Vec<u8> = ("aa123bb456cc789\nno digits here\n").as_bytes().to_vec();
    let mut sample: &[u8] = (sample_v).as_slice();
    let mut o_line: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "[a-z]+.*?[0-9]{3}".to_owned(),
        ]),
    ))?;
    let mut e_line: Engine = (Engine_new(&(o_line)))?;
    assert!(matches!(e_line, Engine::Regex { has_lazy: true, .. }));
    assert!(((count_block(sample, &(o_line), &(e_line), None))? == 1));
    let mut o_only: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-o".to_owned(),
            "[a-z]+.*?[0-9]{3}".to_owned(),
        ]),
    ))?;
    let mut sink: Bytes = Vec::<u8>::new();
    let mut ctx: Ctx = Ctx_new(0, 0);
    let _ = (search_slice(
        ("x").as_bytes(),
        &(o_only),
        &((Engine_new(&(o_only)))?),
        false,
        sample,
        BinaryCheck::Checked,
        &mut (sink),
        &mut (ctx),
        &(make_paint(("x").as_bytes(), &(o_only), false, Shape::Plain)),
        Shape::Plain,
    ))?;
    assert!(((utf8(&(sink)))? == "aa123\nbb456\ncc789\n"));
    let mut o_rep: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-r".to_owned(),
            "[$0]".to_owned(),
            "[a-z]+.*?[0-9]{3}".to_owned(),
        ]),
    ))?;
    (sink).clear();
    let _ = (search_slice(
        ("x").as_bytes(),
        &(o_rep),
        &((Engine_new(&(o_rep)))?),
        false,
        sample,
        BinaryCheck::Checked,
        &mut (sink),
        &mut (ctx),
        &(make_paint(("x").as_bytes(), &(o_rep), false, Shape::Plain)),
        Shape::Plain,
    ))?;
    assert!(((utf8(&(sink)))? == "[aa123][bb456][cc789]\n"));
    let mut abc_v: Vec<u8> = ("abc\n").as_bytes().to_vec();
    let mut o_ungr: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-o".to_owned(),
            "(?U)[a-z]+".to_owned(),
        ]),
    ))?;
    (sink).clear();
    let _ = (search_slice(
        ("x").as_bytes(),
        &(o_ungr),
        &((Engine_new(&(o_ungr)))?),
        false,
        &((abc_v).as_slice()),
        BinaryCheck::Checked,
        &mut (sink),
        &mut (ctx),
        &(make_paint(("x").as_bytes(), &(o_ungr), false, Shape::Plain)),
        Shape::Plain,
    ))?;
    assert!(((utf8(&(sink)))? == "a\nb\nc\n"));
    Ok(())
}

// apps/bgrep/matching_tests.blood:1846
/// regression: parenthesized 128-way alternation and Unicode -i literal fold
#[test]
fn test_matching_tests_1846() -> Result<(), TestError> {
    let mut pat_b: Bytes = Vec::<u8>::new();
    (pat_b).push(b'(');
    for i in 0..128 {
        if (i > 0) {
            (pat_b).push(b'|');
        };
        (pat_b).extend_from_slice(("tok_").as_bytes());
        (pat_b).push_u64(i);
        (pat_b).extend_from_slice(("_end").as_bytes());
    }
    (pat_b).push(b')');
    let mut pat: String = (utf8(&(pat_b)))?;
    let mut o128: Options = (argv_opts(&(["-I".to_owned(), "-N".to_owned(), pat.to_owned()])))?;
    let mut e128: Engine = (Engine_new(&(o128)))?;
    assert!(matches!(e128, Engine::Literals { .. }));
    let mut hay_v: Vec<u8> = ("miss\nhit tok_127_end here\ntok_0_end\n")
        .as_bytes()
        .to_vec();
    assert!(((count_block(&((hay_v).as_slice()), &(o128), &(e128), None))? == 2));
    let mut uhay_v: Vec<u8> = ("CAFÉ\nSTRAẞE\nſtraße\nΑΘΉΝΑ\nΜΌΣΧΑ\nαϑήνα\nµόσχα\nmiss\n")
        .as_bytes()
        .to_vec();
    let mut uhay: &[u8] = (uhay_v).as_slice();
    let mut ou1: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-i".to_owned(),
            "café|straße".to_owned(),
        ]),
    ))?;
    let mut eu1: Engine = (Engine_new(&(ou1)))?;
    assert!(matches!(eu1, Engine::Literals { .. }));
    assert!(((count_block(uhay, &(ou1), &(eu1), None))? == 3));
    let mut ou2: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-i".to_owned(),
            "(?:αθήνα|μόσχα)".to_owned(),
        ]),
    ))?;
    let mut eu2: Engine = (Engine_new(&(ou2)))?;
    assert!(matches!(eu2, Engine::Literals { .. }));
    assert!(((count_block(uhay, &(ou2), &(eu2), None))? == 4));
    let mut cafeau_v: Vec<u8> = ("CAFÉAU\n").as_bytes().to_vec();
    let mut ou3: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-i".to_owned(),
            "-o".to_owned(),
            "café|caféau".to_owned(),
        ]),
    ))?;
    let mut sink: Bytes = Vec::<u8>::new();
    let mut ctx: Ctx = Ctx_new(0, 0);
    let _ = (search_slice(
        ("x").as_bytes(),
        &(ou3),
        &((Engine_new(&(ou3)))?),
        false,
        &((cafeau_v).as_slice()),
        BinaryCheck::Checked,
        &mut (sink),
        &mut (ctx),
        &(make_paint(("x").as_bytes(), &(ou3), false, Shape::Plain)),
        Shape::Plain,
    ))?;
    assert!(((utf8(&(sink)))? == "CAFÉ\n"));
    let mut cpat: Bytes = Vec::<u8>::new();
    let mut alpha_v: Vec<u8> = ("abcdefghiklmnoprstuv").as_bytes().to_vec();
    let mut alpha: &[u8] = (alpha_v).as_slice();
    for i in 0..32 {
        if (i > 0) {
            (cpat).push(b'|');
        };
        for j in 0..6 {
            (cpat).push((alpha)[((((i * 7) + (j * 11)) + 3) % alpha.len())]);
        }
    }
    let mut oc: Options = (argv_opts(&(["-I".to_owned(), "-N".to_owned(), (utf8(&(cpat)))?])))?;
    let mut ec: Engine = (Engine_new(&(oc)))?;
    let mut hit_word: Bytes = Vec::<u8>::new();
    for j in 0..6 {
        (hit_word).push((alpha)[((((25 * 7) + (j * 11)) + 3) % alpha.len())]);
    }
    let mut ch: Bytes = Vec::<u8>::new();
    for _ in 0..10 {
        (ch).extend_from_slice(("ordinary filler text without a match\n").as_bytes());
    }
    (ch).extend_from_slice(&((hit_word).as_slice()));
    (ch).push(10u8);
    assert!(((count_block(&((ch).as_slice()), &(oc), &(ec), None))? == 1));
    Ok(())
}

// apps/bgrep/matching_tests.blood:1905
/// regression: pattern_needs_pike_spans soundness and DFA -o parity
#[test]
fn test_matching_tests_1905() -> Result<(), TestError> {
    assert!(!(pattern_needs_pike_spans("[a-z]+")));
    assert!(!(pattern_needs_pike_spans("\\w+")));
    assert!(!(pattern_needs_pike_spans("\\p{Greek}+")));
    assert!(!(pattern_needs_pike_spans("a*")));
    assert!(!(pattern_needs_pike_spans("[a-z]{4}[0-9]{2}")));
    assert!(pattern_needs_pike_spans("a?(ab)?"));
    assert!(pattern_needs_pike_spans("a+(a+b)?"));
    assert!(pattern_needs_pike_spans("a|ab"));
    assert!(pattern_needs_pike_spans("[a-z]+?"));
    assert!(pattern_needs_pike_spans("(?U)[a-z]+"));
    let mut ab_v: Vec<u8> = ("ab\n").as_bytes().to_vec();
    let mut o_trap: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-o".to_owned(),
            "a?(ab)?".to_owned(),
        ]),
    ))?;
    let mut sink: Bytes = Vec::<u8>::new();
    let mut ctx: Ctx = Ctx_new(0, 0);
    let _ = (search_slice(
        ("x").as_bytes(),
        &(o_trap),
        &((Engine_new(&(o_trap)))?),
        false,
        &((ab_v).as_slice()),
        BinaryCheck::Checked,
        &mut (sink),
        &mut (ctx),
        &(make_paint(("x").as_bytes(), &(o_trap), false, Shape::Plain)),
        Shape::Plain,
    ))?;
    assert!(((utf8(&(sink)))? == "a\n\n"));
    let mut aab_v: Vec<u8> = ("aab\n").as_bytes().to_vec();
    let mut o_trap2: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-o".to_owned(),
            "a+(a+b)?".to_owned(),
        ]),
    ))?;
    (sink).clear();
    let _ = (search_slice(
        ("x").as_bytes(),
        &(o_trap2),
        &((Engine_new(&(o_trap2)))?),
        false,
        &((aab_v).as_slice()),
        BinaryCheck::Checked,
        &mut (sink),
        &mut (ctx),
        &(make_paint(("x").as_bytes(), &(o_trap2), false, Shape::Plain)),
        Shape::Plain,
    ))?;
    assert!(((utf8(&(sink)))? == "aa\n"));
    Ok(())
}

// apps/bgrep/matching_tests.blood:1931
/// regression: LitAnchor CRLF, EOF, invalid UTF-8, and -w boundary checks
#[test]
fn test_matching_tests_1931() -> Result<(), TestError> {
    let mut raw_v: Vec<u8> = vec![
        97, 98, 99, 57, 57, 57, 13, 10, 120, 121, 122, 57, 57, 57, 10, 255, 57, 57, 57, 10, 102,
        111, 111, 95, 115, 10, 102, 111, 111, 32, 120, 10, 101, 110, 100, 95, 57, 57, 57,
    ];
    let mut raw: &[u8] = (raw_v).as_slice();
    let mut o_end: Options = (argv_opts(&(["-I".to_owned(), "-N".to_owned(), "999$".to_owned()])))?;
    let mut e_end: Engine = (Engine_new(&(o_end)))?;
    assert!(matches!(
        e_end,
        Engine::Regex {
            lit_anchor: Some(_),
            ..
        }
    ));
    assert!(((count_block(raw, &(o_end), &(e_end), None))? == 3));
    let mut o_ws: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-w".to_owned(),
            "^foo".to_owned(),
        ]),
    ))?;
    let mut e_ws: Engine = (Engine_new(&(o_ws)))?;
    let mut sink: Bytes = Vec::<u8>::new();
    let mut ctx: Ctx = Ctx_new(0, 0);
    let _ = (search_slice(
        ("x").as_bytes(),
        &(o_ws),
        &(e_ws),
        false,
        raw,
        BinaryCheck::Checked,
        &mut (sink),
        &mut (ctx),
        &(make_paint(("x").as_bytes(), &(o_ws), false, Shape::Plain)),
        Shape::Plain,
    ))?;
    assert!(((utf8(&(sink)))? == "foo x\n"));
    let mut we_v: Vec<u8> = ("a999\n 999\n999\r\n999").as_bytes().to_vec();
    let mut o_we: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-w".to_owned(),
            "999$".to_owned(),
        ]),
    ))?;
    assert!(
        ((count_block(
            &((we_v).as_slice()),
            &(o_we),
            &((Engine_new(&(o_we)))?),
            None
        ))? == 2)
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:1958
pub fn push_s(mut v: &mut Vec<u8>, mut s: &str) -> () {
    let mut tmp: Vec<u8> = text(s);
    (*v).extend_from_slice(&((tmp).as_slice()));
}

// apps/bgrep/matching_tests.blood:1963
/// AltPlan shared regex.Teddy covers Slim (4..=8), Fat (9..=64), 1-byte, empty-needle filter, -i, and -w shared-prefix
#[test]
fn test_matching_tests_1963() -> Result<(), TestError> {
    let mut plan_emp: AltPlan = AltPlan_build(
        &(vec![
            text(""),
            text("foo"),
            text("foo-"),
            text("bar"),
            text("baz"),
        ]),
        false,
    );
    match plan_emp.teddy.clone() {
        Some(td) => {
            assert!((!(rx_Teddy_is_fat(&(td))) && (rx_Teddy_len(&(td)) == 4)))
        }
        None => {
            assert!(false)
        }
    };
    let mut hay_emp: Vec<u8> = text("xx foo- bar baz\n");
    let mut sc_emp: Scan = scan_alternation_plan(
        &((hay_emp).as_slice()),
        &(plan_emp),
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
    assert!((((sc_emp.lines).len() == 1) && ((((sc_emp.lines)[0]).matches).len() == 3)));
    assert!(
        ((((((sc_emp.lines)[0]).matches)[0]).end - ((((sc_emp.lines)[0]).matches)[0]).start) == 3)
    );
    assert!(
        ((whole_out(
            "foobar xfoobar foo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "foo|foobar|baz|qux|quux".to_owned()
                ])
            ))?)
        ))? == "foobar\nfoo\n")
    );
    assert!(
        ((whole_out(
            "FOOBAR XFOOBAR FOO\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-i".to_owned(),
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "foo|foobar|baz|qux|quux".to_owned()
                ])
            ))?)
        ))? == "FOOBAR\nFOO\n")
    );
    let mut plan_s1: AltPlan = AltPlan_build(
        &(vec![text("a"), text("b"), text("c"), text("d"), text("e")]),
        false,
    );
    match plan_s1.teddy.clone() {
        Some(td) => {
            assert!((!(rx_Teddy_is_fat(&(td))) && (rx_Teddy_min_len(&(td)) == 1)))
        }
        None => {
            assert!(false)
        }
    };
    let mut hay_s1: Vec<u8> = text("xyz a1b c\n");
    let mut sc_s1: Scan = scan_alternation_plan(
        &((hay_s1).as_slice()),
        &(plan_s1),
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
    assert!((((sc_s1.lines).len() == 1) && ((((sc_s1.lines)[0]).matches).len() == 3)));
    let mut plan_f1: AltPlan = AltPlan_build(
        &(vec![
            text("a"),
            text("b"),
            text("c"),
            text("d"),
            text("e"),
            text("f"),
            text("g"),
            text("h"),
            text("i"),
            text("j"),
        ]),
        true,
    );
    match plan_f1.teddy.clone() {
        Some(td) => {
            assert!(
                ((rx_Teddy_is_fat(&(td)) && (rx_Teddy_min_len(&(td)) == 1))
                    && rx_Teddy_is_folded(&(td)))
            )
        }
        None => {
            assert!(false)
        }
    };
    let mut hay_f1: Vec<u8> = text("xyz J1A\n");
    let mut sc_f1: Scan = scan_alternation_plan(
        &((hay_f1).as_slice()),
        &(plan_f1),
        MatchFlags {
            fold: true,
            word: false,
            spans: true,
            pike_spans: false,
            crlf: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        None,
    );
    assert!((((sc_f1.lines).len() == 1) && ((((sc_f1.lines)[0]).matches).len() == 2)));
    assert!(
        ((whole_out(
            "noise\nfoxtrot42 and juliet9\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "(alpha|bravo|charlie|delta|echo|foxtrot|golf|hotel|india|juliet)[0-9]+"
                        .to_owned()
                ])
            ))?)
        ))? == "foxtrot42\njuliet9\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:2002
/// P0-1, P0-2, P0-3: CRLF empty-alt, CRLF CR refusal + win_hi clamp, and long-line -i long-s/kelvin
#[test]
fn test_matching_tests_2002() -> Result<(), TestError> {
    let mut crlf_foo: String = "foo\r\n".to_owned();
    assert!(
        ((whole_out(
            &(crlf_foo),
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-r".to_owned(),
                    "X".to_owned(),
                    "-e".to_owned(),
                    "zzz".to_owned(),
                    "-e".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "XfXoXoX\r\n")
    );
    assert!(
        ((whole_out(
            &(crlf_foo),
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-M".to_owned(),
                    "20".to_owned(),
                    "-r".to_owned(),
                    "X".to_owned(),
                    "-e".to_owned(),
                    "zzz".to_owned(),
                    "-e".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "XfXoXoX\r\n")
    );
    assert!(
        ((whole_out(
            &(crlf_foo),
            &((argv_opts(
                &([
                    "--crlf".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "-o".to_owned(),
                    "-e".to_owned(),
                    "zzz".to_owned(),
                    "-e".to_owned(),
                    "".to_owned()
                ])
            ))?)
        ))? == "\r\n\r\n\r\n\r\n")
    );
    let mut js_emp: String = (whole_out(
        &(crlf_foo),
        &((argv_opts(
            &([
                "--crlf".to_owned(),
                "-F".to_owned(),
                "--json".to_owned(),
                "-e".to_owned(),
                "zzz".to_owned(),
                "-e".to_owned(),
                "".to_owned(),
            ]),
        ))?),
    ))?;
    assert!(((js_emp).contains("\"matches\":4") && !((js_emp).contains("\"start\":4"))));
    let mut bad_crlf_pats: &[String] = &([
        "\\r".to_owned(),
        "[\\r]".to_owned(),
        "\\x0d".to_owned(),
        "\\x{0d}".to_owned(),
        "\\u000d".to_owned(),
        "\\u{d}".to_owned(),
        "\\U0000000d".to_owned(),
        "[a-z]+Z\\r".to_owned(),
        "[\\x0b-\\x0f]".to_owned(),
    ]);
    let mut o_fcr: Options =
        (argv_opts(&(["--crlf".to_owned(), "-F".to_owned(), "\r".to_owned()])))?;
    assert!(
        (match (|| -> Result<_, rx_Refused> {
            Ok({
                let _ = (Engine_new(&(o_fcr)))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(rx_Refused { .. }) => {
                true
            }
        })
    );
    for pat in (bad_crlf_pats).iter().cloned() {
        let mut o: Options = (argv_opts(&(["--crlf".to_owned(), (pat).to_owned()])))?;
        assert!(
            (match (|| -> Result<_, rx_Refused> {
                Ok({
                    let _ = (Engine_new(&(o)))?;
                    false
                })
            })() {
                Ok(value) => value,
                Err(rx_Refused { .. }) => {
                    true
                }
            })
        );
    }
    let mut ok_crlf_pats: &[String] = &([
        "[^\\r]+".to_owned(),
        "\\s".to_owned(),
        "(?x)a\rb".to_owned(),
        "a\\\\rb".to_owned(),
    ]);
    for pat in (ok_crlf_pats).iter().cloned() {
        let mut o: Options = (argv_opts(&(["--crlf".to_owned(), (pat).to_owned()])))?;
        let _ = (Engine_new(&(o)))?;
    }
    let Some(aw) = (try_build_anchor_window("[a-z]+Z\\r", false)) else {
        assert!(false);
        return Ok(());
    };
    let mut m_cr: rx_Matcher = (rx_Matcher_from_parsed(
        &((rx_parse_unicode("[a-z]+Z\\r"))?),
        rx_CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut long_cr: Vec<u8> = Vec::<u8>::with_capacity(1031);
    for _i in 0..1030 {
        (long_cr).push(97u8);
    }
    (long_cr).push(90u8);
    assert!(!(anchor_line_is_match_from(&((long_cr).as_slice()), &(aw), 1030, &(m_cr), &(None))));
    assert!(
        ((anchor_line_spans_from(
            &((long_cr).as_slice()),
            &(aw),
            1030,
            &(m_cr),
            &(None),
            false
        ))
        .len()
            == 0)
    );
    let mut pad: String = "".to_owned();
    for _i in 0..1050 {
        (pad).push_str(" ");
    }
    let mut long_s: String = format!("{}sssNEEDLE\n", pad);
    let mut long_k: String = format!("{}kkkNEEDLE\n", pad);
    let mut long_us: String = format!("{}ſNEEDLE\n", pad);
    let mut long_uk: String = format!("{}KNEEDLE\n", pad);
    assert!(
        ((whole_out(
            &(long_s),
            &((argv_opts(
                &([
                    "-i".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "ſ+NEEDLE".to_owned()
                ])
            ))?)
        ))? == "sssNEEDLE\n")
    );
    assert!(
        ((whole_out(
            &(long_s),
            &((argv_opts(
                &([
                    "-i".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "[ſ]+NEEDLE".to_owned()
                ])
            ))?)
        ))? == "sssNEEDLE\n")
    );
    assert!(
        ((whole_out(
            &(long_s),
            &((argv_opts(
                &([
                    "-i".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "ſ*NEEDLE".to_owned()
                ])
            ))?)
        ))? == "sssNEEDLE\n")
    );
    assert!(
        ((whole_out(
            &(long_k),
            &((argv_opts(
                &([
                    "-i".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "K+NEEDLE".to_owned()
                ])
            ))?)
        ))? == "kkkNEEDLE\n")
    );
    assert!(
        ((whole_out(
            &(long_k),
            &((argv_opts(
                &([
                    "-i".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "[K]+NEEDLE".to_owned()
                ])
            ))?)
        ))? == "kkkNEEDLE\n")
    );
    assert!(
        ((whole_out(
            &(long_us),
            &((argv_opts(
                &([
                    "-i".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "s+NEEDLE".to_owned()
                ])
            ))?)
        ))? == "ſNEEDLE\n")
    );
    assert!(
        ((whole_out(
            &(long_uk),
            &((argv_opts(
                &([
                    "-i".to_owned(),
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "k+NEEDLE".to_owned()
                ])
            ))?)
        ))? == "KNEEDLE\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:2052
/// Pass #4 P0/P1/P2 regressions: P4-P0-1..4, P4-P1-1..3, and P4-P2-1
#[test]
fn test_matching_tests_2052() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemProcess,std.sys.SystemFs,std.sys.SystemEnv,std.sys.SystemStdio,std.os.Libc,std.tasks.PoolTasks,std.sys.Clock.Live",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_pass4".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut p_u16: String = std_path_join(&(root), "u16.bin");
            let mut u16_bytes: Vec<u8> = vec![
                0xFFu8, 0xFEu8, 102u8, 0u8, 111u8, 0u8, 111u8, 0u8, 0u8, 0u8, 98u8, 0u8, 97u8, 0u8,
                114u8, 0u8, 10u8, 0u8, 122u8, 0u8, 10u8, 0u8,
            ];
            (std_sys_Fs_write(&(p_u16), &(u16_bytes)))?;
            for pat in (["bar".to_owned(), "bar\nz".to_owned()]).iter().cloned() {
                (sink).clear();
                let mut o1: Options = (argv_opts(&(["-U".to_owned(), (pat).to_owned()])))?;
                let mut h1: FileHit = (search_file(
                    (p_u16).as_bytes(),
                    &(o1),
                    &((Engine_new(&(o1)))?),
                    false,
                    PathOrigin::Explicit,
                    &mut (scratch),
                    &mut (sink),
                    &mut (ctx),
                    SinkMode::Buffer,
                ))?;
                assert!(
                    (h1.matched
                        && std_text_contains(
                            &((utf8(&(sink)))?),
                            "binary file matches".to_owned()
                        ))
                );
            }
            let mut p_lat1: String = std_path_join(&(root), "lat1.bin");
            let mut lat1_b: Vec<u8> = text("foo");
            (lat1_b).push(0u8);
            push_s(&mut (lat1_b), "caf");
            (lat1_b).push(0xE9u8);
            push_s(&mut (lat1_b), "\nnext\n");
            (std_sys_Fs_write(&(p_lat1), &(lat1_b)))?;
            for pat in (["café".to_owned(), "café\nnext".to_owned()])
                .iter()
                .cloned()
            {
                (sink).clear();
                let mut o_l1: Options = (argv_opts(
                    &([
                        "-E".to_owned(),
                        "latin1".to_owned(),
                        "-U".to_owned(),
                        (pat).to_owned(),
                    ]),
                ))?;
                let mut h_l1: FileHit = (search_file(
                    (p_lat1).as_bytes(),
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
                        && std_text_contains(
                            &((utf8(&(sink)))?),
                            "binary file matches".to_owned()
                        ))
                );
            }
            let mut p_u8s: String = std_path_join(&(root), "u8strict.bin");
            let mut u8s_b: Vec<u8> = text("foo");
            (u8s_b).push(0u8);
            (u8s_b).push(0x80u8);
            push_s(&mut (u8s_b), "bar\nnext\n");
            (std_sys_Fs_write(&(p_u8s), &(u8s_b)))?;
            for pat in (["\u{FFFD}bar".to_owned(), "\u{FFFD}bar\nnext".to_owned()])
                .iter()
                .cloned()
            {
                (sink).clear();
                let mut o_u8: Options = (argv_opts(
                    &([
                        "-E".to_owned(),
                        "utf-8".to_owned(),
                        "-U".to_owned(),
                        (pat).to_owned(),
                    ]),
                ))?;
                let mut h_u8: FileHit = (search_file(
                    (p_u8s).as_bytes(),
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
                        && std_text_contains(
                            &((utf8(&(sink)))?),
                            "binary file matches".to_owned()
                        ))
                );
            }
            assert!(
                ((whole_out(
                    "abcdbc\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-P".to_owned(),
                            "(?<=(bc)|(abc))d\\1".to_owned()
                        ])
                    ))?)
                ))? == "abcdbc\n")
            );
            assert!(
                ((whole_out(
                    "abcdabc\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-P".to_owned(),
                            "(?<=(bc)|(abc))d\\1".to_owned()
                        ])
                    ))?)
                ))? == "")
            );
            assert!(
                ((whole_out(
                    "abcd\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-P".to_owned(),
                            "-r".to_owned(),
                            "[$1:$2]".to_owned(),
                            "(?<=(bc)|(abc))d".to_owned()
                        ])
                    ))?)
                ))? == "abc[bc:]\n")
            );
            assert!(
                ((whole_out(
                    "abcd\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-P".to_owned(),
                            "-r".to_owned(),
                            "[$1:$2]".to_owned(),
                            "(?<=(?:(bc)|(abc)))d".to_owned()
                        ])
                    ))?)
                ))? == "abc[:abc]\n")
            );
            let mut p_emp: String = std_path_join(&(root), "empty.txt");
            (std_sys_Fs_write(&(p_emp), &(Vec::<u8>::new())))?;
            for pat in ([
                "^$".to_owned(),
                ".*".to_owned(),
                "^".to_owned(),
                "$".to_owned(),
                "a*".to_owned(),
            ])
            .iter()
            .cloned()
            {
                (sink).clear();
                let mut oe: Options = (argv_opts(&(["-U".to_owned(), (pat).to_owned()])))?;
                let mut he: FileHit = (search_file(
                    (p_emp).as_bytes(),
                    &(oe),
                    &((Engine_new(&(oe)))?),
                    false,
                    PathOrigin::Explicit,
                    &mut (scratch),
                    &mut (sink),
                    &mut (ctx),
                    SinkMode::Buffer,
                ))?;
                assert!((!(he.matched) && ((sink).len() == 0)));
                (sink).clear();
                let mut oec: Options =
                    (argv_opts(&(["-U".to_owned(), "-c".to_owned(), (pat).to_owned()])))?;
                let mut hec: FileHit = (search_file(
                    (p_emp).as_bytes(),
                    &(oec),
                    &((Engine_new(&(oec)))?),
                    false,
                    PathOrigin::Explicit,
                    &mut (scratch),
                    &mut (sink),
                    &mut (ctx),
                    SinkMode::Buffer,
                ))?;
                assert!((!(hec.matched) && ((sink).len() == 0)));
                (sink).clear();
                let mut oej: Options =
                    (argv_opts(&(["-U".to_owned(), "--json".to_owned(), (pat).to_owned()])))?;
                let mut hej: FileHit = (search_file(
                    (p_emp).as_bytes(),
                    &(oej),
                    &((Engine_new(&(oej)))?),
                    false,
                    PathOrigin::Explicit,
                    &mut (scratch),
                    &mut (sink),
                    &mut (ctx),
                    SinkMode::Buffer,
                ))?;
                assert!((!(hej.matched) && ((sink).len() == 0)));
            }
            let mut p4_dir: String = std_path_join(&(root), "walk_lv");
            (std_sys_Fs_make_dir_all(&(p4_dir)))?;
            let mut lv_buf: Vec<u8> = text("KEEP\n");
            for _i in 0..65536 {
                (lv_buf).push(46u8);
            }
            (lv_buf).push(0u8);
            (std_sys_Fs_write(&(std_path_join(&(p4_dir), "f.bin")), &(lv_buf)))?;
            let (mlv1, elv1, _, olv1) = (run_par_dir(
                &(p4_dir),
                &((argv_opts(&(["-l".to_owned(), "-v".to_owned(), "NOMATCH".to_owned()])))?),
                false,
                1,
            ))?;
            let (mlv4, elv4, _, olv4) = (run_par_dir(
                &(p4_dir),
                &((argv_opts(&(["-l".to_owned(), "-v".to_owned(), "NOMATCH".to_owned()])))?),
                false,
                4,
            ))?;
            let (mlvu, elvu, _, olvu) = (run_par_dir(
                &(p4_dir),
                &((argv_opts(
                    &([
                        "--sort".to_owned(),
                        "none".to_owned(),
                        "-l".to_owned(),
                        "-v".to_owned(),
                        "NOMATCH".to_owned(),
                    ]),
                ))?),
                false,
                4,
            ))?;
            assert!((((((mlv1 && !(elv1)) && mlv4) && !(elv4)) && mlvu) && !(elvu)));
            assert!((((olv1 == olv4) && (olv1 == olvu)) && (olv1).contains("f.bin\n")));
            assert!(
                ((whole_out(
                    "ab\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-U".to_owned(),
                            "-o".to_owned(),
                            "a|ab".to_owned()
                        ])
                    ))?)
                ))? == "a\n")
            );
            assert!(
                ((whole_out(
                    "ab\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-U".to_owned(),
                            "-o".to_owned(),
                            "a|ab|a\n".to_owned()
                        ])
                    ))?)
                ))? == "a\n")
            );
            assert!(
                ((whole_out(
                    "L1_HIT_a\nL2_HIT_b\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-U".to_owned(),
                            "-m".to_owned(),
                            "1".to_owned(),
                            "HIT_[a-z]|HIT_[a-z]\nL2_HIT_b".to_owned()
                        ])
                    ))?)
                ))? == "L1_HIT_a\n")
            );
            let mut p_2h: String = std_path_join(&(root), "2h.bin");
            let mut b_2h: Vec<u8> = text("hit");
            (b_2h).push(0u8);
            push_s(&mut (b_2h), "hit\n");
            (std_sys_Fs_write(&(p_2h), &(b_2h)))?;
            (sink).clear();
            let mut o_2hc: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-U".to_owned(),
                    "-c".to_owned(),
                    "hit".to_owned(),
                ]),
            ))?;
            let mut h_2hc: FileHit = (search_file(
                (p_2h).as_bytes(),
                &(o_2hc),
                &((Engine_new(&(o_2hc)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h_2hc.matched && ((utf8(&(sink)))? == "1\n")));
            (sink).clear();
            let mut o_2hdc: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-U".to_owned(),
                    "--crlf".to_owned(),
                    "-c".to_owned(),
                    ".+".to_owned(),
                ]),
            ))?;
            let mut h_2hdc: FileHit = (search_file(
                (p_2h).as_bytes(),
                &(o_2hdc),
                &((Engine_new(&(o_2hdc)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h_2hdc.matched && ((utf8(&(sink)))? == "1\r\n")));
            (sink).clear();
            let mut o_2hvc: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-U".to_owned(),
                    "-v".to_owned(),
                    "-c".to_owned(),
                    "zzz".to_owned(),
                ]),
            ))?;
            let mut h_2hvc: FileHit = (search_file(
                (p_2h).as_bytes(),
                &(o_2hvc),
                &((Engine_new(&(o_2hvc)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h_2hvc.matched && ((utf8(&(sink)))? == "1\n")));
            (sink).clear();
            let mut o_2hj: Options =
                (argv_opts(&(["-U".to_owned(), "--json".to_owned(), "hit".to_owned()])))?;
            let mut h_2hj: FileHit = (search_file(
                (p_2h).as_bytes(),
                &(o_2hj),
                &((Engine_new(&(o_2hj)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            let mut out_2hj: String = (utf8(&(sink)))?;
            assert!(
                ((h_2hj.matched && (out_2hj).contains("\\u0000"))
                    && (out_2hj).contains("\"matched_lines\":1"))
            );
            let (mu_k, eu_k, _, ou_k) = (run_par_dir(
                &(p4_dir),
                &((argv_opts(&(["-U".to_owned(), "KEEP".to_owned()])))?),
                false,
                1,
            ))?;
            assert!(
                (((mu_k && !(eu_k)) && (ou_k).contains("KEEP\n"))
                    && (ou_k).contains("WARNING: stopped searching binary file after match"))
            );
            assert!(
                ((whole_out(
                    "bare\rcr\r\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-P".to_owned(),
                            "--crlf".to_owned(),
                            "(?m)^[a-z]+$".to_owned()
                        ])
                    ))?)
                ))? == "bare\rcr\r\n")
            );
            assert!(
                ((whole_out(
                    "bare\rcr\r\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-P".to_owned(),
                            "--crlf".to_owned(),
                            "^[a-z]+$".to_owned()
                        ])
                    ))?)
                ))? == "bare\rcr\r\n")
            );
            assert!(
                ((whole_out(
                    "bare\rcr\r\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "--crlf".to_owned(),
                            "^[a-z]+$".to_owned()
                        ])
                    ))?)
                ))? == "bare\rcr\r\n")
            );
            assert!(
                ((whole_out(
                    "bare\rcr\r\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-P".to_owned(),
                            "--crlf".to_owned(),
                            "(?-m)^[a-z]+$".to_owned()
                        ])
                    ))?)
                ))? == "")
            );
            assert!(
                ((whole_out(
                    "a\rb\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "--crlf".to_owned(),
                            ".".to_owned()
                        ])
                    ))?)
                ))? == "a\r\nb\r\n")
            );
            let mut r_m0: RunResult = (run_with_args(
                &([
                    "-m".to_owned(),
                    "0".to_owned(),
                    "(abc".to_owned(),
                    (p_emp).to_owned(),
                ]),
                &(vec![]),
            ))?;
            assert!((!(r_m0.matched) && !(r_m0.had_error)));
        }
    };
    Ok(())
}

// apps/bgrep/matching_tests.blood:2194
pub fn bgrep_env_map_envtermdumb() -> std_sys_EnvMap {
    bgrep_env_map(&([("TERM".to_owned(), "dumb".to_owned())]))
}

// apps/bgrep/matching_tests.blood:2204
pub fn bgrep_env_map_envtermdumbforced() -> std_sys_EnvMap {
    bgrep_env_map(
        &([
            ("TERM".to_owned(), "dumb".to_owned()),
            ("FORCE_COLOR".to_owned(), "1".to_owned()),
        ]),
    )
}

// apps/bgrep/matching_tests.blood:2214
pub fn dir_search_out(mut root: &str, mut opts: &Options) -> Result<String, Many> {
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
        let mut _out: ParDirOutcome = (par_search_dir(
            (root).as_bytes(),
            RootPrefix::Keep,
            &(None),
            &([]),
            &(*opts),
            &(e),
            false,
            1,
            SinkMode::Buffer,
            &mut (totals),
            &mut (sink),
            &mut (ctx),
        ))?;
        (utf8(&(sink)))?
    })
}

// apps/bgrep/matching_tests.blood:2223
/// -P \\p{Greek}+ reaches Script_Extensions combining marks that \\p{Script=Greek} skips
#[test]
fn test_matching_tests_2223() -> Result<(), TestError> {
    let mut o: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-P".to_owned(),
            "\\p{Greek}+".to_owned(),
        ]),
    ))?;
    assert!(
        ((whole_out("漢 \u{1F600} \u{0342} α\n日本語\n", &(o)))? == "漢 \u{1F600} \u{0342} α\n")
    );
    let mut explicit: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "-P".to_owned(),
            "\\p{Script=Greek}+".to_owned(),
        ]),
    ))?;
    assert!(((whole_out("漢 \u{1F600} \u{0342}\n", &(explicit)))? == ""));
    Ok(())
}

// apps/bgrep/matching_tests.blood:2230
pub fn bgrep_env_map_userprofileonlyenv() -> std_sys_EnvMap {
    bgrep_env_map(&([("USERPROFILE".to_owned(), "C:/Users/Alice".to_owned())]))
}

// apps/bgrep/matching_tests.blood:2242
pub fn t_ig_verdict(
    mut ig_path: &str,
    mut prefix: &str,
    mut parent: &[u8],
    mut name: &[u8],
    mut is_dir: bool,
) -> Result<Option<bool>, Fault> {
    Ok({
        let mut r: walk_RootIgnore = walk_RootIgnore_empty();
        load_custom_ignore_files(
            &mut (r),
            &((argv_opts(
                &([
                    "--ignore-file".to_owned(),
                    (ig_path).to_owned(),
                    "needle".to_owned(),
                ]),
            ))?),
            prefix,
        );
        let mut dig: walk_DirIgnore = walk_DirIgnore_root(false);
        let mut sc: walk_EntryScratch = walk_EntryScratch_new();
        walk_RootIgnore_entry_verdict(
            &(r),
            &(dig),
            parent,
            name,
            if is_dir {
                walk_EntryKind::Dir
            } else {
                walk_EntryKind::File
            },
            &mut (sc),
        )
    })
}

// apps/bgrep/matching_tests.blood:2250
/// regression: default engine resolves scx=/Script_Extensions=/Age= like ripgrep
#[test]
fn test_matching_tests_2250() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc");
        {
            assert!(
                ((whole_out(
                    "α\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "\\p{scx=Greek}".to_owned()
                        ])
                    ))?)
                ))? == "α\n")
            );
            assert!(
                ((whole_out(
                    "α\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "\\p{Script_Extensions=Greek}".to_owned()
                        ])
                    ))?)
                ))? == "α\n")
            );
            assert!(
                ((whole_out(
                    "\u{0342}\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "\\p{scx=Greek}".to_owned()
                        ])
                    ))?)
                ))? == "\u{0342}\n")
            );
            assert!(
                ((whole_out(
                    "\u{0342}\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "\\p{Script=Greek}".to_owned()
                        ])
                    ))?)
                ))? == "")
            );
            assert!(
                ((whole_out(
                    "A\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "\\p{Age=3.0}".to_owned()
                        ])
                    ))?)
                ))? == "A\n")
            );
            assert!(
                ((whole_out(
                    "A\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "\\p{Age=V3_0}".to_owned()
                        ])
                    ))?)
                ))? == "A\n")
            );
            assert!(
                ((whole_out(
                    "A\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "\\p{Age=v30}".to_owned()
                        ])
                    ))?)
                ))? == "A\n")
            );
            assert!(
                ((whole_out(
                    "A\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "\\p{Age=1.1}".to_owned()
                        ])
                    ))?)
                ))? == "A\n")
            );
            assert!(
                ((whole_out(
                    "A\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "\\p{Age=v160}".to_owned()
                        ])
                    ))?)
                ))? == "A\n")
            );
            assert!(
                ((whole_out(
                    "\u{1d56c}\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "\\p{Age=3.0}".to_owned()
                        ])
                    ))?)
                ))? == "")
            );
            assert!(
                ((whole_out(
                    "\u{1d56c}\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "\\p{Age=3.1}".to_owned()
                        ])
                    ))?)
                ))? == "\u{1d56c}\n")
            );
            assert!(
                (Engine_new(&((argv_opts(&(["-I".to_owned(), "\\p{Age=11}".to_owned()])))?)))
                    .is_err()
            );
            assert!(
                (Engine_new(&((argv_opts(&(["-I".to_owned(), "\\p{Age=30}".to_owned()])))?)))
                    .is_err()
            );
            assert!(
                (Engine_new(&((argv_opts(&(["-I".to_owned(), "\\p{Age=1.2.0}".to_owned()])))?)))
                    .is_err()
            );
            assert!(
                (Engine_new(&((argv_opts(&(["-I".to_owned(), "\\p{Age=3v0}".to_owned()])))?)))
                    .is_err()
            );
            assert!(
                ((whole_out(
                    "\u{0342}\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-P".to_owned(),
                            "-o".to_owned(),
                            "\\p{Greek}".to_owned()
                        ])
                    ))?)
                ))? == "\u{0342}\n")
            );
            assert!(
                (Engine_new(
                    &((argv_opts(
                        &(["-I".to_owned(), "-P".to_owned(), "\\p{Age=3.0}".to_owned()])
                    ))?)
                ))
                .is_err()
            );
        }
    };
    Ok(())
}

// apps/bgrep/matching_tests.blood:2279
pub fn t_scan_with_unreadable_ignore(
    mut root: &str,
    mut name: &str,
) -> Result<(bool, bool, String), Many> {
    Ok({
        let mut p: String = t_host_join(root, name);
        (std_sys_Fs_write(&(p), &(text("*.log\n"))))?;
        if (std_os_target_os() == 2u8) {
            (t_win_deny_read(&(p)))?;
            let (m, err, _t, out): (bool, bool, Totals, String) = {
                defer!(t_win_restore_read(&(p)));
                (run_par_dir(
                    &((root).to_owned()),
                    &((argv_opts(&(["--files".to_owned()])))?),
                    false,
                    2,
                ))?
            };
            std_os_unlink_quiet(p.to_owned());
            return Ok((m, err, out.to_owned()));
        };
        let mut fd: std_os_Fd = (std_os_open(p.to_owned(), sys::O_RDONLY, 0u32))?;
        defer!(std_os_close_quiet(fd.clone()));
        (std_os_fchmod(((fd).borrow()).raw_fd(), 0u32))?;
        let (m, err, _t, out): (bool, bool, Totals, String) = (run_par_dir(
            &((root).to_owned()),
            &((argv_opts(&(["--files".to_owned()])))?),
            false,
            2,
        ))?;
        (std_os_fchmod(((fd).borrow()).raw_fd(), 420u32))?;
        std_os_unlink_quiet(p.to_owned());
        (m, err, out.to_owned())
    })
}

// apps/bgrep/matching_tests.blood:2301
pub fn raw_str(mut text: &str) -> Bytes {
    ((text).as_bytes().to_vec())
}

// apps/bgrep/matching_tests.blood:2306
pub fn raw_token(mut text: &str, mut tail: u8) -> Bytes {
    let mut b: Bytes = Vec::<u8>::with_capacity(((*text).len() + 1));
    (b).extend_from_slice((text).as_bytes());
    (b).push(tail);
    b.clone()
}

// apps/bgrep/matching_tests.blood:2314
pub fn argv_utf8_msg(mut raw: &Vec<Bytes>) -> String {
    match (|| -> Result<_, Fault> {
        Ok({
            (check_argv_utf8(&(*raw)))?;
            "<ok>".to_owned()
        })
    })() {
        Ok(value) => value,
        Err(Fault::Usage { msg: msg }) => msg.to_owned(),
        Err(Fault::Help) => "<help>".to_owned(),
        Err(Fault::Version) => "<version>".to_owned(),
        Err(Fault::TypeList) => "<type-list>".to_owned(),
    }
}

// apps/bgrep/matching_tests.blood:2327
pub fn run_usage_msg(mut argv: &Vec<String>) -> String {
    match (|| -> Result<_, Many> {
        Ok({
            let mut _r: RunResult = (run_with_args(&(*argv), &(vec![])))?;
            "<ok>".to_owned()
        })
    })() {
        Ok(value) => value,
        Err(Many::Fault(Fault::Usage { msg: msg })) => msg.to_owned(),
        Err(Many::Fault(Fault::Help)) => "<help>".to_owned(),
        Err(Many::Fault(Fault::Version)) => "<version>".to_owned(),
        Err(Many::Fault(Fault::TypeList)) => "<type-list>".to_owned(),
        Err(Many::IoError(IoError { .. })) => "<io-error>".to_owned(),
        Err(Many::Errno(Errno { .. })) => "<errno>".to_owned(),
        Err(Many::Malformed(Malformed { .. })) => "<malformed>".to_owned(),
        Err(Many::rx_Refused(rx_Refused { .. })) => "<regex-refused>".to_owned(),
        Err(Many::NotFound(NotFound { .. })) => "<not-found>".to_owned(),
        Err(e) => unreachable!("{e:?}"),
    }
}

// apps/bgrep/matching_tests.blood:2344
/// end-to-end: -e=, -g=, and -f= equal forms search the same text as their spaced forms
#[test]
fn test_matching_tests_2344() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemProcess,std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic,std.sys.Clock.Live",
        );
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_eq".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut only_rs: String = std_path_join(&(root), "only.rs");
            let mut pf: String = std_path_join(&(root), "pat.pat");
            (std_sys_Fs_write(&(only_rs), &(text("alpha rs\n"))))?;
            (std_sys_Fs_write(&(pf), &(text("alpha\n"))))?;
            assert!(
                ((run_with_args(
                    &([
                        "--no-config".to_owned(),
                        "-q".to_owned(),
                        "-e=alpha".to_owned(),
                        (root).to_owned()
                    ]),
                    &(vec![])
                ))?)
                .matched
            );
            assert!(
                !(((run_with_args(
                    &([
                        "--no-config".to_owned(),
                        "-q".to_owned(),
                        "-e=zzz".to_owned(),
                        (root).to_owned()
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
                        "-e=alpha".to_owned(),
                        "-g=*.txt".to_owned(),
                        (root).to_owned()
                    ]),
                    &(vec![])
                ))?)
                .matched)
            );
            assert!(
                ((run_with_args(
                    &([
                        "--no-config".to_owned(),
                        "-q".to_owned(),
                        "-e=alpha".to_owned(),
                        "-g=*.rs".to_owned(),
                        (root).to_owned()
                    ]),
                    &(vec![])
                ))?)
                .matched
            );
            assert!(
                ((run_with_args(
                    &([
                        "--no-config".to_owned(),
                        "-q".to_owned(),
                        format!("-f={}", pf),
                        (root).to_owned()
                    ]),
                    &(vec![])
                ))?)
                .matched
            );
        }
    };
    Ok(())
}

// apps/bgrep/matching_tests.blood:2363
/// invalid UTF-8 in a -f pattern file fails closed with exit code 2, even under -F and -E none
#[test]
fn test_matching_tests_2363() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemProcess,std.sys.SystemFs,std.sys.SystemEnv,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic,std.sys.Clock.Live",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_badpat".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut target: String = std_path_join(&(root), "t.txt");
            let mut pf: String = std_path_join(&(root), "pf2.txt");
            let mut good: String = std_path_join(&(root), "good.txt");
            (std_sys_Fs_write(&(target), &(text("alpha\nbravo\n"))))?;
            (std_sys_Fs_write(&(good), &(text("alpha\nbravo\n"))))?;
            let mut bad: Bytes = Vec::<u8>::with_capacity(24);
            (bad).extend_from_slice(("alpha\n").as_bytes());
            (bad).push(0xFFu8);
            (bad).push(0xFEu8);
            (bad).extend_from_slice((" bravo\n").as_bytes());
            (std_sys_Fs_write(&(pf), &((bad).into_vec())))?;
            assert!(
                (run_usage_msg(
                    &(vec![
                        "--no-config".to_owned(),
                        "-f".to_owned(),
                        (pf).to_owned(),
                        (target).to_owned()
                    ])
                ))
                .contains("found invalid UTF-8 in pattern")
            );
            assert!(
                (run_usage_msg(
                    &(vec![
                        "--no-config".to_owned(),
                        "-F".to_owned(),
                        "-f".to_owned(),
                        (pf).to_owned(),
                        (target).to_owned()
                    ])
                ))
                .contains("found invalid UTF-8 in pattern")
            );
            assert!(
                (run_usage_msg(
                    &(vec![
                        "--no-config".to_owned(),
                        "-E".to_owned(),
                        "none".to_owned(),
                        "-f".to_owned(),
                        (pf).to_owned(),
                        (target).to_owned()
                    ])
                ))
                .contains("found invalid UTF-8 in pattern")
            );
            assert!(
                ((run_with_args(
                    &([
                        "--no-config".to_owned(),
                        "-q".to_owned(),
                        "-f".to_owned(),
                        good.to_owned(),
                        target.to_owned()
                    ]),
                    &(vec![])
                ))?)
                .matched
            );
        }
    };
    Ok(())
}

// apps/bgrep/matching_tests.blood:2387
/// AltPlan Option planning distinguishes .Some(0) from .None and handles empty needle sets
#[test]
fn test_matching_tests_2387() -> Result<(), TestError> {
    assert!(improves(0, None));
    assert!(improves(usize::MAX, None));
    assert!(!(improves(0, Some(0))));
    assert!(!(improves(1, Some(0))));
    assert!(improves(0, Some(1)));
    let mut needles: Vec<Vec<u8>> = vec![
        text("QA"),
        text("QB"),
        text("QC"),
        text("QD"),
        text("RA"),
        text("RB"),
    ];
    let Some(sr_none) = (best_set_range(&(needles), 2, false, None)) else {
        assert!(false);
        return Ok(());
    };
    assert!((sr_none.set_col == 0));
    let Some(sr_skip0) = (best_set_range(&(needles), 2, false, Some(0))) else {
        assert!(false);
        return Ok(());
    };
    assert!((sr_skip0.set_col == 1));
    let Some(sr_skip1) = (best_set_range(&(needles), 2, false, Some(1))) else {
        assert!(false);
        return Ok(());
    };
    assert!((sr_skip1.set_col == 0));
    let mut plan: AltPlan = AltPlan_build(&(needles), false);
    assert!((plan.min_len == 2));
    let Some(p_sr) = (plan.set_range) else {
        assert!(false);
        return Ok(());
    };
    let Some(p_alt) = (plan.set_range_alt) else {
        assert!(false);
        return Ok(());
    };
    assert!(((p_sr.set_col == 0) && (p_alt.set_col == 1)));
    let mut empty_plan: AltPlan = AltPlan_build(&(vec![]), false);
    assert!(
        (if (empty_plan.min_len == 0)
            && let None = (empty_plan.set_range)
            && let None = (empty_plan.set_range_alt)
        {
            true
        } else {
            false
        })
    );
    let mut blanks: AltPlan = AltPlan_build(&(vec![text(""), text("")]), false);
    assert!(
        (if (blanks.min_len == 0)
            && let None = (blanks.set_range)
            && let None = (blanks.set_range_alt)
        {
            true
        } else {
            false
        })
    );
    let mut shared: Vec<Vec<u8>> = vec![text("zzx"), text("zzy")];
    let Some(cp) = (best_common_pair(&(shared), 3, false, 2)) else {
        assert!(false);
        return Ok(());
    };
    assert!(((cp.k1 == 0) && (cp.k2 == 1)));
    let mut small: Vec<Vec<u8>> = vec![text("zxa"), text("zxb")];
    let Some(sp) = (best_small_pair(&(small), 3, false, 2, false)) else {
        assert!(false);
        return Ok(());
    };
    assert!(((sp.has_c2 && (sp.c2 != sp.c0)) && (sp.c2 != sp.c1)));
    Ok(())
}

// apps/bgrep/matching_tests.blood:2422
/// w4 SmallQuad and lazy-c2 trip3 parity, adaptive bailout, cap=16, and direct guards
#[test]
fn test_matching_tests_2422() -> Result<(), TestError> {
    let mut empty: &[u8] = b"";
    let mut umax: usize = usize::MAX;
    assert!(matches!(best_small_quad(&(vec![]), 4usize, 0usize), None));
    assert!(matches!(
        best_small_quad(&(vec![text("aa"), text("bb"), text("cc")]), 2usize, 3usize),
        None
    ));
    assert!(matches!(
        best_small_quad(
            &(vec![text("a"), text("b"), text("c"), text("d")]),
            1usize,
            4usize
        ),
        None
    ));
    assert!(matches!(
        best_small_quad(
            &(vec![text("aa"), text("bb"), text("cc"), text("dd"), text("ee")]),
            2usize,
            5usize
        ),
        None
    ));
    assert!(matches!(
        best_small_quad(
            &(vec![text("aa"), text("bb"), text("cc"), text("dd"), text("ee")]),
            2usize,
            4usize
        ),
        None
    ));
    assert!(matches!(
        best_small_quad(
            &(vec![text("aa"), text("b"), text("cc"), text("dd")]),
            2usize,
            4usize
        ),
        None
    ));
    let mut rare_plan: AltPlan = AltPlan_build(
        &(vec![
            text("GOMAXPROCS"),
            text("FIXME"),
            text("HACK"),
            text("SAFETY"),
        ]),
        false,
    );
    let Some(rq) = (rare_plan.small_quad) else {
        assert!(false);
        return Ok(());
    };
    assert!((rq.rare_c0 && rq.has_c2));
    let mut fold_plan: AltPlan = AltPlan_build(
        &(vec![
            text("GOMAXPROCS"),
            text("FIXME"),
            text("HACK"),
            text("SAFETY"),
        ]),
        true,
    );
    assert!(matches!(fold_plan.small_quad, None));
    let mut com_plan: AltPlan = AltPlan_build(
        &(vec![
            text("dictionary"),
            text("algorithm"),
            text("compressor"),
            text("function"),
        ]),
        false,
    );
    let Some(cq) = (com_plan.small_quad) else {
        assert!(false);
        return Ok(());
    };
    assert!((!(cq.rare_c0) && cq.has_c2));
    let mut two_plan: AltPlan = AltPlan_build(
        &(vec![text("ax"), text("by"), text("cz"), text("dw")]),
        false,
    );
    let Some(tq) = (two_plan.small_quad) else {
        assert!(false);
        return Ok(());
    };
    assert!(!(tq.has_c2));
    assert!((next_quad1_hit128(empty, 0usize, rq) == 0usize));
    assert!((next_quad1_hit128(b"abc", 3usize, rq) == 3usize));
    assert!((next_quad1_hit128(b"abc", umax, rq) == 3usize));
    assert!((next_quad2_hit64(empty, empty, empty, 0usize, cq) == 0usize));
    assert!((next_quad2_hit64(b"abcd", b"ab", b"abcd", 0usize, cq) == 4usize));
    assert!((next_quad2_hit64(b"abcd", b"abcd", b"ab", 0usize, cq) == 4usize));
    assert!((next_quad2_hit64(b"abcd", b"abcd", b"abcd", umax, cq) == 4usize));
    assert!((quad_c2_first_bit(empty, empty, empty, 0usize, 1usize, cq) == 64usize));
    assert!((quad_c2_first_bit(b"abcd", b"abcd", b"abcd", 0usize, 0usize, cq) == 64usize));
    assert!((quad_c2_first_bit(b"abcd", b"abcd", b"abcd", 0usize, 1usize, tq) == 64usize));
    assert!((quad_c2_first_bit(b"abcd", b"ab", b"abcd", 0usize, 1usize, cq) == 64usize));
    assert!((quad_c2_first_bit(b"abcd", b"abcd", b"abcd", 4usize, 1usize, cq) == 64usize));
    assert!(matches!(
        alt_next_quad_exact(empty, 0usize, cq, &(com_plan), false),
        None
    ));
    assert!(matches!(
        alt_next_quad_exact(b"short", 0usize, cq, &(com_plan), false),
        None
    ));
    assert!(matches!(
        alt_next_quad_exact(b"dictionary", 3usize, cq, &(com_plan), false),
        None
    ));
    assert!(matches!(
        alt_next_quad_exact(b"dictionary", umax, cq, &(com_plan), false),
        None
    ));
    let mut bad_sq: SmallQuad = SmallQuad { c0: 99usize, ..cq };
    assert!(matches!(
        alt_next_quad_exact(b"dictionary", 0usize, bad_sq, &(com_plan), false),
        None
    ));
    let mut bad_sq2: SmallQuad = SmallQuad { c2: 99usize, ..cq };
    assert!(matches!(
        alt_next_quad_exact(b"dictionary", 0usize, bad_sq2, &(com_plan), false),
        None
    ));
    let mut empty_plan: AltPlan = AltPlan_build(&(vec![]), false);
    assert!(matches!(
        alt_next_quad_exact(b"dictionary", 0usize, cq, &(empty_plan), false),
        None
    ));
    let mut trip_plan: AltPlan = AltPlan_build(
        &(vec![text("dictionary"), text("algorithm"), text("compressor")]),
        false,
    );
    let Some(sp) = (trip_plan.small_pair) else {
        assert!(false);
        return Ok(());
    };
    assert!((next_trip3_hit64(empty, empty, empty, 0usize, sp) == 0usize));
    assert!((next_trip3_hit64(b"abcd", b"ab", b"abcd", 0usize, sp) == 4usize));
    assert!((next_trip3_hit64(b"abcd", b"abcd", b"ab", 0usize, sp) == 4usize));
    assert!((next_trip3_hit64(b"abcd", b"abcd", b"abcd", umax, sp) == 4usize));
    assert!((trip3_c2_first_bit(empty, empty, empty, 0usize, 1usize, sp) == 64usize));
    assert!((trip3_c2_first_bit(b"abcd", b"abcd", b"abcd", 0usize, 0usize, sp) == 64usize));
    assert!((trip3_c2_first_bit(b"abcd", b"ab", b"abcd", 0usize, 1usize, sp) == 64usize));
    assert!((trip3_c2_first_bit(b"abcd", b"abcd", b"abcd", 4usize, 1usize, sp) == 64usize));
    let mut long3: Vec<Vec<u8>> = vec![
        text("aaaaaaaaaaaa!x"),
        text("aaaaaaaaaaaa!y"),
        text("aaaaaaaaaaaa!z"),
    ];
    let Some(lsp) = (best_small_pair(&(long3), 14usize, false, 3usize, false)) else {
        assert!(false);
        return Ok(());
    };
    assert!(((lsp.c0 >= 8usize) || (lsp.c1 >= 8usize)));
    let mut flood: Bytes = Vec::<u8>::with_capacity(4096usize);
    for _ in 0usize..128usize {
        (flood).push(rq.a0);
        (flood).push(rq.a1);
        (flood).push(rq.a2);
        (flood).push(rq.a3);
        (flood).extend_from_slice(b"____");
    }
    let mut match_pos: usize = (flood).len();
    (flood).extend_from_slice(b"SAFETY\n");
    let Some(found_r) =
        (alt_next_quad_exact(&((flood).as_slice()), 0usize, rq, &(rare_plan), false))
    else {
        assert!(false);
        return Ok(());
    };
    assert!(((found_r.start == match_pos) && (found_r.end == (match_pos + 6usize))));
    let mut offs: &[usize] = &([
        0usize, 1usize, 31usize, 32usize, 33usize, 63usize, 64usize, 65usize, 127usize, 128usize,
        129usize,
    ]);
    let mut hay: Bytes = Vec::<u8>::new();
    for oi in 0usize..(offs).len() {
        (hay).clear();
        for _ in 0usize..(offs)[oi] {
            (hay).push(b'.');
        }
        (hay).extend_from_slice(b"dictxx algxxx funcxx function\n");
        for _ in 0usize..40usize {
            (hay).push(b'.');
        }
        (hay).extend_from_slice(b"dictionary and compressor\n");
        let mut s_hay: String = (utf8(&(hay)))?;
        assert!(
            ((whole_out(
                &(s_hay),
                &((argv_opts(
                    &([
                        "-I".to_owned(),
                        "-N".to_owned(),
                        "-c".to_owned(),
                        "dictionary|algorithm|compressor|function".to_owned()
                    ])
                ))?)
            ))? == "2\n")
        );
        assert!(
            ((whole_out(
                &(s_hay),
                &((argv_opts(
                    &([
                        "-I".to_owned(),
                        "-N".to_owned(),
                        "-o".to_owned(),
                        "dictionary|algorithm|compressor|function".to_owned()
                    ])
                ))?)
            ))? == "function\ndictionary\ncompressor\n")
        );
        assert!(
            ((whole_out(
                &(s_hay),
                &((argv_opts(
                    &([
                        "-I".to_owned(),
                        "-N".to_owned(),
                        "-c".to_owned(),
                        "dictionary|algorithm|compressor".to_owned()
                    ])
                ))?)
            ))? == "1\n")
        );
        assert!(
            ((whole_out(
                &(s_hay),
                &((argv_opts(
                    &([
                        "-I".to_owned(),
                        "-N".to_owned(),
                        "-o".to_owned(),
                        "dictionary|algorithm|compressor".to_owned()
                    ])
                ))?)
            ))? == "dictionary\ncompressor\n")
        );
    }
    assert!(
        ((whole_out(
            "xfunction function myax ax\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "dictionary|algorithm|compressor|function".to_owned()
                ])
            ))?)
        ))? == "function\n")
    );
    assert!(
        ((whole_out(
            "00 ax 11 by 22 cz 33 dw\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "ax|by|cz|dw".to_owned()
                ])
            ))?)
        ))? == "ax\nby\ncz\ndw\n")
    );
    assert!(
        ((whole_out(
            "xx foobar baz qux\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "foo|foobar|baz|qux".to_owned()
                ])
            ))?)
        ))? == "foo\nbaz\nqux\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:2527
pub fn inner_req_alts(mut q: &str) -> Result<Vec<String>, rx_Refused> {
    Ok({
        let mut p: rx_Parsed = (rx_parse_runtime(q))?;
        let mut ss: Vec<Vec<String>> = rx_Parsed_required_literal_sets(&(p));
        if ((ss).len() > 0usize) {
            ((ss)[0]).clone()
        } else {
            vec![]
        }
    })
}

// apps/bgrep/matching_tests.blood:2533
/// bgrep-w6: count_byte_avx2, pike span relaxation, suffix check, sk_teddy, and inner req alts
#[test]
fn test_matching_tests_2533() -> Result<(), TestError> {
    let mut sizes: &[usize] = &([
        0usize, 1usize, 31usize, 32usize, 33usize, 63usize, 64usize, 65usize, 95usize, 96usize,
        127usize, 128usize, 255usize, 256usize, 8191usize, 8192usize, 8193usize, 16384usize,
    ]);
    let mut b: Bytes = Vec::<u8>::new();
    for si in 0usize..(sizes).len() {
        (b).clear();
        let mut want: usize = 0usize;
        for i in 0usize..(sizes)[si] {
            if (((i % 7usize) == 0usize) || (i == ((sizes)[si] - 1usize))) {
                (b).push(b'\n');
                want += 1usize;
            } else {
                (b).push(b'a');
            };
        }
        assert!((count_byte_avx2(&((b).as_slice()), b'\n') == want));
    }
    assert!(!(pattern_needs_pike_spans("\\w+@\\w+\\.\\w+")));
    assert!(!(pattern_needs_pike_spans("[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}")));
    assert!(!(pattern_needs_pike_spans("[a-z.]+\\.[a-z]{2,}")));
    assert!(pattern_needs_pike_spans("[a-z.]+\\.[a-z]{2,}\\b"));
    assert!(pattern_needs_pike_spans("a{1,2}(?:aa)?"));
    assert!(pattern_needs_pike_spans("a+a"));
    assert!(pattern_needs_pike_spans("[a-z]+a{0}[a-z]+"));
    assert!(!(pattern_needs_pike_spans_fold("a+b+", true)));
    assert!(pattern_needs_pike_spans_fold("a+a", true));
    let Some(sc1) = (try_build_suffix_check("[0-9]{4}ms", false)) else {
        assert!(false);
        return Ok(());
    };
    assert!((sc1.exact && (sc1.min_len == 6u8)));
    let Some(sc2) = (try_build_suffix_check("[1-9][0-9]{2,}", false)) else {
        assert!(false);
        return Ok(());
    };
    assert!((sc2.exact && (sc2.min_len == 3u8)));
    let Some(sc3) = (try_build_suffix_check("[A-Z]+\"", false)) else {
        assert!(false);
        return Ok(());
    };
    assert!(!(sc3.exact));
    assert!(matches!(try_build_suffix_check("\\d{4}", false), None));
    let Some(sc4) = (try_build_suffix_check("\\d{4}", true)) else {
        assert!(false);
        return Ok(());
    };
    assert!(sc4.exact);
    assert!(matches!(
        build_sk_teddy(&(vec![text("sherlock"), text("holmes"), text("watson")])),
        Some(_)
    ));
    assert!(matches!(
        build_sk_teddy(&(vec![text("sssssss"), text("a")])),
        None
    ));
    assert!(
        ((whole_out(
            "as ash a\u{017f} a\u{017f}h\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-i".to_owned(),
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "as|ash".to_owned()
                ])
            ))?)
        ))? == "as\nash\na\u{017f}\na\u{017f}h\n")
    );
    assert!(
        ((whole_out(
            "x\u{017f}herloc\u{212a}x \u{017f}herloc\u{212a} \u{212a}elvin\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-i".to_owned(),
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "sherlock|kelvin|holmes".to_owned()
                ])
            ))?)
        ))? == "\u{017f}herloc\u{212a}\n\u{212a}elvin\n")
    );
    assert!(
        (((inner_req_alts("\"msg\":\"[^\"]*(?:failed|timeout|error)[^\"]*\""))?).len() == 3usize)
    );
    assert!((((inner_req_alts("foo(?:bar|baz)?"))?).len() == 0usize));
    assert!((((inner_req_alts("foo(?:bar|baz){0,1}"))?).len() == 0usize));
    assert!(matches!((rx_parse_runtime("foo(?:bar|baz){,2}")), Err(_)));
    assert!((((inner_req_alts("foo(?:bar|baz){0,2}"))?).len() == 0usize));
    assert!((q_scan_flags("foo(?:bar|baz)") == 0u8));
    assert!(((q_scan_flags("foo|bar") & 1u8) != 0u8));
    assert!(((q_scan_flags("(?i)foo") & 2u8) != 0u8));
    assert!(
        ((whole_out(
            "foo bar foo\nfoo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "-m1".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "foo\nfoo\n")
    );
    assert!(
        ((whole_out(
            "miss\nfoo bar foo\nfoo\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-n".to_owned(),
                    "-o".to_owned(),
                    "-m1".to_owned(),
                    "foo".to_owned()
                ])
            ))?)
        ))? == "2:foo\n2:foo\n")
    );
    let Some(spd) = (best_small_pair(
        &(vec![text("\"level\":\"error\""), text("\"level\":\"warn\"")]),
        14usize,
        false,
        2usize,
        true,
    )) else {
        assert!(false);
        return Ok(());
    };
    assert!(((spd.a0 != spd.a1) || (spd.b0 != spd.b1)));
    Ok(())
}

// apps/bgrep/matching_tests.blood:2593
/// bgrep-w6 r2: suffix check range/stacked-quant, nested/POSIX class scan, spaced bounds, and stacked-repeat pike spans
#[test]
fn test_matching_tests_2593() -> Result<(), TestError> {
    assert!(matches!(try_build_suffix_check("[--a]", false), None));
    assert!(matches!(try_build_suffix_check("[--z]", false), None));
    assert!(matches!(try_build_suffix_check("[!--]", false), None));
    assert!(matches!(try_build_suffix_check("[&-&]", false), None));
    assert!(matches!(try_build_suffix_check("[~-~]", false), None));
    assert!(matches!(try_build_suffix_check("[0-9]{2}*", false), None));
    assert!(matches!(try_build_suffix_check("[0-9]+*", false), None));
    assert!(matches!(try_build_suffix_check("c{2}{0}", false), None));
    assert!(matches!(try_build_suffix_check("[0-9]{2}+Z", false), None));
    assert!(matches!(try_build_suffix_check("[0-9]{ 0,1}", false), None));
    assert!(matches!(try_build_suffix_check("[0-9]{2}??", false), None));
    assert!(
        ((whole_out(
            "ab0\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "ab[--a]".to_owned()])))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "ab-\naba\nab0\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "ab[--a]".to_owned()])))?)
        ))? == "ab-\naba\n")
    );
    assert!(
        ((whole_out(
            "ab\"\nab-\nab!\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "ab[!--]".to_owned()])))?)
        ))? == "ab!\n")
    );
    assert!(
        ((whole_out(
            "fooa\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "foo[--z]".to_owned()])))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            "foo-\nfooz\nfooa\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "foo[--z]".to_owned()])))?)
        ))? == "foo-\nfooz\n")
    );
    assert!(
        ((whole_out(
            "ab\nabx\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "ab[0-9]{2}*".to_owned()])))?)
        ))? == "ab\nabx\n")
    );
    assert!(
        ((whole_out(
            "ab\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "ab[0-9]+*".to_owned()])))?)
        ))? == "ab\n")
    );
    assert!(
        ((whole_out(
            "ab\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "abc{2}{0}".to_owned()])))?)
        ))? == "ab\n")
    );
    assert!(
        ((whole_out(
            "foo12Z\nfoo123Z\nfoo1234Z\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "foo[0-9]{2}+Z".to_owned()])))?)
        ))? == "foo12Z\nfoo1234Z\n")
    );
    assert!(
        ((whole_out(
            "ab\nab5\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "ab[0-9]{ 0,1}".to_owned()])))?)
        ))? == "ab\nab5\n")
    );
    assert!(((q_scan_flags(".*ab[[:digit:](](?:foo|bar)|.*abQ") & 1u8) != 0u8));
    assert!((q_scan_flags("ab[[:digit:]") == 3u8));
    assert!((((inner_req_alts("ab[](?:foo|bar)]"))?).len() == 0usize));
    assert!((((inner_req_alts("ab[^](?:foo|bar)]"))?).len() == 0usize));
    assert!((((inner_req_alts("ab[[:digit:](?:foo|bar)]"))?).len() == 0usize));
    assert!((((inner_req_alts("ab[[a-z](?:foo|bar)]"))?).len() == 0usize));
    assert!((((inner_req_alts("ab(?:[[:digit:])]x|(?:foo|bar))"))?).len() == 0usize));
    assert!((((inner_req_alts("foo[[:alpha:](bar|baz)]"))?).len() == 0usize));
    assert!((((inner_req_alts("ab[[:digit:]](?:foo|bar)"))?).len() == 2usize));
    assert!((((inner_req_alts("ab(?:foo|bar){ 0,1}z"))?).len() == 0usize));
    assert!((((inner_req_alts("ab(?:foo|bar){\u{00a0}0,1}z"))?).len() == 0usize));
    assert!((((inner_req_alts("ab(?:foo|bar)+*z"))?).len() == 0usize));
    assert!((((inner_req_alts("ab(?:foo|bar){2}{0}z"))?).len() == 0usize));
    assert!((((inner_req_alts("ab(?:foo|bar){2}+z"))?).len() == 4usize));
    assert!((((inner_req_alts("ab(?:foo|bar)+??z"))?).len() == 0usize));
    let mut abx64: Bytes = Vec::<u8>::new();
    let mut abr64: Bytes = Vec::<u8>::new();
    let mut ab064: Bytes = Vec::<u8>::new();
    let mut foo064: Bytes = Vec::<u8>::new();
    let mut foo65: Bytes = Vec::<u8>::new();
    for _ in 0usize..64usize {
        (abx64).extend_from_slice(("abx\n").as_bytes());
        (abr64).extend_from_slice(("ab]\n").as_bytes());
        (ab064).extend_from_slice(("ab0\n").as_bytes());
        (foo064).extend_from_slice(("foo0\n").as_bytes());
        (foo65).extend_from_slice(("foo\n").as_bytes());
    }
    (foo65).extend_from_slice(("foo\n").as_bytes());
    let mut px: String = (utf8(&(abx64)))?;
    let mut pr: String = (utf8(&(abr64)))?;
    let mut p0: String = (utf8(&(ab064)))?;
    let mut pf0: String = (utf8(&(foo064)))?;
    let mut pf65: String = (utf8(&(foo65)))?;
    assert!(
        ((whole_out(
            &(format!("{}abf\n", px)),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "ab[](?:foo|bar)]".to_owned()
                ])
            ))?)
        ))? == "abf\n")
    );
    assert!(
        ((whole_out(
            &(format!("{}abx\n", pr)),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "ab[^](?:foo|bar)]".to_owned()
                ])
            ))?)
        ))? == "abx\n")
    );
    assert!(
        ((whole_out(
            &(format!("{}ab1\n", px)),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "ab[[:digit:](?:foo|bar)]".to_owned()
                ])
            ))?)
        ))? == "ab1\n")
    );
    assert!(
        ((whole_out(
            &(format!("{}aba\n", p0)),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "ab[[a-z](?:foo|bar)]".to_owned()
                ])
            ))?)
        ))? == "aba\n")
    );
    assert!(
        ((whole_out(
            &(format!("{}ab1x\n", px)),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "ab(?:[[:digit:])]x|(?:foo|bar))".to_owned()
                ])
            ))?)
        ))? == "ab1x\n")
    );
    assert!(
        ((whole_out(
            &(format!("{}fooa\n", pf0)),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "foo[[:alpha:](bar|baz)]".to_owned()
                ])
            ))?)
        ))? == "fooa\n")
    );
    assert!(
        ((whole_out(
            &(format!("{}abz\n", px)),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "ab(?:foo|bar){ 0,1}z".to_owned()
                ])
            ))?)
        ))? == "abz\n")
    );
    assert!(
        ((whole_out(
            &(format!("{}abz\n", px)),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "ab(?:foo|bar){\u{00a0}0,1}z".to_owned()
                ])
            ))?)
        ))? == "abz\n")
    );
    assert!(
        ((whole_out(
            &(format!("{}abz\n", px)),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "ab(?:foo|bar)+*z".to_owned()
                ])
            ))?)
        ))? == "abz\n")
    );
    assert!(
        ((whole_out(
            &(format!("{}abz\n", px)),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "ab(?:foo|bar){2}{0}z".to_owned()
                ])
            ))?)
        ))? == "abz\n")
    );
    assert!(
        ((whole_out(
            &(pf65),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "foo(?:bar|baz){ 0,1}".to_owned()
                ])
            ))?)
        ))? == pf65)
    );
    assert!(pattern_needs_pike_spans("a+b?[ac]{2}+"));
    assert!(pattern_needs_pike_spans("c+a{2}+a{3}+"));
    assert!(pattern_needs_pike_spans("a++"));
    assert!(pattern_needs_pike_spans("a{2}{0}"));
    assert!(
        ((whole_out(
            "aaccc\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "a+b?[ac]{2}+".to_owned()
                ])
            ))?)
        ))? == "aacc\n")
    );
    assert!(
        ((whole_out(
            "caaaaaaaaaa\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "c+a{2}+a{3}+".to_owned()
                ])
            ))?)
        ))? == "caaaaaaaaa\n")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:2668
/// bgrep: adaptive multi-hint alt_req_plan switch and trial revert
#[test]
fn test_matching_tests_2668() -> Result<(), TestError> {
    let mut buf: Bytes = Vec::<u8>::with_capacity(((220usize * 32usize) + 32usize));
    for i in 0usize..220usize {
        if ((i % 2usize) == 1usize) {
            if ((i % 10usize) == 3usize) {
                (buf).extend_from_slice(("svc-20 host=node-01 ms=850\n").as_bytes());
            } else {
                (buf).extend_from_slice(("svc-20 host=node-01 ms=100\n").as_bytes());
            };
        } else if ((((i == 0usize) || (i == 126usize)) || (i == 128usize)) || (i == 200usize)) {
            (buf).extend_from_slice(("svc-01 host=node-01 ms=850\n").as_bytes());
        } else {
            (buf).extend_from_slice(("svc-01 host=node-01 ms=100\n").as_bytes());
        };
    }
    (buf).extend_from_slice(("svc-15 host=node-01 ms=999").as_bytes());
    let mut data: String = (utf8(&(buf)))?;
    let mut pat_a: String = "svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}".to_owned();
    assert!(
        ((whole_out(
            &(data),
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), (pat_a).to_owned()])))?)
        ))? == "svc-01 host=node-01 ms=850\nsvc-01 host=node-01 ms=850\nsvc-01 host=node-01 ms=850\nsvc-01 host=node-01 ms=850\nsvc-15 host=node-01 ms=999\n")
    );
    assert!(
        ((whole_out(
            &(data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-c".to_owned(),
                    (pat_a).to_owned()
                ])
            ))?)
        ))? == "5\n")
    );
    assert!(
        ((whole_out(
            &(data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-n".to_owned(),
                    (pat_a).to_owned()
                ])
            ))?)
        ))? == "1:svc-01 host=node-01 ms=850\n127:svc-01 host=node-01 ms=850\n129:svc-01 host=node-01 ms=850\n201:svc-01 host=node-01 ms=850\n221:svc-15 host=node-01 ms=999\n")
    );
    assert!(
        ((whole_out(
            &(data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-m".to_owned(),
                    "3".to_owned(),
                    (pat_a).to_owned()
                ])
            ))?)
        ))? == "svc-01 host=node-01 ms=850\nsvc-01 host=node-01 ms=850\nsvc-01 host=node-01 ms=850\n")
    );
    assert!(
        ((whole_out(
            &(data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    (pat_a).to_owned()
                ])
            ))?)
        ))? == "svc-01 host=node-01 ms=850\nsvc-01 host=node-01 ms=850\nsvc-01 host=node-01 ms=850\nsvc-01 host=node-01 ms=850\nsvc-15 host=node-01 ms=999\n")
    );
    assert!(
        ((whole_out(
            &(data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-c".to_owned(),
                    "-v".to_owned(),
                    (pat_a).to_owned()
                ])
            ))?)
        ))? == "216\n")
    );
    let mut pat_b: String = "svc-(0[0-9]|1[0-5]).*host=node-[01]".to_owned();
    assert!(
        ((whole_out(
            &(data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-c".to_owned(),
                    (pat_b).to_owned()
                ])
            ))?)
        ))? == "111\n")
    );
    let mut b_n: String = (whole_out(
        &(data),
        &((argv_opts(
            &([
                "-I".to_owned(),
                "-N".to_owned(),
                "-n".to_owned(),
                (pat_b).to_owned(),
            ]),
        ))?),
    ))?;
    assert!((b_n).contains("127:svc-01 host=node-01 ms=850\n"));
    assert!(!((b_n).contains("128:")));
    assert!((b_n).contains("129:svc-01 host=node-01 ms=850\n"));
    assert!((b_n).contains("191:svc-01 host=node-01 ms=100\n"));
    assert!(!((b_n).contains("192:")));
    assert!((b_n).contains("193:svc-01 host=node-01 ms=100\n"));
    assert!((b_n).contains("221:svc-15 host=node-01 ms=999\n"));
    let mut pat_opt: String = "svc-(0[0-9]|1[0-5]).*ms=[89]?".to_owned();
    assert!(
        ((whole_out(
            &(data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-c".to_owned(),
                    (pat_opt).to_owned()
                ])
            ))?)
        ))? == "111\n")
    );
    let mut opt_n: String = (whole_out(
        &(data),
        &((argv_opts(
            &([
                "-I".to_owned(),
                "-N".to_owned(),
                "-n".to_owned(),
                (pat_opt).to_owned(),
            ]),
        ))?),
    ))?;
    assert!((opt_n).contains("1:svc-01 host=node-01 ms=850\n"));
    assert!((opt_n).contains("221:svc-15 host=node-01 ms=999\n"));
    let mut pat_fold: String = "svc-(0[0-9]|1[0-5]).*(?i:ms)=[89]".to_owned();
    assert!(
        ((whole_out(
            "svc-01 m\u{017f}=8\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), pat_fold.to_owned()])))?)
        ))? == "svc-01 m\u{017f}=8\n")
    );
    let mut want_a: Vec<String> = (inner_req_alts(&(pat_a)))?;
    assert!(((((want_a).len() == 2usize) && ((want_a)[0] == "ms=8")) && ((want_a)[1] == "ms=9")));
    let mut eng_a: Engine =
        (Engine_new(&((argv_opts(&(["-I".to_owned(), "-N".to_owned(), (pat_a).to_owned()])))?)))?;
    match eng_a.clone() {
        Engine::Regex {
            alt_req_plan: alt_req_plan,
            ..
        } => {
            let Some(ap) = (alt_req_plan.clone()) else {
                assert!(false);
                return Ok(());
            };
            assert!(((ap.needles).len() == 2usize));
            assert!(std_bytes_eq(&(((ap.needles)[0]).as_slice()), b"ms=8"));
            assert!(std_bytes_eq(&(((ap.needles)[1]).as_slice()), b"ms=9"));
        }
        _ => {
            assert!(false)
        }
    };
    let mut first_set: Vec<String> = vec!["svc-0".to_owned(), "svc-1".to_owned()];
    let mut second_set: Vec<String> = vec!["ms=8".to_owned(), "ms=9".to_owned()];
    let mut cand_sets: Vec<Vec<String>> = vec![first_set.clone(), second_set.clone()];
    let mut req_hints: Vec<Vec<u8>> = vec![text("svc-")];
    let mut picked: Option<AltPlan> = pick_alt_req_plan(&(cand_sets), &(req_hints));
    let Some(picked_ap) = (picked.clone()) else {
        assert!(false);
        return Ok(());
    };
    assert!(((picked_ap.needles).len() == 2usize));
    assert!(std_bytes_eq(
        &(((picked_ap.needles)[0]).as_slice()),
        b"ms=8"
    ));
    assert!(std_bytes_eq(
        &(((picked_ap.needles)[1]).as_slice()),
        b"ms=9"
    ));
    Ok(())
}

// apps/bgrep/matching_tests.blood:2744
/// bgrep: adaptive trial EOF, committed handoff past 32 KiB, and long-line anchor window
#[test]
fn test_matching_tests_2744() -> Result<(), TestError> {
    let mut pat_a: String = "svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}".to_owned();
    let mut eof_buf: Bytes = Vec::<u8>::with_capacity((80usize * 27usize));
    for _i in 0usize..80usize {
        (eof_buf).extend_from_slice(("svc-01 host=node-01 ms=100\n").as_bytes());
    }
    let mut eof_data: String = (utf8(&(eof_buf)))?;
    assert!(
        ((whole_out(
            &(eof_data),
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), (pat_a).to_owned()])))?)
        ))? == "")
    );
    let mut handoff_buf: Bytes = Vec::<u8>::with_capacity((1500usize * 27usize));
    for i in 0usize..1500usize {
        if (i == 1451usize) {
            (handoff_buf).extend_from_slice(("svc-20 host=node-01 ms=850\n").as_bytes());
        } else if (((i == 10usize) || (i == 1450usize)) || (i == 1452usize)) {
            (handoff_buf).extend_from_slice(("svc-01 host=node-01 ms=850\n").as_bytes());
        } else {
            (handoff_buf).extend_from_slice(("svc-01 host=node-01 ms=100\n").as_bytes());
        };
    }
    let mut handoff_data: String = (utf8(&(handoff_buf)))?;
    assert!(
        ((whole_out(
            &(handoff_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-n".to_owned(),
                    (pat_a).to_owned()
                ])
            ))?)
        ))? == "11:svc-01 host=node-01 ms=850\n1451:svc-01 host=node-01 ms=850\n1453:svc-01 host=node-01 ms=850\n")
    );
    assert!(
        ((whole_out(
            &(handoff_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-c".to_owned(),
                    (pat_a).to_owned()
                ])
            ))?)
        ))? == "3\n")
    );
    let mut long_buf: Bytes =
        Vec::<u8>::with_capacity((((64usize * 7usize) + 1024usize) + 11usize));
    for _i in 0usize..64usize {
        (long_buf).extend_from_slice(("aafooa\n").as_bytes());
    }
    for _i in 0usize..1024usize {
        (long_buf).push(120u8);
    }
    (long_buf).extend_from_slice(("aafooaaz8x\n").as_bytes());
    let mut long_data: String = (utf8(&(long_buf)))?;
    let mut expected_long_buf: Bytes = Vec::<u8>::with_capacity((1024usize + 11usize));
    for _i in 0usize..1024usize {
        (expected_long_buf).push(120u8);
    }
    (expected_long_buf).extend_from_slice(("aafooaaz8x\n").as_bytes());
    let mut expected_long_line: String = (utf8(&(expected_long_buf)))?;
    assert!(
        ((whole_out(
            &((long_data).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "--no-unicode".to_owned(),
                    "(aa|bb)fooa{1}+z[89]x".to_owned()
                ])
            ))?)
        ))? == (expected_long_line).to_owned())
    );
    assert!(
        ((whole_out(
            &((long_data).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "aafooa{1}+z[89]x".to_owned()
                ])
            ))?)
        ))? == (expected_long_line).to_owned())
    );
    assert!(
        ((whole_out(
            &((long_data).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "--no-unicode".to_owned(),
                    "aafooa{1}+z[89]x".to_owned()
                ])
            ))?)
        ))? == (expected_long_line).to_owned())
    );
    assert!(
        ((whole_out(
            &((long_data).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "aafooa{1}+z[89]x".to_owned()
                ])
            ))?)
        ))? == "aafooaaz8x\n")
    );
    let mut handoff_long_buf: Bytes = Vec::<u8>::with_capacity(
        (((((64usize * 7usize) + (850usize * 41usize)) + 4usize) + 1024usize) + 11usize),
    );
    for _i in 0usize..64usize {
        (handoff_long_buf).extend_from_slice(("aafooa\n").as_bytes());
    }
    for _i in 0usize..850usize {
        (handoff_long_buf)
            .extend_from_slice(("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n").as_bytes());
    }
    (handoff_long_buf).extend_from_slice(("z8x\n").as_bytes());
    for _i in 0usize..1024usize {
        (handoff_long_buf).push(120u8);
    }
    (handoff_long_buf).extend_from_slice(("aafooaaz8x\n").as_bytes());
    let mut handoff_long: String = (utf8(&(handoff_long_buf)))?;
    assert!(
        ((whole_out(
            &((handoff_long).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "--no-unicode".to_owned(),
                    "(aa|bb)fooa{1}+z[89]x".to_owned()
                ])
            ))?)
        ))? == (expected_long_line).to_owned())
    );
    assert!(
        ((whole_out(
            &(long_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "aafooa{1}+?z[89]x".to_owned()
                ])
            ))?)
        ))? == expected_long_line)
    );
    match (Engine_new(&((argv_opts(&(["aafooa{1,2}z[89]x".to_owned()])))?)))? {
        Engine::Regex {
            hints: hints,
            alt_req_plan: alt_req_plan,
            anchor: anchor,
            ..
        } => {
            assert!(
                (((hints).len() == 1usize)
                    && std_bytes_eq(&(((hints)[0usize]).as_slice()), b"aafooa"))
            );
            assert!(matches!(alt_req_plan, Some(_)));
            let Some(aw) = (anchor.clone()) else {
                assert!(false);
                return Ok(());
            };
            assert!(std_bytes_eq(&((aw.lit).as_slice()), b"aafooa"));
        }
        _ => {
            assert!(false)
        }
    };
    match (Engine_new(&((argv_opts(&(["(aa|bb)fooa{1,2}z[89]x".to_owned()])))?)))? {
        Engine::Regex {
            hints: hints,
            alt_req_plan: alt_req_plan,
            anchor: anchor,
            ..
        } => {
            assert!(((hints).len() == 2usize));
            assert!(matches!(alt_req_plan, Some(_)));
            let Some(aw) = (anchor.clone()) else {
                assert!(false);
                return Ok(());
            };
            assert!(std_bytes_eq(&((aw.lit).as_slice()), b"fooa"));
        }
        _ => {
            assert!(false)
        }
    };
    assert!(
        ((whole_out(
            &(long_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "aafooa{1,2}z[89]x".to_owned()
                ])
            ))?)
        ))? == expected_long_line)
    );
    assert!(
        ((whole_out(
            &(long_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "aafooa{1,2}z[89]x".to_owned()
                ])
            ))?)
        ))? == "aafooaaz8x\n")
    );
    assert!(
        ((whole_out(
            &(long_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "(aa|bb)fooa{1,2}z[89]x".to_owned()
                ])
            ))?)
        ))? == expected_long_line)
    );
    assert!(
        ((whole_out(
            &(long_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "(aa|bb)fooa{1,2}z[89]x".to_owned()
                ])
            ))?)
        ))? == "aafooaaz8x\n")
    );
    assert!(
        ((whole_out(
            &(handoff_long),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "(aa|bb)fooa{1,2}z[89]x".to_owned()
                ])
            ))?)
        ))? == expected_long_line)
    );
    let mut miss_buf: Bytes =
        Vec::<u8>::with_capacity((((64usize * 7usize) + 1024usize) + 12usize));
    for _i in 0usize..64usize {
        (miss_buf).extend_from_slice(("aafooa\n").as_bytes());
    }
    for _i in 0usize..1024usize {
        (miss_buf).push(120u8);
    }
    (miss_buf).extend_from_slice(("aafooaaaz8x\n").as_bytes());
    let mut miss_data: String = (utf8(&(miss_buf)))?;
    assert!(
        ((whole_out(
            &(miss_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "aafooa{1,2}z[89]x".to_owned()
                ])
            ))?)
        ))? == "")
    );
    assert!(
        ((whole_out(
            &(miss_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "(aa|bb)fooa{1,2}z[89]x".to_owned()
                ])
            ))?)
        ))? == "")
    );
    let mut hex_buf: Bytes = Vec::<u8>::with_capacity((((64usize * 7usize) + 1024usize) + 11usize));
    for _i in 0usize..64usize {
        (hex_buf).extend_from_slice(("aafooa\n").as_bytes());
    }
    for _i in 0usize..1024usize {
        (hex_buf).push(120u8);
    }
    (hex_buf).extend_from_slice(("aafooa-z8x\n").as_bytes());
    let mut hex_data: String = (utf8(&(hex_buf)))?;
    let mut hex_line_buf: Bytes = Vec::<u8>::with_capacity((1024usize + 11usize));
    for _i in 0usize..1024usize {
        (hex_line_buf).push(120u8);
    }
    (hex_line_buf).extend_from_slice(("aafooa-z8x\n").as_bytes());
    let mut hex_line: String = (utf8(&(hex_line_buf)))?;
    assert!(
        ((whole_out(
            &(hex_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "aafooa[^\\x80-\\xff]z[89]x".to_owned()
                ])
            ))?)
        ))? == hex_line)
    );
    assert!(
        ((whole_out(
            &(hex_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "aafooa[^\\x80-\\xff]z[89]x".to_owned()
                ])
            ))?)
        ))? == "aafooa-z8x\n")
    );
    let mut nest_buf: Bytes =
        Vec::<u8>::with_capacity((((64usize * 7usize) + 1024usize) + 13usize));
    for _i in 0usize..64usize {
        (nest_buf).extend_from_slice(("aaQfoo\n").as_bytes());
    }
    for _i in 0usize..1024usize {
        (nest_buf).push(32u8);
    }
    (nest_buf).extend_from_slice(("aaQfooa>0z8x\n").as_bytes());
    let mut nest_data: String = (utf8(&(nest_buf)))?;
    let mut nest_line_buf: Bytes = Vec::<u8>::with_capacity((1024usize + 13usize));
    for _i in 0usize..1024usize {
        (nest_line_buf).push(32u8);
    }
    (nest_line_buf).extend_from_slice(("aaQfooa>0z8x\n").as_bytes());
    let mut nest_line: String = (utf8(&(nest_line_buf)))?;
    assert!(
        ((whole_out(
            &(nest_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "aaQfoo([[a])(?P<]>)[0-9]z[89]x".to_owned()
                ])
            ))?)
        ))? == nest_line)
    );
    assert!(
        ((whole_out(
            &(nest_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "aaQfoo([[a])(?P<]>)[0-9]z[89]x".to_owned()
                ])
            ))?)
        ))? == "aaQfooa>0z8x\n")
    );
    assert!(
        ((whole_out(
            &(nest_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "(aa|bb)Qfoo([[a])(?P<]>)[0-9]z[89]x".to_owned()
                ])
            ))?)
        ))? == nest_line)
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:2866
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct AdaptiveSpySink {
    pub tail_calls: usize,
    pub line_calls: usize,
}

// apps/bgrep/matching_tests.blood:2871
pub fn AdaptiveSpySink_on_span(
    mut _s: &mut AdaptiveSpySink,
    mut _data: &[u8],
    mut _at: usize,
    mut _end: usize,
    mut _spans: bool,
    mut _limit: Option<usize>,
) -> usize {
    0usize
}

// apps/bgrep/matching_tests.blood:2872
pub fn AdaptiveSpySink_on_empty(
    mut _s: &mut AdaptiveSpySink,
    mut _data: &[u8],
    mut _spans: bool,
    mut _byte_mode: bool,
    mut _limit: Option<usize>,
) -> () {
}

// apps/bgrep/matching_tests.blood:2873
pub fn AdaptiveSpySink_on_regex_line(
    mut s: &mut AdaptiveSpySink,
    mut _data: &[u8],
    mut _start: usize,
    mut _line_end: usize,
    mut _m: &rx_Matcher,
    mut _ascii_m: &Option<rx_Matcher>,
    mut _anchor: &Option<AnchorWindow>,
    mut _flags: MatchFlags,
    mut _limit: Option<usize>,
) -> bool {
    (*s).line_calls += 1usize;
    false
}

// apps/bgrep/matching_tests.blood:2877
pub fn AdaptiveSpySink_on_regex_tail(
    mut s: &mut AdaptiveSpySink,
    mut _data: &[u8],
    mut _from: usize,
    mut _p: usize,
    mut _line_end: usize,
    mut _m: &rx_Matcher,
    mut _ascii_m: &Option<rx_Matcher>,
    mut _flags: MatchFlags,
    mut _limit: Option<usize>,
) -> bool {
    (*s).tail_calls += 1usize;
    false
}

// apps/bgrep/matching_tests.blood:2883
/// bgrep: adaptive unplanned hints, tail_ok false, ratio win, plain -v, and pick_alt_req_plan tie-breakers
#[test]
fn test_matching_tests_2883() -> Result<(), TestError> {
    let mut pat_a: String = "svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}".to_owned();
    let mut pat_ab: String = "(?:a|b).*ms=[89]".to_owned();
    match (Engine_new(&((argv_opts(&(["-I".to_owned(), "-N".to_owned(), (pat_ab).to_owned()])))?)))?
    {
        Engine::Regex {
            hint_plan: hint_plan,
            alt_req_plan: alt_req_plan,
            ..
        } => {
            match hint_plan.clone() {
                None => (),
                Some(hp) => {
                    assert!(hp.each)
                }
            };
            let Some(ap) = (alt_req_plan.clone()) else {
                assert!(false);
                return Ok(());
            };
            assert!(!(ap.each));
        }
        _ => {
            assert!(false)
        }
    };
    let mut ab_buf: Bytes = Vec::<u8>::with_capacity((201usize * 22usize));
    for i in 0usize..200usize {
        let mut line: String = "a host=node-01 ms=100\n".to_owned();
        if ((i % 2usize) == 1usize) {
            line = "b host=node-01 ms=100\n".to_owned();
        };
        if (((((i == 0usize) || (i == 63usize)) || (i == 64usize)) || (i == 150usize))
            || (i == 199usize))
        {
            if ((i % 2usize) == 0usize) {
                line = "a host=node-01 ms=850\n".to_owned();
            } else {
                line = "b host=node-01 ms=850\n".to_owned();
            };
        };
        (ab_buf).extend_from_slice((line).as_bytes());
    }
    (ab_buf).extend_from_slice(("b host=node-01 ms=999").as_bytes());
    let mut ab_data: String = (utf8(&(ab_buf)))?;
    assert!(
        ((whole_out(
            &(ab_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-n".to_owned(),
                    pat_ab.to_owned()
                ])
            ))?)
        ))? == "1:a host=node-01 ms=850\n64:b host=node-01 ms=850\n65:a host=node-01 ms=850\n151:a host=node-01 ms=850\n200:b host=node-01 ms=850\n201:b host=node-01 ms=999\n")
    );
    let mut pat_rev: String = "(?:a|b).*host=node-[01]".to_owned();
    match (Engine_new(
        &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), (pat_rev).to_owned()])))?),
    ))? {
        Engine::Regex {
            hint_plan: hint_plan,
            alt_req_plan: alt_req_plan,
            ..
        } => {
            match hint_plan.clone() {
                None => (),
                Some(hp) => {
                    assert!(hp.each)
                }
            };
            let Some(ap) = (alt_req_plan.clone()) else {
                assert!(false);
                return Ok(());
            };
            assert!(!(ap.each));
        }
        _ => {
            assert!(false)
        }
    };
    let mut rev_buf: Bytes = Vec::<u8>::with_capacity((201usize * 22usize));
    let mut rev_exp: Bytes = Vec::<u8>::with_capacity((201usize * 22usize));
    let mut rev_num: usize = 1usize;
    for i in 0usize..200usize {
        let mut line: String = "a host=node-01 ms=100\n".to_owned();
        if ((i % 2usize) == 1usize) {
            line = "b host=node-01 ms=100\n".to_owned();
        };
        (rev_buf).extend_from_slice((line).as_bytes());
        (rev_exp).extend_from_slice((format!("{}:", rev_num)).as_bytes());
        (rev_exp).extend_from_slice((line).as_bytes());
        rev_num += 1usize;
    }
    (rev_buf).extend_from_slice(("b host=node-01 ms=999").as_bytes());
    (rev_exp).extend_from_slice((format!("{}:b host=node-01 ms=999\n", rev_num)).as_bytes());
    let mut rev_data: String = (utf8(&(rev_buf)))?;
    let mut rev_want: String = (utf8(&(rev_exp)))?;
    assert!(
        ((whole_out(
            &(rev_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-n".to_owned(),
                    pat_rev.to_owned()
                ])
            ))?)
        ))? == rev_want)
    );
    let mut pat_anc: String = "^(svc-0|svc-1).*ms=[89]".to_owned();
    match (Engine_new(
        &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), (pat_anc).to_owned()])))?),
    ))? {
        Engine::Regex {
            slice: slice,
            alt_req_plan: alt_req_plan,
            ..
        } => {
            assert!(!(matches!(slice, LineSlice::Tail)));
            assert!(matches!(alt_req_plan, Some(_)));
        }
        _ => {
            assert!(false)
        }
    };
    let mut anc_buf: Bytes = Vec::<u8>::with_capacity((161usize * 26usize));
    for i in 0usize..160usize {
        if (((i == 10usize) || (i == 64usize)) || (i == 141usize)) {
            (anc_buf).extend_from_slice(("x svc-0 ms=850\n").as_bytes());
        } else if (i == 65usize) {
            (anc_buf).extend_from_slice(("svc-1 host=node-01 ms=850\n").as_bytes());
        } else if (((i == 0usize) || (i == 63usize)) || (i == 140usize)) {
            (anc_buf).extend_from_slice(("svc-0 host=node-01 ms=850\n").as_bytes());
        } else {
            (anc_buf).extend_from_slice(("svc-0 host=node-01 ms=100\n").as_bytes());
        };
    }
    (anc_buf).extend_from_slice(("svc-1 ms=900").as_bytes());
    let mut anc_data: String = (utf8(&(anc_buf)))?;
    assert!(
        ((whole_out(
            &(anc_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-n".to_owned(),
                    pat_anc.to_owned()
                ])
            ))?)
        ))? == "1:svc-0 host=node-01 ms=850\n64:svc-0 host=node-01 ms=850\n66:svc-1 host=node-01 ms=850\n141:svc-0 host=node-01 ms=850\n161:svc-1 ms=900\n")
    );
    let mut pat_w: String = "svc-(0[0-9]|1[0-5]).*ms=[89]".to_owned();
    match (Engine_new(
        &((argv_opts(
            &([
                "-I".to_owned(),
                "-N".to_owned(),
                "-w".to_owned(),
                (pat_w).to_owned(),
            ]),
        ))?),
    ))? {
        Engine::Regex {
            slice: slice,
            alt_req_plan: alt_req_plan,
            ..
        } => {
            assert!(!(matches!(slice, LineSlice::Tail)));
            assert!(matches!(alt_req_plan, Some(_)));
        }
        _ => {
            assert!(false)
        }
    };
    assert!(
        ((whole_out(
            "xsvc-01 ms=850\nsvc-01x ms=850\nsvc-01 ms=8\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-w".to_owned(),
                    "-n".to_owned(),
                    (pat_w).to_owned()
                ])
            ))?)
        ))? == "3:svc-01 ms=8\n")
    );
    let mut w_buf: Bytes = Vec::<u8>::with_capacity((161usize * 20usize));
    for i in 0usize..160usize {
        if (((i == 0usize) || (i == 63usize)) || (i == 140usize)) {
            (w_buf).extend_from_slice(("svc-01 ms=8\n").as_bytes());
        } else if (i == 65usize) {
            (w_buf).extend_from_slice(("svc-01 ms=9\n").as_bytes());
        } else if ((i == 10usize) || (i == 70usize)) {
            (w_buf).extend_from_slice(("xsvc-01 ms=850\n").as_bytes());
        } else if ((i == 11usize) || (i == 71usize)) {
            (w_buf).extend_from_slice(("svc-01x ms=850\n").as_bytes());
        } else {
            (w_buf).extend_from_slice(("svc-01 ms=100\n").as_bytes());
        };
    }
    (w_buf).extend_from_slice(("svc-01 ms=9").as_bytes());
    let mut w_data: String = (utf8(&(w_buf)))?;
    assert!(
        ((whole_out(
            &(w_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-w".to_owned(),
                    "-n".to_owned(),
                    pat_w.to_owned()
                ])
            ))?)
        ))? == "1:svc-01 ms=8\n64:svc-01 ms=8\n66:svc-01 ms=9\n141:svc-01 ms=8\n161:svc-01 ms=9\n")
    );
    let mut ratio_buf: Bytes = Vec::<u8>::with_capacity((211usize * 27usize));
    let mut ratio_v: Bytes = Vec::<u8>::with_capacity((211usize * 27usize));
    let mut ratio_num: usize = 1usize;
    for i in 0usize..210usize {
        let mut line: String = "svc-01 host=node-01 ms=100\n".to_owned();
        let mut matched: bool = false;
        if (i < 64usize) {
            if ((i == 0usize) || (i == 63usize)) {
                line = "svc-01 host=node-01 ms=850\n".to_owned();
                matched = true;
            };
        } else if (i < 192usize) {
            if ((i % 2usize) == 0usize) {
                if ((i == 64usize) || (i == 190usize)) {
                    line = "svc-01 host=node-01 ms=850\n".to_owned();
                    matched = true;
                } else {
                    line = "svc-20 host=node-01 ms=850\n".to_owned();
                };
            };
        } else {
            if (i == 195usize) {
                line = "svc-01 host=node-01 ms=850\n".to_owned();
                matched = true;
            } else if (i == 200usize) {
                line = "svc-20 host=node-01 ms=850\n".to_owned();
            };
        };
        (ratio_buf).extend_from_slice((line).as_bytes());
        if !(matched) {
            (ratio_v).extend_from_slice((format!("{}:", ratio_num)).as_bytes());
            (ratio_v).extend_from_slice((line).as_bytes());
        };
        ratio_num += 1usize;
    }
    (ratio_buf).extend_from_slice(("svc-15 host=node-01 ms=999").as_bytes());
    let mut ratio_data: String = (utf8(&(ratio_buf)))?;
    let mut ratio_v_want: String = (utf8(&(ratio_v)))?;
    assert!(
        ((whole_out(
            &((ratio_data).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-n".to_owned(),
                    (pat_a).to_owned()
                ])
            ))?)
        ))? == "1:svc-01 host=node-01 ms=850\n64:svc-01 host=node-01 ms=850\n65:svc-01 host=node-01 ms=850\n191:svc-01 host=node-01 ms=850\n196:svc-01 host=node-01 ms=850\n211:svc-15 host=node-01 ms=999\n")
    );
    assert!(
        ((whole_out(
            &((ratio_data).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-c".to_owned(),
                    (pat_a).to_owned()
                ])
            ))?)
        ))? == "6\n")
    );
    let mut eq_buf: Bytes = Vec::<u8>::with_capacity((145usize * 27usize));
    for _i in 0usize..80usize {
        (eq_buf).extend_from_slice(("svc-01 host=node-01 ms=100\n").as_bytes());
    }
    for _i in 0usize..64usize {
        (eq_buf).extend_from_slice(("svc-01 host=node-01 ms=850\n").as_bytes());
    }
    (eq_buf).extend_from_slice(("svc-01 host=node-01 ms=850").as_bytes());
    let mut eq_data: String = (utf8(&(eq_buf)))?;
    assert!(
        ((whole_out(
            &((eq_data).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-c".to_owned(),
                    (pat_a).to_owned()
                ])
            ))?)
        ))? == "65\n")
    );
    let mut eq_want_buf: Bytes = Vec::<u8>::with_capacity((65usize * 28usize));
    let mut eq_line: usize = 81usize;
    for _i in 0usize..65usize {
        (eq_want_buf)
            .extend_from_slice((format!("{}:svc-01 host=node-01 ms=850\n", eq_line)).as_bytes());
        eq_line += 1usize;
    }
    let mut eq_want: String = (utf8(&(eq_want_buf)))?;
    let mut eq_n: String = (whole_out(
        &((eq_data).to_owned()),
        &((argv_opts(
            &([
                "-I".to_owned(),
                "-N".to_owned(),
                "-n".to_owned(),
                (pat_a).to_owned(),
            ]),
        ))?),
    ))?;
    assert!((eq_n == eq_want));
    let mut lo_buf: Bytes = Vec::<u8>::with_capacity((144usize * 27usize));
    for _i in 0usize..79usize {
        (lo_buf).extend_from_slice(("svc-01 host=node-01 ms=100\n").as_bytes());
    }
    for _i in 0usize..64usize {
        (lo_buf).extend_from_slice(("svc-01 host=node-01 ms=850\n").as_bytes());
    }
    (lo_buf).extend_from_slice(("svc-01 host=node-01 ms=850").as_bytes());
    let mut lo_data: String = (utf8(&(lo_buf)))?;
    assert!(
        ((whole_out(
            &((lo_data).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-c".to_owned(),
                    (pat_a).to_owned()
                ])
            ))?)
        ))? == "65\n")
    );
    let mut lo_want_buf: Bytes = Vec::<u8>::with_capacity((65usize * 28usize));
    let mut lo_line: usize = 80usize;
    for _i in 0usize..65usize {
        (lo_want_buf)
            .extend_from_slice((format!("{}:svc-01 host=node-01 ms=850\n", lo_line)).as_bytes());
        lo_line += 1usize;
    }
    let mut lo_want: String = (utf8(&(lo_want_buf)))?;
    let mut lo_n: String = (whole_out(
        &((lo_data).to_owned()),
        &((argv_opts(
            &([
                "-I".to_owned(),
                "-N".to_owned(),
                "-n".to_owned(),
                (pat_a).to_owned(),
            ]),
        ))?),
    ))?;
    assert!((lo_n == lo_want));
    match (Engine_new(&((argv_opts(&(["-I".to_owned(), "-N".to_owned(), (pat_a).to_owned()])))?)))?
    {
        Engine::Regex {
            matcher: matcher,
            ascii_matcher: ascii_matcher,
            anchor: anchor,
            hints: hints,
            hint_plan: hint_plan,
            alt_req_plan: alt_req_plan,
            slice: slice,
            hint_fold: hint_fold,
            ..
        } => {
            assert!(matches!(slice, LineSlice::Tail));
            assert!(matches!(alt_req_plan, Some(_)));
            let mut eq_bytes: Vec<u8> = (eq_data).as_bytes().to_vec();
            let mut eq_spy: AdaptiveSpySink = AdaptiveSpySink {
                tail_calls: 0usize,
                line_calls: 0usize,
            };
            drive_regex_lines_adaptive(
                &((eq_bytes).as_slice()),
                &(matcher),
                &(ascii_matcher),
                &(anchor),
                &(hints),
                &(hint_plan),
                &(alt_req_plan),
                true,
                MatchFlags {
                    fold: hint_fold,
                    word: false,
                    spans: false,
                    pike_spans: false,
                    crlf: false,
                    ascii_fold: false,
                    anchor_hit: usize::MAX,
                },
                None,
                &mut (eq_spy),
            );
            assert!(((eq_spy.tail_calls == 64usize) && (eq_spy.line_calls == 65usize)));
        }
        _ => {
            assert!(false)
        }
    };
    match (Engine_new(&((argv_opts(&(["-I".to_owned(), "-N".to_owned(), (pat_a).to_owned()])))?)))?
    {
        Engine::Regex {
            matcher: matcher,
            ascii_matcher: ascii_matcher,
            anchor: anchor,
            hints: hints,
            hint_plan: hint_plan,
            alt_req_plan: alt_req_plan,
            hint_fold: hint_fold,
            ..
        } => {
            let mut lo_bytes: Vec<u8> = (lo_data).as_bytes().to_vec();
            let mut lo_spy: AdaptiveSpySink = AdaptiveSpySink {
                tail_calls: 0usize,
                line_calls: 0usize,
            };
            drive_regex_lines_adaptive(
                &((lo_bytes).as_slice()),
                &(matcher),
                &(ascii_matcher),
                &(anchor),
                &(hints),
                &(hint_plan),
                &(alt_req_plan),
                true,
                MatchFlags {
                    fold: hint_fold,
                    word: false,
                    spans: false,
                    pike_spans: false,
                    crlf: false,
                    ascii_fold: false,
                    anchor_hit: usize::MAX,
                },
                None,
                &mut (lo_spy),
            );
            assert!(((lo_spy.tail_calls == 65usize) && (lo_spy.line_calls == 64usize)));
        }
        _ => {
            assert!(false)
        }
    };
    assert!(
        ((whole_out(
            &(ratio_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-n".to_owned(),
                    "-v".to_owned(),
                    (pat_a).to_owned()
                ])
            ))?)
        ))? == ratio_v_want)
    );
    let mut rev2_buf: Bytes = Vec::<u8>::with_capacity((211usize * 27usize));
    let mut rev2_v: Bytes = Vec::<u8>::with_capacity((211usize * 27usize));
    let mut rev2_num: usize = 1usize;
    for i in 0usize..210usize {
        let mut line: String = "svc-01 host=node-01 ms=100\n".to_owned();
        let mut matched: bool = false;
        if (i < 64usize) {
            if ((i == 0usize) || (i == 63usize)) {
                line = "svc-01 host=node-01 ms=850\n".to_owned();
                matched = true;
            };
        } else if (i < 192usize) {
            if ((i % 2usize) == 0usize) {
                if ((i == 64usize) || (i == 190usize)) {
                    line = "svc-01 host=node-01 ms=850\n".to_owned();
                    matched = true;
                } else {
                    line = "svc-20 host=node-01 ms=850\n".to_owned();
                };
            } else {
                line = "svc-01 host=node-01 ms=850\n".to_owned();
                matched = true;
            };
        } else {
            if (i == 195usize) {
                line = "svc-01 host=node-01 ms=850\n".to_owned();
                matched = true;
            } else if (i == 200usize) {
                line = "svc-20 host=node-01 ms=850\n".to_owned();
            };
        };
        (rev2_buf).extend_from_slice((line).as_bytes());
        if !(matched) {
            (rev2_v).extend_from_slice((format!("{}:", rev2_num)).as_bytes());
            (rev2_v).extend_from_slice((line).as_bytes());
        };
        rev2_num += 1usize;
    }
    (rev2_buf).extend_from_slice(("svc-99 host=node-01 ms=999").as_bytes());
    (rev2_v).extend_from_slice((format!("{}:svc-99 host=node-01 ms=999\n", rev2_num)).as_bytes());
    let mut rev2_data: String = (utf8(&(rev2_buf)))?;
    let mut rev2_v_want: String = (utf8(&(rev2_v)))?;
    assert!(
        ((whole_out(
            &(rev2_data),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-n".to_owned(),
                    "-v".to_owned(),
                    (pat_a).to_owned()
                ])
            ))?)
        ))? == rev2_v_want)
    );
    let mut s_ms: Vec<String> = vec!["ms=8".to_owned(), "ms=9".to_owned()];
    let mut s_err: Vec<String> = vec!["err".to_owned(), "wrn".to_owned()];
    let mut h_ms: Vec<Vec<u8>> = vec![text("ms=8"), text("ms=9")];
    let mut eq_cands: Vec<Vec<String>> = vec![(s_ms).clone()];
    assert!(matches!(pick_alt_req_plan(&(eq_cands), &(h_ms)), None));
    let mut drop_cands: Vec<Vec<String>> = vec![(s_ms).clone(), s_err.clone()];
    let Some(ap_drop) = (pick_alt_req_plan(&(drop_cands), &(h_ms))) else {
        assert!(false);
        return Ok(());
    };
    assert!(((ap_drop.needles).len() == 2usize));
    assert!(
        (std_bytes_eq(&(((ap_drop.needles)[0]).as_slice()), b"err")
            && std_bytes_eq(&(((ap_drop.needles)[1]).as_slice()), b"wrn"))
    );
    let mut h_zzz: Vec<Vec<u8>> = vec![text("zzz")];
    let mut s_abc: Vec<String> = vec!["aaa".to_owned(), "bbb".to_owned(), "ccc".to_owned()];
    let mut s_ett: Vec<String> = vec!["eee".to_owned(), "ttt".to_owned()];
    let mut c32: Vec<Vec<String>> = vec![(s_abc).clone(), (s_ett).clone()];
    let Some(ap32) = (pick_alt_req_plan(&(c32), &(h_zzz))) else {
        assert!(false);
        return Ok(());
    };
    assert!(((ap32.needles).len() == 2usize));
    assert!(
        (std_bytes_eq(&(((ap32.needles)[0]).as_slice()), b"eee")
            && std_bytes_eq(&(((ap32.needles)[1]).as_slice()), b"ttt"))
    );
    let mut c23: Vec<Vec<String>> = vec![s_ett.clone(), s_abc.clone()];
    let Some(ap23) = (pick_alt_req_plan(&(c23), &(h_zzz))) else {
        assert!(false);
        return Ok(());
    };
    assert!(((ap23.needles).len() == 2usize));
    assert!(
        (std_bytes_eq(&(((ap23.needles)[0]).as_slice()), b"eee")
            && std_bytes_eq(&(((ap23.needles)[1]).as_slice()), b"ttt"))
    );
    let mut lq8: Vec<u8> = text("ms=8");
    let mut lq9: Vec<u8> = text("ms=9");
    let mut lee: Vec<u8> = text("ee");
    let mut ltt: Vec<u8> = text("tt");
    let (q8f, _q8s) = lit_min_freqs(&((lq8).as_slice()), false);
    let (q9f, _q9s) = lit_min_freqs(&((lq9).as_slice()), false);
    let (eef, _ees) = lit_min_freqs(&((lee).as_slice()), false);
    let (ttf, _tts) = lit_min_freqs(&((ltt).as_slice()), false);
    let mut w_ms: usize = if (q8f > q9f) { q8f } else { q9f };
    let mut w_et: usize = if (eef > ttf) { eef } else { ttf };
    assert!((w_ms < w_et));
    let mut s_ee: Vec<String> = vec!["ee".to_owned(), "tt".to_owned()];
    let mut frc: Vec<Vec<String>> = vec![(s_ms).clone(), (s_ee).clone()];
    let Some(ap_frc) = (pick_alt_req_plan(&(frc), &(h_zzz))) else {
        assert!(false);
        return Ok(());
    };
    assert!(((ap_frc.needles).len() == 2usize));
    assert!(
        (std_bytes_eq(&(((ap_frc.needles)[0]).as_slice()), b"ms=8")
            && std_bytes_eq(&(((ap_frc.needles)[1]).as_slice()), b"ms=9"))
    );
    let mut fcr: Vec<Vec<String>> = vec![s_ee.clone(), s_ms.clone()];
    let Some(ap_fcr) = (pick_alt_req_plan(&(fcr), &(h_zzz))) else {
        assert!(false);
        return Ok(());
    };
    assert!(((ap_fcr.needles).len() == 2usize));
    assert!(
        (std_bytes_eq(&(((ap_fcr.needles)[0]).as_slice()), b"ms=8")
            && std_bytes_eq(&(((ap_fcr.needles)[1]).as_slice()), b"ms=9"))
    );
    let mut each_plan: AltPlan = AltPlan_build(&(vec![text("a"), text("b")]), false);
    assert!(each_plan.each);
    let mut s_each: Vec<String> = vec!["a".to_owned(), "b".to_owned()];
    let mut each_only: Vec<Vec<String>> = vec![(s_each).clone()];
    assert!(matches!(pick_alt_req_plan(&(each_only), &(h_zzz)), None));
    let mut s3: Vec<String> = vec!["err".to_owned(), "wrn".to_owned(), "ftl".to_owned()];
    let mut each_after: Vec<Vec<String>> = vec![s3.clone(), s_each.clone()];
    let Some(ap_each) = (pick_alt_req_plan(&(each_after), &(h_zzz))) else {
        assert!(false);
        return Ok(());
    };
    assert!(((ap_each.needles).len() == 3usize));
    assert!(
        ((std_bytes_eq(&(((ap_each.needles)[0]).as_slice()), b"err")
            && std_bytes_eq(&(((ap_each.needles)[1]).as_slice()), b"wrn"))
            && std_bytes_eq(&(((ap_each.needles)[2]).as_slice()), b"ftl"))
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:3191
/// bgrep: AnchorWindow declines stacked quantifiers including trailing plus (b1923)
#[test]
fn test_matching_tests_3191() -> Result<(), TestError> {
    let mut rejected: &[String] = &([
        "aafooa{1}+z[89]x".to_owned(),
        "(aa|bb)fooa{1}+z[89]x".to_owned(),
        "aafooa{1,2}+z[89]x".to_owned(),
        "aafooa{0}+z[89]x".to_owned(),
        "aafooa{1}?+z[89]x".to_owned(),
        "aafooa{1}??z[89]x".to_owned(),
        "aafooa{1}*z[89]x".to_owned(),
        "aafooa{1}{2}z[89]x".to_owned(),
        "aafooa?+z[89]x".to_owned(),
        "aafooa*+z[89]x".to_owned(),
        "aafooa++z[89]x".to_owned(),
        "aafooa+?+z[89]x".to_owned(),
        "[a-z]{1}+NEEDLE".to_owned(),
        "(ab){1}+NEEDLE".to_owned(),
        "[xy]aafooa{1}+z[89]x".to_owned(),
        "aafooa{1}+?z[89]x".to_owned(),
        "aafooa[^\\x80-\\xff]z[89]x".to_owned(),
        "aafooa[\\d-a]z[89]x".to_owned(),
        "aafooa[a-[b]]z[89]x".to_owned(),
        "aafooa[a---b]z[89]x".to_owned(),
        "aafooa[0-[b]z[89]x".to_owned(),
        "aafooa[!-&&b]z[89]x".to_owned(),
        "aafooa[a-~~b]z[89]x".to_owned(),
        "aaQfoo([[a])(?P<]>)[0-9]z[89]x".to_owned(),
        "aafoo(?P<bad!>a)z[89]x".to_owned(),
        "aafoo(?P<>a)z[89]x".to_owned(),
    ]);
    for pat in (rejected).iter().cloned() {
        assert!(matches!(try_build_anchor_window(&(pat), false), None));
        assert!(matches!(try_build_anchor_window(&(pat), true), None));
    }
    for pat in ([
        "aafooa[0-Z]z[89]x".to_owned(),
        "aafooa[!-&]z[89]x".to_owned(),
        "aafooa[a-~]z[89]x".to_owned(),
    ])
    .iter()
    .cloned()
    {
        assert!(matches!(try_build_anchor_window(&(pat), false), Some(_)));
        assert!(matches!(try_build_anchor_window(&(pat), true), Some(_)));
    }
    let Some(aw_exact) = (try_build_anchor_window("aafooa{1}z[89]x", false)) else {
        assert!(false);
        return Ok(());
    };
    assert!(std_bytes_eq(&((aw_exact.lit).as_slice()), b"aafooaz"));
    let Some(aw_lazy) = (try_build_anchor_window("aafooa{1}?z[89]x", false)) else {
        assert!(false);
        return Ok(());
    };
    assert!(std_bytes_eq(&((aw_lazy.lit).as_slice()), b"aafooaz"));
    let Some(aw_rep) = (try_build_anchor_window("aafooa{2}z[89]x", false)) else {
        assert!(false);
        return Ok(());
    };
    assert!(std_bytes_eq(&((aw_rep.lit).as_slice()), b"aafooa"));
    assert!(matches!(
        try_build_anchor_window("aafooa+?z[89]x", false),
        Some(_)
    ));
    assert!(matches!(
        try_build_anchor_window("aafooa*?z[89]x", false),
        Some(_)
    ));
    assert!(matches!(
        try_build_anchor_window("aafooa??z[89]x", false),
        Some(_)
    ));
    assert!(matches!(
        try_build_anchor_window("(ab)+z[89]x", false),
        Some(_)
    ));
    let mut pad_buf: Bytes = Vec::<u8>::with_capacity(1040usize);
    for _i in 0usize..1024usize {
        (pad_buf).push(120u8);
    }
    (pad_buf).extend_from_slice(("aafooaaz8x\n").as_bytes());
    let mut line_aa: String = (utf8(&(pad_buf)))?;
    assert!(
        ((whole_out(
            &((line_aa).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "aafooa{1}+z[89]x".to_owned()
                ])
            ))?)
        ))? == (line_aa).to_owned())
    );
    assert!(
        ((whole_out(
            &((line_aa).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "--no-unicode".to_owned(),
                    "aafooa{1}+z[89]x".to_owned()
                ])
            ))?)
        ))? == (line_aa).to_owned())
    );
    assert!(
        ((whole_out(
            &((line_aa).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "aafooa{1}+z[89]x".to_owned()
                ])
            ))?)
        ))? == "aafooaaz8x\n")
    );
    assert!(
        ((whole_out(
            &((line_aa).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "(?:aa|bb)fooa{1}+z[89]x".to_owned()
                ])
            ))?)
        ))? == (line_aa).to_owned())
    );
    assert!(
        ((whole_out(
            &(line_aa),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "[xy]aafooa{1}+z[89]x".to_owned()
                ])
            ))?)
        ))? == line_aa)
    );
    assert!(
        ((whole_out(
            &(line_aa),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-o".to_owned(),
                    "[xy]aafooa{1}+z[89]x".to_owned()
                ])
            ))?)
        ))? == "xaafooaaz8x\n")
    );
    assert!(
        ((whole_out(
            &(line_aa),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "[xy]aafooa{1}+?z[89]x".to_owned()
                ])
            ))?)
        ))? == line_aa)
    );
    assert!(matches!(
        try_build_anchor_window("aafooa[\\x80-]z[89]x", false),
        Some(_)
    ));
    assert!(
        ((whole_out(
            &((line_aa).to_owned()),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "aafooa{1}?z[89]x".to_owned()
                ])
            ))?)
        ))? == "")
    );
    Ok(())
}

// apps/bgrep/matching_tests.blood:3257
pub fn assert_ascii_fast_engine(mut eng: &Engine) -> () {
    match (*eng).clone() {
        Engine::Regex {
            ascii_matcher: ascii_matcher,
            ..
        } => {
            let Some(am) = (ascii_matcher.clone()) else {
                assert!(false);
                return ();
            };
            assert!(
                ((!(rx_Matcher_uses_pike(&(am))) && am.fast) && rx_Matcher_has_flat_dfa(&(am)))
            );
        }
        _ => {
            assert!(false)
        }
    };
}

// apps/bgrep/matching_tests.blood:3267
/// bgrep: compile_ascii_matcher uses BudgetMode.Runtime across all branches (b1972)
#[test]
fn test_matching_tests_3267() -> Result<(), TestError> {
    let mut am_def: rx_Matcher = (compile_ascii_matcher("\\da{1}+z", false, false))?;
    assert!((!(rx_Matcher_uses_pike(&(am_def))) && am_def.fast));
    assert!(rx_is_match_bytes(&(am_def), b"1az"));
    assert!(rx_is_match_bytes(&(am_def), b"1aaz"));
    assert!(!(rx_is_match_bytes(&(am_def), b"1z")));
    match (Engine_new(&((argv_opts(&(["\\d[ab]{1}+[cd]".to_owned()])))?)))? {
        Engine::Regex {
            matcher: matcher,
            ascii_matcher: ascii_matcher,
            ..
        } => {
            assert!(matches!(matcher.prefilter, rx_Prefilter::None));
            let Some(am) = (ascii_matcher.clone()) else {
                assert!(false);
                return Ok(());
            };
            assert!((!(rx_Matcher_uses_pike(&(am))) && am.fast));
            assert!(rx_is_match_bytes(&(am), b"1aac"));
        }
        _ => {
            assert!(false)
        }
    };
    assert!(
        ((whole_out(
            "1aac\n1c\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "\\d[ab]{1}+[cd]".to_owned()
                ])
            ))?)
        ))? == "1aac\n")
    );
    let mut am_x: rx_Matcher = (compile_ascii_matcher("(?x)\\d[a b]", false, false))?;
    assert!(!(rx_is_match_bytes(&(am_x), b"1 ")));
    assert!(rx_is_match_bytes(&(am_x), b"1a"));
    assert!(rx_is_match_bytes(&(am_x), b"1b"));
    assert!(
        ((whole_out(
            "1 \n1a\n1b\n",
            &((argv_opts(&(["-I".to_owned(), "-N".to_owned(), "(?x)\\d[a b]".to_owned()])))?)
        ))? == "1a\n1b\n")
    );
    let mut am_w: rx_Matcher = (compile_ascii_matcher("(?:\\da{1}+z)", true, false))?;
    assert!((!(rx_Matcher_uses_pike(&(am_w))) && am_w.fast));
    assert!(rx_is_match_bytes(&(am_w), b"1aaz"));
    assert!(!(rx_is_match_bytes(&(am_w), b"1aaz9")));
    match (Engine_new(&((argv_opts(&(["-w".to_owned(), "\\d[ab]{1}+[cd]".to_owned()])))?)))? {
        Engine::Regex {
            matcher: matcher,
            ascii_matcher: ascii_matcher,
            ..
        } => {
            assert!(matches!(matcher.prefilter, rx_Prefilter::None));
            let Some(am) = (ascii_matcher.clone()) else {
                assert!(false);
                return Ok(());
            };
            assert!((!(rx_Matcher_uses_pike(&(am))) && am.fast));
        }
        _ => {
            assert!(false)
        }
    };
    assert!(
        ((whole_out(
            "1aac\n1aac9\n1c\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-w".to_owned(),
                    "\\d[ab]{1}+[cd]".to_owned()
                ])
            ))?)
        ))? == "1aac\n")
    );
    let mut am_wx: rx_Matcher = (compile_ascii_matcher("(?:(?x)\\d[a b])", true, false))?;
    assert!(!(rx_is_match_bytes(&(am_wx), b"1 ")));
    assert!(rx_is_match_bytes(&(am_wx), b"1a"));
    let mut am_l: rx_Matcher = (compile_ascii_matcher("\\d+?a{1}+z", false, true))?;
    assert!((!(rx_Matcher_uses_pike(&(am_l))) && am_l.fast));
    assert!(rx_is_match_bytes(&(am_l), b"1az"));
    assert!(rx_is_match_bytes(&(am_l), b"12aaz"));
    assert!(!(rx_is_match_bytes(&(am_l), b"12z")));
    match (Engine_new(&((argv_opts(&(["\\d+?[ab]{1}+[cd]".to_owned()])))?)))? {
        Engine::Regex {
            matcher: matcher,
            ascii_matcher: ascii_matcher,
            ..
        } => {
            assert!(matches!(matcher.prefilter, rx_Prefilter::None));
            let Some(am) = (ascii_matcher.clone()) else {
                assert!(false);
                return Ok(());
            };
            assert!((!(rx_Matcher_uses_pike(&(am))) && am.fast));
            assert!(rx_is_match_bytes(&(am), b"12aac"));
        }
        _ => {
            assert!(false)
        }
    };
    assert!(
        ((whole_out(
            "12aac\n12c\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "\\d+?[ab]{1}+[cd]".to_owned()
                ])
            ))?)
        ))? == "12aac\n")
    );
    let mut am_lx: rx_Matcher = (compile_ascii_matcher("(?x)\\d+?[a b]", false, true))?;
    assert!(!(rx_is_match_bytes(&(am_lx), b"12 ")));
    assert!(rx_is_match_bytes(&(am_lx), b"12a"));
    assert!(
        ((whole_out(
            "12 \n12a\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "(?x)\\d+?[a b]".to_owned()
                ])
            ))?)
        ))? == "12a\n")
    );
    match (Engine_new(&((argv_opts(&(["a\\db.*?".to_owned()])))?)))? {
        Engine::Regex {
            ascii_matcher: ascii_matcher,
            ..
        } => {
            let Some(am) = (ascii_matcher.clone()) else {
                assert!(false);
                return Ok(());
            };
            assert!(
                (((!(rx_Matcher_uses_pike(&(am))) && am.fast) && rx_Matcher_has_flat_dfa(&(am)))
                    && (matches!(am.prefilter, rx_Prefilter::Pair { .. })))
            );
        }
        _ => {
            assert!(false)
        }
    };
    assert_ascii_fast_engine(&((Engine_new(&((argv_opts(&(["(?i)s.*?k".to_owned()])))?)))?));
    assert_ascii_fast_engine(&((Engine_new(&((argv_opts(&(["\\w+?\\W+\\w+".to_owned()])))?)))?));
    assert_ascii_fast_engine(&((Engine_new(&((argv_opts(&(["\\d+?[^0-9]+\\d".to_owned()])))?)))?));
    assert_ascii_fast_engine(&((Engine_new(&((argv_opts(&(["\\d+?.+?\\d".to_owned()])))?)))?));
    assert_ascii_fast_engine(
        &((Engine_new(&((argv_opts(&(["\\w+?[[:^digit:]]+".to_owned()])))?)))?),
    );
    assert_ascii_fast_engine(&((Engine_new(&((argv_opts(&(["\\d+?.a{1}+z".to_owned()])))?)))?));
    let mut am_dot: rx_Matcher = (compile_ascii_matcher("\\d+?.a{1}+z", false, true))?;
    assert!(rx_is_match_bytes(&(am_dot), b"12xaaz"));
    assert!(!(rx_is_match_bytes(&(am_dot), b"12xz")));
    assert_ascii_fast_engine(&((Engine_new(&((argv_opts(&(["(?u)\\d+?a{1}+z".to_owned()])))?)))?));
    assert_ascii_fast_engine(&((Engine_new(&((argv_opts(&(["(?u)\\d+?[a b]".to_owned()])))?)))?));
    assert_ascii_fast_engine(&((Engine_new(&((argv_opts(&(["\\b\\d+?(?u)\\b".to_owned()])))?)))?));
    assert!(
        ((whole_out(
            "12aaz\n12z\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "(?u)\\d+?a{1}+z".to_owned()
                ])
            ))?)
        ))? == "12aaz\n")
    );
    assert!(
        ((whole_out(
            "12 \n12a\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "(?x)(?u)\\d+?[a b]".to_owned()
                ])
            ))?)
        ))? == "12a\n")
    );
    Ok(())
}
