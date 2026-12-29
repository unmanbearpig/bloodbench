// Ported from pkg/regex/v016_pcre_regex_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/v016_pcre_regex_tests.blood:5
pub fn v016p_spans_fmt(mut spans: &Vec<Span>) -> String {
    let mut out: String = "".to_owned();
    for i in 0..(*spans).len() {
        if (i > 0) {
            (out).push((44u8) as char);
        };
        let mut sp: Span = (*spans)[i];
        (out).push_str(&(format!("{}-{}", sp.lo, sp.hi)));
    }
    out.to_owned()
}

// pkg/regex/v016_pcre_regex_tests.blood:15
pub fn v016p_raw(mut xs: &[u8]) -> Bytes {
    let mut out: Bytes = Vec::<u8>::with_capacity((xs.len() + 1));
    for b in (xs).iter().cloned() {
        (out).push(b);
    }
    out.clone()
}

// pkg/regex/v016_pcre_regex_tests.blood:21
pub fn v016p_pcre_err(mut pat: &str) -> String {
    match (|| -> Result<_, Refused> {
        Ok({
            let _ = (compile_pcre(&(pat)))?;
            "".to_owned()
        })
    })() {
        Ok(value) => value,
        Err(Refused { why: why, .. }) => why.to_owned(),
    }
}

// pkg/regex/v016_pcre_regex_tests.blood:33
/// v016 P0: AltLits prefilter never traps across input lengths 0..=64
#[test]
fn test_v016_pcre_regex_tests_33() -> Result<(), TestError> {
    let mut pats: [String; 4] = [
        "(?=x)|(?=y)".to_owned(),
        "(?|e|o)".to_owned(),
        "(?:a(?!b))|(?:line)".to_owned(),
        "(?:alpha(?=[0-9]))|(?:beta(?=[0-9]))".to_owned(),
    ];
    for pi in 0..4 {
        let mut m: PcreMatcher = (compile_pcre(&((pats)[pi])))?;
        assert!(PcreMatcher_has_buf_prefilter(&(m), false));
        assert!(PcreMatcher_buf_prefilter_needs_scratch(&(m)));
        let mut sc: PcreScratch = PcreMatcher_scratch(&(m));
        for n in 0..=64 {
            let mut buf_q: Bytes = Vec::<u8>::with_capacity((n + 1));
            for k in 0..n {
                (buf_q).push(if ((k & 3) == 3) { 10u8 } else { b'q' });
            }
            let mut d: &[u8] = (buf_q).as_slice();
            let mut hit: usize = PcreMatcher_find_buf_candidate(&(m), d, 0, false, &mut (sc));
            assert!((hit == n));
            assert!(!(PcreMatcher_is_match(&(m), d)));
            if (n > 0) {
                let mut hit2: usize =
                    PcreMatcher_find_buf_candidate(&(m), d, (n >> 1), false, &mut (sc));
                assert!((hit2 == n));
            };
        }
    }
    let mut m_la: PcreMatcher = (compile_pcre("(?=x)|(?=y)"))?;
    let mut sc_la: PcreScratch = PcreMatcher_scratch(&(m_la));
    assert!(
        (PcreMatcher_find_buf_candidate(
            &(m_la),
            ("qqq\nqqq\n").as_bytes(),
            0,
            false,
            &mut (sc_la)
        ) == 8)
    );
    assert!(!(PcreMatcher_is_match(&(m_la), ("qqq\nqqq\n").as_bytes())));
    let mut m_br: PcreMatcher = (compile_pcre("(?|e|o)"))?;
    let mut sc_br: PcreScratch = PcreMatcher_scratch(&(m_br));
    assert!(
        (PcreMatcher_find_buf_candidate(
            &(m_br),
            ("hello world\n").as_bytes(),
            0,
            false,
            &mut (sc_br)
        ) == 1)
    );
    assert!(
        (PcreMatcher_find_buf_candidate(
            &(m_br),
            ("hello world\n").as_bytes(),
            2,
            false,
            &mut (sc_br)
        ) == 4)
    );
    assert!(
        (PcreMatcher_find_buf_candidate(
            &(m_br),
            ("hello world\n").as_bytes(),
            5,
            false,
            &mut (sc_br)
        ) == 7)
    );
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_br), ("hello world\n").as_bytes()),
        1,
        2
    ));
    let mut m_multi: PcreMatcher = (compile_pcre("(?:a(?!b))|(?:line)"))?;
    let mut sc_m: PcreScratch = PcreMatcher_scratch(&(m_multi));
    assert!(
        (PcreMatcher_find_buf_candidate(
            &(m_multi),
            ("zzz\nqqq\n").as_bytes(),
            0,
            false,
            &mut (sc_m)
        ) == 8)
    );
    assert!(!(PcreMatcher_is_match(&(m_multi), ("zzz\nqqq\n").as_bytes())));
    for n in 8..=16 {
        let mut h: Bytes = Vec::<u8>::with_capacity((n + 1));
        for k in 0..n {
            (h).push(if (k == (n - 1)) { b'e' } else { b'q' });
        }
        let mut sc2: PcreScratch = PcreMatcher_scratch(&(m_br));
        assert!(
            (PcreMatcher_find_buf_candidate(&(m_br), &((h).as_slice()), 0, false, &mut (sc2))
                == (n - 1))
        );
        assert!(pcre_span_eq(
            PcreMatcher_find(&(m_br), &((h).as_slice())),
            (n - 1),
            n
        ));
    }
    Ok(())
}

