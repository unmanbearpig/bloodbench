// Ported from pkg/regex/parse_bounds_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/parse_bounds_tests.blood:5
pub fn pb_distinct_scalars(mut n: usize) -> String {
    let mut out: String = "".to_owned();
    for i in 0..n {
        (out).push_scalar(((0x0100usize + i) as u32));
    }
    out.to_owned()
}

// pkg/regex/parse_bounds_tests.blood:14
pub fn pb_repeat_class(mut unit: &str, mut n: usize) -> String {
    format!("[{}]", unit.repeat(n))
}

// pkg/regex/parse_bounds_tests.blood:18
pub fn pb_comment_pat(mut total_len: usize) -> String {
    format!("(?#{})a", "a".repeat((total_len - 5usize)))
}

// pkg/regex/parse_bounds_tests.blood:23
pub fn pb_parse_eq(mut a: &str, mut b: &str) -> Result<bool, Refused> {
    Ok({
        let mut pa: Parsed = (parse_runtime(&(a)))?;
        let mut pb: Parsed = (parse_runtime(&(b)))?;
        if (((pa.sets).len() != 1usize) || ((pb.sets).len() != 1usize)) {
            return Ok(false);
        };
        pat_set_eq(&((pa.sets)[0usize]), &((pb.sets)[0usize]))
    })
}

// pkg/regex/parse_bounds_tests.blood:30
pub fn pb_check_match_parity(mut m1: &Matcher, mut m2: &Matcher) -> () {
    let mut samples: &[String] = &([
        "a".to_owned(),
        "Z".to_owned(),
        "0".to_owned(),
        "_".to_owned(),
        "-".to_owned(),
        " ".to_owned(),
        "\n".to_owned(),
        "\r".to_owned(),
        "!".to_owned(),
        ".".to_owned(),
        "&".to_owned(),
        "~".to_owned(),
        "é".to_owned(),
        "É".to_owned(),
        "ſ".to_owned(),
        "K".to_owned(),
        "丁".to_owned(),
        "٠".to_owned(),
        "—".to_owned(),
        "😀".to_owned(),
        "\u{0301}".to_owned(),
    ]);
    for s in (samples).iter().cloned() {
        assert!((Matcher_matches(&(*m1), &(s)) == Matcher_matches(&(*m2), &(s))));
        assert!((is_match(&(*m1), &(s)) == is_match(&(*m2), &(s))));
    }
    assert!((is_match_bytes(&(*m1), b"\xff") == is_match_bytes(&(*m2), b"\xff")));
    assert!((is_match_bytes(&(*m1), b"a\xff") == is_match_bytes(&(*m2), b"a\xff")));
}

// pkg/regex/parse_bounds_tests.blood:43
pub fn pb_check_pcre_parity(mut m1: &PcreMatcher, mut m2: &PcreMatcher) -> () {
    let mut samples: &[String] = &([
        "a".to_owned(),
        "Z".to_owned(),
        "0".to_owned(),
        "_".to_owned(),
        "-".to_owned(),
        " ".to_owned(),
        "\n".to_owned(),
        "!".to_owned(),
        "é".to_owned(),
        "丁".to_owned(),
        "٠".to_owned(),
        "—".to_owned(),
        "😀".to_owned(),
        "\u{0301}".to_owned(),
    ]);
    for s in (samples).iter().cloned() {
        assert!(
            (PcreMatcher_is_match(&(*m1), (s).as_bytes())
                == PcreMatcher_is_match(&(*m2), (s).as_bytes()))
        );
    }
    assert!((PcreMatcher_is_match(&(*m1), b"\xff") == PcreMatcher_is_match(&(*m2), b"\xff")));
}

