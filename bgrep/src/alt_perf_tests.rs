// Ported from apps/bgrep/alt_perf_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/alt_perf_tests.blood:6
pub fn w7_bytes(mut xs: &[u8]) -> Vec<u8> {
    let mut v: Vec<u8> = Vec::<u8>::with_capacity(xs.len());
    for i in 0usize..xs.len() {
        (v).push((xs)[i]);
    }
    v.clone()
}

// apps/bgrep/alt_perf_tests.blood:12
pub fn w7_naive_alt_all(
    mut data: &[u8],
    mut needles: &Vec<Vec<u8>>,
    mut fold: bool,
    mut word: bool,
) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = vec![];
    let mut p: usize = 0usize;
    while (p < data.len()) {
        let mut matched: bool = false;
        for i in 0usize..(*needles).len() {
            let mut h: &[u8] = ((*needles)[i]).as_slice();
            if ((h.len() == 0usize) || ((p + h.len()) > data.len())) {
                continue;
            };
            let mut eq: bool = if fold {
                fold_holds(data, p, h)
            } else {
                lit_holds(data, p, h)
            };
            if eq && (!(word) || word_ok(data, p, (p + h.len()))) {
                (out).push((p, (p + h.len())));
                p += h.len();
                matched = true;
                break;
            };
        }
        if !(matched) {
            p += 1usize;
        };
    }
    out.clone()
}

// apps/bgrep/alt_perf_tests.blood:33
pub fn w7_plan_alt_all(
    mut data: &[u8],
    mut plan: &AltPlan,
    mut fold: bool,
    mut word: bool,
) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = vec![];
    let mut p: usize = 0usize;
    let mut mode: u8 = 0u8;
    let mut fp: usize = 0usize;
    let mut flags: MatchFlags = MatchFlags {
        fold: fold,
        word: word,
        spans: true,
        crlf: false,
        pike_spans: false,
        ascii_fold: false,
        anchor_hit: usize::MAX,
    };
    let mut sink: CollectSink = CollectSink_new();
    drive_alternation_plan(data, &(*plan), flags, None, &mut (sink));
    while (p < data.len()) {
        let mut found: Option<Submatch> = if (*plan).each {
            let mut cached: Vec<usize> = vec![NO_POS; ((*plan).needles).len()];
            alt_next_each(data, p, &((*plan).needles), &mut (cached), fold, word)
        } else {
            alt_next_dispatch(data, p, &(*plan), word, &mut (mode), &mut (fp))
        };
        match found {
            None => break,
            Some(sm) => {
                (out).push((sm.start, sm.end));
                p = sm.end;
            }
        };
    }
    let mut cs: CountSink = CountSink { count: 0usize };
    drive_alternation_plan(
        data,
        &(*plan),
        MatchFlags {
            fold: fold,
            word: word,
            spans: false,
            crlf: false,
            pike_spans: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        None,
        &mut (cs),
    );
    assert!((cs.count == (sink.lines).len()));
    w7_assert_spans_eq(&(w7_collect_sink_spans(&(sink))), &(out));
    out.clone()
}

// apps/bgrep/alt_perf_tests.blood:64
pub fn w7_collect_sink_spans(mut sink: &CollectSink) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = vec![];
    for ln in ((*sink).lines).iter().cloned() {
        for m in (ln.matches).iter().cloned() {
            (out).push(((ln.start + m.start), (ln.start + m.end)));
        }
    }
    out.clone()
}

// apps/bgrep/alt_perf_tests.blood:74
pub fn w7_assert_spans_eq(mut got: &Vec<(usize, usize)>, mut want: &Vec<(usize, usize)>) -> () {
    assert!(((*got).len() == (*want).len()));
    for i in 0usize..(*want).len() {
        assert!(((((*got)[i]).0 == ((*want)[i]).0) && (((*got)[i]).1 == ((*want)[i]).1)));
    }
}