// pkg/regex/v016_pcre_regex_tests.blood:94
/// v016 P1: PCRE2 paren nesting cap matches rg (249 ok, 250 refused, 50k O(N))
#[test]
fn test_v016_pcre_regex_tests_94() -> Result<(), TestError> {
    let mut p249: String = "".to_owned();
    for _i in 0..249 {
        (p249).push_str("(");
    }
    (p249).push_str("a");
    for _i in 0..249 {
        (p249).push_str(")");
    }
    assert!(pcre_only_semantics(&(p249)));
    let mut m249: PcreMatcher = (compile_pcre(&(p249)))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m249), ("xay").as_bytes()),
        1,
        2
    ));
    let mut p249_alt: String = "".to_owned();
    for _i in 0..249 {
        (p249_alt).push_str("(");
    }
    (p249_alt).push_str("a|b");
    for _i in 0..249 {
        (p249_alt).push_str(")");
    }
    let mut m249_alt: PcreMatcher = (compile_pcre(&(p249_alt)))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m249_alt), ("xby").as_bytes()),
        1,
        2
    ));
    let mut p249_seq: String = "".to_owned();
    for _i in 0..249 {
        (p249_seq).push_str("(");
    }
    (p249_seq).push_str("ab+");
    for _i in 0..249 {
        (p249_seq).push_str(")");
    }
    let mut m249_seq: PcreMatcher = (compile_pcre(&(p249_seq)))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m249_seq), ("xabbby").as_bytes()),
        1,
        5
    ));
    let mut p250: String = "".to_owned();
    for _i in 0..250 {
        (p250).push_str("(");
    }
    (p250).push_str("a");
    for _i in 0..250 {
        (p250).push_str(")");
    }
    assert!(pcre_only_semantics(&(p250)));
    assert!(needs_pcre(&(p250)));
    assert!((v016p_pcre_err(&(p250)) == "parentheses are too deeply nested"));
    let mut p50k: String = "".to_owned();
    for _i in 0..50000 {
        (p50k).push_str("(");
    }
    (p50k).push_str("a");
    for _i in 0..50000 {
        (p50k).push_str(")");
    }
    assert!(pcre_only_semantics(&(p50k)));
    assert!(needs_pcre(&(p50k)));
    assert!((v016p_pcre_err(&(p50k)) == "parentheses are too deeply nested"));
    Ok(())
}