// pkg/regex/parse_bounds_tests.blood:53
/// repeated \\w class stays bounded in allocations and matches [\\w]
#[test]
fn test_parse_bounds_tests_53() -> Result<(), TestError> {
    let mut one_pat: String = "[\\w]".to_owned();
    let mut many_pat: String = pb_repeat_class("\\w", 2048usize);
    let mut warm: Parsed = (parse_runtime(&(one_pat)))?;
    let mut word_ranges: usize = (((warm.sets)[0usize]).ranges).len();
    assert!(((word_ranges > 0usize) && (word_ranges < 2048usize)));
    let mut a0: usize = std_perf_heap_allocs();
    let mut b0: usize = std_perf_heap_bytes();
    let mut p1: Parsed = (parse_runtime(&(one_pat)))?;
    let mut a_one: usize = (std_perf_heap_allocs() - a0);
    let mut b_one: usize = (std_perf_heap_bytes() - b0);
    let mut a1: usize = std_perf_heap_allocs();
    let mut b1: usize = std_perf_heap_bytes();
    let mut pn: Parsed = (parse_runtime(&(many_pat)))?;
    let mut a_many: usize = (std_perf_heap_allocs() - a1);
    let mut b_many: usize = (std_perf_heap_bytes() - b1);
    assert!((((p1.sets).len() == 1usize) && ((pn.sets).len() == 1usize)));
    assert!(pat_set_eq(&((p1.sets)[0usize]), &((pn.sets)[0usize])));
    assert!(((((pn.sets)[0usize]).ranges).len() == word_ranges));
    assert!((b_many <= (b_one + 65_536usize)));
    assert!((a_many <= (a_one + 16usize)));
    let mut _pw: PcreMatcher = (compile_pcre(&(one_pat)))?;
    let mut pa0: usize = std_perf_heap_allocs();
    let mut pb0: usize = std_perf_heap_bytes();
    let mut pm1: PcreMatcher = (compile_pcre(&(one_pat)))?;
    let mut pa_one: usize = (std_perf_heap_allocs() - pa0);
    let mut pb_one: usize = (std_perf_heap_bytes() - pb0);
    let mut pa1: usize = std_perf_heap_allocs();
    let mut pb1: usize = std_perf_heap_bytes();
    let mut pmn: PcreMatcher = (compile_pcre(&(many_pat)))?;
    let mut pa_many: usize = (std_perf_heap_allocs() - pa1);
    let mut pb_many: usize = (std_perf_heap_bytes() - pb1);
    assert!((pa_many <= (pa_one + 16usize)));
    assert!((pb_many <= (pb_one + 65_536usize)));
    pb_check_pcre_parity(&(pm1), &(pmn));
    let mut m1: Matcher = (Matcher_compile(
        &(one_pat),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut mn: Matcher = (Matcher_compile(
        &(many_pat),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    pb_check_match_parity(&(m1), &(mn));
    Ok(())
}

// pkg/regex/parse_bounds_tests.blood:105
/// repeated large non-shorthand classes, nested classes, negation, and set ops stay exact
#[test]
fn test_parse_bounds_tests_105() -> Result<(), TestError> {
    assert!((pb_parse_eq(&(pb_repeat_class("\\W", 128usize)), "[\\W]"))?);
    assert!((pb_parse_eq(&(pb_repeat_class("\\d", 128usize)), "[\\d]"))?);
    assert!((pb_parse_eq(&(pb_repeat_class("\\s", 128usize)), "[\\s]"))?);
    assert!((pb_parse_eq(&(pb_repeat_class("\\w\\W", 64usize)), "[\\w\\W]"))?);
    assert!((pb_parse_eq(&(pb_repeat_class("\\p{L}", 64usize)), "[\\p{L}]"))?);
    assert!((pb_parse_eq(&(pb_repeat_class("[\\w]", 64usize)), "[\\w]"))?);
    assert!((pb_parse_eq(&(format!("[^{}]", "\\w".repeat(128usize))), "[^\\w]"))?);
    assert!(
        (pb_parse_eq(
            &(format!("(?-u){}", pb_repeat_class("\\w", 128usize))),
            "(?-u)[\\w]"
        ))?
    );
    assert!((pb_parse_eq(&(pb_repeat_class("-", 1024usize)), "[-]"))?);
    assert!(
        (pb_parse_eq(
            &(format!(
                "[{}&&[a-z{}]]",
                "\\w".repeat(64usize),
                "\\d".repeat(64usize)
            )),
            "[\\w&&[a-z\\d]]"
        ))?
    );
    assert!(
        (pb_parse_eq(
            &(format!("[{}--[{}]]", "\\w".repeat(64usize), "\\d".repeat(64usize))),
            "[\\w--\\d]"
        ))?
    );
    assert!(
        (pb_parse_eq(
            &(format!("[{}~~[{}a!]]", "\\w".repeat(64usize), "\\d".repeat(64usize))),
            "[\\w~~[\\da!]]"
        ))?
    );
    let mut nested_one: String = "[\\w]".to_owned();
    let mut nested_many: String = pb_repeat_class("[\\w]", 256usize);
    let mut _nw: Parsed = (parse_runtime(&(nested_one)))?;
    let mut nb0: usize = std_perf_heap_bytes();
    let mut np: Parsed = (parse_runtime(&(nested_many)))?;
    let mut nb_many: usize = (std_perf_heap_bytes() - nb0);
    assert!(((np.sets).len() == 1usize));
    assert!((nb_many < 6_000_000usize));
    let mut all_w: Parsed = (parse_runtime(&(pb_repeat_class("\\w\\W", 64usize))))?;
    assert!(((((all_w.sets)[0usize]).ranges).len() == 1usize));
    let mut bad_range: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_runtime("[\\w\\w-a]"))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => true,
    };
    assert!(bad_range);
    let mut bad_range_x: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_runtime("(?x)[\\w\\w # gap\n -a]"))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => true,
    };
    assert!(bad_range_x);
    assert!((pb_parse_eq("[\\w\\w--a]", "[\\w--a]"))?);
    let mut pcre_dash: PcreMatcher = (compile_pcre("[\\w\\w-a]"))?;
    assert!(
        (((PcreMatcher_is_match(&(pcre_dash), ("-").as_bytes())
            && PcreMatcher_is_match(&(pcre_dash), ("a").as_bytes()))
            && PcreMatcher_is_match(&(pcre_dash), ("é").as_bytes()))
            && !(PcreMatcher_is_match(&(pcre_dash), ("!").as_bytes())))
    );
    let mut odd_a: String = "[".to_owned();
    let mut odd_b: String = "[".to_owned();
    for i in 0usize..400usize {
        let mut cp: u32 = ((0x0100usize + (i * 2usize)) as u32);
        (odd_a).push_scalar(cp);
        (odd_a).push_scalar(cp);
        (odd_b).push_scalar(cp);
    }
    (odd_a).push_str("]");
    (odd_b).push_str("]");
    assert!((pb_parse_eq(&(odd_a), &(odd_b)))?);
    let mut p_odd: Parsed = (parse_runtime(&(odd_a)))?;
    assert!(((((p_odd.sets)[0usize]).ranges).len() == 400usize));
    let mut mix_a: String = "[".to_owned();
    for i in 0usize..400usize {
        (mix_a).push_scalar(((0x0100usize + (i * 2usize)) as u32));
    }
    for i in 0usize..400usize {
        (mix_a).push_scalar(((0x0100usize + ((399usize - i) * 2usize)) as u32));
    }
    (mix_a).push_str("]");
    assert!((pb_parse_eq(&(mix_a), &(odd_b)))?);
    assert!(pat_ranges_subset(
        &((((p_odd.sets)[0usize]).ranges).as_slice()),
        &((((p_odd.sets)[0usize]).ranges).as_slice())
    ));
    assert!(
        !(pat_ranges_subset(
            &((((p_odd.sets)[0usize]).ranges).as_slice()),
            &(((pat_one(0x0101usize)).ranges).as_slice())
        ))
    );
    let mut pairs: &[(String, String)] = &([
        (format!("[^{}]", "\\w".repeat(64usize)), "[^\\w]".to_owned()),
        (
            format!("[[{}][{}]]", "\\w".repeat(32usize), "\\d".repeat(32usize)),
            "[\\w\\d]".to_owned(),
        ),
        (
            format!("[{}--[{}]]", "\\w".repeat(32usize), "\\d".repeat(32usize)),
            "[\\w--\\d]".to_owned(),
        ),
        (
            format!("[{}&&[a-z0-9_]]", "\\w".repeat(32usize)),
            "[\\w&&[a-z0-9_]]".to_owned(),
        ),
        (
            format!("[{}~~[a-z!]]", "\\w".repeat(32usize)),
            "[\\w~~[a-z!]]".to_owned(),
        ),
    ]);
    let mut opts: CompileOptions = CompileOptions {
        budget: BudgetMode::Runtime,
        unicode: true,
        ucp: false,
        word: false,
        longest: false,
        dialect: Dialect::Default,
    };
    for pair in (pairs).iter().cloned() {
        let (a, b) = pair.clone();
        pb_check_match_parity(
            &((Matcher_compile(&(a), opts))?),
            &((Matcher_compile(&(b), opts))?),
        );
    }
    let mut posix_opts: CompileOptions = CompileOptions {
        budget: BudgetMode::Runtime,
        ucp: true,
        dialect: Dialect::PosixEre,
        unicode: true,
        word: false,
        longest: false,
    };
    let mut pm1: Matcher = (Matcher_compile("[[:alpha:]]", posix_opts))?;
    let mut pm2: Matcher = (Matcher_compile(&(pb_repeat_class("[:alpha:]", 64usize)), posix_opts))?;
    pb_check_match_parity(&(pm1), &(pm2));
    Ok(())
}