// apps/bgrep/alt_perf_tests.blood:81
pub fn w7_check_alt_lines_parity(
    mut data: &[u8],
    mut needles: &Vec<Vec<u8>>,
    mut fold: bool,
    mut word: bool,
) -> () {
    let mut plan: AltPlan = AltPlan_build(&(*needles), fold);
    let mut want: Vec<(usize, usize)> = w7_naive_alt_all(data, &(*needles), fold, word);
    let mut got: Vec<(usize, usize)> = w7_plan_alt_all(data, &(plan), fold, word);
    w7_assert_spans_eq(&(got), &(want));
    let mut want_lines: usize = 0usize;
    let mut last_nl: usize = usize::MAX;
    for i in 0usize..(want).len() {
        let mut s: usize = ((want)[i]).0;
        let mut lb: usize = if (s == 0usize) {
            0usize
        } else {
            line_begin(data, s)
        };
        if (lb != last_nl) {
            want_lines += 1usize;
            last_nl = lb;
        };
    }
    let mut cs: CountSink = CountSink { count: 0usize };
    drive_alternation_plan(
        data,
        &(plan),
        MatchFlags {
            fold: fold,
            word: word,
            spans: false,
            crlf: false,
            pike_spans: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        None,
        &mut (cs),
    );
    assert!((cs.count == want_lines));
}

// apps/bgrep/alt_perf_tests.blood:99
pub fn w7_huge_search(
    mut path: &str,
    mut args: &[String],
    mut threads: usize,
) -> Result<(FileHit, Bytes), Many> {
    Ok({
        let mut opts: Options = (t_opts(&(args)))?;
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
        let mut sink: Bytes = Vec::<u8>::new();
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
        let mut paint: Paint = make_paint((path).as_bytes(), &(opts), color, shape);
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
                (hit, sink.clone())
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

// apps/bgrep/alt_perf_tests.blood:120
pub fn w7_bytes_eq(mut a: &Bytes, mut b: &Bytes) -> bool {
    std_bytes_eq(&((*a).as_slice()), &((*b).as_slice()))
}

// apps/bgrep/alt_perf_tests.blood:124
/// w7 push_u64_sep_direct and push_u64_direct cover boundaries, prefixes, and spare caps
#[test]
fn test_alt_perf_tests_124() -> Result<(), TestError> {
    let mut vals: &[usize] = &([
        0usize,
        1usize,
        9usize,
        10usize,
        99usize,
        100usize,
        9_999_999usize,
        10_000_000usize,
        99_999_999usize,
        100_000_000usize,
        1_234_567_890usize,
        usize::MAX,
    ]);
    let mut seps: &[u8] = &([(b":")[0], (b"-")[0], 0u8, (b"\t")[0]]);
    for vi in 0usize..vals.len() {
        let mut x: usize = (vals)[vi];
        let mut expected: Bytes = Vec::<u8>::new();
        (expected).push_u64(x);
        for cap in 0usize..=12usize {
            let mut a: Bytes = Vec::<u8>::with_capacity(cap);
            (a).extend_from_slice(b"pre|");
            push_u64_sep_direct(&mut (a), x, (b":")[0], false);
            let mut b: Bytes = Vec::<u8>::with_capacity(cap);
            (b).extend_from_slice(b"pre|");
            push_u64_direct(&mut (b), x);
            let mut want: Bytes = Vec::<u8>::new();
            (want).extend_from_slice(b"pre|");
            (want).extend_from_slice(&((expected).as_slice()));
            assert!(w7_bytes_eq(&(a), &(want)));
            assert!(w7_bytes_eq(&(b), &(want)));
        }
        for si in 0usize..seps.len() {
            let mut sep: u8 = (seps)[si];
            let mut got: Bytes = Vec::<u8>::new();
            (got).push((b"[")[0]);
            push_u64_sep_direct(&mut (got), x, sep, true);
            let mut want: Bytes = Vec::<u8>::new();
            (want).push((b"[")[0]);
            (want).extend_from_slice(&((expected).as_slice()));
            (want).push(sep);
            assert!(w7_bytes_eq(&(got), &(want)));
        }
    }
    let mut opts_n: Options = (t_opts(&(["-H".to_owned(), "-n".to_owned(), "hit".to_owned()])))?;
    let mut eng_n: Engine = (Engine_new(&(opts_n)))?;
    let (hn, on) = (scan_human_block(
        b"no\nhit1\nno\nhit2",
        b"f",
        10usize,
        &(opts_n),
        &(eng_n),
        None,
        Vec::<u8>::new(),
    ))?;
    assert!(
        ((hn.matched_lines == 2usize)
            && std_bytes_eq(&((on).as_slice()), b"f:11:hit1\nf:13:hit2\n"))
    );
    let mut opts_p: Options = (t_opts(&(["-I".to_owned(), "-N".to_owned(), "hit".to_owned()])))?;
    let mut eng_p: Engine = (Engine_new(&(opts_p)))?;
    let (hp, op) = (scan_human_block(
        b"no\nhit1\nhit2",
        b"f",
        1usize,
        &(opts_p),
        &(eng_p),
        Some(1usize),
        Vec::<u8>::new(),
    ))?;
    assert!(((hp.matched_lines == 1usize) && std_bytes_eq(&((op).as_slice()), b"hit1\n")));
    Ok(())
}

// apps/bgrep/alt_perf_tests.blood:173
/// w7 alternation parity for 2/3/4/5/8 needles, short haystacks, SIMD seams, -i, -w, overlaps, non-ASCII
#[test]
fn test_alt_perf_tests_173() -> Result<(), TestError> {
    let mut sets: Vec<Vec<Vec<u8>>> = vec![
        vec![w7_bytes(b"fn "), w7_bytes(b"struct ")],
        vec![w7_bytes(b"fn "), w7_bytes(b"struct "), w7_bytes(b"enum ")],
        vec![
            w7_bytes(b"fn "),
            w7_bytes(b"type "),
            w7_bytes(b"struct "),
            w7_bytes(b"enum "),
        ],
        vec![
            w7_bytes(b"if "),
            w7_bytes(b"for "),
            w7_bytes(b"while "),
            w7_bytes(b"match "),
        ],
        vec![
            w7_bytes(b"const "),
            w7_bytes(b"static "),
            w7_bytes(b"pub "),
            w7_bytes(b"priv "),
        ],
        vec![
            w7_bytes(b"if"),
            w7_bytes(b"fn"),
            w7_bytes(b"do"),
            w7_bytes(b"in"),
        ],
        vec![
            w7_bytes(b"foo"),
            w7_bytes(b"foobar"),
            w7_bytes(b"baz"),
            w7_bytes(b"qux"),
        ],
        vec![
            w7_bytes(b"fn "),
            w7_bytes(b"fn "),
            w7_bytes(b"type "),
            w7_bytes(b"type "),
        ],
        vec![
            w7_bytes(b"std_aaa"),
            w7_bytes(b"std_bbb"),
            w7_bytes(b"std_ccc"),
            w7_bytes(b"std_ddd"),
        ],
        vec![
            w7_bytes(b""),
            w7_bytes(b"fn "),
            w7_bytes(b"type "),
            w7_bytes(b"struct "),
            w7_bytes(b"enum "),
        ],
        vec![
            w7_bytes(b"fn "),
            w7_bytes(b"type "),
            w7_bytes(b"struct "),
            w7_bytes(b"enum "),
            w7_bytes(b"trait "),
        ],
        vec![
            w7_bytes(b"fn "),
            w7_bytes(b"type "),
            w7_bytes(b"struct "),
            w7_bytes(b"enum "),
            w7_bytes(b"trait "),
            w7_bytes(b"impl "),
            w7_bytes(b"const "),
            w7_bytes(b"let "),
        ],
    ];
    assert!(
        (best_quad_trigram_col(b"std_aaa", b"std_bbb", b"std_ccc", b"std_ddd", 7usize) > 0usize)
    );
    let mut base_hay: &[u8] = b"str typ enu fn_ FN type struct enum foobar baz std_ccc xif for while match const pub priv trait impl let do in\n";
    let mut rich: Bytes = Vec::<u8>::new();
    for _ in 0usize..4usize {
        (rich).extend_from_slice(base_hay);
    }
    (rich).extend_from_slice(b"end-fn ");
    for si in 0usize..(sets).len() {
        let mut ns: Vec<Vec<u8>> = (sets)[si].clone();
        w7_check_alt_lines_parity(b"", &(ns), false, false);
        w7_check_alt_lines_parity(
            b"zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
            &(ns),
            false,
            false,
        );
        w7_check_alt_lines_parity(&((rich).as_slice()), &(ns), false, false);
        w7_check_alt_lines_parity(&((rich).as_slice()), &(ns), true, false);
        w7_check_alt_lines_parity(&((rich).as_slice()), &(ns), false, true);
    }
    let mut q4: Vec<Vec<u8>> = vec![
        w7_bytes(b"fn "),
        w7_bytes(b"type "),
        w7_bytes(b"struct "),
        w7_bytes(b"enum "),
    ];
    let mut hay: Bytes = Vec::<u8>::new();
    for n in 0usize..=65usize {
        (hay).clear();
        for j in 0usize..n {
            (hay).push(if ((j % 5usize) == 0usize) {
                (b"\n")[0]
            } else {
                (b".")[0]
            });
        }
        w7_check_alt_lines_parity(&((hay).as_slice()), &(q4), false, false);
        if (n >= 3usize) {
            (hay).clear();
            for _ in 0usize..(n - 3usize) {
                (hay).push((b".")[0]);
            }
            (hay).extend_from_slice(b"fn ");
            w7_check_alt_lines_parity(&((hay).as_slice()), &(q4), false, false);
        };
    }
    let mut seam_offs: &[usize] = &([
        0usize, 1usize, 2usize, 29usize, 30usize, 31usize, 32usize, 33usize, 61usize, 62usize,
        63usize, 64usize, 65usize, 94usize, 95usize, 96usize,
    ]);
    let mut tail_lens: &[usize] = &([0usize, 1usize, 2usize, 31usize, 32usize, 33usize, 34usize]);
    for oi in 0usize..seam_offs.len() {
        for ti in 0usize..tail_lens.len() {
            (hay).clear();
            for _ in 0usize..(seam_offs)[oi] {
                (hay).push((b".")[0]);
            }
            (hay).extend_from_slice(b"fn ");
            for _ in 0usize..(tail_lens)[ti] {
                (hay).push((b".")[0]);
            }
            w7_check_alt_lines_parity(&((hay).as_slice()), &(q4), false, false);
        }
    }
    let mut raw_ns: Vec<Vec<u8>> = vec![
        w7_bytes(&([0x80u8, 0xffu8, 0xfeu8])),
        w7_bytes(&([0xc3u8, 0xa9u8, 0x20u8])),
        w7_bytes(&([0xf0u8, 0x9fu8, 0x94u8, 0xa5u8])),
        w7_bytes(&([0xa1u8, 0xb2u8, 0xc3u8])),
    ];
    let mut raw_hay: Bytes = Vec::<u8>::new();
    for _ in 0usize..31usize {
        (raw_hay).push(0x7fu8);
    }
    (raw_hay).extend_from_slice(&([0x80u8, 0xffu8, 0xfeu8]));
    for _ in 0usize..28usize {
        (raw_hay).push(0xeeu8);
    }
    (raw_hay).extend_from_slice(&([0xf0u8, 0x9fu8, 0x94u8, 0xa5u8]));
    for _ in 0usize..40usize {
        (raw_hay).push(0x0au8);
    }
    (raw_hay).extend_from_slice(&([0xa1u8, 0xb2u8, 0xc3u8]));
    w7_check_alt_lines_parity(&((raw_hay).as_slice()), &(raw_ns), false, false);
    w7_check_alt_lines_parity(
        ("café alpha βγδ\n").as_bytes(),
        &(vec![
            ("café").as_bytes().to_vec(),
            ("βγδ").as_bytes().to_vec(),
            ("εζη").as_bytes().to_vec(),
            ("θικ").as_bytes().to_vec(),
        ]),
        false,
        false,
    );
    let mut qplan: AltPlan = AltPlan_build(&(q4), false);
    let Some(sq) = (qplan.small_quad) else {
        assert!(false);
        return Ok(());
    };
    let mut c0: CountSink = CountSink { count: 0usize };
    drive_small_quad(
        &((rich).as_slice()),
        sq,
        &(qplan),
        MatchFlags {
            fold: false,
            word: false,
            spans: false,
            crlf: false,
            pike_spans: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        Some(0usize),
        &mut (c0),
    );
    assert!((c0.count == 0usize));
    let mut c2: CountSink = CountSink { count: 0usize };
    drive_small_quad(
        &((rich).as_slice()),
        sq,
        &(qplan),
        MatchFlags {
            fold: false,
            word: false,
            spans: false,
            crlf: false,
            pike_spans: false,
            ascii_fold: false,
            anchor_hit: usize::MAX,
        },
        Some(2usize),
        &mut (c2),
    );
    assert!((c2.count == 2usize));
    Ok(())
}

// apps/bgrep/alt_perf_tests.blood:260
/// w7 drive_quad_teddy3 covers trigram_col > 0, mixed high-bit bytes, exact spans, and -o output
#[test]
fn test_alt_perf_tests_260() -> Result<(), TestError> {
    let mut ns_col: Vec<Vec<u8>> = vec![
        w7_bytes(b"etadlp"),
        w7_bytes(b"taeluc"),
        w7_bytes(b"oanscm"),
        w7_bytes(b"inrdpf"),
    ];
    let mut plan_col: AltPlan = AltPlan_build(&(ns_col), false);
    assert!(
        (if let None = (plan_col.common_pair)
            && (plan_col.min_len == 6usize)
        {
            true
        } else {
            false
        })
    );
    let Some(sq_col) = (plan_col.small_quad) else {
        assert!(false);
        return Ok(());
    };
    assert!(!(sq_col.rare_c0));
    assert!((best_quad_trigram_col(b"etadlp", b"taeluc", b"oanscm", b"inrdpf", 6usize) > 0usize));
    let mut hay_col_s: String = "etadlp..eta...dlp..taeluc oanscm__xetadlpy__................................inrdpf..taeluc\n..................................oanscm..inrdpf!..........................etadlp".to_owned();
    let mut hay_col: Vec<u8> = (hay_col_s).as_bytes().to_vec();
    assert!(((hay_col).len() >= (plan_col.min_len + 32usize)));
    w7_check_alt_lines_parity(&((hay_col).as_slice()), &(ns_col), false, false);
    w7_check_alt_lines_parity(&((hay_col).as_slice()), &(ns_col), false, true);
    let mut qs_col: CollectSink = CollectSink_new();
    assert!(drive_quad_teddy3(
        &((hay_col).as_slice()),
        &(plan_col),
        MatchFlags {
            fold: false,
            word: false,
            spans: true,
            crlf: false,
            pike_spans: false,
            ascii_fold: false,
            anchor_hit: usize::MAX
        },
        None,
        &mut (qs_col)
    ));
    w7_assert_spans_eq(
        &(w7_collect_sink_spans(&(qs_col))),
        &(w7_naive_alt_all(&((hay_col).as_slice()), &(ns_col), false, false)),
    );
    assert!(
        ((whole_out(
            &(hay_col_s),
            &((t_opts(
                &([
                    "-I".to_owned(),
                    "-o".to_owned(),
                    "etadlp|taeluc|oanscm|inrdpf".to_owned()
                ])
            ))?)
        ))? == "etadlp\ntaeluc\noanscm\netadlp\ninrdpf\ntaeluc\noanscm\ninrdpf\netadlp\n")
    );
    assert!(
        ((whole_out(
            &(hay_col_s),
            &((t_opts(
                &([
                    "-I".to_owned(),
                    "-o".to_owned(),
                    "-w".to_owned(),
                    "etadlp|taeluc|oanscm|inrdpf".to_owned()
                ])
            ))?)
        ))? == "etadlp\ntaeluc\ninrdpf\ntaeluc\noanscm\ninrdpf\netadlp\n")
    );
    let mut seam: Bytes = Vec::<u8>::new();
    for off in ([
        0usize, 1usize, 2usize, 3usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize,
        33usize, 60usize, 61usize, 62usize, 63usize, 64usize,
    ])
    .iter()
    .cloned()
    {
        for tail in ([0usize, 1usize, 3usize, 31usize, 32usize, 33usize, 40usize])
            .iter()
            .cloned()
        {
            (seam).clear();
            for _ in 0usize..off {
                (seam).push((b".")[0]);
            }
            (seam).extend_from_slice(b"oanscm");
            for _ in 0usize..tail {
                (seam).push((b".")[0]);
            }
            w7_check_alt_lines_parity(&((seam).as_slice()), &(ns_col), false, false);
        }
    }
    let mut ns_mix: Vec<Vec<u8>> = vec![
        w7_bytes(&([0x80u8, (b"e")[0], (b"t")[0], (b"a")[0], 0xffu8])),
        w7_bytes(&([(b"e")[0], 0xfeu8, (b"a")[0], (b"t")[0], (b"o")[0]])),
        w7_bytes(&([(b"t")[0], (b"a")[0], 0xffu8, (b"o")[0], (b"i")[0]])),
        w7_bytes(&([(b"a")[0], (b"o")[0], (b"i")[0], 0xc3u8, (b"n")[0]])),
    ];
    let mut plan_mix: AltPlan = AltPlan_build(&(ns_mix), false);
    assert!(
        (if let None = (plan_mix.common_pair)
            && (plan_mix.min_len == 5usize)
        {
            true
        } else {
            false
        })
    );
    let Some(sq_mix) = (plan_mix.small_quad) else {
        assert!(false);
        return Ok(());
    };
    assert!(!(sq_mix.rare_c0));
    let mut hay_mix: Bytes = Vec::<u8>::new();
    for _ in 0usize..16usize {
        (hay_mix).push(0x7fu8);
    }
    (hay_mix).extend_from_slice(&([0x00u8, (b"e")[0], (b"t")[0], (b"a")[0], 0x7fu8]));
    (hay_mix).extend_from_slice(&([(b"e")[0], 0x7eu8, (b"a")[0], (b"t")[0], (b"o")[0]]));
    (hay_mix).extend_from_slice(&([0x80u8, (b"e")[0], (b"t")[0], (b"a")[0], 0xffu8]));
    for _ in 0usize..29usize {
        (hay_mix).push(0x81u8);
    }
    (hay_mix).extend_from_slice(&([(b"e")[0], 0xfeu8, (b"a")[0], (b"t")[0], (b"o")[0]]));
    (hay_mix).push((b"\n")[0]);
    for _ in 0usize..32usize {
        (hay_mix).push(0x01u8);
    }
    (hay_mix).extend_from_slice(&([(b"t")[0], (b"a")[0], 0xffu8, (b"o")[0], (b"i")[0]]));
    (hay_mix).extend_from_slice(&([(b"a")[0], (b"o")[0], (b"i")[0], 0xc3u8, (b"n")[0]]));
    assert!(((hay_mix).len() >= (plan_mix.min_len + 32usize)));
    w7_check_alt_lines_parity(&((hay_mix).as_slice()), &(ns_mix), false, false);
    let mut qs_mix: CollectSink = CollectSink_new();
    assert!(drive_quad_teddy3(
        &((hay_mix).as_slice()),
        &(plan_mix),
        MatchFlags {
            fold: false,
            word: false,
            spans: true,
            crlf: false,
            pike_spans: false,
            ascii_fold: false,
            anchor_hit: usize::MAX
        },
        None,
        &mut (qs_mix)
    ));
    w7_assert_spans_eq(
        &(w7_collect_sink_spans(&(qs_mix))),
        &(w7_naive_alt_all(&((hay_mix).as_slice()), &(ns_mix), false, false)),
    );
    let mut ns_u8: Vec<Vec<u8>> = vec![
        ("étai").as_bytes().to_vec(),
        ("téoan").as_bytes().to_vec(),
        ("aoéir").as_bytes().to_vec(),
        ("inréa").as_bytes().to_vec(),
    ];
    let mut plan_u8: AltPlan = AltPlan_build(&(ns_u8), false);
    assert!(
        (if let None = (plan_u8.common_pair)
            && (plan_u8.min_len == 5usize)
        {
            true
        } else {
            false
        })
    );
    let Some(sq_u8) = (plan_u8.small_quad) else {
        assert!(false);
        return Ok(());
    };
    assert!(!(sq_u8.rare_c0));
    assert!(
        (best_quad_trigram_col(
            &(((ns_u8)[0]).as_slice()),
            &(((ns_u8)[1]).as_slice()),
            &(((ns_u8)[2]).as_slice()),
            &(((ns_u8)[3]).as_slice()),
            5usize
        ) > 0usize)
    );
    let mut hay_u8_s: String = "................................étai--etai--téoan................................aoéir\n..................................inréa".to_owned();
    let mut hay_u8: Vec<u8> = (hay_u8_s).as_bytes().to_vec();
    assert!(((hay_u8).len() >= (plan_u8.min_len + 32usize)));
    w7_check_alt_lines_parity(&((hay_u8).as_slice()), &(ns_u8), false, false);
    let mut qs_u8: CollectSink = CollectSink_new();
    assert!(drive_quad_teddy3(
        &((hay_u8).as_slice()),
        &(plan_u8),
        MatchFlags {
            fold: false,
            word: false,
            spans: true,
            crlf: false,
            pike_spans: false,
            ascii_fold: false,
            anchor_hit: usize::MAX
        },
        None,
        &mut (qs_u8)
    ));
    w7_assert_spans_eq(
        &(w7_collect_sink_spans(&(qs_u8))),
        &(w7_naive_alt_all(&((hay_u8).as_slice()), &(ns_u8), false, false)),
    );
    assert!(
        ((whole_out(
            &(hay_u8_s),
            &((t_opts(
                &([
                    "-I".to_owned(),
                    "-o".to_owned(),
                    "étai|téoan|aoéir|inréa".to_owned()
                ])
            ))?)
        ))? == "étai\ntéoan\naoéir\ninréa\n")
    );
    Ok(())
}

// apps/bgrep/alt_perf_tests.blood:346
/// w7 PreadBufPool enforces single-buffer and aggregate capacity caps
#[test]
fn test_alt_perf_tests_346() -> Result<(), TestError> {
    let mut pool: PreadBufPool = PreadBufPool_new();
    assert!((PreadBufPool_len(&(pool)) == 0usize));
    assert!(((PreadBufPool_take(&mut (pool))).capacity() == 0usize));
    PreadBufPool_give(&mut (pool), Vec::<u8>::new());
    assert!((PreadBufPool_len(&(pool)) == 0usize));
    let mut ok_buf: Bytes = Vec::<u8>::with_capacity(4096usize);
    (ok_buf).extend_from_slice(b"stale data");
    PreadBufPool_give(&mut (pool), ok_buf);
    assert!((PreadBufPool_len(&(pool)) == 1usize));
    let mut reused: Bytes = PreadBufPool_take(&mut (pool));
    assert!((((reused).len() == 0usize) && ((reused).capacity() >= 4096usize)));
    assert!((PreadBufPool_len(&(pool)) == 0usize));
    let mut huge_buf: Bytes = Vec::<u8>::with_capacity((PREAD_MAX_RECYCLE_CAP + 4096usize));
    PreadBufPool_give(&mut (pool), huge_buf);
    assert!((PreadBufPool_len(&(pool)) == 0usize));
    let mut max_items: usize = (PREAD_MAX_POOL_BYTES / PREAD_MAX_RECYCLE_CAP);
    for _ in 0usize..(max_items + 3usize) {
        PreadBufPool_give(&mut (pool), Vec::<u8>::with_capacity(PREAD_MAX_RECYCLE_CAP));
    }
    assert!((PreadBufPool_len(&(pool)) == max_items));
    let mut _popped: Bytes = PreadBufPool_take(&mut (pool));
    assert!((PreadBufPool_len(&(pool)) == (max_items - 1usize)));
    PreadBufPool_give(&mut (pool), Vec::<u8>::with_capacity(PREAD_MAX_RECYCLE_CAP));
    assert!((PreadBufPool_len(&(pool)) == max_items));
    PreadBufPool_clear(&mut (pool));
    assert!((PreadBufPool_len(&(pool)) == 0usize));
    assert!(((PreadBufPool_take(&mut (pool))).capacity() == 0usize));
    for _ in 0usize..max_items {
        PreadBufPool_give(&mut (pool), Vec::<u8>::with_capacity(PREAD_MAX_RECYCLE_CAP));
    }
    assert!((PreadBufPool_len(&(pool)) == max_items));
    Ok(())
}

// apps/bgrep/alt_perf_tests.blood:390
/// w7 par_pread_file multi-stripe recycling parity: ordering, dense, empty, -n/-c/-l/-m, NUL, long line
#[test]
fn test_alt_perf_tests_390() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_w7_pread".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut p_mix: String = std_path_join(&(root), "mix.txt");
            let mut mix: Bytes = Vec::<u8>::with_capacity(3_400_000usize);
            let mut pad: String =
                "............................................................\n".to_owned();
            for blk in 0usize..10usize {
                let mut dense: bool =
                    ((((blk == 0usize) || (blk == 2usize)) || (blk == 5usize)) || (blk == 9usize));
                let mut target: usize = ((mix).len() + 320_000usize);
                let mut li: usize = 0usize;
                while ((mix).len() < target) {
                    if dense {
                        (mix).extend_from_slice(("row ").as_bytes());
                        (mix).push_u64(blk);
                        (mix).push((b":")[0]);
                        (mix).push_u64(li);
                        (mix).extend_from_slice((" needle_ok\n").as_bytes());
                    } else {
                        (mix).extend_from_slice((pad).as_bytes());
                    };
                    li += 1usize;
                }
            }
            (mix).extend_from_slice(("final needle_ok no_nl").as_bytes());
            let mut fm: std_os_Fd = (std_sys_Fs_open(&(p_mix), std_sys_OpenHow::Truncate))?;
            defer!(std_sys_close_quiet(fm.clone()));
            (std_sys_Fs_write_all(fm.clone(), (mix).as_slice()))?;
            let mut cases: Vec<Vec<String>> = vec![
                vec!["-N".to_owned(), "needle_ok".to_owned()],
                vec!["-N".to_owned(), "-n".to_owned(), "needle_ok".to_owned()],
                vec!["-N".to_owned(), "-o".to_owned(), "needle_ok".to_owned()],
                vec!["-N".to_owned(), "-c".to_owned(), "needle_ok".to_owned()],
                vec!["-l".to_owned(), "needle_ok".to_owned()],
                vec![
                    "-N".to_owned(),
                    "-m".to_owned(),
                    "1".to_owned(),
                    "needle_ok".to_owned(),
                ],
                vec![
                    "-N".to_owned(),
                    "-m".to_owned(),
                    "5".to_owned(),
                    "needle_ok".to_owned(),
                ],
                vec!["-N".to_owned(), "ZZZ_NO_MATCH".to_owned()],
                vec!["-N".to_owned(), "-n".to_owned(), "ZZZ_NO_MATCH".to_owned()],
                vec!["-N".to_owned(), "-c".to_owned(), "ZZZ_NO_MATCH".to_owned()],
            ];
            for ci in 0usize..(cases).len() {
                let mut av: &[String] = ((cases)[ci]).as_slice();
                let (h1, o1) = (w7_huge_search(&(p_mix), &(av), 1usize))?;
                let (h4, o4) = (w7_huge_search(&(p_mix), &(av), 4usize))?;
                let (h8, o8) = (w7_huge_search(&(p_mix), &(av), 8usize))?;
                assert!(((h4.matched == h1.matched) && (h4.matched_lines == h1.matched_lines)));
                assert!(((h8.matched == h1.matched) && (h8.matched_lines == h1.matched_lines)));
                assert!((w7_bytes_eq(&(o4), &(o1)) && w7_bytes_eq(&(o8), &(o1))));
            }
            let mut p_nul: String = std_path_join(&(root), "nul.txt");
            let mut nb: Bytes = Vec::<u8>::with_capacity((PAR_HUGE_MIN + 262_144usize));
            for _ in 0usize..4000usize {
                (nb).extend_from_slice(("alpha line filler for pread wave\n").as_bytes());
            }
            while ((nb).len() < (PAR_HUGE_MIN + 131_072usize)) {
                (nb).extend_from_slice((pad).as_bytes());
            }
            (nb).extend_from_slice(("before_nul alpha\n").as_bytes());
            (nb).push(0u8);
            (nb).extend_from_slice(("after_nul alpha\n").as_bytes());
            let mut fnul: std_os_Fd = (std_sys_Fs_open(&(p_nul), std_sys_OpenHow::Truncate))?;
            defer!(std_sys_close_quiet(fnul.clone()));
            (std_sys_Fs_write_all(fnul.clone(), (nb).as_slice()))?;
            let (hn1, on1) =
                (w7_huge_search(&(p_nul), &(["-N".to_owned(), "alpha".to_owned()]), 1usize))?;
            let (hn4, on4) =
                (w7_huge_search(&(p_nul), &(["-N".to_owned(), "alpha".to_owned()]), 4usize))?;
            assert!(
                (((hn4.matched == hn1.matched) && (hn4.matched_lines == hn1.matched_lines))
                    && w7_bytes_eq(&(on4), &(on1)))
            );
            let mut p_long: String = std_path_join(&(root), "long.txt");
            let mut lb: Bytes = Vec::<u8>::with_capacity((PREAD_MAX_RECYCLE_CAP + 400_000usize));
            (lb).extend_from_slice(("lead_hit\n").as_bytes());
            for _ in 0usize..((PREAD_MAX_RECYCLE_CAP / 64usize) + 1024usize) {
                (lb).extend_from_slice(
                    ("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx").as_bytes(),
                );
            }
            (lb).extend_from_slice(("MID_HIT\n").as_bytes());
            while ((lb).len() < (PREAD_MAX_RECYCLE_CAP + 350_000usize)) {
                (lb).extend_from_slice((pad).as_bytes());
            }
            (lb).extend_from_slice(("trail_hit\n").as_bytes());
            let mut fl: std_os_Fd = (std_sys_Fs_open(&(p_long), std_sys_OpenHow::Truncate))?;
            defer!(std_sys_close_quiet(fl.clone()));
            (std_sys_Fs_write_all(fl.clone(), (lb).as_slice()))?;
            let (hl1, ol1) = (w7_huge_search(
                &(p_long),
                &([
                    "-N".to_owned(),
                    "-n".to_owned(),
                    "lead_hit|MID_HIT|trail_hit|none".to_owned(),
                ]),
                1usize,
            ))?;
            let (hl4, ol4) = (w7_huge_search(
                &(p_long),
                &([
                    "-N".to_owned(),
                    "-n".to_owned(),
                    "lead_hit|MID_HIT|trail_hit|none".to_owned(),
                ]),
                4usize,
            ))?;
            assert!(
                (((hl4.matched_lines == 3usize) && (hl4.matched_lines == hl1.matched_lines))
                    && w7_bytes_eq(&(ol4), &(ol1)))
            );
        }
    };
    Ok(())
}