// pkg/regex/v016_pcre_regex_tests.blood:140
/// v016 P1: multi-digit backrefs \\10..\\20, octal fallback, and \\g forms
#[test]
fn test_v016_pcre_regex_tests_140() -> Result<(), TestError> {
    let mut m10: PcreMatcher = (compile_pcre("(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\10"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m10), ("abcdefghijj").as_bytes()),
        0,
        11
    ));
    assert!(!(PcreMatcher_is_match(&(m10), ("abcdefghija0").as_bytes())));
    let mut m12: PcreMatcher = (compile_pcre("(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)\\12\\10"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m12), ("abcdefghijkllj").as_bytes()),
        0,
        14
    ));
    assert!(!(PcreMatcher_is_match(&(m12), ("abcdefghijkla2a0").as_bytes())));
    let mut m_oct10: PcreMatcher = (compile_pcre("(a)(b)(c)(d)(e)(f)(g)(h)(i)\\10"))?;
    let mut h_oct: Bytes = Vec::<u8>::new();
    (h_oct).extend_from_slice(("abcdefghi").as_bytes());
    (h_oct).push(8u8);
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_oct10), &((h_oct).as_slice())),
        0,
        10
    ));
    assert!(!(PcreMatcher_is_match(&(m_oct10), ("abcdefghia0").as_bytes())));
    let mut m_octA: PcreMatcher = (compile_pcre("\\101"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_octA), ("xAy").as_bytes()),
        1,
        2
    ));
    let mut m_oct_long: PcreMatcher = (compile_pcre("^\\123456789$"))?;
    assert!(PcreMatcher_is_match(&(m_oct_long), ("S456789").as_bytes()));
    let mut m_oct0: PcreMatcher = (compile_pcre("\\010"))?;
    let mut h_bs: Bytes = v016p_raw(&([8u8]));
    assert!(PcreMatcher_is_match(&(m_oct0), &((h_bs).as_slice())));
    assert!(needs_pcre("(a)(b)\\g-1"));
    assert!(needs_pcre("(a)(b)\\g{-1}"));
    assert!(needs_pcre("(a)(b)\\g{1}"));
    let mut mg10: PcreMatcher = (compile_pcre("(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)\\g{10}"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(mg10), ("abcdefghijj").as_bytes()),
        0,
        11
    ));
    assert!(!(PcreMatcher_is_match(&(mg10), ("abcdefghija0").as_bytes())));
    let mut mg_rel: PcreMatcher = (compile_pcre("(a)(b)\\g-1"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(mg_rel), ("abb").as_bytes()),
        0,
        3
    ));
    assert!(!(PcreMatcher_is_match(&(mg_rel), ("aba").as_bytes())));
    let mut mg_relb: PcreMatcher = (compile_pcre("(a)(b)\\g{-2}"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(mg_relb), ("aba").as_bytes()),
        0,
        3
    ));
    let mut mfwd_g: PcreMatcher =
        (compile_pcre("^(?:\\g{10}|(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)){2}$"))?;
    assert!(PcreMatcher_is_match(&(mfwd_g), ("abcdefghijj").as_bytes()));
    let mut mfwd_oct: PcreMatcher = (compile_pcre("^(a)(b)(c)(d)(e)(f)(g)(h)(i)\\10(j)$"))?;
    let mut h_oct_fwd: Bytes = Vec::<u8>::new();
    (h_oct_fwd).extend_from_slice(("abcdefghi").as_bytes());
    (h_oct_fwd).push(8u8);
    (h_oct_fwd).extend_from_slice(("j").as_bytes());
    assert!(PcreMatcher_is_match(&(mfwd_oct), &((h_oct_fwd).as_slice())));
    assert!(pcre_refused("(a)\\g<1>"));
    assert!(pcre_refused("(a)\\g'1'"));
    assert!(pcre_refused("(?<x>a)\\g<x>"));
    assert!(pcre_refused("\\999999999"));
    assert!(pcre_refused("(a)\\g{10}"));
    assert!(pcre_refused("(a)\\g{-2}"));
    Ok(())
}