// pkg/regex/parse_bounds_tests.blood:208
/// distinct-atom cap is enforced eagerly during parsing without breaking the exact cap
#[test]
fn test_parse_bounds_tests_208() -> Result<(), TestError> {
    let mut c512: String = pb_distinct_scalars(PAT_ATOMS);
    (c512).push_scalar(0x0100u32);
    let mut pc: Parsed = (parse_unicode(&(c512)))?;
    assert!(((pc.sets).len() == PAT_ATOMS));
    let mut c513_tail: String = pb_distinct_scalars((PAT_ATOMS + 100usize));
    let mut cp: Parser = pat_parser(&(c513_tail), true);
    let mut cast = pcre_ast_new();
    let mut c_refused: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (pat_tree(&mut (cp), &(empty_unicode()), &mut (cast)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            to: to,
            why: why,
        }) => {
            (((from == 0usize) && (to == c513_tail.len()))
                && (why == "a pattern may name at most 512 distinct atoms"))
        }
    };
    assert!(((c_refused && ((cp.sets).len() == PAT_ATOMS)) && (cp.at < c513_tail.len())));
    let mut r_cap: usize = PAT_RUNTIME_ATOMS;
    assert!((r_cap == 16_384usize));
    let mut r_ok: String = pb_distinct_scalars(r_cap);
    (r_ok).push_scalar(0x0100u32);
    let mut pr: Parsed = (parse_runtime(&(r_ok)))?;
    assert!(((pr.sets).len() == r_cap));
    let mut r_over: String = pb_distinct_scalars((r_cap + 4096usize));
    (r_over).push_str("(");
    let mut rp: Parser = pat_parser(&(r_over), true);
    rp.budget = BudgetMode::Runtime;
    let mut rast = pcre_ast_new();
    let mut r_refused: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (pat_tree(&mut (rp), &(empty_unicode()), &mut (rast)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            to: to,
            why: why,
        }) => {
            (((from == 0usize) && (to == r_over.len()))
                && (why == "a pattern may name at most 16384 distinct atoms"))
        }
    };
    assert!(((r_refused && ((rp.sets).len() == r_cap)) && (rp.at < r_over.len())));
    let mut pr_refused: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_runtime(&(r_over)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            to: to,
            why: why,
        }) => {
            (((from == 0usize) && (to == r_over.len()))
                && (why == "a pattern may name at most 16384 distinct atoms"))
        }
    };
    assert!(pr_refused);
    Ok(())
}

