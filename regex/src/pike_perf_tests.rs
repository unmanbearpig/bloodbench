// Ported from pkg/regex/pike_perf_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/pike_perf_tests.blood:6
pub fn pp_rep(mut unit: &str, mut n: usize) -> String {
    let mut out: String = "".to_owned();
    for _i in 0..n {
        (out).push_str(&(unit));
    }
    out.to_owned()
}

// pkg/regex/pike_perf_tests.blood:12
pub fn pp_opt_seq(mut n: usize) -> String {
    format!("{}{}", pp_rep("a?", n), pp_rep("a", n))
}

// pkg/regex/pike_perf_tests.blood:16
pub fn pp_noncap_seq(mut n: usize) -> String {
    format!("(?:a?){{{}}}a{{{}}}", n, n)
}

// pkg/regex/pike_perf_tests.blood:20
pub fn pp_cap_seq(mut n: usize) -> String {
    format!("(a?){{{}}}a{{{}}}", n, n)
}

// pkg/regex/pike_perf_tests.blood:24
pub fn pp_compile_rt(mut pat: &str) -> Result<Matcher, Refused> {
    Ok({
        (Matcher_compile(
            &(pat),
            CompileOptions {
                budget: BudgetMode::Runtime,
                unicode: true,
                ucp: false,
                word: false,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?
    })
}

// pkg/regex/pike_perf_tests.blood:28
pub fn pp_fmt_spans(mut xs: &Vec<Span>) -> String {
    let mut out: String = "".to_owned();
    for i in 0..(*xs).len() {
        if (i > 0usize) {
            (out).push_str(",");
        };
        let mut sp: Span = (*xs)[i];
        (out).push_str(&(format!("{}-{}", sp.lo, sp.hi)));
    }
    out.to_owned()
}

// pkg/regex/pike_perf_tests.blood:38
pub fn pp_replace_byte(mut s: &str, mut idx: usize, mut ch: u8) -> Bytes {
    let mut b: Bytes = Vec::<u8>::new();
    (b).extend_from_slice((s).as_bytes());
    let mut raw: &[u8] = (b).as_slice();
    let mut out: Bytes = Vec::<u8>::new();
    (out).extend_from_slice(&(&(raw)[0..idx]));
    (out).push(ch);
    if ((idx + 1usize) < raw.len()) {
        (out).extend_from_slice(&(&(raw)[(idx + 1usize)..raw.len()]));
    };
    out.clone()
}

// pkg/regex/pike_perf_tests.blood:49
/// pike_perf: a?^n a^n and (a?){n}a{n} match and non-match semantics
#[test]
fn test_pike_perf_tests_49() -> Result<(), TestError> {
    let mut ns: Vec<usize> = vec![1, 5, 8, 15, 16, 25, 30, 64, 70];
    for n in (ns).iter().cloned() {
        let mut exact: String = pp_rep("a", n);
        let mut short_b: String = format!("{}b", pp_rep("a", (n - 1usize)));
        let mut dbl: String = pp_rep("a", (n * 2usize));
        let mut over: String = pp_rep("a", ((n * 2usize) + 1usize));
        let mut embed: String = format!("xx{}yy{}zz", exact, dbl);
        let mut pats: Vec<String> = vec![pp_opt_seq(n), pp_noncap_seq(n), pp_cap_seq(n)];
        for pat in (pats).iter().cloned() {
            let mut m: Matcher = (pp_compile_rt(&(pat)))?;
            assert!(Matcher_matches(&(m), &(exact)));
            assert!(Matcher_matches(&(m), &(dbl)));
            assert!(!(Matcher_matches(&(m), "")));
            assert!(!(Matcher_matches(&(m), &(short_b))));
            assert!(!(Matcher_matches(&(m), &(over))));
            assert!(is_match(&(m), &(exact)));
            assert!(!(is_match(&(m), &(short_b))));
            assert!(
                (if let Some(Span { lo: 0, hi: hi }) = (find(&(m), &(exact)))
                    && (hi == n)
                {
                    true
                } else {
                    false
                })
            );
            assert!(
                (if let Some(Span { lo: 0, hi: hi }) = (find(&(m), &(dbl)))
                    && (hi == (n * 2usize))
                {
                    true
                } else {
                    false
                })
            );
            assert!(
                (if let Some(Span { lo: 0, hi: hi }) = (find(&(m), &(over)))
                    && (hi == (n * 2usize))
                {
                    true
                } else {
                    false
                })
            );
            assert!(matches!(find(&(m), &(short_b)), None));
            assert!(matches!(find_at(&(m), &(exact), 1usize), None));
            assert!(
                (if let Some(Span { lo: 1, hi: hi }) = (find_at(&(m), &(over), 1usize))
                    && (hi == ((n * 2usize) + 1usize))
                {
                    true
                } else {
                    false
                })
            );
            assert!(
                (pp_fmt_spans(&(find_all(&(m), &(embed))))
                    == format!(
                        "2-{},{}-{}",
                        (2usize + n),
                        (4usize + n),
                        (4usize + (3usize * n))
                    ))
            );
            let mut sc: Scratch = Matcher_scratch(&(m));
            let mut out: Vec<Span> = Vec::<Span>::new();
            Matcher_find_all_bytes_into_scratch(&(m), (embed).as_bytes(), &mut (sc), &mut (out));
            assert!(
                (pp_fmt_spans(&(out))
                    == format!(
                        "2-{},{}-{}",
                        (2usize + n),
                        (4usize + n),
                        (4usize + (3usize * n))
                    ))
            );
            assert!(Matcher_is_match_bytes_at_scratch(
                &(m),
                (exact).as_bytes(),
                0usize,
                &mut (sc)
            ));
            assert!(
                !(Matcher_is_match_bytes_at_scratch(&(m), (short_b).as_bytes(), 0usize, &mut (sc)))
            );
            assert!(
                (if let Some(Span { lo: 1, hi: hi }) =
                    (Matcher_find_bytes_at_scratch(&(m), (over).as_bytes(), 1usize, &mut (sc)))
                    && (hi == ((n * 2usize) + 1usize))
                {
                    true
                } else {
                    false
                })
            );
            let mut vm: Pike = (pike_from_parsed(&((parse_runtime(&(pat)))?)))?;
            let mut w: PikeWork = Pike_work(&(vm));
            assert!(
                (if let Some(Span { lo: 0, hi: hi }) =
                    (find_first_bytes(&(vm), &mut (w), (exact).as_bytes(), 0usize))
                    && (hi == n)
                {
                    true
                } else {
                    false
                })
            );
            assert!(matches!(
                find_first_bytes(&(vm), &mut (w), (short_b).as_bytes(), 0usize),
                None
            ));
            assert!(
                (pp_fmt_spans(&(find_all_first_bytes(&(vm), &mut (w), (embed).as_bytes())))
                    == format!(
                        "2-{},{}-{}",
                        (2usize + n),
                        (4usize + n),
                        (4usize + (3usize * n))
                    ))
            );
        }
    }
    Ok(())
}

// pkg/regex/pike_perf_tests.blood:92
/// pike_perf: single-byte CountedRun SIMD boundaries and sparse dual-probe skip
#[test]
fn test_pike_perf_tests_92() -> Result<(), TestError> {
    let mut widths: Vec<usize> = vec![1, 2, 7, 8, 15, 16, 17, 25, 31, 32, 33, 48, 63, 64, 65, 100];
    let mut pad_l: String = pp_rep("x", 97usize);
    let mut pad_r: String = pp_rep("y", 41usize);
    for n in (widths).iter().cloned() {
        let mut pat: String = if (n >= 8usize) {
            pp_opt_seq(n)
        } else if (n == 1usize) {
            "a+".to_owned()
        } else {
            format!("a{{{},16}}", n)
        };
        let mut m: Matcher = (pp_compile_rt(&(pat)))?;
        assert!(
            (if let Some(CountedRun {
                min: min,
                single: 97,
                ..
            }) = (m.prog.run.clone())
                && (min == n)
            {
                true
            } else {
                false
            })
        );
        if (n == 1usize) {
            assert!(
                (if let Some(CountedRun {
                    min: min,
                    max: max,
                    single: 97,
                    ..
                }) = (m.prog.run.clone())
                    && (min == 1usize)
                    && (max == usize::MAX)
                {
                    true
                } else {
                    false
                })
            );
        };
        let mut run: String = pp_rep("a", n);
        assert!(
            (if let Some(Span { lo: 0, hi: hi }) = (find(&(m), &(run)))
                && (hi == n)
            {
                true
            } else {
                false
            })
        );
        let mut probes: Vec<usize> = vec![0, (n / 2usize), (n - 1usize)];
        if (n > 1usize) {
            (probes).push(1usize);
            (probes).push((n - 2usize));
        };
        if (n > 16usize) {
            (probes).push(15usize);
            (probes).push(16usize);
            (probes).push((n - 16usize));
        };
        if (n > 32usize) {
            (probes).push(31usize);
            (probes).push(32usize);
            (probes).push((n - 32usize));
        };
        for idx in (probes).iter().cloned() {
            let mut bad: Bytes = pp_replace_byte(&(run), idx, b'b');
            assert!(matches!(find_bytes(&(m), &((bad).as_slice())), None));
        }
        if (n >= 3usize) {
            let mut near: Bytes = pp_replace_byte(&(run), (n / 2usize), b'b');
            let mut hay: Bytes = Vec::<u8>::new();
            (hay).extend_from_slice((pad_l).as_bytes());
            (hay).extend_from_slice(&((near).as_slice()));
            (hay).extend_from_slice((pp_rep("z", 19usize)).as_bytes());
            (hay).extend_from_slice((run).as_bytes());
            (hay).extend_from_slice((pad_r).as_bytes());
            let mut want_lo: usize = ((pad_l.len() + n) + 19usize);
            let mut want_hi: usize = (want_lo + n);
            assert!(
                (if let Some(Span { lo: lo, hi: hi }) = (find_bytes(&(m), &((hay).as_slice())))
                    && (lo == want_lo)
                    && (hi == want_hi)
                {
                    true
                } else {
                    false
                })
            );
        };
        let mut tail_hay: String = format!("z{}{}w", pp_rep("q", 35usize), run);
        assert!(
            (if let Some(Span { lo: 36, hi: hi }) = (find(&(m), &(tail_hay)))
                && (hi == (36usize + n))
            {
                true
            } else {
                false
            })
        );
    }
    let mut mplus: Matcher = (pp_compile_rt("a+"))?;
    assert!(
        (if let Some(CountedRun {
            min: 1,
            max: max,
            single: 97,
            ..
        }) = (mplus.prog.run.clone())
            && (max == usize::MAX)
            && let Some(Span { lo: 0, hi: 4 }) = (find(&(mplus), "aaaa"))
        {
            true
        } else {
            false
        })
    );
    let mut m25: Matcher = (pp_compile_rt(&(pp_opt_seq(25usize))))?;
    assert!(matches!(
        m25.prog.run,
        Some(CountedRun {
            min: 25,
            max: 50,
            single: 97,
            ..
        })
    ));
    let mut m16: Matcher = (pp_compile_rt(&(pp_rep("a", 16usize))))?;
    assert!(matches!(
        find(
            &(m16),
            &(format!("{}{}{}", pad_l, pp_rep("a", 16usize), pad_r))
        ),
        Some(Span { lo: 97, hi: 113 })
    ));
    let mut mff: Matcher = (Matcher_compile(
        "\\xff{16}",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(mff.prog.run, Some(CountedRun { single: 255, .. })));
    let mut raw: Bytes = Vec::<u8>::new();
    for _i in 0..40 {
        (raw).push(0xfe);
    }
    for _i in 0..16 {
        (raw).push(0xff);
    }
    assert!(matches!(
        find_bytes(&(mff), &((raw).as_slice())),
        Some(Span { lo: 40, hi: 56 })
    ));
    let mut mab: Matcher =
        (pp_compile_rt(&(format!("{}{}", pp_rep("[ab]?", 16usize), pp_rep("[ab]", 16usize)))))?;
    assert!(matches!(
        mab.prog.run,
        Some(CountedRun {
            min: 16,
            max: 32,
            single: 256,
            ..
        })
    ));
    assert!(matches!(
        find(&(mab), &(format!("zz{}zz", pp_rep("ab", 10usize)))),
        Some(Span { lo: 2, hi: 22 })
    ));
    Ok(())
}

// pkg/regex/pike_perf_tests.blood:151
/// pike_perf: anchors, captures, empty matches, and epsilon cycles
#[test]
fn test_pike_perf_tests_151() -> Result<(), TestError> {
    let mut ma: Matcher = (pp_compile_rt(&(format!("^{}", pp_opt_seq(25usize)))))?;
    assert!(!(Matcher_matches(&(ma), "baaaaaaaaaaaaaaaaaaaaaaaaa")));
    assert!(matches!(find(&(ma), "baaaaaaaaaaaaaaaaaaaaaaaaa"), None));
    assert!(matches!(
        find(&(ma), &(pp_rep("a", 25usize))),
        Some(Span { lo: 0, hi: 25 })
    ));
    let mut me: Matcher = (pp_compile_rt(&(format!("{}$", pp_opt_seq(25usize)))))?;
    assert!(matches!(
        find(&(me), &(format!("{}b", pp_rep("a", 25usize)))),
        None
    ));
    assert!(matches!(
        find(&(me), &(format!("b{}", pp_rep("a", 25usize)))),
        Some(Span { lo: 1, hi: 26 })
    ));
    let mut ov: Matcher = (Matcher_compile(
        "(a|ab)(c|bc)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut ovc: Vec<Captures> = Matcher_captures_all(&(ov), "abc");
    assert!(((ovc).len() == 1usize));
    assert!(matches!(Captures_group(&((ovc)[0]), 0), Some((0, 3))));
    assert!(matches!(Captures_group(&((ovc)[0]), 1), Some((0, 1))));
    assert!(matches!(Captures_group(&((ovc)[0]), 2), Some((1, 3))));
    let mut c3: Matcher = (Matcher_compile(
        "(a?){3}(a{3})",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut c3_4: Vec<Captures> = Matcher_captures_all(&(c3), "aaaa");
    assert!(matches!(Captures_group(&((c3_4)[0]), 0), Some((0, 4))));
    assert!(matches!(Captures_group(&((c3_4)[0]), 1), Some((1, 1))));
    assert!(matches!(Captures_group(&((c3_4)[0]), 2), Some((1, 4))));
    let mut c3_6: Vec<Captures> = Matcher_captures_all(&(c3), "aaaaaa");
    assert!(matches!(Captures_group(&((c3_6)[0]), 1), Some((2, 3))));
    assert!(matches!(Captures_group(&((c3_6)[0]), 2), Some((3, 6))));
    let mut c64: Matcher = (pp_compile_rt("((a?){64})(a{64})"))?;
    let mut c64_h: String = format!("!aa{}", pp_rep("a", 64usize));
    let mut c64_m: Vec<Captures> = Matcher_captures_all(&(c64), &(c64_h));
    assert!(matches!(Captures_group(&((c64_m)[0]), 1), Some((1, 3))));
    assert!(matches!(Captures_group(&((c64_m)[0]), 2), Some((3, 3))));
    assert!(matches!(Captures_group(&((c64_m)[0]), 3), Some((3, 67))));
    let mut m_star: Matcher = (Matcher_compile(
        "a*",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((pp_fmt_spans(&(find_all(&(m_star), "aba"))) == "0-1,2-3"));
    assert!((pp_fmt_spans(&(find_all(&(m_star), ""))) == "0-0"));
    let mut cyc1: Matcher = (Matcher_compile(
        "(a*)*b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        find(&(cyc1), &(format!("{}b", pp_rep("a", 25usize)))),
        Some(Span { lo: 0, hi: 26 })
    ));
    assert!(matches!(find(&(cyc1), &(pp_rep("a", 25usize))), None));
    let mut cyc2: Matcher = (Matcher_compile(
        "(a|)*",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(cyc2), "aa"), Some(Span { lo: 0, hi: 2 })));
    let mut cyc3: Matcher = (Matcher_compile(
        "(|a)*",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(cyc3), "aa"), Some(Span { lo: 0, hi: 2 })));
    let mut cyc3_vm: Pike = (pike_unicode("(|a)*"))?;
    let mut cyc3_w: PikeWork = Pike_work(&(cyc3_vm));
    assert!(matches!(
        find_first_bytes(&(cyc3_vm), &mut (cyc3_w), ("aa").as_bytes(), 0usize),
        Some(Span { lo: 0, hi: 0 })
    ));
    let mut cyc4: Matcher = (Matcher_compile(
        "(a|aa)+b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        find(&(cyc4), &(format!("{}b", pp_rep("a", 25usize)))),
        Some(Span { lo: 0, hi: 26 })
    ));
    assert!(matches!(find(&(cyc4), &(pp_rep("a", 25usize))), None));
    let mut nfa20: Matcher = (pp_compile_rt("(a|b)*a(a|b){20}"))?;
    assert!(matches!(
        find(&(nfa20), &(pp_rep("a", 25usize))),
        Some(Span { lo: 0, hi: 25 })
    ));
    assert!(matches!(
        find(&(nfa20), &(format!("{}", pp_rep("b", 25usize)))),
        None
    ));
    Ok(())
}

// pkg/regex/pike_perf_tests.blood:209
/// pike_perf: unicode, multiline, word boundaries, scratch reuse, and budgets
#[test]
fn test_pike_perf_tests_209() -> Result<(), TestError> {
    let mut ml: Matcher = (Matcher_compile(
        "(?m)^a+$",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((pp_fmt_spans(&(find_all(&(ml), "aa\nbb\na\n"))) == "0-2,6-7"));
    let mut wb: Matcher = (Matcher_compile(
        &(format!("\\b{}\\b", pp_opt_seq(16usize))),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        find(&(wb), &(format!(" {} ", pp_rep("a", 16usize)))),
        Some(Span { lo: 1, hi: 17 })
    ));
    assert!(matches!(
        find(&(wb), &(format!("x{}x", pp_rep("a", 16usize)))),
        None
    ));
    let mut mk: Matcher = (pp_compile_rt(&(format!("{}", pp_rep("(?i)k", 16usize)))))?;
    assert!(Matcher_matches(
        &(mk),
        &(format!("{}KK", pp_rep("kK", 7usize)))
    ));
    let mut m16: Matcher = (pp_compile_rt(&(pp_opt_seq(16usize))))?;
    let mut u_hay: String = format!("é{}", pp_rep("a", 16usize));
    assert!(matches!(
        find_at(&(m16), &(u_hay), 1usize),
        Some(Span { lo: 2, hi: 18 })
    ));
    let mut sc: Scratch = Scratch_new();
    let mut out: Vec<Span> = Vec::<Span>::new();
    let mut m_pike: Matcher = (pp_compile_rt("(a|b)*a(a|b){12}"))?;
    for _r in 0..8 {
        (out).clear();
        Matcher_find_all_bytes_into_scratch(
            &(m16),
            (format!("x{}y", pp_rep("a", 16usize))).as_bytes(),
            &mut (sc),
            &mut (out),
        );
        assert!((pp_fmt_spans(&(out)) == "1-17"));
        (out).clear();
        Matcher_find_all_bytes_into_scratch(
            &(m_pike),
            (pp_rep("a", 20usize)).as_bytes(),
            &mut (sc),
            &mut (out),
        );
        assert!((pp_fmt_spans(&(out)) == "0-20"));
        (out).clear();
        Matcher_find_all_bytes_into_scratch(&(ml), ("a\nb\naa").as_bytes(), &mut (sc), &mut (out));
        assert!((pp_fmt_spans(&(out)) == "0-1,4-6"));
    }
    let mut huge: String = format!("{}{}", pp_rep("a?", 5000usize), pp_rep("a", 5000usize));
    let mut const_err: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile(
                &(huge),
                CompileOptions {
                    budget: BudgetMode::ConstBounded,
                    unicode: true,
                    ucp: false,
                    word: false,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => true,
    };
    assert!(const_err);
    Ok(())
}

// pkg/regex/pike_perf_tests.blood:250
/// pike_perf: run_skip_pair boundaries, lanes, byte extremes, captured cutoff, and single_lead
#[test]
fn test_pike_perf_tests_250() -> Result<(), TestError> {
    let mut s31: Vec<u8> = vec![b'x'; 34usize];
    assert!((run_skip_pair(b'a', &(&(s31)[0..(s31).len()]), 0usize, 4usize) == 0usize));
    let mut s32: Vec<u8> = vec![b'x'; 35usize];
    assert!((run_skip_pair(b'a', &(&(s32)[0..(s32).len()]), 0usize, 4usize) == 32usize));
    (s32)[31usize] = b'a';
    (s32)[34usize] = b'a';
    assert!((run_skip_pair(b'a', &(&(s32)[0..(s32).len()]), 0usize, 4usize) == 31usize));
    let mut s127: Vec<u8> = vec![b'x'; 130usize];
    assert!((run_skip_pair(b'a', &(&(s127)[0..(s127).len()]), 0usize, 4usize) == 96usize));
    (s127)[126usize] = b'a';
    (s127)[129usize] = b'a';
    assert!((run_skip_pair(b'a', &(&(s127)[0..(s127).len()]), 0usize, 4usize) == 96usize));
    let mut s127b: Vec<u8> = vec![b'x'; 130usize];
    (s127b)[95usize] = b'a';
    (s127b)[98usize] = b'a';
    assert!((run_skip_pair(b'a', &(&(s127b)[0..(s127b).len()]), 0usize, 4usize) == 95usize));
    let mut s128: Vec<u8> = vec![b'x'; 131usize];
    assert!((run_skip_pair(b'a', &(&(s128)[0..(s128).len()]), 0usize, 4usize) == 128usize));
    (s128)[127usize] = b'a';
    (s128)[130usize] = b'a';
    assert!((run_skip_pair(b'a', &(&(s128)[0..(s128).len()]), 0usize, 4usize) == 127usize));
    let mut decoys: Vec<u8> = vec![b'x'; 260usize];
    for pos in ([5usize, 40usize, 70usize, 110usize]).iter().cloned() {
        (decoys)[pos] = b'a';
    }
    assert!((run_skip_pair(b'a', &(&(decoys)[0..(decoys).len()]), 0usize, 5usize) == 256usize));
    (decoys)[140usize] = b'a';
    (decoys)[144usize] = b'a';
    assert!((run_skip_pair(b'a', &(&(decoys)[0..(decoys).len()]), 0usize, 5usize) == 140usize));
    let mut positions: Vec<usize> = vec![0, 17, 31, 32, 45, 63, 64, 81, 95, 96, 113, 127];
    for pos in (positions).iter().cloned() {
        let mut lanes: Vec<u8> = vec![b'x'; 163usize];
        if (pos >= 10usize) {
            (lanes)[2usize] = b'a';
        };
        if (pos >= 70usize) {
            (lanes)[38usize] = b'a';
        };
        (lanes)[pos] = b'a';
        (lanes)[(pos + 3usize)] = b'a';
        assert!((run_skip_pair(b'a', &(&(lanes)[0..(lanes).len()]), 0usize, 4usize) == pos));
    }
    let mut from7: Vec<u8> = vec![b'x'; 163usize];
    (from7)[0usize] = b'a';
    (from7)[3usize] = b'a';
    (from7)[77usize] = b'a';
    (from7)[80usize] = b'a';
    assert!((run_skip_pair(b'a', &(&(from7)[0..(from7).len()]), 7usize, 4usize) == 77usize));
    for (ch, fill, pat) in ([
        (0u8, 1u8, "\\x00{16}".to_owned()),
        (127u8, 126u8, "\\x7f{16}".to_owned()),
        (128u8, 129u8, "\\x80{16}".to_owned()),
        (255u8, 254u8, "\\xff{16}".to_owned()),
    ])
    .iter()
    .cloned()
    {
        let mut skip: Vec<u8> = vec![fill; 163usize];
        (skip)[100usize] = ch;
        (skip)[103usize] = ch;
        assert!((run_skip_pair(ch, &(&(skip)[0..(skip).len()]), 0usize, 4usize) == 100usize));
        let mut mx: Matcher = (Matcher_compile(
            &(pat),
            CompileOptions {
                unicode: false,
                budget: BudgetMode::Runtime,
                ucp: false,
                word: false,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        assert!(
            (if let Some(CountedRun { single: single, .. }) = (mx.prog.run.clone())
                && (single == (ch as u16))
            {
                true
            } else {
                false
            })
        );
        let mut raw: Vec<u8> = vec![fill; 60usize];
        for i in 40usize..56usize {
            (raw)[i] = ch;
        }
        assert!(matches!(
            find_bytes(&(mx), &(&(raw)[0..(raw).len()])),
            Some(Span { lo: 40, hi: 56 })
        ));
    }
    let mut c25: Matcher = (pp_compile_rt("(a?){25}(a{25})"))?;
    assert!(matches!(
        c25.prog.run,
        Some(CountedRun {
            min: 25,
            max: 50,
            single: 97,
            ..
        })
    ));
    let mut c25_25: Vec<Captures> =
        Matcher_captures_all(&(c25), &(format!("!{}!", pp_rep("a", 25usize))));
    assert!(((c25_25).len() == 1usize));
    assert!(
        (if let Some((1, 1)) = (Captures_group(&((c25_25)[0]), 1))
            && let Some((1, 26)) = (Captures_group(&((c25_25)[0]), 2))
        {
            true
        } else {
            false
        })
    );
    let mut c25_49: Vec<Captures> =
        Matcher_captures_all(&(c25), &(format!("!{}!", pp_rep("a", 49usize))));
    assert!(((c25_49).len() == 1usize));
    assert!(
        (if let Some((25, 25)) = (Captures_group(&((c25_49)[0]), 1))
            && let Some((25, 50)) = (Captures_group(&((c25_49)[0]), 2))
        {
            true
        } else {
            false
        })
    );
    let mut c25_50: Vec<Captures> =
        Matcher_captures_all(&(c25), &(format!("!{}!", pp_rep("a", 50usize))));
    assert!(((c25_50).len() == 1usize));
    assert!(
        (if let Some((25, 26)) = (Captures_group(&((c25_50)[0]), 1))
            && let Some((26, 51)) = (Captures_group(&((c25_50)[0]), 2))
        {
            true
        } else {
            false
        })
    );
    let mut mu8: Matcher = (pp_compile_rt("a*a{8}"))?;
    assert!(
        (if let Some(CountedRun {
            min: 8,
            max: max,
            single: 97,
            ..
        }) = (mu8.prog.run.clone())
            && (max == usize::MAX)
        {
            true
        } else {
            false
        })
    );
    let mut mu7: Matcher = (pp_compile_rt("a*a{7}"))?;
    assert!(matches!(mu7.prog.run, None));
    let mut opts_u: CompileOptions = CompileOptions {
        budget: BudgetMode::Runtime,
        unicode: true,
        ucp: false,
        word: false,
        longest: false,
        dialect: Dialect::Default,
    };
    let mut opts_a: CompileOptions = CompileOptions {
        unicode: false,
        budget: BudgetMode::Runtime,
        ucp: false,
        word: false,
        longest: false,
        dialect: Dialect::Default,
    };
    let mut m_tag: Matcher = (Matcher_compile("<[^>]{1,20}>", opts_u))?;
    assert!(matches!(m_tag.single_lead, SingleLead::Exact { byte: 60 }));
    let mut m_fold: Matcher = (Matcher_compile("[aA][^>]{1,20}>", opts_u))?;
    assert!(
        ((matches!(m_fold.lead, LeadSkip::None))
            && (matches!(m_fold.single_lead, SingleLead::Fold { lower: 97 })))
    );
    let mut fold_out: Vec<Span> = Vec::<Span>::new();
    Matcher_find_all_bytes_into(&(m_fold), ("x a1> A2> b3>").as_bytes(), &mut (fold_out));
    assert!((pp_fmt_spans(&(fold_out)) == "2-5,6-9"));
    let mut m_fold_skip: Matcher = (Matcher_compile("[aA][0-9]+", opts_a))?;
    assert!(
        ((matches!(m_fold_skip.lead, LeadSkip::Fold { full: false, .. }))
            && (matches!(m_fold_skip.single_lead, SingleLead::None)))
    );
    let mut m_ab: Matcher = (Matcher_compile("[ab][0-9]+", opts_a))?;
    assert!(matches!(m_ab.single_lead, SingleLead::None));
    let mut m_hash: Matcher = (Matcher_compile("#[0-9a-fA-F]{6}", opts_u))?;
    assert!(matches!(m_hash.single_lead, SingleLead::Exact { byte: 35 }));
    let mut m_anch: Matcher = (Matcher_compile("^<[a-z]+>", opts_u))?;
    assert!(matches!(m_anch.single_lead, SingleLead::None));
    let mut dead_fwd: Dfa = match_no_dfa();
    dead_fwd.direct = vec![DDEAD_ENTRY; 512usize];
    dead_fwd.accepts = vec![0usize; 2usize];
    let mut dead_next: Vec<u16> = vec![0u16; (m_tag.next).len()];
    let mut empty_lead: SingleLead = match_single_lead(
        &(m_tag.alphabet),
        &(dead_fwd),
        &(m_tag.accepts),
        &(m_tag.inv),
        &(dead_next),
        m_tag.stride,
        m_tag.word_start,
        m_tag.has_uni_nwb,
    );
    assert!(matches!(empty_lead, SingleLead::Empty));
    m_tag.single_lead = SingleLead::Empty;
    let mut abc: &[u8] = b"abc";
    let mut empty_out: Vec<Span> = Vec::<Span>::new();
    assert!((find_all_lead_byte_into(&(m_tag), abc, &mut (empty_out)) == 4usize));
    assert!(((empty_out).len() == 0usize));
    Ok(())
}