// pkg/regex/v016_pcre_regex_tests.blood:204
/// v016 P1: PCRE2 character classes treat &&, ~~, [ as literals and [a--b] as reversed range
#[test]
fn test_v016_pcre_regex_tests_204() -> Result<(), TestError> {
    assert!(pcre_only_semantics("[a&&b]"));
    assert!(pcre_only_semantics("[a--b]"));
    assert!(pcre_only_semantics("[a~~b]"));
    assert!(pcre_only_semantics("[a[b]"));
    let mut m_amp: PcreMatcher = (compile_pcre("[a&&b]"))?;
    assert!(PcreMatcher_is_match(&(m_amp), ("a").as_bytes()));
    assert!(PcreMatcher_is_match(&(m_amp), ("&").as_bytes()));
    assert!(PcreMatcher_is_match(&(m_amp), ("b").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(m_amp), ("c").as_bytes())));
    let mut m_tilde: PcreMatcher = (compile_pcre("[a~~b]"))?;
    assert!(PcreMatcher_is_match(&(m_tilde), ("a").as_bytes()));
    assert!(PcreMatcher_is_match(&(m_tilde), ("~").as_bytes()));
    assert!(PcreMatcher_is_match(&(m_tilde), ("b").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(m_tilde), ("c").as_bytes())));
    let mut m_lbr: PcreMatcher = (compile_pcre("[a[b]"))?;
    assert!(PcreMatcher_is_match(&(m_lbr), ("[").as_bytes()));
    assert!(PcreMatcher_is_match(&(m_lbr), ("a").as_bytes()));
    assert!(PcreMatcher_is_match(&(m_lbr), ("b").as_bytes()));
    assert!(pcre_refused("[a--b]"));
    assert!(pcre_refused("[a---b]"));
    assert!(pcre_refused("[a--]"));
    let mut m_da: PcreMatcher = (compile_pcre("[--a]"))?;
    assert!(
        ((PcreMatcher_is_match(&(m_da), ("-").as_bytes())
            && PcreMatcher_is_match(&(m_da), ("0").as_bytes()))
            && PcreMatcher_is_match(&(m_da), ("a").as_bytes()))
    );
    let mut m_abc: PcreMatcher = (compile_pcre("[a-b-c]"))?;
    assert!(
        ((PcreMatcher_is_match(&(m_abc), ("a").as_bytes())
            && PcreMatcher_is_match(&(m_abc), ("-").as_bytes()))
            && PcreMatcher_is_match(&(m_abc), ("c").as_bytes()))
    );
    let mut m_pos: PcreMatcher = (compile_pcre("[[:alpha:]]"))?;
    assert!(
        (PcreMatcher_is_match(&(m_pos), ("z").as_bytes())
            && !(PcreMatcher_is_match(&(m_pos), ("9").as_bytes())))
    );
    let mut m_coct: PcreMatcher = (compile_pcre("[\\10]"))?;
    let mut h_bs: Bytes = v016p_raw(&([8u8]));
    assert!(PcreMatcher_is_match(&(m_coct), &((h_bs).as_slice())));
    let mut m_c8: PcreMatcher = (compile_pcre("[\\8]"))?;
    assert!(PcreMatcher_is_match(&(m_c8), ("8").as_bytes()));
    assert!(matches!(pcre_literal_nl_at("[a[b]\n"), Some(5)));
    assert!(matches!(pcre_literal_nl_at("[a-z&&[^aeiou]]\n"), Some(15)));
    let mut m_rust: Matcher = (Matcher_compile(
        "[a-z&&[^aeiou]]",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(is_match(&(m_rust), "b"));
    assert!(!(is_match(&(m_rust), "a")));
    assert!(!(is_match(&(m_rust), "&")));
    Ok(())
}

// pkg/regex/v016_pcre_regex_tests.blood:261
/// v016 P1: [u8] APIs step zero-width matches per byte while str APIs keep scalar step
#[test]
fn test_v016_pcre_regex_tests_261() -> Result<(), TestError> {
    let mut hay: String = "xßy".to_owned();
    let mut hb: Bytes = Vec::<u8>::new();
    (hb).extend_from_slice((hay).as_bytes());
    let mut dv: &[u8] = (hb).as_slice();
    let mut m_emp: Matcher = (Matcher_compile(
        "",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((v016p_spans_fmt(&(find_all_bytes_raw(&(m_emp), dv))) == "0-0,1-1,2-2,3-3,4-4"));
    assert!((v016p_spans_fmt(&(pike_find_all_bytes_raw(&(m_emp), dv))) == "0-0,1-1,2-2,3-3,4-4"));
    assert!(((pike_captures_all_bytes_raw(&(m_emp), dv)).len() == 5));
    let mut m_alt: Matcher = (Matcher_compile(
        "a|",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((v016p_spans_fmt(&(find_all_bytes_raw(&(m_alt), dv))) == "0-0,1-1,2-2,3-3,4-4"));
    assert!((v016p_spans_fmt(&(pike_find_all_bytes_raw(&(m_alt), dv))) == "0-0,1-1,2-2,3-3,4-4"));
    assert!(((pike_captures_all_bytes_raw(&(m_alt), dv)).len() == 5));
    assert!((v016p_spans_fmt(&(find_all_bytes(&(m_emp), dv))) == "0-0,1-1,3-3,4-4"));
    assert!((v016p_spans_fmt(&(pike_find_all_bytes(&(m_emp), dv))) == "0-0,1-1,3-3,4-4"));
    assert!((v016p_spans_fmt(&(find_all_bytes(&(m_alt), dv))) == "0-0,1-1,3-3,4-4"));
    assert!((v016p_spans_fmt(&(pike_find_all_bytes(&(m_alt), dv))) == "0-0,1-1,3-3,4-4"));
    assert!((v016p_spans_fmt(&(find_all(&(m_emp), &(hay)))) == "0-0,1-1,3-3,4-4"));
    assert!((v016p_spans_fmt(&(find_all(&(m_alt), &(hay)))) == "0-0,1-1,3-3,4-4"));
    let mut p_alt: PcreMatcher = (compile_pcre("a|"))?;
    assert!((PcreMatcher_count_all(&(p_alt), ("xßy\n").as_bytes(), true) == 5));
    assert!((PcreMatcher_count_all(&(p_alt), ("xßy").as_bytes(), false) == 5));
    let mut m_ml: Matcher = (Matcher_compile(
        "(?m)\\w*\\s*$",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches_empty_at(&(m_ml), ("x\n\ny\n").as_bytes(), 2));
    assert!(!(matches_empty_at(&(m_ml), ("x\nyz\n").as_bytes(), 2)));
    let mut m_ne: Matcher = (Matcher_compile(
        "x\n",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(!(matches_empty_at(&(m_ne), ("x\n\ny\n").as_bytes(), 2)));
    Ok(())
}

// pkg/regex/v016_pcre_regex_tests.blood:303
/// v016 P1: Unicode \\b on invalid UTF-8 matches rg decode_last across DFA and PikeVM
#[test]
fn test_v016_pcre_regex_tests_303() -> Result<(), TestError> {
    let mut mb: Matcher = (Matcher_compile(
        "\\b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut mnb: Matcher = (Matcher_compile(
        "\\B",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut d1: Bytes = v016p_raw(&([97u8, 98u8, 99u8, 0x80u8, 100u8, 101u8, 102u8]));
    assert!((v016p_spans_fmt(&(find_all_bytes(&(mb), &((d1).as_slice())))) == "0-0,3-3,7-7"));
    assert!((v016p_spans_fmt(&(pike_find_all_bytes(&(mb), &((d1).as_slice())))) == "0-0,3-3,7-7"));
    let mut d2: Bytes = v016p_raw(&([97u8, 98u8, 0x80u8, 99u8, 100u8]));
    assert!((v016p_spans_fmt(&(find_all_bytes(&(mb), &((d2).as_slice())))) == "0-0,2-2,5-5"));
    assert!((v016p_spans_fmt(&(pike_find_all_bytes(&(mb), &((d2).as_slice())))) == "0-0,2-2,5-5"));
    let mut d3: Bytes = v016p_raw(&([97u8, 98u8, 0x80u8, 0x80u8, 99u8, 100u8]));
    assert!((v016p_spans_fmt(&(find_all_bytes(&(mb), &((d3).as_slice())))) == "0-0,2-2,3-3,6-6"));
    assert!(
        (v016p_spans_fmt(&(pike_find_all_bytes(&(mb), &((d3).as_slice())))) == "0-0,2-2,3-3,6-6")
    );
    let mut d4: Bytes = v016p_raw(&([0x80u8, 97u8, 98u8, 99u8]));
    assert!((v016p_spans_fmt(&(find_all_bytes(&(mb), &((d4).as_slice())))) == "1-1,4-4"));
    assert!((v016p_spans_fmt(&(pike_find_all_bytes(&(mb), &((d4).as_slice())))) == "1-1,4-4"));
    let mut d5: Bytes = v016p_raw(&([97u8, 0xc3u8, 98u8]));
    assert!((v016p_spans_fmt(&(find_all_bytes(&(mb), &((d5).as_slice())))) == "0-0,1-1,2-2,3-3"));
    assert!(
        (v016p_spans_fmt(&(pike_find_all_bytes(&(mb), &((d5).as_slice())))) == "0-0,1-1,2-2,3-3")
    );
    let mut d6: Bytes = v016p_raw(&([97u8, 0x80u8, 98u8]));
    assert!((v016p_spans_fmt(&(find_all_bytes(&(mb), &((d6).as_slice())))) == "0-0,1-1,3-3"));
    assert!((v016p_spans_fmt(&(pike_find_all_bytes(&(mb), &((d6).as_slice())))) == "0-0,1-1,3-3"));
    assert!((v016p_spans_fmt(&(find_all_bytes(&(mnb), &((d6).as_slice())))) == "2-2"));
    assert!((v016p_spans_fmt(&(pike_find_all_bytes(&(mnb), &((d6).as_slice())))) == "2-2"));
    let mut d7: Bytes = v016p_raw(
        &([
            97u8, 98u8, 99u8, 0x80u8, 0x80u8, 0x80u8, 0x80u8, 100u8, 101u8, 102u8,
        ]),
    );
    assert!(
        (v016p_spans_fmt(&(find_all_bytes(&(mb), &((d7).as_slice()))))
            == "0-0,3-3,4-4,5-5,6-6,7-7,10-10")
    );
    assert!(
        (v016p_spans_fmt(&(pike_find_all_bytes(&(mb), &((d7).as_slice()))))
            == "0-0,3-3,4-4,5-5,6-6,7-7,10-10")
    );
    let mut dxby: Bytes = Vec::<u8>::new();
    (dxby).extend_from_slice(("xßy").as_bytes());
    assert!((v016p_spans_fmt(&(find_all_bytes_raw(&(mnb), &((dxby).as_slice())))) == "1-1,3-3"));
    assert!(
        (v016p_spans_fmt(&(pike_find_all_bytes_raw(&(mnb), &((dxby).as_slice())))) == "1-1,3-3")
    );
    let mut d_bad2: Bytes = v016p_raw(&([0x80u8, 0x80u8]));
    assert!((v016p_spans_fmt(&(find_all_bytes_raw(&(mnb), &((d_bad2).as_slice())))) == ""));
    assert!((v016p_spans_fmt(&(pike_find_all_bytes_raw(&(mnb), &((d_bad2).as_slice())))) == ""));
    assert!(
        (v016p_spans_fmt(&(find_all_bytes_raw(&(mnb), &((d1).as_slice()))))
            == "1-1,2-2,4-4,5-5,6-6")
    );
    assert!(
        (v016p_spans_fmt(&(pike_find_all_bytes_raw(&(mnb), &((d1).as_slice()))))
            == "1-1,2-2,4-4,5-5,6-6")
    );
    let mut d_bang: Bytes = v016p_raw(&([33u8, 0x80u8, 33u8]));
    assert!(
        (v016p_spans_fmt(&(find_all_bytes_raw(&(mnb), &((d_bang).as_slice())))) == "0-0,2-2,3-3")
    );
    assert!(
        (v016p_spans_fmt(&(pike_find_all_bytes_raw(&(mnb), &((d_bang).as_slice()))))
            == "0-0,2-2,3-3")
    );
    let mut d_b0: Bytes = v016p_raw(&([0x80u8, 33u8]));
    assert!((v016p_spans_fmt(&(find_all_bytes_raw(&(mnb), &((d_b0).as_slice())))) == "2-2"));
    assert!((v016p_spans_fmt(&(pike_find_all_bytes_raw(&(mnb), &((d_b0).as_slice())))) == "2-2"));
    let mut p_nwb: PcreMatcher = (compile_pcre("\\B"))?;
    assert!((PcreMatcher_count_all(&(p_nwb), &((dxby).as_slice()), false) == 2));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(p_nwb), &((dxby).as_slice()), 0),
        1,
        1
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(p_nwb), &((dxby).as_slice()), 2),
        3,
        3
    ));
    assert!((PcreMatcher_count_all(&(p_nwb), &((d_bad2).as_slice()), false) == 2));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(p_nwb), &((d_bad2).as_slice()), 0),
        0,
        0
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(p_nwb), &((d_bad2).as_slice()), 1),
        2,
        2
    ));
    assert!((PcreMatcher_count_all(&(p_nwb), &((d1).as_slice()), false) == 4));
    let mut d_b2: Bytes = v016p_raw(&([33u8, 0x80u8, 0x80u8, 33u8]));
    assert!((PcreMatcher_count_all(&(p_nwb), &((d_b2).as_slice()), false) == 4));
    let mut d_han: Bytes = Vec::<u8>::new();
    (d_han).extend_from_slice(("x中y").as_bytes());
    assert!((PcreMatcher_count_all(&(p_nwb), &((d_han).as_slice()), false) == 2));
    let mut d_emo: Bytes = Vec::<u8>::new();
    (d_emo).extend_from_slice(("x😀y").as_bytes());
    assert!((PcreMatcher_count_all(&(p_nwb), &((d_emo).as_slice()), false) == 0));
    let mut p_nwb_a: PcreMatcher = (compile_pcre("(?-u)\\B"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(p_nwb_a), &((dxby).as_slice()), 2),
        2,
        2
    ));
    let mut mb_ascii: Matcher = (Matcher_compile_with_unicode(
        "\\b",
        &(ascii()),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(
        (v016p_spans_fmt(&(find_all_bytes(&(mb_ascii), &((d1).as_slice())))) == "0-0,3-3,4-4,7-7")
    );
    let mut mw: Matcher = (Matcher_compile(
        "def",
        CompileOptions {
            word: true,
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find_bytes(&(mw), &((d1).as_slice())), None));
    Ok(())
}

// pkg/regex/v016_pcre_regex_tests.blood:397
/// v016 P2: Aho-Corasick depth-bounded lookahead preserves leftmost-first with long outliers
#[test]
fn test_v016_pcre_regex_tests_397() -> Result<(), TestError> {
    let mut needles: Vec<String> = Vec::<String>::new();
    let mut long200: String = "".to_owned();
    for _i in 0..200 {
        (long200).push_str("z");
    }
    (needles).push(long200.to_owned());
    (needles).push("bc".to_owned());
    (needles).push("abcd".to_owned());
    (needles).push("ab".to_owned());
    (needles).push("abc".to_owned());
    for k in 0..70 {
        (needles).push(format!("kw_{}_end", k));
    }
    let mut ac: AhoCorasick = match aho_build(&(needles)) {
        Some(value) => value.clone(),
        None => {
            assert!(false);
            return Ok(());
        }
    };
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac), ("xxabcdyy").as_bytes(), 0),
        Some(Span { lo: 2, hi: 6 })
    ));
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac), ("xxabxyy").as_bytes(), 0),
        Some(Span { lo: 2, hi: 4 })
    ));
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac), ("xxabcxyy").as_bytes(), 0),
        Some(Span { lo: 2, hi: 4 })
    ));
    assert!(matches!(
        AhoCorasick_find_bytes_at(&(ac), ("--kw_42_end--").as_bytes(), 0),
        Some(Span { lo: 2, hi: 11 })
    ));
    Ok(())
}