// pkg/regex/parse_bounds_tests.blood:253
/// compile_pcre_with enforces the 1 MiB runtime pattern length cap
#[test]
fn test_parse_bounds_tests_253() -> Result<(), TestError> {
    let mut limit: usize = PAT_RUNTIME_BYTES;
    assert!((limit == 1_048_576usize));
    let mut at_cap: String = pb_comment_pat(limit);
    assert!((at_cap.len() == limit));
    let mut ok_m: PcreMatcher = (compile_pcre_with(
        &(at_cap),
        PcreOptions {
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
            need_captures: true,
        },
    ))?;
    assert!(
        (PcreMatcher_is_match(&(ok_m), ("a").as_bytes())
            && !(PcreMatcher_is_match(&(ok_m), ("b").as_bytes())))
    );
    let mut over_one: String = pb_comment_pat((limit + 1usize));
    let mut r1: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (compile_pcre_with(
                &(over_one),
                PcreOptions {
                    case_insensitive: false,
                    multi_line: false,
                    dot_all: false,
                    crlf: false,
                    need_captures: true,
                },
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            to: to,
            why: why,
        }) => {
            (((from == limit) && (to == over_one.len()))
                && (why == "a pattern may be at most 1048576 bytes"))
        }
    };
    assert!(r1);
    let mut over_big: String = format!("(?#{})a", "a".repeat(1_100_000usize));
    let mut r_big: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (compile_pcre_with(
                &(over_big),
                PcreOptions {
                    case_insensitive: false,
                    multi_line: false,
                    dot_all: false,
                    crlf: false,
                    need_captures: true,
                },
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            to: to,
            why: why,
        }) => {
            (((from == limit) && (to == over_big.len()))
                && (why == "a pattern may be at most 1048576 bytes"))
        }
    };
    assert!(r_big);
    let mut over_lit: String = "a".repeat((limit + 1usize));
    let mut r_lit: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (compile_pcre_with(
                &(over_lit),
                PcreOptions {
                    case_insensitive: false,
                    multi_line: false,
                    dot_all: false,
                    crlf: false,
                    need_captures: true,
                },
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            to: to,
            why: why,
        }) => {
            (((from == limit) && (to == over_lit.len()))
                && (why == "a pattern may be at most 1048576 bytes"))
        }
    };
    assert!(r_lit);
    let mut utf8_pat: String = format!("(?#{}é)a", "a".repeat((limit - 4usize)));
    let mut r_utf8: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (compile_pcre_with(
                &(utf8_pat),
                PcreOptions {
                    case_insensitive: false,
                    multi_line: false,
                    dot_all: false,
                    crlf: false,
                    need_captures: true,
                },
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            to: to,
            why: why,
        }) => {
            ((((from == (limit - 1usize)) && (to == utf8_pat.len()))
                && ((&(utf8_pat)[from..to]) == "é)a"))
                && (why == "a pattern may be at most 1048576 bytes"))
        }
    };
    assert!(r_utf8);
    Ok(())
}

// pkg/regex/parse_bounds_tests.blood:299
pub fn pb_assert_pcre_node_cap_refused(mut pat: &str) -> () {
    let mut refused: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (compile_pcre_with(
                &(pat),
                PcreOptions {
                    case_insensitive: false,
                    multi_line: false,
                    dot_all: false,
                    crlf: false,
                    need_captures: true,
                },
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { why: why, .. }) => (why == "pattern exceeds the 16384 AST node budget"),
    };
    assert!(refused);
}

// pkg/regex/parse_bounds_tests.blood:306
pub fn pb_assert_pcre_atom_cap_refused(mut pat: &str, mut cap: usize) -> () {
    let mut refused: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (compile_pcre_with(
                &(pat),
                PcreOptions {
                    case_insensitive: false,
                    multi_line: false,
                    dot_all: false,
                    crlf: false,
                    need_captures: true,
                },
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            to: to,
            why: why,
        }) => {
            (((from == 0usize) && (to == (*pat).len()))
                && (why == format!("a pattern may name at most {} distinct atoms", cap)))
        }
    };
    assert!(refused);
}

// pkg/regex/parse_bounds_tests.blood:314
pub fn pb_assert_parse_atom_cap_refused(mut pat: &str, mut cap: usize) -> () {
    let mut refused: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_unicode(&(pat)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            to: to,
            why: why,
        }) => {
            (((from == 0usize) && (to == (*pat).len()))
                && (why == format!("a pattern may name at most {} distinct atoms", cap)))
        }
    };
    assert!(refused);
}

// pkg/regex/parse_bounds_tests.blood:322
pub fn pb_assert_dialect_atom_cap_refused(
    mut pat: &str,
    mut dialect: Dialect,
    mut cap: usize,
) -> () {
    let mut refused: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_with_dialect(
                &(pat),
                &(empty_unicode()),
                true,
                BudgetMode::ConstBounded,
                Flags {
                    icase: false,
                    unicode: true,
                    dotall: false,
                    multiline: false,
                    crlf: false,
                    extended: false,
                    swap_greed: false,
                },
                false,
                false,
                dialect,
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            to: to,
            why: why,
        }) => {
            (((from == 0usize) && (to == (*pat).len()))
                && (why == format!("a pattern may name at most {} distinct atoms", cap)))
        }
    };
    assert!(refused);
}

// pkg/regex/parse_bounds_tests.blood:336
/// compile_pcre_with, POSIX dialects, and non-symbol escapes enforce distinct-atom caps
#[test]
fn test_parse_bounds_tests_336() -> Result<(), TestError> {
    let mut r_cap: usize = PAT_RUNTIME_ATOMS;
    let mut ok_p: String = pb_distinct_scalars((PCRE_MAX_NODES - 1usize));
    let mut ok_m: PcreMatcher = (compile_pcre_with(
        &(ok_p),
        PcreOptions {
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
            need_captures: true,
        },
    ))?;
    assert!(PcreMatcher_is_match(&(ok_m), (ok_p).as_bytes()));
    let mut base_p: String = pb_distinct_scalars(r_cap);
    pb_assert_pcre_node_cap_refused(&(base_p));
    let mut dup_p: String = (base_p).to_owned();
    (dup_p).push_scalar(0x0100u32);
    pb_assert_pcre_node_cap_refused(&(dup_p));
    let mut over_p: String = (base_p).to_owned();
    (over_p).push_scalar(((0x0100usize + r_cap) as u32));
    pb_assert_pcre_atom_cap_refused(&(over_p), r_cap);
    let mut b_p: String = (base_p).to_owned();
    (b_p).push_str("\\b");
    pb_assert_pcre_atom_cap_refused(&(b_p), r_cap);
    let mut nb_p: String = (base_p).to_owned();
    (nb_p).push_str("\\B");
    pb_assert_pcre_atom_cap_refused(&(nb_p), r_cap);
    let mut oct_p: String = (base_p).to_owned();
    (oct_p).push_str("\\01");
    pb_assert_pcre_atom_cap_refused(&(oct_p), r_cap);
    let mut r_p: String = (base_p).to_owned();
    (r_p).push_str("\\R");
    pb_assert_pcre_atom_cap_refused(&(r_p), r_cap);
    let mut r_two: String = pb_distinct_scalars((r_cap - 1usize));
    (r_two).push_str("\\R");
    pb_assert_pcre_atom_cap_refused(&(r_two), r_cap);
    let mut r_three: String = pb_distinct_scalars((r_cap - 2usize));
    (r_three).push_str("\\R");
    pb_assert_pcre_atom_cap_refused(&(r_three), r_cap);
    let mut r_four: String = pb_distinct_scalars((r_cap - 3usize));
    (r_four).push_str("\\R");
    pb_assert_pcre_node_cap_refused(&(r_four));
    let mut ub_p: String = pb_distinct_scalars(PAT_ATOMS);
    (ub_p).push_str("\\b");
    pb_assert_parse_atom_cap_refused(&(ub_p), PAT_ATOMS);
    let mut ub_upper_p: String = pb_distinct_scalars(PAT_ATOMS);
    (ub_upper_p).push_str("\\B");
    pb_assert_parse_atom_cap_refused(&(ub_upper_p), PAT_ATOMS);
    let mut bre_pat: String = pb_distinct_scalars(PAT_ATOMS);
    let mut bre_ok: Parsed = (parse_with_dialect(
        &(bre_pat),
        &(empty_unicode()),
        true,
        BudgetMode::ConstBounded,
        Flags {
            icase: false,
            unicode: true,
            dotall: false,
            multiline: false,
            crlf: false,
            extended: false,
            swap_greed: false,
        },
        false,
        false,
        Dialect::PosixBre,
    ))?;
    assert!(((bre_ok.sets).len() == PAT_ATOMS));
    let mut ere_ok: Parsed = (parse_with_dialect(
        &(bre_pat),
        &(empty_unicode()),
        true,
        BudgetMode::ConstBounded,
        Flags {
            icase: false,
            unicode: true,
            dotall: false,
            multiline: false,
            crlf: false,
            extended: false,
            swap_greed: false,
        },
        false,
        false,
        Dialect::PosixEre,
    ))?;
    assert!(((ere_ok.sets).len() == PAT_ATOMS));
    let mut over_atoms: String = pb_distinct_scalars((PAT_ATOMS + 1usize));
    pb_assert_dialect_atom_cap_refused(&(over_atoms), Dialect::PosixBre, PAT_ATOMS);
    pb_assert_dialect_atom_cap_refused(&(over_atoms), Dialect::PosixEre, PAT_ATOMS);
    Ok(())
}
