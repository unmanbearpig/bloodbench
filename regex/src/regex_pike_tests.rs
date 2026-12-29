// Ported from pkg/regex/regex_pike_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/regex_pike_tests.blood:5
pub fn pk_refused(mut pat: &str) -> bool {
    match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile(
                &(pat),
                CompileOptions {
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
        Err(Refused { .. }) => true,
    }
}

// pkg/regex/regex_pike_tests.blood:9
pub fn pk_spans_fmt(mut xs: &Vec<Span>) -> String {
    let mut out: String = "".to_owned();
    for i in 0..(*xs).len() {
        if (i > 0) {
            (out).push_str(",");
        };
        let mut sp: Span = (*xs)[i];
        (out).push_str(&(format!("{}-{}", sp.lo, sp.hi)));
    }
    out.to_owned()
}

// pkg/regex/regex_pike_tests.blood:19
pub fn pk_push_str(mut b: &mut Vec<u8>, mut s: &str) -> () {
    let mut at: usize = (*b).len();
    for _i in 0..(*s).len() {
        (*b).push(0u8);
    }
    (*b).copy_from_str(at, s.to_owned(), 0, (*s).len());
}

// pkg/regex/regex_pike_tests.blood:25
pub fn pk_span_eq(mut a: Option<Span>, mut b: Option<Span>) -> bool {
    match a {
        None => {
            matches!(b, None)
        }
        Some(sa) => match b {
            Some(sb) => ((sa.lo == sb.lo) && (sa.hi == sb.hi)),
            None => false,
        },
    }
}

// pkg/regex/regex_pike_tests.blood:35
pub fn pk_spans_eq(mut a: &Vec<Span>, mut b: &Vec<Span>) -> bool {
    if ((*a).len() != (*b).len()) {
        return false;
    };
    for i in 0..(*a).len() {
        let mut sa: Span = (*a)[i];
        let mut sb: Span = (*b)[i];
        if ((sa.lo != sb.lo) || (sa.hi != sb.hi)) {
            return false;
        };
    }
    true
}

// pkg/regex/regex_pike_tests.blood:45
/// pike: numbered and named captures on flat-DFA Matcher
#[test]
fn test_regex_pike_tests_45() -> Result<(), TestError> {
    let mut m: Matcher = (Matcher_compile(
        "(?P<y>\\d{4})-(?<m>\\d{2})-(?<d>\\d{2})",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_has_flat_dfa(&(m)));
    let mut names: &[String] = Matcher_capture_names(&(m));
    assert!(
        ((((names.len() == 3) && ((names)[0] == "y")) && ((names)[1] == "m"))
            && ((names)[2] == "d"))
    );
    assert!(matches!(Matcher_capture_index(&(m), "y"), Some(1)));
    assert!(matches!(Matcher_capture_index(&(m), "m"), Some(2)));
    assert!(matches!(Matcher_capture_index(&(m), "d"), Some(3)));
    assert!(matches!(Matcher_capture_index(&(m), "missing"), None));
    assert!(matches!(Matcher_capture_index(&(m), ""), None));
    let mut hay: String = "dates: 2026-12-07 and 1999-01-31!".to_owned();
    match Matcher_captures(&(m), &(hay)) {
        Some(c) => {
            assert!((Captures_len(&(c)) == 4));
            assert!(matches!(
                Captures_get(&(c), 0),
                Some(Span { lo: 7, hi: 17 })
            ));
            assert!(matches!(Captures_group(&(c), 0), Some((7, 17))));
            assert!(matches!(
                Captures_name(&(c), "y"),
                Some(Span { lo: 7, hi: 11 })
            ));
            assert!(matches!(Captures_named(&(c), "m"), Some((12, 14))));
            assert!(matches!(
                Captures_name(&(c), "d"),
                Some(Span { lo: 15, hi: 17 })
            ));
            assert!(matches!(Captures_name(&(c), "nope"), None));
            assert!(matches!(Captures_get(&(c), 4), None));
            assert!(matches!(
                (Captures_text(&(c), &(hay), 0)).as_deref(),
                Some("2026-12-07")
            ));
            assert!(matches!(
                (Captures_text(&(c), &(hay), 1)).as_deref(),
                Some("2026")
            ));
            assert!(matches!(
                (Captures_text(&(c), &(hay), 2)).as_deref(),
                Some("12")
            ));
            assert!(matches!(
                (Captures_text(&(c), &(hay), 3)).as_deref(),
                Some("07")
            ));
            assert!(matches!(Captures_text(&(c), &(hay), 4), None));
        }
        None => {
            assert!(false)
        }
    };
    match Matcher_captures_at(&(m), &(hay), 17) {
        Some(c2) => {
            assert!(matches!(
                (Captures_text(&(c2), &(hay), 0)).as_deref(),
                Some("1999-01-31")
            ));
            assert!(matches!(
                (Captures_text(&(c2), &(hay), 1)).as_deref(),
                Some("1999")
            ));
        }
        None => {
            assert!(false)
        }
    };
    assert!(matches!(
        Matcher_captures_at(&(m), &(hay), (hay.len() + 1)),
        None
    ));
    let mut all: Vec<Captures> = Matcher_captures_all(&(m), &(hay));
    assert!(((all).len() == 2));
    assert!(matches!(
        (Captures_text(&((all)[0]), &(hay), 0)).as_deref(),
        Some("2026-12-07")
    ));
    assert!(matches!(
        (Captures_text(&((all)[1]), &(hay), 0)).as_deref(),
        Some("1999-01-31")
    ));
    assert!(matches!(
        (Captures_text(&((all)[1]), &(hay), 3)).as_deref(),
        Some("31")
    ));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:95
/// pike: optional unmatched, nested, failed branch, repeated last-win, and leftmost-first captures
#[test]
fn test_regex_pike_tests_95() -> Result<(), TestError> {
    let mut m_opt: Matcher = (Matcher_compile(
        "(a)?(b)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    match Matcher_captures(&(m_opt), "b") {
        Some(c) => {
            assert!((Captures_len(&(c)) == 3));
            assert!(matches!(Captures_get(&(c), 0), Some(Span { lo: 0, hi: 1 })));
            assert!(matches!(Captures_get(&(c), 1), None));
            assert!(matches!(Captures_text(&(c), "b", 1), None));
            assert!(matches!(
                (Captures_text(&(c), "b", 2)).as_deref(),
                Some("b")
            ));
        }
        None => {
            assert!(false)
        }
    };
    let mut m_nest: Matcher = (Matcher_compile(
        "(?<outer>(a)(?<inner>b))",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut nn: &[String] = Matcher_capture_names(&(m_nest));
    assert!(
        ((((nn.len() == 3) && ((nn)[0] == "outer")) && ((nn)[1] == "")) && ((nn)[2] == "inner"))
    );
    match Matcher_captures(&(m_nest), "zzabqq") {
        Some(c) => {
            assert!(matches!(
                (Captures_text(&(c), "zzabqq", 1)).as_deref(),
                Some("ab")
            ));
            assert!(matches!(
                (Captures_text(&(c), "zzabqq", 2)).as_deref(),
                Some("a")
            ));
            assert!(matches!(
                (Captures_text(&(c), "zzabqq", 3)).as_deref(),
                Some("b")
            ));
            assert!(matches!(
                Captures_name(&(c), "outer"),
                Some(Span { lo: 2, hi: 4 })
            ));
            assert!(matches!(
                Captures_name(&(c), "inner"),
                Some(Span { lo: 3, hi: 4 })
            ));
        }
        None => {
            assert!(false)
        }
    };
    let mut m_fail: Matcher = (Matcher_compile(
        "((a)c)?ab",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    match Matcher_captures(&(m_fail), "ab") {
        Some(c) => {
            assert!(matches!(Captures_get(&(c), 0), Some(Span { lo: 0, hi: 2 })));
            assert!(matches!(Captures_get(&(c), 1), None));
            assert!(matches!(Captures_get(&(c), 2), None));
        }
        None => {
            assert!(false)
        }
    };
    let mut m_rep: Matcher = (Matcher_compile(
        "(a|b)+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    match Matcher_captures(&(m_rep), "aabba") {
        Some(c) => {
            assert!(matches!(Captures_get(&(c), 0), Some(Span { lo: 0, hi: 5 })));
            assert!(matches!(Captures_get(&(c), 1), Some(Span { lo: 4, hi: 5 })));
        }
        None => {
            assert!(false)
        }
    };
    let mut m_keep: Matcher = (Matcher_compile(
        "(?:(a)|b)+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    match Matcher_captures(&(m_keep), "ab") {
        Some(c) => {
            assert!(matches!(Captures_get(&(c), 0), Some(Span { lo: 0, hi: 2 })));
            assert!(matches!(Captures_get(&(c), 1), Some(Span { lo: 0, hi: 1 })));
        }
        None => {
            assert!(false)
        }
    };
    let mut m_pri: Matcher = (Matcher_compile(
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
    match Matcher_captures(&(m_pri), "abc") {
        Some(c) => {
            assert!(matches!(
                (Captures_text(&(c), "abc", 1)).as_deref(),
                Some("a")
            ));
            assert!(matches!(
                (Captures_text(&(c), "abc", 2)).as_deref(),
                Some("bc")
            ));
        }
        None => {
            assert!(false)
        }
    };
    let mut p1: Pike = (pike_unicode("a|ab"))?;
    let mut w1: PikeWork = Pike_work(&(p1));
    assert!(matches!(
        find_first_bytes(&(p1), &mut (w1), ("ab").as_bytes(), 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut p2: Pike = (pike_unicode("ab|a"))?;
    let mut w2: PikeWork = Pike_work(&(p2));
    assert!(matches!(
        find_first_bytes(&(p2), &mut (w2), ("ab").as_bytes(), 0),
        Some(Span { lo: 0, hi: 2 })
    ));
    match Matcher_captures(
        &((Matcher_compile(
            "()",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?),
        "",
    ) {
        Some(c) => {
            assert!(matches!(Captures_get(&(c), 0), Some(Span { lo: 0, hi: 0 })));
            assert!(matches!(Captures_get(&(c), 1), Some(Span { lo: 0, hi: 0 })));
        }
        None => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:182
/// pike: lazy quantifiers, (?U) swap-greed, whole-string matches, and UTF-8 empty advance
#[test]
fn test_regex_pike_tests_182() -> Result<(), TestError> {
    let mut m_star: Matcher = (Matcher_compile(
        "a*?",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(!(Matcher_has_flat_dfa(&(m_star))));
    assert!(is_match(&(m_star), "aaa"));
    assert!(matches!(
        find(&(m_star), "aaa"),
        Some(Span { lo: 0, hi: 0 })
    ));
    assert!(
        ((Matcher_matches(&(m_star), "") && Matcher_matches(&(m_star), "aaa"))
            && !(Matcher_matches(&(m_star), "aab")))
    );
    let mut m_q: Matcher = (Matcher_compile(
        "\".*?\"",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut qhay: String = "\"a\" \"b\" \"\"".to_owned();
    assert!((pk_spans_fmt(&(find_all(&(m_q), &(qhay)))) == "0-3,4-7,8-10"));
    assert!(matches!(
        find_at(&(m_q), &(qhay), 3),
        Some(Span { lo: 4, hi: 7 })
    ));
    let mut m_u: Matcher = (Matcher_compile(
        "(?U)a+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_ug: Matcher = (Matcher_compile(
        "(?U)a+?",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((!(Matcher_has_flat_dfa(&(m_u))) && Matcher_has_flat_dfa(&(m_ug))));
    assert!(matches!(find(&(m_u), "aaaa"), Some(Span { lo: 0, hi: 1 })));
    assert!((pk_spans_fmt(&(find_all(&(m_u), "aaa"))) == "0-1,1-2,2-3"));
    assert!(matches!(find(&(m_ug), "aaaa"), Some(Span { lo: 0, hi: 4 })));
    let mut m_rng: Matcher = (Matcher_compile(
        "a{2,5}?",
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
        find(&(m_rng), "aaaaa"),
        Some(Span { lo: 0, hi: 2 })
    ));
    assert!((pk_spans_fmt(&(find_all(&(m_rng), "aaaaa"))) == "0-2,2-4"));
    assert!(
        (((Matcher_matches(&(m_rng), "aa") && Matcher_matches(&(m_rng), "aaaaa"))
            && !(Matcher_matches(&(m_rng), "a")))
            && !(Matcher_matches(&(m_rng), "aaaaaa")))
    );
    let mut m_rng_b: Matcher = (Matcher_compile(
        "a{2,5}?b",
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
        find(&(m_rng_b), "aaaab"),
        Some(Span { lo: 0, hi: 5 })
    ));
    assert!(matches!(
        find(&(m_rng_b), "aaaaaab"),
        Some(Span { lo: 1, hi: 7 })
    ));
    let mut m_opt: Matcher = (Matcher_compile(
        "a??b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(m_opt), "ab"), Some(Span { lo: 0, hi: 2 })));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "a??",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "a"
        ),
        Some(Span { lo: 0, hi: 0 })
    ));
    let mut m_tag: Matcher = (Matcher_compile(
        "<(?<tag>[^>]+?)>(?<body>.*?)</[^>]+?>",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut html: String = "<b>hi</b><i>ok</i>".to_owned();
    let mut hits: Vec<Captures> = Matcher_captures_all(&(m_tag), &(html));
    assert!(((hits).len() == 2));
    assert!(matches!(
        Captures_name(&((hits)[0]), "tag"),
        Some(Span { lo: 1, hi: 2 })
    ));
    assert!(matches!(
        (Captures_text(&((hits)[0]), &(html), 2)).as_deref(),
        Some("hi")
    ));
    assert!(matches!(
        (Captures_text(&((hits)[1]), &(html), 1)).as_deref(),
        Some("i")
    ));
    assert!(matches!(
        (Captures_text(&((hits)[1]), &(html), 2)).as_deref(),
        Some("ok")
    ));
    assert!((pk_spans_fmt(&(find_all(&(m_star), "é漢😀"))) == "0-0,2-2,5-5,9-9"));
    let mut empty_caps: Vec<Captures> = Matcher_captures_all(&(m_star), "é漢😀");
    assert!(((empty_caps).len() == 4));
    assert!(matches!(
        Captures_get(&((empty_caps)[1]), 0),
        Some(Span { lo: 2, hi: 2 })
    ));
    assert!(matches!(
        Captures_get(&((empty_caps)[2]), 0),
        Some(Span { lo: 5, hi: 5 })
    ));
    assert!(matches!(
        Captures_get(&((empty_caps)[3]), 0),
        Some(Span { lo: 9, hi: 9 })
    ));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:237
/// pike: (?m) multiline anchors, mixed ^foo|bar, and \\A/\\z inside (?m)
#[test]
fn test_regex_pike_tests_237() -> Result<(), TestError> {
    let mut ml: Matcher = (Matcher_compile(
        "(?m)^foo$",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(!(Matcher_has_flat_dfa(&(ml))));
    let mut txt: String = "foo\nbar\nfoobar\nfoo\nfoo".to_owned();
    assert!(is_match(&(ml), &(txt)));
    assert!((pk_spans_fmt(&(find_all(&(ml), &(txt)))) == "0-3,15-18,19-22"));
    assert!(matches!(
        find_at(&(ml), &(txt), 1),
        Some(Span { lo: 15, hi: 18 })
    ));
    assert!((Matcher_matches(&(ml), "foo") && !(Matcher_matches(&(ml), "foo\nfoo"))));
    let mut ml_empty: Matcher = (Matcher_compile(
        "(?m)^$",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((pk_spans_fmt(&(find_all(&(ml_empty), "a\n\nb"))) == "2-2"));
    assert!((pk_spans_fmt(&(find_all(&(ml_empty), ""))) == "0-0"));
    let mut m_a: Matcher = (Matcher_compile(
        "(?m)\\Afoo$",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((pk_spans_fmt(&(find_all(&(m_a), "foo\nfoo"))) == "0-3"));
    assert!(matches!(find(&(m_a), "x\nfoo"), None));
    let mut m_z: Matcher = (Matcher_compile(
        "(?m)^foo\\z",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((pk_spans_fmt(&(find_all(&(m_z), "foo\nfoo"))) == "4-7"));
    assert!(matches!(find(&(m_z), "foo\nx"), None));
    let mut m_mid: Matcher = (Matcher_compile(
        "(?m)a\\n^b",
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
        find(&(m_mid), "xa\nby"),
        Some(Span { lo: 1, hi: 4 })
    ));
    let mut mx1: Matcher = (Matcher_compile(
        "^foo|bar",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(!(Matcher_has_flat_dfa(&(mx1))));
    assert!((pk_spans_fmt(&(find_all(&(mx1), "foo bar foo bar"))) == "0-3,4-7,12-15"));
    assert!(matches!(find(&(mx1), "xfoo"), None));
    assert!((!(is_match(&(mx1), "xfoo")) && is_match(&(mx1), "xbar")));
    assert!(matches!(
        find_at(&(mx1), "foobar", 1),
        Some(Span { lo: 3, hi: 6 })
    ));
    assert!(
        ((Matcher_matches(&(mx1), "foo") && Matcher_matches(&(mx1), "bar"))
            && !(Matcher_matches(&(mx1), "xbar")))
    );
    let mut mx2: Matcher = (Matcher_compile(
        "foo|^bar",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((pk_spans_fmt(&(find_all(&(mx2), "bar foo bar"))) == "0-3,4-7"));
    let mut mx3: Matcher = (Matcher_compile(
        "(^foo|bar)baz",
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
        find(&(mx3), "foobaz"),
        Some(Span { lo: 0, hi: 6 })
    ));
    assert!(matches!(find(&(mx3), "xfoobaz"), None));
    assert!(matches!(
        find(&(mx3), "xbarbaz"),
        Some(Span { lo: 1, hi: 7 })
    ));
    let mut mw: Matcher = (Matcher_compile(
        "a+?",
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(mw), "baaa a"), Some(Span { lo: 5, hi: 6 })));
    assert!(matches!(find(&(mw), "aa"), Some(Span { lo: 0, hi: 2 })));
    let mut mal: Matcher = (Matcher_compile(
        "^a+?",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(mal), "aaa"), Some(Span { lo: 0, hi: 1 })));
    assert!(matches!(find_at(&(mal), "aaa", 1), None));
    assert!(matches!(Matcher_captures_at(&(mal), "aaa", 1), None));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:292
/// pike: Unicode 16.0.0 \\p{...} and \\P{...} scripts, binary props, inner negation, and smart-case
#[test]
fn test_regex_pike_tests_292() -> Result<(), TestError> {
    assert!((whole_uni("\\p{Greek}+", "ΑλφαΩμέγα") && !(whole_uni("\\p{Greek}", "A"))));
    assert!((whole_uni("\\p{Han}+", "日本語漢字") && !(whole_uni("\\p{Han}", "あ"))));
    assert!((whole_uni("\\p{Hiragana}+", "ひらがな") && !(whole_uni("\\p{Hiragana}", "カタカナ"))));
    assert!((whole_uni("\\p{Katakana}+", "カタカナ") && !(whole_uni("\\p{Katakana}", "ひらがな"))));
    assert!((whole_uni("\\p{Cyrillic}+", "Привет") && !(whole_uni("\\p{Cyrillic}", "Hello"))));
    assert!((whole_uni("\\p{Arabic}+", "مرحبا") && !(whole_uni("\\p{Arabic}", "a"))));
    assert!((whole_uni("\\p{Hebrew}+", "שלום") && !(whole_uni("\\p{Hebrew}", "a"))));
    assert!((whole_uni("\\p{Devanagari}+", "नमस्ते") && !(whole_uni("\\p{Devanagari}", "a"))));
    assert!((whole_uni("\\p{Thai}+", "สวัสดี") && !(whole_uni("\\p{Thai}", "a"))));
    assert!((whole_uni("\\p{Latin}+", "CaféRésumé") && !(whole_uni("\\p{Latin}", "α"))));
    assert!((whole_uni("\\p{sc=Greek}+", "βγ") && whole_uni("\\p{Script=Latin}+", "abc")));
    assert!(
        (whole_uni("\\p{sc=Hiragana}+", "あいう") && whole_uni("\\p{Script=Cyrillic}+", "мир"))
    );
    assert!((whole_uni("\\p{ASCII}+", "abc123!~") && !(whole_uni("\\p{ASCII}", "é"))));
    assert!((whole_uni("\\P{ASCII}+", "éα漢😀") && !(whole_uni("\\P{ASCII}", "z"))));
    assert!((whole_uni("\\p{Uppercase}+", "ABCÉΩЖ") && !(whole_uni("\\p{Uppercase}", "a"))));
    assert!((whole_uni("\\p{Lowercase}+", "abcéωж") && !(whole_uni("\\p{Lowercase}", "A"))));
    assert!((whole_uni("\\p{Alphabetic}+", "abcÉα漢あ") && !(whole_uni("\\p{Alphabetic}", "5"))));
    assert!(whole_uni("\\p{White_Space}+", " \t\n\u{00a0}\u{3000}"));
    assert!(
        (whole_uni("\\p{Hex_Digit}+", "09afAF\u{ff10}\u{ff26}")
            && !(whole_uni("\\p{Hex_Digit}", "g")))
    );
    assert!((whole_uni("\\p{Assigned}", "漢") && !(whole_uni("\\p{Assigned}", "\u{0378}"))));
    assert!(
        (whole_uni("[\\p{Greek}\\p{Han}]+", "α漢β字") && !(whole_uni("[\\p{Greek}\\p{Han}]", "a")))
    );
    assert!((whole_uni("[\\P{ASCII}_]+", "é_漢") && !(whole_uni("[\\P{ASCII}_]", "a"))));
    assert!((whole_uni("\\p{^ASCII}", "é") && !(whole_uni("\\p{^ASCII}", "a"))));
    assert!((whole_uni("\\P{^ASCII}", "a") && !(whole_uni("\\P{^ASCII}", "é"))));
    assert!((whole_uni("\\p{sc!=Greek}", "a") && !(whole_uni("\\p{sc!=Greek}", "α"))));
    assert!(((analyze("\\p{Uppercase}"))?).has_upper_literal);
    assert!(((analyze("\\p{Upper}"))?).has_upper_literal);
    assert!(((analyze("\\p{UPPER_CASE}"))?).has_upper_literal);
    assert!(((analyze("[\\p{Uppercase}]"))?).has_upper_literal);
    assert!(!(((analyze("(?i)\\p{Uppercase}"))?).has_upper_literal));
    assert!(!(((analyze("(?i)\\p{Upper}"))?).has_upper_literal));
    assert!(!(((analyze("\\p{Lowercase}"))?).has_upper_literal));
    assert!(!(((analyze("\\p{Greek}"))?).has_upper_literal));
    assert!(Matcher_matches(
        &((Matcher_compile(
            "\\p{Emoji}",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "😀"
    ));
    assert!(
        !(Matcher_matches(
            &((Matcher_compile(
                "\\p{Emoji}",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "a"
        ))
    );
    assert!(Matcher_matches(
        &((Matcher_compile(
            "\\p{Extended_Pictographic}",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "🚀"
    ));
    assert!(Matcher_matches(
        &((Matcher_compile(
            "\\p{Letter}+",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "café"
    ));
    assert!(pk_refused("\\p{NotAProperty}"));
    assert!(pk_refused("\\p{sc=ASCII}"));
    assert!(pk_refused("\\p{^}"));
    assert!(pk_refused("\\p{sc!=}"));
    assert!(pk_refused("\\p{!=Greek}"));
    assert!(pk_refused("(?-u)\\p{Greek}"));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:347
/// pike: replacement template expand_template and validate_template
#[test]
fn test_regex_pike_tests_347() -> Result<(), TestError> {
    let mut p: Pike = (pike_unicode("(?<y>\\d{4})-(\\d{2})(?:-(?<d>\\d{2}))?"))?;
    let mut w: PikeWork = Pike_work(&(p));
    let mut hay: String = "2026-12-07".to_owned();
    let mut cap: Captures = match captures(&(p), &mut (w), &(hay)) {
        Some(value) => value.clone(),
        None => {
            assert!(false);
            return Ok(());
        }
    };
    assert!(
        ((utf8(
            &(expand_template(
                "$$|$0|${0}|$y|${y}|$2|${2}x|$d|$2foo|$99",
                (hay).as_bytes(),
                &(cap)
            ))
        ))? == "$|2026-12-07|2026-12-07|2026|2026|12|12x|07||")
    );
    assert!(
        ((utf8(&(expand_template("a${unclosed $y", (hay).as_bytes(), &(cap)))))?
            == "a${unclosed 2026")
    );
    assert!(((utf8(&(expand_template("end$", (hay).as_bytes(), &(cap)))))? == "end$"));
    assert!(((utf8(&(expand_template("$ $y", (hay).as_bytes(), &(cap)))))? == "$ 2026"));
    let mut cap2: Captures = match captures(&(p), &mut (w), "2026-12") {
        Some(value) => value.clone(),
        None => {
            assert!(false);
            return Ok(());
        }
    };
    let mut acc: Bytes = Vec::<u8>::new();
    (acc).extend_from_slice(("v=").as_bytes());
    expand_template_into("$y/$2/[$d]", ("2026-12").as_bytes(), &(cap2), &mut (acc));
    assert!(((utf8(&(acc)))? == "v=2026/12/[]"));
    let mut m: Matcher = (Matcher_compile(
        "(?<y>\\d{4})-(\\d{2})",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut names: &[String] = Matcher_capture_names(&(m));
    (validate_template("$$ $0 ${0} $1 $2 ${y} ${2}foo $!", &(names), 2))?;
    assert!(match (|| -> Result<_, Refused> {
        Ok({
            (validate_template("${unclosed", &(names), 2))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => {
            true
        }
    });
    assert!(match (|| -> Result<_, Refused> {
        Ok({
            (validate_template("${}", &(names), 2))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => {
            true
        }
    });
    assert!(match (|| -> Result<_, Refused> {
        Ok({
            (validate_template("$3", &(names), 2))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => {
            true
        }
    });
    assert!(match (|| -> Result<_, Refused> {
        Ok({
            (validate_template("${unknown}", &(names), 2))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => {
            true
        }
    });
    assert!(match (|| -> Result<_, Refused> {
        Ok({
            (validate_template("$1foo", &(names), 2))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => {
            true
        }
    });
    assert!(match (|| -> Result<_, Refused> {
        Ok({
            (validate_template("${9999999999999999999999999}", &(names), 2))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => {
            true
        }
    });
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:383
/// pike: invalid UTF-8 bytes, warm PikeWork reuse, and mixed Unicode/ASCII \\b
#[test]
fn test_regex_pike_tests_383() -> Result<(), TestError> {
    let mut p: Pike = (pike_unicode("\\bfoo\\b"))?;
    let mut w: PikeWork = Pike_work(&(p));
    let mut bad: Vec<u8> = vec![0xffu8];
    pk_push_str(&mut (bad), "foo");
    (bad).push(0xfeu8);
    pk_push_str(&mut (bad), "afoo");
    (bad).push(0x80u8);
    pk_push_str(&mut (bad), "foo");
    assert!((pk_spans_fmt(&(find_all_first_bytes(&(p), &mut (w), &((bad).as_slice())))) == "1-4"));
    assert!(matches!(
        find_first_bytes(&(p), &mut (w), ("bar foo baz").as_bytes(), 0),
        Some(Span { lo: 4, hi: 7 })
    ));
    let mut ml: Matcher = (Matcher_compile(
        ".+?",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut b2: Vec<u8> = vec![0xffu8];
    pk_push_str(&mut (b2), "é");
    (b2).push(0xc3u8);
    pk_push_str(&mut (b2), "z");
    assert!((pk_spans_fmt(&(find_all_bytes(&(ml), &((b2).as_slice())))) == "1-3,4-5"));
    let mut pmix: Pike = (pike_unicode("\\bcaf(?-u:\\b)"))?;
    let mut wm: PikeWork = Pike_work(&(pmix));
    assert!(matches!(
        find_first_bytes(&(pmix), &mut (wm), ("café").as_bytes(), 0),
        Some(Span { lo: 0, hi: 3 })
    ));
    assert!(matches!(
        find_first_bytes(&(pmix), &mut (wm), ("écafé").as_bytes(), 0),
        None
    ));
    let mut pa: Pike = (pike("([a-z]+)=([0-9]+)", &(ascii())))?;
    let mut wa: PikeWork = Pike_work(&(pa));
    let mut all_a: Vec<Captures> = captures_all_bytes(&(pa), &mut (wa), ("x=1 y=22").as_bytes());
    assert!(((all_a).len() == 2));
    assert!(matches!(Captures_group(&((all_a)[0]), 1), Some((0, 1))));
    assert!(matches!(Captures_group(&((all_a)[1]), 2), Some((6, 8))));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:420
/// pike: differential parity against flat DFA across 55 patterns and diverse haystacks
#[test]
fn test_regex_pike_tests_420() -> Result<(), TestError> {
    let mut pats: [String; 55] = [
        "foo".to_owned(),
        "abc".to_owned(),
        "".to_owned(),
        "a".to_owned(),
        "z".to_owned(),
        "a*".to_owned(),
        "a+".to_owned(),
        "a?".to_owned(),
        "a{3}".to_owned(),
        "a{2,4}".to_owned(),
        "a{0}".to_owned(),
        "a{0,3}".to_owned(),
        "a{2,}".to_owned(),
        "^foo".to_owned(),
        "foo$".to_owned(),
        "^foo$".to_owned(),
        "^$".to_owned(),
        "\\Afoo\\z".to_owned(),
        "foo|bar".to_owned(),
        "cat|dog|bird".to_owned(),
        "fn [a-z_]+\\(".to_owned(),
        "[0-9]{4}-[0-9]{2}-[0-9]{2}".to_owned(),
        "\\w+@\\w+\\.\\w+".to_owned(),
        "\\d+".to_owned(),
        "\\D+".to_owned(),
        "\\s+".to_owned(),
        "\\S+".to_owned(),
        "\\w+".to_owned(),
        "\\W+".to_owned(),
        "(?-u)\\w+".to_owned(),
        "(?-u)\\d+".to_owned(),
        "(?-u)\\s+".to_owned(),
        "(?i)hello".to_owned(),
        "(?i)café".to_owned(),
        "(?i)σ+".to_owned(),
        "(?i)status".to_owned(),
        "(?s)a.b".to_owned(),
        "a.b".to_owned(),
        "[^a-z]+".to_owned(),
        "[[:digit:]]+".to_owned(),
        "[[:upper:]]+".to_owned(),
        "[[:^space:]]+".to_owned(),
        "[]a]+".to_owned(),
        "[^]a]+".to_owned(),
        "\\bfoo\\b".to_owned(),
        "\\Bbar".to_owned(),
        "foo\\b".to_owned(),
        "(?-u)\\bcaf\\b".to_owned(),
        "\\b\\w+\\b".to_owned(),
        "a++b".to_owned(),
        "\\d{1,3}+".to_owned(),
        "a(?!b)".to_owned(),
        "\\s+(?!\\S)".to_owned(),
        "\\p{Greek}+".to_owned(),
        "\\p{Han}+".to_owned(),
    ];
    let mut hays: [String; 10] = [
        "".to_owned(),
        "foo".to_owned(),
        "xfooy bar baz foobar foo".to_owned(),
        "aaa aaaaa ab aab aaab".to_owned(),
        "fn main(x) { 2026-12-07 a@b.c }".to_owned(),
        "a\nb  \t\nhello HELLO café CAFÉ".to_owned(),
        "Σσς ſtatUS ٠١٢٣ 日本語漢字 ΑβΓδ".to_owned(),
        "catdog dog cat bird ]a]b]c".to_owned(),
        "123456 99 foo_bar _foo_ bar".to_owned(),
        "   trailing  \u{00a0}  end".to_owned(),
    ];
    for pi in 0..55 {
        let mut pat: String = (pats)[pi].clone();
        let mut m: Matcher = (Matcher_compile(
            &(pat),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        let mut p: Pike = (pike_unicode(&(pat)))?;
        let mut w: PikeWork = Pike_work(&(p));
        for hi in 0..10 {
            let mut s: String = (hays)[hi].clone();
            let mut dfa_one: Option<Span> = find(&(m), &(s));
            let mut pk_one: Option<Span> = find_first_bytes(&(p), &mut (w), (s).as_bytes(), 0);
            assert!(pk_span_eq(dfa_one, pk_one));
            let mut dfa_all: Vec<Span> = find_all_bytes(&(m), (s).as_bytes());
            let mut pk_all: Vec<Span> = find_all_first_bytes(&(p), &mut (w), (s).as_bytes());
            assert!(pk_spans_eq(&(dfa_all), &(pk_all)));
            assert!(
                (Matcher_matches(&(m), &(s))
                    == pike_matches_bytes(&(p.prog), &(p.alphabet), &mut (w), (s).as_bytes()))
            );
        }
    }
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:465
/// pike: ReDoS linear-time proof on pathological patterns
#[test]
fn test_regex_pike_tests_465() -> Result<(), TestError> {
    let mut pat: String = "".to_owned();
    let mut hay: String = "".to_owned();
    for _i in 0..28 {
        (pat).push_str("a?");
    }
    for _i in 0..28 {
        (pat).push_str("a");
        (hay).push_str("a");
    }
    let mut p: Pike = (pike_unicode(&(pat)))?;
    let mut w: PikeWork = Pike_work(&(p));
    assert!(matches!(
        find_first_bytes(&(p), &mut (w), (hay).as_bytes(), 0),
        Some(Span { lo: 0, hi: 28 })
    ));
    let mut lpat: String = "".to_owned();
    for _i in 0..28 {
        (lpat).push_str("a??");
    }
    for _i in 0..28 {
        (lpat).push_str("a");
    }
    let mut ml: Matcher = (Matcher_compile(
        &(lpat),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(!(Matcher_has_flat_dfa(&(ml))));
    assert!(matches!(find(&(ml), &(hay)), Some(Span { lo: 0, hi: 28 })));
    let mut miss: String = "".to_owned();
    for _i in 0..27 {
        (miss).push_str("a");
    }
    (miss).push_str("b");
    assert!(matches!(
        find_first_bytes(&(p), &mut (w), (miss).as_bytes(), 0),
        None
    ));
    assert!(matches!(find(&(ml), &(miss)), None));
    let mut a64: String = "".to_owned();
    for _i in 0..64 {
        (a64).push_str("a");
    }
    let mut pn1: Pike = (pike_unicode("(a*)*b"))?;
    let mut wn1: PikeWork = Pike_work(&(pn1));
    assert!(matches!(
        find_first_bytes(&(pn1), &mut (wn1), (a64).as_bytes(), 0),
        None
    ));
    let mut pn2: Pike = (pike_unicode("(()|a)*b"))?;
    let mut wn2: PikeWork = Pike_work(&(pn2));
    assert!(matches!(
        find_first_bytes(&(pn2), &mut (wn2), (a64).as_bytes(), 0),
        None
    ));
    let mut pe: Pike = (pike_unicode("(a|b)*a(a|b){20}"))?;
    let mut we: PikeWork = Pike_work(&(pe));
    let mut ab: String = "bbbbabbbbbbbbbbbbbbbbbbbbb".to_owned();
    assert!(matches!(
        find_first_bytes(&(pe), &mut (we), (ab).as_bytes(), 0),
        Some(Span { lo: 0, hi: 25 })
    ));
    (ab).push_str("b");
    assert!(matches!(
        find_first_bytes(&(pe), &mut (we), (ab).as_bytes(), 0),
        Some(Span { lo: 0, hi: 25 })
    ));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:507
/// pike: inline & spill Captures, DFA-prefiltered leftmost-first, zero-alloc warm reuse, and template edges
#[test]
fn test_regex_pike_tests_507() -> Result<(), TestError> {
    let mut ma: Matcher = (Matcher_compile(
        "(a|ab)",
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
        (if let Some(ca) = (Matcher_captures(&(ma), "xxab"))
            && let Some(Span { lo: 2, hi: 3 }) = (Captures_get(&(ca), 0))
        {
            true
        } else {
            false
        })
    );
    let mut it: Vec<Captures> = Matcher_captures_all(&(ma), "ab ab");
    assert!(
        (if ((it).len() == 2)
            && let Some(Span { lo: 0, hi: 1 }) = (Captures_get(&((it)[0]), 0))
            && let Some(Span { lo: 3, hi: 4 }) = (Captures_get(&((it)[1]), 0))
        {
            true
        } else {
            false
        })
    );
    let mut m7: Matcher = (Matcher_compile(
        "(a)(b)(c)(d)(e)(f)(g)",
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
        (if let Some(c7) = (Matcher_captures(&(m7), "zzabcdefg"))
            && (Captures_len(&(c7)) == 8)
            && let Some(Span { lo: 2, hi: 9 }) = (Captures_get(&(c7), 0))
            && let Some(Span { lo: 8, hi: 9 }) = (Captures_get(&(c7), 7))
        {
            true
        } else {
            false
        })
    );
    let mut m9: Matcher = (Matcher_compile(
        "(a)(b)(c)(d)(e)(f)(g)(h)(i)",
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
        (if let Some(c9) = (Matcher_captures(&(m9), "zabcdefghi"))
            && (Captures_len(&(c9)) == 10)
            && let Some(Span { lo: 1, hi: 10 }) = (Captures_get(&(c9), 0))
            && let Some(Span { lo: 9, hi: 10 }) = (Captures_get(&(c9), 9))
        {
            true
        } else {
            false
        })
    );
    let mut p: Pike = (pike_unicode("([0-9]{4})-([0-9]{2})-([0-9]{2})"))?;
    let mut w: PikeWork = Pike_work(&(p));
    let mut hay: String = "prefix padding text 2026-12-08 suffix text 2027-01-02 tail".to_owned();
    let _ = captures_bytes(&(p), &mut (w), (hay).as_bytes(), 0);
    let mut before: usize = std_perf_heap_allocs();
    for _r in 0..20 {
        let mut hit: Option<Captures> = captures_bytes(&(p), &mut (w), (hay).as_bytes(), 0);
        assert!(
            (if let Some(c) = (hit.clone())
                && let Some(Span { lo: 25, hi: 27 }) = (Captures_get(&(c), 2))
            {
                true
            } else {
                false
            })
        );
    }
    assert!((std_perf_heap_allocs() == before));
    let mut m10: Matcher = (Matcher_compile(
        "(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    if let Some(c10) = (Matcher_captures(&(m10), "abcdefghij")) {
        let mut long_tpl: String = "".to_owned();
        for _k in 0..8 {
            (long_tpl).push_str("0123456789");
        }
        (long_tpl).push_str(":$1/$10/$1_x/$$/$");
        let mut out: Bytes = Vec::<u8>::new();
        expand_template_into(&(long_tpl), ("abcdefghij").as_bytes(), &(c10), &mut (out));
        let mut want: String = "".to_owned();
        for _k in 0..8 {
            (want).push_str("0123456789");
        }
        (want).push_str(":a/j//$/$");
        assert!(((utf8(&(out)))? == want));
    } else {
        assert!(false);
    };
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:553
/// pike: regression — Captures.get overflow guard and ill-formed UTF-8 Ahead parity
#[test]
fn test_regex_pike_tests_553() -> Result<(), TestError> {
    let mut ma: Matcher = (Matcher_compile(
        "(a)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    if let Some(cap) = (Matcher_captures(&(ma), "a")) {
        assert!(matches!(Captures_get(&(cap), (1usize << 63)), None));
        assert!(matches!(Captures_get(&(cap), usize::MAX), None));
        assert!(matches!(Captures_get(&(cap), (usize::MAX / 2)), None));
        assert!(
            ((utf8(&(expand_template("$9223372036854775808", ("a").as_bytes(), &(cap)))))? == "")
        );
        assert!(
            ((utf8(&(expand_template("${18446744073709551615}", ("a").as_bytes(), &(cap)))))?
                == "")
        );
        assert!(
            ((utf8(&(expand_template("x$9223372036854775808-y$1", ("a").as_bytes(), &(cap)))))?
                == "x-ya")
        );
    } else {
        assert!(false);
    };
    let mut empty_names: &[String] = Matcher_capture_names(&(ma));
    assert!(match (|| -> Result<_, Refused> {
        Ok({
            (validate_template("$9223372036854775808", &(empty_names), 1))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => {
            true
        }
    });
    let mut z_bad: Vec<u8> = vec![122u8];
    (z_bad).push(0xffu8);
    let mut a_bad: Vec<u8> = vec![97u8];
    (a_bad).push(0xffu8);
    let mut k_bad: Vec<u8> = vec![107u8];
    (k_bad).push(0xfeu8);
    let mut bad_only: Vec<u8> = vec![0xffu8];
    let mut bad_b: Vec<u8> = vec![0xffu8];
    (bad_b).push(33u8);
    let mut m_zpp: Matcher = (Matcher_compile(
        "z++",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut p_zpp: Pike = (pike_unicode("z++"))?;
    let mut w_zpp: PikeWork = Pike_work(&(p_zpp));
    assert!(matches!(
        find_bytes(&(m_zpp), &((z_bad).as_slice())),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_zpp), &mut (w_zpp), &((z_bad).as_slice()), 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut m_zwb: Matcher = (Matcher_compile(
        "z++q*+\\b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut p_zwb: Pike = (pike_unicode("z++q*+\\b"))?;
    let mut w_zwb: PikeWork = Pike_work(&(p_zwb));
    assert!(matches!(
        find_bytes(&(m_zwb), &((z_bad).as_slice())),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_zwb), &mut (w_zwb), &((z_bad).as_slice()), 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut m_kw: Matcher = (Matcher_compile(
        "K*+",
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut w_kw: PikeWork = pike_work_for(&(m_kw.prog));
    assert!(matches!(
        find_bytes(&(m_kw), &((bad_only).as_slice())),
        None
    ));
    assert!(matches!(
        pike_find_first_bytes(
            &(m_kw.prog),
            &(m_kw.alphabet),
            &mut (w_kw),
            &((bad_only).as_slice()),
            0
        ),
        None
    ));
    let mut m_union: Matcher = (Matcher_compile(
        "a(?!b)|a(?!c)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut p_union: Pike = (pike_unicode("a(?!b)|a(?!c)"))?;
    let mut w_union: PikeWork = Pike_work(&(p_union));
    assert!(!(is_match_bytes(&(m_union), &((a_bad).as_slice()))));
    assert!(matches!(
        find_bytes(&(m_union), &((a_bad).as_slice())),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_union), &mut (w_union), &((a_bad).as_slice()), 0),
        None
    ));
    let mut m_la_wb: Matcher = (Matcher_compile(
        "(?!\\w)\\b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut p_la_wb: Pike = (pike_unicode("(?!\\w)\\b"))?;
    let mut w_la_wb: PikeWork = Pike_work(&(p_la_wb));
    assert!(!(is_match_bytes(&(m_la_wb), &((k_bad).as_slice()))));
    assert!(matches!(
        find_bytes(&(m_la_wb), &((k_bad).as_slice())),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_la_wb), &mut (w_la_wb), &((k_bad).as_slice()), 0),
        None
    ));
    let mut m_cw_la: Matcher = (Matcher_compile(
        "(?!a)",
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut w_cw_la: PikeWork = pike_work_for(&(m_cw_la.prog));
    assert!(matches!(
        find_bytes(&(m_cw_la), &((bad_b).as_slice())),
        Some(Span { lo: 2, hi: 2 })
    ));
    assert!(matches!(
        pike_find_first_bytes(
            &(m_cw_la.prog),
            &(m_cw_la.alphabet),
            &mut (w_cw_la),
            &((bad_b).as_slice()),
            0
        ),
        Some(Span { lo: 2, hi: 2 })
    ));
    let mut m_emp_la: Matcher = (Matcher_compile(
        "a(?![^\\x00-\\U0010FFFF])",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut p_emp_la: Pike = (pike_unicode("a(?![^\\x00-\\U0010FFFF])"))?;
    let mut w_emp_la: PikeWork = Pike_work(&(p_emp_la));
    assert!(matches!(
        find_bytes(&(m_emp_la), &((a_bad).as_slice())),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_emp_la), &mut (w_emp_la), &((a_bad).as_slice()), 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:621
/// pike: adjacent empty matches suppressed across find_all, captures_all_bytes, and Matcher.captures_all
#[test]
fn test_regex_pike_tests_621() -> Result<(), TestError> {
    let mut pa: Pike = (pike_unicode("a*"))?;
    let mut wa: PikeWork = Pike_work(&(pa));
    assert!(
        (pk_spans_fmt(&(find_all_first_bytes(&(pa), &mut (wa), ("aba").as_bytes()))) == "0-1,2-3")
    );
    assert!(
        (pk_spans_fmt(&(find_all_first_bytes(&(pa), &mut (wa), ("abba").as_bytes())))
            == "0-1,2-2,3-4")
    );
    assert!(
        (pk_spans_fmt(&(find_all_first_bytes(&(pa), &mut (wa), ("ba").as_bytes()))) == "0-0,1-2")
    );
    assert!(
        (pk_spans_fmt(&(find_all_first_bytes(&(pa), &mut (wa), ("b").as_bytes()))) == "0-0,1-1")
    );
    assert!((pk_spans_fmt(&(find_all_first_bytes(&(pa), &mut (wa), ("").as_bytes()))) == "0-0"));
    let mut ca: Vec<Captures> = captures_all_bytes(&(pa), &mut (wa), ("aba").as_bytes());
    assert!(
        (if ((ca).len() == 2)
            && let Some(Span { lo: 0, hi: 1 }) = (Captures_get(&((ca)[0]), 0))
            && let Some(Span { lo: 2, hi: 3 }) = (Captures_get(&((ca)[1]), 0))
        {
            true
        } else {
            false
        })
    );
    let mut pab: Pike = (pike_unicode("a*|b"))?;
    let mut wab: PikeWork = Pike_work(&(pab));
    assert!(
        (pk_spans_fmt(&(find_all_first_bytes(&(pab), &mut (wab), ("aba").as_bytes())))
            == "0-1,2-3")
    );
    let mut pba: Pike = (pike_unicode("b|a*"))?;
    let mut wba: PikeWork = Pike_work(&(pba));
    assert!(
        (pk_spans_fmt(&(find_all_first_bytes(&(pba), &mut (wba), ("aba").as_bytes())))
            == "0-1,1-2,2-3")
    );
    let mut mab: Matcher = (Matcher_compile(
        "(a*|b)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut it_ab: Vec<Captures> = Matcher_captures_all(&(mab), "aba");
    assert!(
        (if ((it_ab).len() == 2)
            && let Some(Span { lo: 0, hi: 1 }) = (Captures_get(&((it_ab)[0]), 0))
            && let Some(Span { lo: 2, hi: 3 }) = (Captures_get(&((it_ab)[1]), 0))
        {
            true
        } else {
            false
        })
    );
    let mut mlz: Matcher = (Matcher_compile(
        "(a*?)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut it_lz: Vec<Captures> = Matcher_captures_all(&(mlz), "ab");
    assert!(((it_lz).len() == 3));
    let mut mml: Matcher = (Matcher_compile(
        "(?m)(a*)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut it_ml: Vec<Captures> = Matcher_captures_all(&(mml), "aba");
    assert!(
        (if ((it_ml).len() == 2)
            && let Some(Span { lo: 0, hi: 1 }) = (Captures_get(&((it_ml)[0]), 0))
            && let Some(Span { lo: 2, hi: 3 }) = (Captures_get(&((it_ml)[1]), 0))
        {
            true
        } else {
            false
        })
    );
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:661
/// mid-UTF-8 search offset aligns to next scalar boundary across DFA and PikeVM
#[test]
fn test_regex_pike_tests_661() -> Result<(), TestError> {
    let mut m_wb: Matcher = (Matcher_compile(
        "\\b\\w+\\b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut p_wb: Pike = (pike_unicode("\\b\\w+\\b"))?;
    let mut w_wb: PikeWork = Pike_work(&(p_wb));
    assert!(matches!(find_at(&(m_wb), "ſervice", 1), None));
    assert!(matches!(
        find_first_bytes(&(p_wb), &mut (w_wb), ("ſervice").as_bytes(), 1),
        None
    ));
    assert!(matches!(Matcher_captures_at(&(m_wb), "ſervice", 1), None));
    assert!(matches!(
        captures_bytes(&(p_wb), &mut (w_wb), ("ſervice").as_bytes(), 1),
        None
    ));
    assert!(matches!(
        find_at(&(m_wb), "ſaaaaa foo", 1),
        Some(Span { lo: 8, hi: 11 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_wb), &mut (w_wb), ("ſaaaaa foo").as_bytes(), 1),
        Some(Span { lo: 8, hi: 11 })
    ));
    let mut m_lazy: Matcher = (Matcher_compile(
        "\\b\\w+?\\b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find_at(&(m_lazy), "ſervice", 1), None));
    let mut m_nwb: Matcher = (Matcher_compile(
        "\\B\\w+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut p_nwb: Pike = (pike_unicode("\\B\\w+"))?;
    let mut w_nwb: PikeWork = Pike_work(&(p_nwb));
    assert!(matches!(
        find_at(&(m_nwb), "ſervice", 1),
        Some(Span { lo: 2, hi: 8 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_nwb), &mut (w_nwb), ("ſervice").as_bytes(), 1),
        Some(Span { lo: 2, hi: 8 })
    ));
    let mut m_b: Matcher = (Matcher_compile(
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
    let mut p_b: Pike = (pike_unicode("\\B"))?;
    let mut w_b: PikeWork = Pike_work(&(p_b));
    assert!(matches!(
        find_at(&(m_b), "ſervice", 1),
        Some(Span { lo: 2, hi: 2 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_b), &mut (w_b), ("ſervice").as_bytes(), 1),
        Some(Span { lo: 2, hi: 2 })
    ));
    let mut m_4: Matcher = (Matcher_compile(
        "\\b\\w+\\b",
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
        find_at(&(m_4), "😀abc", 3),
        Some(Span { lo: 4, hi: 7 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_wb), &mut (w_wb), ("😀abc").as_bytes(), 3),
        Some(Span { lo: 4, hi: 7 })
    ));
    let mut stray: Bytes = Vec::<u8>::new();
    (stray).push(0x80u8);
    (stray).extend_from_slice(("foo").as_bytes());
    {
        assert!(matches!(
            find_first_bytes(&(p_wb), &mut (w_wb), &((stray).as_slice()), 0),
            Some(Span { lo: 1, hi: 4 })
        ));
    };
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:701
/// runtime matcher falls back to linear-time Pike past the DFA budget while preserving const bounds
#[test]
fn test_regex_pike_tests_701() -> Result<(), TestError> {
    let mut pat_blow: String = "[01]*1[01]{11}".to_owned();
    assert!(
        (Matcher_compile(
            &(pat_blow),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))
        .is_err()
    );
    let mut parsed_blow: Parsed = (parse_runtime(&(pat_blow)))?;
    let mut m_blow: Matcher = (Matcher_from_parsed(
        &(parsed_blow),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_uses_pike(&(m_blow)));
    assert!(is_match_bytes(&(m_blow), ("000100000000000").as_bytes()));
    assert!(!(is_match_bytes(&(m_blow), ("000000000000000").as_bytes())));
    assert!(matches!(
        find_at(&(m_blow), "xx 101010101010 yy", 0),
        Some(Span { lo: 3, hi: 15 })
    ));
    let mut mw_blow: Matcher = (Matcher_compile(
        &(pat_blow),
        CompileOptions {
            word: true,
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_uses_pike(&(mw_blow)));
    assert!(is_match_bytes(
        &(mw_blow),
        ("xx 100000000000 yy").as_bytes()
    ));
    assert!(!(is_match_bytes(&(mw_blow), ("xx_100000000000_yy").as_bytes())));
    let mut big_pat: String = String::with_capacity(5200);
    for i in 0..70 {
        if (i > 0) {
            (big_pat).push_str("|");
        };
        (big_pat).push_str("(tok_0123456789abcdef_0123456789abcdef_0123456789abcdef_0123456789)");
    }
    assert!((big_pat.len() > 4096));
    assert!((parse_unicode(&(big_pat))).is_err());
    let mut parsed_big: Parsed = (parse_runtime(&(big_pat)))?;
    let mut m_big: Matcher = (Matcher_from_parsed(
        &(parsed_big),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(is_match_bytes(
        &(m_big),
        ("prefix tok_0123456789abcdef_0123456789abcdef_0123456789abcdef_0123456789 suffix")
            .as_bytes()
    ));
    let mut bad_look: String = (big_pat).to_owned();
    (bad_look).push_str("(?=x)");
    assert!((parse_runtime(&(bad_look))).is_err());
    assert!((analyze_runtime("(a)\\1")).is_err());
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:738
/// w1b: unescaped } and ] as literals, invalid {...} refused, and \\< \\> word-boundary escapes
#[test]
fn test_regex_pike_tests_738() -> Result<(), TestError> {
    let mut m_brace: Matcher = (Matcher_compile(
        "}",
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
        find(&(m_brace), "fn f() { ok }"),
        Some(Span { lo: 12, hi: 13 })
    ));
    let mut m_brack: Matcher = (Matcher_compile(
        "]",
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
        find(&(m_brack), "a[0] = 1"),
        Some(Span { lo: 3, hi: 4 })
    ));
    assert!(Matcher_matches(
        &((Matcher_compile(
            "}+]+",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "}}]]"
    ));
    assert!(pk_refused("{a}"));
    assert!(pk_refused("{}"));
    assert!(pk_refused("x{y}z"));
    assert!(pk_refused("a{,2}"));
    let mut m_ws: Matcher = (Matcher_compile(
        "\\<foo",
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
        find(&(m_ws), "xfoo foo_bar"),
        Some(Span { lo: 5, hi: 8 })
    ));
    let mut m_we: Matcher = (Matcher_compile(
        "foo\\>",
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
        find(&(m_we), "foo_bar xfoo!"),
        Some(Span { lo: 9, hi: 12 })
    ));
    let mut m_wb: Matcher = (Matcher_compile(
        "\\<café\\>",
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
        find(&(m_wb), "xcafé café!"),
        Some(Span { lo: 7, hi: 12 })
    ));
    let mut p_wb: Pike = (pike_unicode("\\<(\\w+)\\>"))?;
    let mut pw: PikeWork = Pike_work(&(p_wb));
    assert!(matches!(
        captures(&(p_wb), &mut (pw), "  hello_1  "),
        Some(_)
    ));
    assert!(pk_refused("[\\<]"));
    assert!(pk_refused("[\\>]"));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:763
/// Matcher.from_parsed longest enforces POSIX leftmost-longest across backends
#[test]
fn test_regex_pike_tests_763() -> Result<(), TestError> {
    let mut sc: Scratch = Scratch_new();
    let mut first_m: Matcher = (Matcher_from_parsed(
        &((parse_runtime("^a|^ab|zz"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_uses_pike(&(first_m)));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(first_m), ("ab").as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut long_m: Matcher = (Matcher_from_parsed(
        &((parse_runtime("^a|^ab|zz"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_uses_pike(&(long_m)));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(long_m), ("ab").as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 2 })
    ));
    let mut cat_m: Matcher = (Matcher_from_parsed(
        &((parse_runtime("^(?:a|ab)(?:c|bc)|zz"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(cat_m), ("abc").as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 3 })
    ));
    let mut loop_m: Matcher = (Matcher_from_parsed(
        &((parse_runtime("^(?:|a)*|zz"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(loop_m), ("aa").as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 2 })
    ));
    let mut empty_m: Matcher = (Matcher_from_parsed(
        &((parse_runtime("^b*|^a"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(empty_m), ("ab").as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut raw_m: Matcher = (Matcher_from_parsed(
        &((parse_runtime_bytes("(?s)a|ab|\\xff"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(raw_m), ("zab").as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 1, hi: 3 })
    ));
    let mut wide_pat: String = "a|ab|abc".to_owned();
    for i in 0usize..68usize {
        (wide_pat).push_str("|arm");
        (wide_pat).push(((97usize + (i % 26usize)) as u8) as char);
        (wide_pat).push(((97usize + (i / 26usize)) as u8) as char);
    }
    let mut wide_first: Matcher = (Matcher_from_parsed(
        &((parse_runtime(&(wide_pat)))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(wide_first), ("zabc").as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 1, hi: 2 })
    ));
    let mut wide_long: Matcher = (Matcher_from_parsed(
        &((parse_runtime(&(wide_pat)))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(wide_long), ("zabc").as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 1, hi: 4 })
    ));
    let mut a20: String = "aaaaaaaaaaaaaaaaaaaa".to_owned();
    let mut lc_first: Matcher = (Matcher_from_parsed(
        &((parse_runtime("a{2,20}?"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(lc_first), (a20).as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 2 })
    ));
    let mut lc_long: Matcher = (Matcher_from_parsed(
        &((parse_runtime("a{2,20}?"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(lc_long), (a20).as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 20 })
    ));
    let mut lu_first: Matcher = (Matcher_from_parsed(
        &((parse_runtime("a{16,}?"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(lu_first), (a20).as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 16 })
    ));
    let mut lu_long: Matcher = (Matcher_from_parsed(
        &((parse_runtime("a{16,}?"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(lu_long), (a20).as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 20 })
    ));
    let mut ab40: String = "".to_owned();
    let mut ea40: String = "".to_owned();
    for _i in 0usize..20usize {
        (ab40).push_str("ab");
        (ea40).push_str("é");
    }
    let mut ll_first: Matcher = (Matcher_from_parsed(
        &((parse_runtime("(?:ab){16,20}?"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(ll_first), (ab40).as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 32 })
    ));
    let mut ll_long: Matcher = (Matcher_from_parsed(
        &((parse_runtime("(?:ab){16,20}?"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(ll_long), (ab40).as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 40 })
    ));
    let mut ls_first: Matcher = (Matcher_from_parsed(
        &((parse_runtime("[^x]{16,20}?"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(ls_first), (ea40).as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 32 })
    ));
    let mut ls_long: Matcher = (Matcher_from_parsed(
        &((parse_runtime("[^x]{16,20}?"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(ls_long), (ea40).as_bytes(), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 40 })
    ));
    assert!(Matcher_is_match_bytes_at_scratch(
        &(long_m),
        ("ab").as_bytes(),
        0,
        &mut (sc)
    ));
    assert!(!(Matcher_is_match_bytes_at_scratch(&(long_m), ("cd").as_bytes(), 0, &mut (sc))));
    assert!(Matcher_is_match_bytes_at_scratch(
        &(lc_long),
        (a20).as_bytes(),
        0,
        &mut (sc)
    ));
    assert!(!(Matcher_is_match_bytes_at_scratch(&(lc_long), ("a").as_bytes(), 0, &mut (sc))));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:828
/// parse_runtime_lossy matches ill-formed UTF-8 bytes without splitting valid scalars
#[test]
fn test_regex_pike_tests_828() -> Result<(), TestError> {
    let mut sc: Scratch = Scratch_new();
    let mut rejected: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_runtime("\\u{dcff}"))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => true,
    };
    assert!(rejected);
    let mut strict_dot: Matcher = (Matcher_from_parsed(
        &((parse_runtime("(?s)."))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(strict_dot), &([0xff]), 0, &mut (sc)),
        None
    ));
    let mut dot: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy("(?s)."))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(dot), &([0xff]), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(dot), &([0xc3, 0xa9]), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 2 })
    ));
    let mut raw_ff: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy("\\u{dcff}"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(raw_ff), &([0x61, 0xff, 0x62]), 0, &mut (sc)),
        Some(Span { lo: 1, hi: 2 })
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(raw_ff), &([0xfe]), 0, &mut (sc)),
        None
    ));
    let mut raw_c3: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy("\\u{dcc3}"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut raw_a9: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy("\\u{dca9}"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(raw_c3), &([0xc3, 0xa9]), 0, &mut (sc)),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(raw_a9), &([0xc3, 0xa9]), 0, &mut (sc)),
        None
    ));
    let mut not_ea: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy("(?s)[^\\u{e9}]+"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(not_ea), &([0xc3, 0xa9, 0xff, 0x78]), 0, &mut (sc)),
        Some(Span { lo: 2, hi: 4 })
    ));
    let mut non_ascii: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy("[^\\x00-\\x7f]"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(non_ascii), &([0xff]), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut pair: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy("a\\u{dcff}b"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(pair), &([0x61, 0xff, 0x62]), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 3 })
    ));
    let mut a63: String =
        "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_".to_owned();
    let mut h_ff: Bytes = Vec::<u8>::new();
    (h_ff).extend_from_slice((a63).as_bytes());
    (h_ff).push(0xffu8);
    let mut h_ea: Bytes = Vec::<u8>::new();
    (h_ea).extend_from_slice((a63).as_bytes());
    (h_ea).push(0xc3u8);
    (h_ea).push(0xa9u8);
    let mut h_sur: Bytes = Vec::<u8>::new();
    (h_sur).extend_from_slice((a63).as_bytes());
    (h_sur).push(0xedu8);
    (h_sur).push(0xa0u8);
    (h_sur).push(0x80u8);
    let mut h_c3sp: Bytes = Vec::<u8>::new();
    (h_c3sp).extend_from_slice((a63).as_bytes());
    (h_c3sp).push(0xc3u8);
    (h_c3sp).push(0x20u8);
    let mut h_a9: Bytes = Vec::<u8>::new();
    (h_a9).extend_from_slice((a63).as_bytes());
    (h_a9).push(0xa9u8);
    let mut big_strict: Matcher = (Matcher_from_parsed(
        &((parse_runtime(&(format!("(?s){}.", a63))))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(big_strict), &(h_ff), 0, &mut (sc)),
        None
    ));
    let mut big_dot: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy(&(format!("(?s){}.", a63))))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(big_dot), &(h_ff), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 64 })
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(big_dot), &(h_ea), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 65 })
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(big_dot), &(h_sur), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 64 })
    ));
    let mut big_neg: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy(&(format!("(?s){}[^a]", a63))))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(big_neg), &(h_ff), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 64 })
    ));
    let mut big_c3: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy(&(format!("(?s){}\\u{{dcc3}}", a63))))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(big_c3), &(h_c3sp), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 64 })
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(big_c3), &(h_ea), 0, &mut (sc)),
        None
    ));
    let mut big_a9: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy(&(format!("(?s){}\\u{{dca9}}", a63))))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(big_a9), &(h_a9), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 64 })
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(big_a9), &(h_ea), 0, &mut (sc)),
        None
    ));
    let mut ill64: String = "".to_owned();
    for i in 0usize..64usize {
        if (i > 0usize) {
            (ill64).push_str("|");
        };
        let mut b: usize = (0x80usize + i);
        let mut hi_n: usize = ((b >> 4usize) & 0xfusize);
        let mut lo_n: usize = (b & 0xfusize);
        (ill64).push_str("\\u{dc");
        (ill64).push(
            ((if (hi_n < 10usize) {
                (48usize + hi_n)
            } else {
                (87usize + hi_n)
            }) as u8) as char,
        );
        (ill64).push(
            ((if (lo_n < 10usize) {
                (48usize + lo_n)
            } else {
                (87usize + lo_n)
            }) as u8) as char,
        );
        (ill64).push_str("}");
    }
    let mut ill64_m: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy(&(ill64)))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(ill64_m), &([0x61u8, 0x80u8]), 0, &mut (sc)),
        Some(Span { lo: 1, hi: 2 })
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(ill64_m), &([0xa9u8]), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(ill64_m), &([0xbfu8]), 0, &mut (sc)),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(ill64_m), &([0xc3u8, 0xa9u8]), 0, &mut (sc)),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(ill64_m), &([0xc0u8]), 0, &mut (sc)),
        None
    ));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:910
/// pike_is_match_bytes handles CountedRun with empty work and stops on first Match
#[test]
fn test_regex_pike_tests_910() -> Result<(), TestError> {
    let mut cr: Matcher = (Matcher_from_parsed(
        &((parse_runtime("a{16,32}"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(cr.prog.run, Some(_)));
    let mut w_empty: PikeWork = pike_work_empty();
    let mut a20: String = "aaaaaaaaaaaaaaaaaaaa".to_owned();
    assert!(pike_is_match_bytes(
        &(cr.prog),
        &(cr.alphabet),
        &mut (w_empty),
        (a20).as_bytes(),
        0
    ));
    assert!(
        !(pike_is_match_bytes(
            &(cr.prog),
            &(cr.alphabet),
            &mut (w_empty),
            ("aaaaaaaaaaaaaaa").as_bytes(),
            0
        ))
    );
    let mut hay_a: String = "a".to_owned();
    let mut hay_z: String = "z".to_owned();
    for _i in 0usize..4096usize {
        (hay_a).push_str("c");
        (hay_z).push_str("c");
    }
    let mut sc: Scratch = Scratch_new();
    let mut m_alt: Matcher = (Matcher_from_parsed(
        &((parse_runtime("^a.*b|^a"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(pike_is_match_bytes(
        &(m_alt.prog),
        &(m_alt.alphabet),
        &mut (w_empty),
        (hay_a).as_bytes(),
        0
    ));
    assert!(
        !(pike_is_match_bytes(
            &(m_alt.prog),
            &(m_alt.alphabet),
            &mut (w_empty),
            (hay_z).as_bytes(),
            0
        ))
    );
    assert!(Matcher_is_match_bytes_at_scratch(
        &(m_alt),
        (hay_a).as_bytes(),
        0,
        &mut (sc)
    ));
    assert!(!(Matcher_is_match_bytes_at_scratch(&(m_alt), (hay_z).as_bytes(), 0, &mut (sc))));
    let mut m_lazy: Matcher = (Matcher_from_parsed(
        &((parse_runtime("^a.*?b|^a"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_is_match_bytes_at_scratch(
        &(m_lazy),
        (hay_a).as_bytes(),
        0,
        &mut (sc)
    ));
    assert!(!(Matcher_is_match_bytes_at_scratch(&(m_lazy), (hay_z).as_bytes(), 0, &mut (sc))));
    let mut m_raw: Matcher = (Matcher_from_parsed(
        &((parse_runtime_bytes("^a.*b|^a"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(m_raw.prog.raw_bytes);
    assert!(Matcher_is_match_bytes_at_scratch(
        &(m_raw),
        (hay_a).as_bytes(),
        0,
        &mut (sc)
    ));
    assert!(!(Matcher_is_match_bytes_at_scratch(&(m_raw), (hay_z).as_bytes(), 0, &mut (sc))));
    let mut m_seed: Matcher = (Matcher_from_parsed(
        &((parse_runtime("^a.*b|^"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(pike_is_match_bytes(
        &(m_seed.prog),
        &(m_seed.alphabet),
        &mut (w_empty),
        (hay_z).as_bytes(),
        0
    ));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:940
/// pike_from_parsed and set_byte_bounds_mode preserve raw_ill semantics
#[test]
fn test_regex_pike_tests_940() -> Result<(), TestError> {
    let mut p_ill: Pike = (pike_from_parsed(&((parse_runtime_lossy("\\u{dc80}"))?)))?;
    assert!((!(p_ill.prog.raw_bytes) && p_ill.alphabet.raw_ill));
    let mut w_ill: PikeWork = Pike_work(&(p_ill));
    assert!(matches!(
        find_first_bytes(&(p_ill), &mut (w_ill), &([0x61u8, 0x80u8, 0x62u8]), 0),
        Some(Span { lo: 1, hi: 2 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_ill), &mut (w_ill), &([0xc2u8, 0x80u8]), 0),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_ill), &mut (w_ill), &([0xc4u8, 0x80u8]), 0),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_ill), &mut (w_ill), &([0x81u8]), 0),
        None
    ));
    let mut dead_p: Parsed =
        (parse_runtime_lossy("[^\\x00-\\u{d7ff}\\u{dc80}-\\u{dcff}\\u{e000}-\\u{10ffff}]"))?;
    assert!((((dead_p.sets).len() == 1) && ((((dead_p.sets)[0]).ranges).len() > 0)));
    let mut sb: ByteBounds = set_byte_bounds_mode(&((dead_p.sets)[0]), true);
    assert!(((sb.dead && (sb.min == 0)) && (sb.max == 0)));
    let mut pb: ByteBounds = pf_bounds_mode(&(dead_p.parts), &(dead_p.sets), dead_p.root, 0, true);
    assert!(((pb.dead && (pb.min == 0)) && (pb.max == 0)));
    let mut dead_m: Matcher = (Matcher_from_parsed(
        &(dead_p),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut sc: Scratch = Scratch_new();
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(dead_m), ("a").as_bytes(), 0, &mut (sc)),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(dead_m), &([0xc3u8, 0xa9u8]), 0, &mut (sc)),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(dead_m), &([0x80u8]), 0, &mut (sc)),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at_scratch(&(dead_m), &([0xedu8, 0xa0u8, 0x80u8]), 0, &mut (sc)),
        None
    ));
    let mut opt_a9: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy("\\u{dca9}?"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((pk_spans_fmt(&(find_all_bytes_raw(&(opt_a9), &([0xc3u8, 0xa9u8])))) == "0-0,2-2"));
    assert!(
        (pk_spans_fmt(&(pike_find_all_bytes_raw(&(opt_a9), &([0xc3u8, 0xa9u8])))) == "0-0,2-2")
    );
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:970
/// pike_captures_all_bytes validates backed-up UTF-8 capture start in lossy CountedRun
#[test]
fn test_regex_pike_tests_970() -> Result<(), TestError> {
    let mut m: Matcher = (Matcher_from_parsed(
        &((parse_runtime_lossy("(.)+"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(m.prog.run, Some(_)));
    let mut ill: Vec<Captures> = pike_captures_all_bytes(&(m), &([0x61u8, 0x80u8]));
    assert!(((ill).len() == 1));
    assert!(matches!(Captures_group(&((ill)[0]), 0), Some((0, 2))));
    assert!(matches!(Captures_group(&((ill)[0]), 1), Some((1, 2))));
    let mut valid: Vec<Captures> = pike_captures_all_bytes(&(m), &([0xc3u8, 0xa9u8]));
    assert!(((valid).len() == 1));
    assert!(matches!(Captures_group(&((valid)[0]), 0), Some((0, 2))));
    assert!(matches!(Captures_group(&((valid)[0]), 1), Some((0, 2))));
    let mut tail: Vec<Captures> = pike_captures_all_bytes(&(m), &([0xc3u8, 0xa9u8, 0x80u8]));
    assert!(((tail).len() == 1));
    assert!(matches!(Captures_group(&((tail)[0]), 0), Some((0, 3))));
    assert!(matches!(Captures_group(&((tail)[0]), 1), Some((2, 3))));
    let mut overlong: Vec<Captures> = pike_captures_all_bytes(&(m), &([0xe0u8, 0x80u8, 0x80u8]));
    assert!(((overlong).len() == 1));
    assert!(matches!(Captures_group(&((overlong)[0]), 0), Some((0, 3))));
    assert!(matches!(Captures_group(&((overlong)[0]), 1), Some((2, 3))));
    let mut four: Vec<Captures> =
        pike_captures_all_bytes(&(m), &([0xf0u8, 0x9fu8, 0x98u8, 0x80u8]));
    assert!(((four).len() == 1));
    assert!(matches!(Captures_group(&((four)[0]), 0), Some((0, 4))));
    assert!(matches!(Captures_group(&((four)[0]), 1), Some((0, 4))));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:1000
/// pike: greedy non-dotall accel truncates LF literal and caches line end
#[test]
fn test_regex_pike_tests_1000() -> Result<(), TestError> {
    let mut m_nl: Matcher = (Matcher_compile(
        "(?m)^.*\\n",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((m_nl.prog.accel_kind == 0u8));
    assert!(matches!(find(&(m_nl), "a\n"), Some(Span { lo: 0, hi: 2 })));
    assert!(matches!(
        find(&(m_nl), "a\n\n"),
        Some(Span { lo: 0, hi: 2 })
    ));
    assert!((pk_spans_fmt(&(find_all(&(m_nl), "a\n\n"))) == "0-2,2-3"));
    let mut m_cap: Matcher = (Matcher_compile(
        "(?m)^(.*)\\n",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((m_cap.prog.accel_kind == 0u8));
    assert!(
        (if let Some(cap) = (Matcher_captures(&(m_cap), "a\n"))
            && let Some(Span { lo: 0, hi: 2 }) = (Captures_get(&(cap), 0))
            && let Some(Span { lo: 0, hi: 1 }) = (Captures_get(&(cap), 1))
        {
            true
        } else {
            false
        })
    );
    let mut m_crlf: Matcher = (Matcher_compile(
        "(?m)^.*\\r\\n",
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
        (((m_crlf.prog.accel_kind == 4u8) && (m_crlf.prog.accel_len == 1u8))
            && ((m_crlf.prog.accel_lit)[0] == 13u8))
    );
    assert!(matches!(
        find(&(m_crlf), "a\r\n"),
        Some(Span { lo: 0, hi: 3 })
    ));
    assert!(matches!(find(&(m_crlf), "ab\n"), None));
    let mut m_xnl: Matcher = (Matcher_compile(
        "(?m)^.*x\\n",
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
        (((m_xnl.prog.accel_kind == 4u8) && (m_xnl.prog.accel_len == 1u8))
            && ((m_xnl.prog.accel_lit)[0] == 120u8))
    );
    assert!(matches!(
        find(&(m_xnl), "ax\n"),
        Some(Span { lo: 0, hi: 3 })
    ));
    assert!(matches!(find(&(m_xnl), "ax"), None));
    let mut m_anl: Matcher = (Matcher_compile(
        "(?m)^a.*\\n",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((m_anl.prog.accel_kind == 0u8));
    assert!(matches!(find(&(m_anl), "a\n"), Some(Span { lo: 0, hi: 2 })));
    let mut m_nlf: Matcher = (Matcher_compile(
        "(?m)^.*\\nfoo",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((m_nlf.prog.accel_kind == 0u8));
    assert!(matches!(
        find(&(m_nlf), "a\nfoo"),
        Some(Span { lo: 0, hi: 5 })
    ));
    let mut m_xnlf: Matcher = (Matcher_compile(
        "(?m)^.*x\\nfoo",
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
        (((m_xnlf.prog.accel_kind == 4u8) && (m_xnlf.prog.accel_len == 1u8))
            && ((m_xnlf.prog.accel_lit)[0] == 120u8))
    );
    assert!(matches!(
        find(&(m_xnlf), "ax\nfoo"),
        Some(Span { lo: 0, hi: 6 })
    ));
    let mut p_nl: Pike = (pike_from_parsed(&((parse_unicode("^.*\\n"))?)))?;
    let mut w_nl: PikeWork = Pike_work(&(p_nl));
    assert!((p_nl.prog.accel_kind == 0u8));
    assert!(matches!(
        find_first_bytes(&(p_nl), &mut (w_nl), ("a\n").as_bytes(), 0),
        Some(Span { lo: 0, hi: 2 })
    ));
    let mut p_xnl: Pike = (pike_from_parsed(&((parse_unicode("^.*x\\n"))?)))?;
    let mut w_xnl: PikeWork = Pike_work(&(p_xnl));
    assert!(
        (((p_xnl.prog.accel_kind == 4u8) && (p_xnl.prog.accel_len == 1u8))
            && ((p_xnl.prog.accel_lit)[0] == 120u8))
    );
    assert!(matches!(
        find_first_bytes(&(p_xnl), &mut (w_xnl), ("ax\n").as_bytes(), 0),
        Some(Span { lo: 0, hi: 3 })
    ));
    let mut m_mlx: Matcher = (Matcher_compile(
        "(?m)^.*x$",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((m_mlx.prog.accel_kind == 4u8));
    assert!(matches!(
        find(&(m_mlx), "xa\nxa\nx"),
        Some(Span { lo: 6, hi: 7 })
    ));
    let mut p_lin: Pike = (pike_unicode("^.*x$"))?;
    assert!(
        (((p_lin.prog.accel_kind == 4u8) && (p_lin.prog.accel_len == 1u8))
            && ((p_lin.prog.accel_lit)[0] == 120u8))
    );
    let mut w_lin: PikeWork = Pike_work(&(p_lin));
    let mut xa: String = String::with_capacity(100001);
    for _i in 0usize..50000usize {
        (xa).push_str("xa");
    }
    assert!(matches!(
        find_first_bytes(&(p_lin), &mut (w_lin), (xa).as_bytes(), 0),
        None
    ));
    (xa).push_str("x");
    assert!(matches!(
        find_first_bytes(&(p_lin), &mut (w_lin), (xa).as_bytes(), 0),
        Some(Span { lo: 0, hi: 100001 })
    ));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:1061
/// pike raw-byte fallback rejects strict-Unicode non-empty (?!X) before ill-formed UTF-8
#[test]
fn test_regex_pike_tests_1061() -> Result<(), TestError> {
    let mut a64: String =
        "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_!".to_owned();
    let mut m: Matcher = (Matcher_from_parsed(
        &((parse_runtime(&(format!("{}(?!b)", a64))))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((m.prog.raw_bytes && !(m.prog.raw_ill)) && !(m.prog.byte_mode)));
    let mut h_ff: Bytes = Vec::<u8>::new();
    (h_ff).extend_from_slice((a64).as_bytes());
    (h_ff).push(0xffu8);
    let mut h_trunc: Bytes = Vec::<u8>::new();
    (h_trunc).extend_from_slice((a64).as_bytes());
    (h_trunc).push(0xc3u8);
    let mut h_b: Bytes = Vec::<u8>::new();
    (h_b).extend_from_slice((a64).as_bytes());
    (h_b).push(98u8);
    let mut h_c: Bytes = Vec::<u8>::new();
    (h_c).extend_from_slice((a64).as_bytes());
    (h_c).push(99u8);
    let mut h_utf8: Bytes = Vec::<u8>::new();
    (h_utf8).extend_from_slice((a64).as_bytes());
    (h_utf8).extend_from_slice(("é").as_bytes());
    assert!(!(is_match_bytes(&(m), &((h_ff).as_slice()))));
    assert!(matches!(find_bytes(&(m), &((h_ff).as_slice())), None));
    assert!(matches!(find_bytes(&(m), &((h_trunc).as_slice())), None));
    assert!(matches!(find_bytes(&(m), &((h_b).as_slice())), None));
    assert!(matches!(
        find_bytes(&(m), (a64).as_bytes()),
        Some(Span { lo: 0, hi: 64 })
    ));
    assert!(matches!(
        find_bytes(&(m), &((h_c).as_slice())),
        Some(Span { lo: 0, hi: 64 })
    ));
    assert!(matches!(
        find_bytes(&(m), &((h_utf8).as_slice())),
        Some(Span { lo: 0, hi: 64 })
    ));
    let mut p: Pike = (pike_from_parsed(&((parse_runtime(&(format!("{}(?!b)", a64))))?)))?;
    let mut w: PikeWork = Pike_work(&(p));
    assert!(matches!(
        find_first_bytes(&(p), &mut (w), &((h_ff).as_slice()), 0),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p), &mut (w), &((h_c).as_slice()), 0),
        Some(Span { lo: 0, hi: 64 })
    ));
    let mut m_emp: Matcher = (Matcher_from_parsed(
        &((parse_runtime(&(format!("{}(?![^\\x00-\\U0010FFFF])", a64))))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(m_emp.prog.raw_bytes);
    assert!(matches!(
        find_bytes(&(m_emp), &((h_ff).as_slice())),
        Some(Span { lo: 0, hi: 64 })
    ));
    let mut p_pos: Pike = (pike_from_parsed(&((parse_unicode(&(format!("{}z++", a64))))?)))?;
    let mut w_pos: PikeWork = Pike_work(&(p_pos));
    let mut h_zff: Bytes = Vec::<u8>::new();
    (h_zff).extend_from_slice((a64).as_bytes());
    (h_zff).push(122u8);
    (h_zff).push(0xffu8);
    assert!(matches!(
        find_first_bytes(&(p_pos), &mut (w_pos), &((h_zff).as_slice()), 0),
        Some(Span { lo: 0, hi: 65 })
    ));
    let mut m_byte: Matcher = (Matcher_from_parsed(
        &((parse_runtime_bytes(&(format!("{}(?!b)", a64))))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        find_bytes(&(m_byte), &((h_ff).as_slice())),
        Some(Span { lo: 0, hi: 64 })
    ));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:1106
/// byte-mode (?!X) accepts raw invalid UTF-8 across DFA, compiled Pike, raw Pike, and PCRE
#[test]
fn test_regex_pike_tests_1106() -> Result<(), TestError> {
    let mut a_ff: &[u8] = b"a\xff";
    let mut a_fe: &[u8] = b"a\xfe";
    let mut a_trunc: &[u8] = b"a\xc3";
    let mut a_cont: &[u8] = b"a\x80";
    let mut a_utf8: &[u8] = b"a\xc3\xa9";
    let mut a_y_dia: &[u8] = b"a\xc3\xbf";
    let mut ff: &[u8] = b"\xff";
    let mut dfa_rt: Matcher = (Matcher_compile(
        "a(?!b)",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut dfa_cb: Matcher = (Matcher_compile(
        "a(?!b)",
        CompileOptions {
            unicode: false,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut dfa_inline: Matcher = (Matcher_compile(
        "(?-u)a(?!b)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((!(dfa_rt.use_pike) && !(dfa_rt.prog.raw_bytes)) && dfa_rt.prog.byte_mode));
    assert!(((!(dfa_cb.use_pike) && !(dfa_cb.prog.raw_bytes)) && dfa_cb.prog.byte_mode));
    assert!(
        ((!(dfa_inline.use_pike) && !(dfa_inline.prog.raw_bytes)) && dfa_inline.prog.byte_mode)
    );
    for m in ([dfa_rt.clone(), dfa_cb.clone(), dfa_inline.clone()])
        .iter()
        .cloned()
    {
        assert!(
            (if is_match_bytes(&(m), a_ff)
                && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(m), a_ff))
            {
                true
            } else {
                false
            })
        );
        assert!(
            (if is_match_bytes(&(m), a_fe)
                && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(m), a_fe))
            {
                true
            } else {
                false
            })
        );
        assert!(
            ((is_match_bytes(&(m), a_trunc) && is_match_bytes(&(m), a_cont))
                && is_match_bytes(&(m), a_utf8))
        );
        assert!(
            (if !(is_match_bytes(&(m), b"ab"))
                && let None = (find_bytes(&(m), b"ab"))
            {
                true
            } else {
                false
            })
        );
        assert!(
            (if is_match_bytes(&(m), b"a")
                && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(m), b"a"))
            {
                true
            } else {
                false
            })
        );
        assert!(
            (if is_match_bytes(&(m), b"ac")
                && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(m), b"ac"))
            {
                true
            } else {
                false
            })
        );
    }
    assert!(is_match_bytes(
        &((Matcher_compile(
            "^a(?!b)",
            CompileOptions {
                unicode: false,
                budget: BudgetMode::Runtime,
                ucp: false,
                word: false,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        a_ff
    ));
    assert!(is_match_bytes(
        &((Matcher_compile(
            "aa(?!b)",
            CompileOptions {
                unicode: false,
                budget: BudgetMode::Runtime,
                ucp: false,
                word: false,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        b"aa\xff"
    ));
    assert!(is_match_bytes(
        &((Matcher_compile(
            "[ax](?!b)",
            CompileOptions {
                unicode: false,
                budget: BudgetMode::Runtime,
                ucp: false,
                word: false,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        b"zza\xff"
    ));
    let mut m_bare: Matcher = (Matcher_compile(
        "(?!b)",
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
        (if is_match_bytes(&(m_bare), ff)
            && let Some(Span { lo: 0, hi: 0 }) = (find_bytes(&(m_bare), ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        !(is_match_bytes(
            &((Matcher_compile(
                "a(?!b)$",
                CompileOptions {
                    unicode: false,
                    budget: BudgetMode::Runtime,
                    ucp: false,
                    word: false,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            a_ff
        ))
    );
    let mut m_wrap: Matcher = (Matcher_compile(
        "a(?!b)",
        CompileOptions {
            unicode: false,
            word: true,
            budget: BudgetMode::Runtime,
            ucp: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(!(m_wrap.use_pike));
    assert!(matches!(
        find_bytes(&(m_wrap), a_ff),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_bytes(&(m_wrap), b"\xffa\xff"),
        Some(Span { lo: 1, hi: 2 })
    ));
    assert!(matches!(find_bytes(&(m_wrap), b"ab"), None));
    assert!(matches!(
        find_bytes(
            &((Matcher_compile(
                "\\ba(?!b)\\b",
                CompileOptions {
                    unicode: false,
                    budget: BudgetMode::Runtime,
                    ucp: false,
                    word: false,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            a_ff
        ),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_bytes(
            &((Matcher_compile(
                "a(?!b)\\B",
                CompileOptions {
                    unicode: false,
                    budget: BudgetMode::Runtime,
                    ucp: false,
                    word: false,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            a_ff
        ),
        None
    ));
    assert!(matches!(
        find_bytes(
            &((Matcher_compile(
                "!(?!b)\\B",
                CompileOptions {
                    unicode: false,
                    budget: BudgetMode::Runtime,
                    ucp: false,
                    word: false,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            b"!\xff"
        ),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut p_rt: Pike = (pike_from_parsed(&((parse_runtime_bytes("a(?!b)"))?)))?;
    let mut p_inline: Pike = (pike_unicode("(?-u)a(?!b)"))?;
    assert!((!(p_rt.prog.raw_bytes) && !(p_inline.prog.raw_bytes)));
    let mut w_rt: PikeWork = Pike_work(&(p_rt));
    let mut w_inline: PikeWork = Pike_work(&(p_inline));
    assert!(matches!(
        find_first_bytes(&(p_rt), &mut (w_rt), a_ff, 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_rt), &mut (w_rt), b"ab", 0),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_rt), &mut (w_rt), b"a", 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_inline), &mut (w_inline), a_ff, 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut m_pike: Matcher = (Matcher_compile(
        "a+?(?!b)",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((m_pike.use_pike && !(m_pike.prog.raw_bytes)));
    assert!(
        (if is_match_bytes(&(m_pike), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(m_pike), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(!(is_match_bytes(&(m_pike), b"ab")));
    assert!(matches!(
        find_bytes(&(m_pike), b"a"),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut a64: String =
        "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_!".to_owned();
    let mut h_ff: Bytes = Vec::<u8>::new();
    (h_ff).extend_from_slice((a64).as_bytes());
    (h_ff).push(0xffu8);
    let mut h_b: Bytes = Vec::<u8>::new();
    (h_b).extend_from_slice((a64).as_bytes());
    (h_b).push(98u8);
    let mut p_big: Pike =
        (pike_from_parsed(&((parse_runtime_bytes(&(format!("{}(?!b)", a64))))?)))?;
    let mut m_big: Matcher = (Matcher_compile(
        &(format!("{}(?!b)", a64)),
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((p_big.prog.raw_bytes && m_big.prog.raw_bytes) && m_big.use_pike));
    let mut w_big: PikeWork = Pike_work(&(p_big));
    assert!(matches!(
        find_first_bytes(&(p_big), &mut (w_big), &((h_ff).as_slice()), 0),
        Some(Span { lo: 0, hi: 64 })
    ));
    assert!(
        (if is_match_bytes(&(m_big), &((h_ff).as_slice()))
            && let Some(Span { lo: 0, hi: 64 }) = (find_bytes(&(m_big), &((h_ff).as_slice())))
        {
            true
        } else {
            false
        })
    );
    assert!(!(is_match_bytes(&(m_big), &((h_b).as_slice()))));
    assert!(matches!(find_bytes(&(m_big), &((h_b).as_slice())), None));
    assert!(matches!(
        find_first_bytes(&(p_big), &mut (w_big), &((h_b).as_slice()), 0),
        None
    ));
    let mut m_cls: Matcher = (Matcher_compile(
        "a(?![a-z])",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut p_cls: Pike = (pike_from_parsed(&((parse_runtime_bytes("a(?![a-z])"))?)))?;
    let mut w_cls: PikeWork = Pike_work(&(p_cls));
    assert!((!(m_cls.prog.raw_bytes) && !(p_cls.prog.raw_bytes)));
    assert!(
        (if is_match_bytes(&(m_cls), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_first_bytes(&(p_cls), &mut (w_cls), a_ff, 0))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(m_cls), b"az"))
            && let None = (find_first_bytes(&(p_cls), &mut (w_cls), b"az", 0))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(m_cls), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_first_bytes(&(p_cls), &mut (w_cls), b"a", 0))
        {
            true
        } else {
            false
        })
    );
    let mut m_ff: Matcher = (Matcher_compile(
        "a(?!\\xff)",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut p_ff: Pike = (pike_from_parsed(&((parse_runtime_bytes("a(?!\\xff)"))?)))?;
    let mut w_ff: PikeWork = Pike_work(&(p_ff));
    assert!((m_ff.prog.raw_bytes && p_ff.prog.raw_bytes));
    assert!(
        (if !(is_match_bytes(&(m_ff), a_ff))
            && let None = (find_first_bytes(&(p_ff), &mut (w_ff), a_ff, 0))
        {
            true
        } else {
            false
        })
    );
    assert!(matches!(
        find_bytes(&(m_ff), a_fe),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_ff), &mut (w_ff), a_fe, 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_bytes(&(m_ff), b"a"),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_bytes(&(m_ff), a_y_dia),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut m_nb: Matcher = (Matcher_compile(
        "a(?![^b])",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(!(is_match_bytes(&(m_nb), a_ff)));
    assert!(matches!(
        find_bytes(&(m_nb), b"ab"),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_bytes(&(m_nb), b"a"),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut pc_neg: PcreMatcher = (compile_pcre("(?-u)a(?!b)"))?;
    assert!(matches!(
        PcreMatcher_find(&(pc_neg), a_ff),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(PcreMatcher_find(&(pc_neg), b"ab"), None));
    assert!(matches!(
        PcreMatcher_find(&(pc_neg), b"a"),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        PcreMatcher_find(&((compile_pcre("(?-u)a(?![a-z])"))?), a_ff),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut pc_ff: PcreMatcher = (compile_pcre("(?-u)a(?!\\xff)"))?;
    assert!(matches!(PcreMatcher_find(&(pc_ff), a_ff), None));
    assert!(matches!(
        PcreMatcher_find(&(pc_ff), a_fe),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut pc_pos: PcreMatcher = (compile_pcre("(?-u)a(?=b)"))?;
    assert!(
        (if let None = (PcreMatcher_find(&(pc_pos), a_ff))
            && let None = (PcreMatcher_find(&(pc_pos), b"a"))
        {
            true
        } else {
            false
        })
    );
    assert!(matches!(
        PcreMatcher_find(&(pc_pos), b"ab"),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        PcreMatcher_find(&((compile_pcre("(?-u)a(?=\\xff)"))?), a_ff),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        PcreMatcher_find(&((compile_pcre("(?-u)(?<!b)a"))?), b"\xffa"),
        Some(Span { lo: 1, hi: 2 })
    ));
    assert!(matches!(
        PcreMatcher_find(&((compile_pcre("(?-u)(?<!\\xff)a"))?), b"\xffa"),
        None
    ));
    assert!(matches!(
        PcreMatcher_find(&((compile_pcre("(?-u)(?<!\\xff)a"))?), b"\xfea"),
        Some(Span { lo: 1, hi: 2 })
    ));
    let mut u_dfa: Matcher = (Matcher_compile(
        "a(?!b)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut u_cls: Matcher = (Matcher_compile(
        "a(?![a-z])",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut u_wb: Matcher = (Matcher_compile(
        "a(?!b)",
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut u_pike_m: Matcher = (Matcher_compile(
        "a+?(?!b)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut u_restore: Matcher = (Matcher_compile(
        "(?-u)a(?u)(?!b)",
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
        (if !(is_match_bytes(&(u_dfa), a_ff))
            && let None = (find_bytes(&(u_dfa), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(matches!(
        find_bytes(&(u_dfa), b"a"),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(!(is_match_bytes(&(u_cls), a_ff)));
    assert!(!(is_match_bytes(&(u_wb), a_ff)));
    assert!(!(is_match_bytes(&(u_pike_m), a_ff)));
    assert!(!(is_match_bytes(&(u_restore), a_ff)));
    let mut p_uni: Pike = (pike_unicode("a(?!b)"))?;
    let mut w_uni: PikeWork = Pike_work(&(p_uni));
    assert!(matches!(
        find_first_bytes(&(p_uni), &mut (w_uni), a_ff, 0),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_uni), &mut (w_uni), b"a", 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:1240
/// scoped and re-toggled u flags apply per (?!X) node across DFA and Pike
#[test]
fn test_regex_pike_tests_1240() -> Result<(), TestError> {
    let mut a_ff: &[u8] = b"a\xff";
    let mut c_ff: &[u8] = b"c\xff";
    let mut d_scoped: Matcher = (Matcher_compile(
        "(?-u:a(?!b))",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((!(d_scoped.prog.byte_mode) && !(d_scoped.prog.raw_bytes)) && !(d_scoped.use_pike)));
    assert!(
        (if is_match_bytes(&(d_scoped), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_scoped), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_scoped), b"ab"))
            && let None = (find_bytes(&(d_scoped), b"ab"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(d_scoped), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_scoped), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut d_retoggled: Matcher = (Matcher_compile(
        "(?-u)a(?!b)(?u)",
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
        ((!(d_retoggled.prog.byte_mode) && !(d_retoggled.prog.raw_bytes))
            && !(d_retoggled.use_pike))
    );
    assert!(
        (if is_match_bytes(&(d_retoggled), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_retoggled), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_retoggled), b"ab"))
            && let None = (find_bytes(&(d_retoggled), b"ab"))
        {
            true
        } else {
            false
        })
    );
    let mut d_scoped_u: Matcher = (Matcher_compile(
        "(?u:a(?!b))",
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
        ((d_scoped_u.prog.byte_mode && !(d_scoped_u.prog.raw_bytes)) && !(d_scoped_u.use_pike))
    );
    assert!(
        (if !(is_match_bytes(&(d_scoped_u), a_ff))
            && let None = (find_bytes(&(d_scoped_u), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_scoped_u), b"ab"))
            && let None = (find_bytes(&(d_scoped_u), b"ab"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(d_scoped_u), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_scoped_u), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut d_wrap_u: Matcher = (Matcher_compile(
        "(?-u)(?u:a(?!b))",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((d_wrap_u.prog.byte_mode && !(d_wrap_u.prog.raw_bytes)) && !(d_wrap_u.use_pike)));
    assert!(
        (if !(is_match_bytes(&(d_wrap_u), a_ff))
            && let None = (find_bytes(&(d_wrap_u), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(d_wrap_u), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_wrap_u), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut d_trail_u: Matcher = (Matcher_compile(
        "a(?!b)(?-u)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((d_trail_u.prog.byte_mode && !(d_trail_u.prog.raw_bytes)) && !(d_trail_u.use_pike)));
    assert!(
        (if !(is_match_bytes(&(d_trail_u), a_ff))
            && let None = (find_bytes(&(d_trail_u), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(d_trail_u), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_trail_u), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut d_inner_u: Matcher = (Matcher_compile(
        "a(?!(?-u)b)",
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
        ((!(d_inner_u.prog.byte_mode) && !(d_inner_u.prog.raw_bytes)) && !(d_inner_u.use_pike))
    );
    assert!(
        (if is_match_bytes(&(d_inner_u), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_inner_u), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_inner_u), b"ab"))
            && let None = (find_bytes(&(d_inner_u), b"ab"))
        {
            true
        } else {
            false
        })
    );
    let mut d_mixed: Matcher = (Matcher_compile(
        "(?:a(?!b))|(?:(?-u:c(?!d)))",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((!(d_mixed.prog.byte_mode) && !(d_mixed.prog.raw_bytes)) && !(d_mixed.use_pike)));
    assert!(
        (if !(is_match_bytes(&(d_mixed), a_ff))
            && let None = (find_bytes(&(d_mixed), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(d_mixed), c_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_mixed), c_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_mixed), b"cd"))
            && let None = (find_bytes(&(d_mixed), b"cd"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(d_mixed), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_mixed), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut wb_scoped: Matcher = (Matcher_compile(
        "\\b(?-u:a(?!b))",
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
        ((!(wb_scoped.use_pike) && !(wb_scoped.prog.byte_mode)) && !(wb_scoped.prog.raw_bytes))
    );
    assert!(
        (if is_match_bytes(&(wb_scoped), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(wb_scoped), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(wb_scoped), b"ab"))
            && let None = (find_bytes(&(wb_scoped), b"ab"))
        {
            true
        } else {
            false
        })
    );
    let mut wb_trail: Matcher = (Matcher_compile(
        "\\ba(?!b)(?-u)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((!(wb_trail.use_pike) && wb_trail.prog.byte_mode) && !(wb_trail.prog.raw_bytes)));
    assert!(
        (if !(is_match_bytes(&(wb_trail), a_ff))
            && let None = (find_bytes(&(wb_trail), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(wb_trail), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(wb_trail), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut wb_scoped_u: Matcher = (Matcher_compile(
        "\\b(?u:a(?!b))",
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
        ((!(wb_scoped_u.use_pike) && wb_scoped_u.prog.byte_mode) && !(wb_scoped_u.prog.raw_bytes))
    );
    assert!(
        (if !(is_match_bytes(&(wb_scoped_u), a_ff))
            && let None = (find_bytes(&(wb_scoped_u), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(wb_scoped_u), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(wb_scoped_u), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut p_scoped: Pike = (pike_unicode("(?-u:a(?!b))"))?;
    assert!((!(p_scoped.prog.byte_mode) && !(p_scoped.prog.raw_bytes)));
    let mut w_scoped: PikeWork = Pike_work(&(p_scoped));
    assert!(matches!(
        find_first_bytes(&(p_scoped), &mut (w_scoped), a_ff, 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_scoped), &mut (w_scoped), b"ab", 0),
        None
    ));
    let mut p_retoggled: Pike = (pike_unicode("(?-u)a(?!b)(?u)"))?;
    assert!((!(p_retoggled.prog.byte_mode) && !(p_retoggled.prog.raw_bytes)));
    let mut w_retoggled: PikeWork = Pike_work(&(p_retoggled));
    assert!(matches!(
        find_first_bytes(&(p_retoggled), &mut (w_retoggled), a_ff, 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut p_scoped_u: Pike = (pike_from_parsed(&((parse_runtime_bytes("(?u:a(?!b))"))?)))?;
    assert!((p_scoped_u.prog.byte_mode && !(p_scoped_u.prog.raw_bytes)));
    let mut w_scoped_u: PikeWork = Pike_work(&(p_scoped_u));
    assert!(matches!(
        find_first_bytes(&(p_scoped_u), &mut (w_scoped_u), a_ff, 0),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_scoped_u), &mut (w_scoped_u), b"a", 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut p_trail_u: Pike = (pike_unicode("a(?!b)(?-u)"))?;
    assert!((p_trail_u.prog.byte_mode && !(p_trail_u.prog.raw_bytes)));
    let mut w_trail_u: PikeWork = Pike_work(&(p_trail_u));
    assert!(matches!(
        find_first_bytes(&(p_trail_u), &mut (w_trail_u), a_ff, 0),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_trail_u), &mut (w_trail_u), b"a", 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut m_pike_scoped: Matcher = (Matcher_compile(
        "(?-u:a+?(?!b))",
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
        ((m_pike_scoped.use_pike && !(m_pike_scoped.prog.raw_bytes))
            && !(m_pike_scoped.prog.byte_mode))
    );
    assert!(
        (if is_match_bytes(&(m_pike_scoped), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(m_pike_scoped), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(m_pike_scoped), b"ab"))
            && let None = (find_bytes(&(m_pike_scoped), b"ab"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(m_pike_scoped), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(m_pike_scoped), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut m_pike_trail: Matcher = (Matcher_compile(
        "a+?(?!b)(?-u)",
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
        ((m_pike_trail.use_pike && !(m_pike_trail.prog.raw_bytes)) && m_pike_trail.prog.byte_mode)
    );
    assert!(
        (if !(is_match_bytes(&(m_pike_trail), a_ff))
            && let None = (find_bytes(&(m_pike_trail), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(m_pike_trail), b"ab"))
            && let None = (find_bytes(&(m_pike_trail), b"ab"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(m_pike_trail), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(m_pike_trail), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut m_pike_scoped_u: Matcher = (Matcher_compile(
        "(?u:a+?(?!b))",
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
        ((m_pike_scoped_u.use_pike && m_pike_scoped_u.prog.byte_mode)
            && !(m_pike_scoped_u.prog.raw_bytes))
    );
    assert!(
        (if !(is_match_bytes(&(m_pike_scoped_u), a_ff))
            && let None = (find_bytes(&(m_pike_scoped_u), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(m_pike_scoped_u), b"ab"))
            && let None = (find_bytes(&(m_pike_scoped_u), b"ab"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(m_pike_scoped_u), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(m_pike_scoped_u), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut a64: String =
        "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_!".to_owned();
    let mut h_ff: Bytes = Vec::<u8>::new();
    (h_ff).extend_from_slice((a64).as_bytes());
    (h_ff).push(0xffu8);
    let mut h_b: Bytes = Vec::<u8>::new();
    (h_b).extend_from_slice((a64).as_bytes());
    (h_b).push(98u8);
    let mut m_raw_scoped: Matcher = (Matcher_compile(
        &(format!("{}(?-u:(?!b))", a64)),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(
        ((m_raw_scoped.prog.raw_bytes && m_raw_scoped.use_pike) && !(m_raw_scoped.prog.byte_mode))
    );
    assert!(
        (if is_match_bytes(&(m_raw_scoped), &((h_ff).as_slice()))
            && let Some(Span { lo: 0, hi: 64 }) =
                (find_bytes(&(m_raw_scoped), &((h_ff).as_slice())))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(m_raw_scoped), &((h_b).as_slice())))
            && let None = (find_bytes(&(m_raw_scoped), &((h_b).as_slice())))
        {
            true
        } else {
            false
        })
    );
    let mut m_raw_trail: Matcher = (Matcher_compile(
        &(format!("{}(?!b)(?-u)", a64)),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((m_raw_trail.prog.raw_bytes && m_raw_trail.use_pike) && m_raw_trail.prog.byte_mode));
    assert!(
        (if !(is_match_bytes(&(m_raw_trail), &((h_ff).as_slice())))
            && let None = (find_bytes(&(m_raw_trail), &((h_ff).as_slice())))
        {
            true
        } else {
            false
        })
    );
    assert!(matches!(
        find_bytes(&(m_raw_trail), (a64).as_bytes()),
        Some(Span { lo: 0, hi: 64 })
    ));
    let mut m_raw_u: Matcher = (Matcher_compile(
        &(format!("{}(?u:(?!b))", a64)),
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((m_raw_u.prog.raw_bytes && m_raw_u.use_pike) && m_raw_u.prog.byte_mode));
    assert!(
        (if !(is_match_bytes(&(m_raw_u), &((h_ff).as_slice())))
            && let None = (find_bytes(&(m_raw_u), &((h_ff).as_slice())))
        {
            true
        } else {
            false
        })
    );
    assert!(matches!(
        find_bytes(&(m_raw_u), (a64).as_bytes()),
        Some(Span { lo: 0, hi: 64 })
    ));
    let mut d_byte_inner_u: Matcher = (Matcher_compile(
        "a(?!(?u)b)",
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
        ((!(d_byte_inner_u.use_pike) && d_byte_inner_u.prog.byte_mode)
            && !(d_byte_inner_u.prog.raw_bytes))
    );
    assert!(
        (if !(is_match_bytes(&(d_byte_inner_u), a_ff))
            && let None = (find_bytes(&(d_byte_inner_u), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(d_byte_inner_u), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_byte_inner_u), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut s_not_u: Matcher = (Matcher_compile(
        "(?-u:(?!b))",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((!(s_not_u.use_pike) && !(s_not_u.prog.raw_bytes)) && !(s_not_u.prog.byte_mode)));
    assert!(
        (if is_match_bytes(&(s_not_u), b"\xff")
            && let Some(Span { lo: 0, hi: 0 }) = (find_bytes(&(s_not_u), b"\xff"))
        {
            true
        } else {
            false
        })
    );
    assert!(matches!(
        find_bytes(&(s_not_u), b"b"),
        Some(Span { lo: 1, hi: 1 })
    ));
    let mut s_not_u_anc: Matcher = (Matcher_compile(
        "^(?-u:(?!b))",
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
        ((!(s_not_u_anc.use_pike) && !(s_not_u_anc.prog.raw_bytes))
            && !(s_not_u_anc.prog.byte_mode))
    );
    assert!(
        (if is_match_bytes(&(s_not_u_anc), b"\xff")
            && let Some(Span { lo: 0, hi: 0 }) = (find_bytes(&(s_not_u_anc), b"\xff"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(s_not_u_anc), b"b"))
            && let None = (find_bytes(&(s_not_u_anc), b"b"))
        {
            true
        } else {
            false
        })
    );
    let mut s_not_u_true: Matcher = (Matcher_compile(
        "(?u:(?!b))",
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
        ((!(s_not_u_true.use_pike) && !(s_not_u_true.prog.raw_bytes))
            && s_not_u_true.prog.byte_mode)
    );
    assert!(
        !(matches!(
            find_bytes(&(s_not_u_true), b"\xff"),
            Some(Span { lo: 0, hi: 0 })
        ))
    );
    assert!(
        (if is_match_bytes(&(s_not_u_true), b"")
            && let Some(Span { lo: 0, hi: 0 }) = (find_bytes(&(s_not_u_true), b""))
        {
            true
        } else {
            false
        })
    );
    let mut s_not_u_true_anc: Matcher = (Matcher_compile(
        "^(?u:(?!b))",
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
        ((!(s_not_u_true_anc.use_pike) && !(s_not_u_true_anc.prog.raw_bytes))
            && s_not_u_true_anc.prog.byte_mode)
    );
    assert!(
        (if !(is_match_bytes(&(s_not_u_true_anc), b"\xff"))
            && let None = (find_bytes(&(s_not_u_true_anc), b"\xff"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(s_not_u_true_anc), b"")
            && let Some(Span { lo: 0, hi: 0 }) = (find_bytes(&(s_not_u_true_anc), b""))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(s_not_u_true_anc), b"b"))
            && let None = (find_bytes(&(s_not_u_true_anc), b"b"))
        {
            true
        } else {
            false
        })
    );
    Ok(())
}

// pkg/regex/regex_pike_tests.blood:1393
/// (?!X) keeps the inner symbol unicode flag across nested groups and trailing flags
#[test]
fn test_regex_pike_tests_1393() -> Result<(), TestError> {
    let mut a_ff: &[u8] = b"a\xff";
    let mut d_nested_b: Matcher = (Matcher_compile(
        "a(?!(?-u:b))",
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
        ((!(d_nested_b.use_pike) && !(d_nested_b.prog.raw_bytes)) && !(d_nested_b.prog.byte_mode))
    );
    assert!(
        (if is_match_bytes(&(d_nested_b), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_nested_b), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_nested_b), b"ab"))
            && let None = (find_bytes(&(d_nested_b), b"ab"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(d_nested_b), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_nested_b), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut p_nested_b: Pike = (pike_unicode("a(?!(?-u:b))"))?;
    assert!((!(p_nested_b.prog.raw_bytes) && !(p_nested_b.prog.byte_mode)));
    let mut w_nested_b: PikeWork = Pike_work(&(p_nested_b));
    assert!(matches!(
        find_first_bytes(&(p_nested_b), &mut (w_nested_b), a_ff, 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_nested_b), &mut (w_nested_b), b"ab", 0),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_nested_b), &mut (w_nested_b), b"a", 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut d_nested_digit: Matcher = (Matcher_compile(
        "a(?!(?-u:\\d))",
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
        ((!(d_nested_digit.use_pike) && !(d_nested_digit.prog.raw_bytes))
            && !(d_nested_digit.prog.byte_mode))
    );
    assert!(
        (if is_match_bytes(&(d_nested_digit), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_nested_digit), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_nested_digit), b"a5"))
            && let None = (find_bytes(&(d_nested_digit), b"a5"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(d_nested_digit), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_nested_digit), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut p_nested_digit: Pike = (pike_unicode("a(?!(?-u:\\d))"))?;
    assert!((!(p_nested_digit.prog.raw_bytes) && !(p_nested_digit.prog.byte_mode)));
    let mut w_nested_digit: PikeWork = Pike_work(&(p_nested_digit));
    assert!(matches!(
        find_first_bytes(&(p_nested_digit), &mut (w_nested_digit), a_ff, 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_nested_digit), &mut (w_nested_digit), b"a5", 0),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_nested_digit), &mut (w_nested_digit), b"a", 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut d_double: Matcher = (Matcher_compile(
        "a(?!(?:(?-u:b)))",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((!(d_double.use_pike) && !(d_double.prog.raw_bytes)) && !(d_double.prog.byte_mode)));
    assert!(
        (if is_match_bytes(&(d_double), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_double), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_double), b"ab"))
            && let None = (find_bytes(&(d_double), b"ab"))
        {
            true
        } else {
            false
        })
    );
    let mut p_double: Pike = (pike_unicode("a(?!(?:(?-u:b)))"))?;
    assert!((!(p_double.prog.raw_bytes) && !(p_double.prog.byte_mode)));
    let mut w_double: PikeWork = Pike_work(&(p_double));
    assert!(matches!(
        find_first_bytes(&(p_double), &mut (w_double), a_ff, 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_double), &mut (w_double), b"ab", 0),
        None
    ));
    let mut d_flip_back: Matcher = (Matcher_compile(
        "a(?!(?-u:(?u:b)))",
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
        ((!(d_flip_back.use_pike) && !(d_flip_back.prog.raw_bytes))
            && !(d_flip_back.prog.byte_mode))
    );
    assert!(
        (if !(is_match_bytes(&(d_flip_back), a_ff))
            && let None = (find_bytes(&(d_flip_back), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(d_flip_back), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_flip_back), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut p_flip_back: Pike = (pike_unicode("a(?!(?-u:(?u:b)))"))?;
    assert!((!(p_flip_back.prog.raw_bytes) && !(p_flip_back.prog.byte_mode)));
    let mut w_flip_back: PikeWork = Pike_work(&(p_flip_back));
    assert!(matches!(
        find_first_bytes(&(p_flip_back), &mut (w_flip_back), a_ff, 0),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_flip_back), &mut (w_flip_back), b"a", 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut d_scoped_trail: Matcher = (Matcher_compile(
        "a(?!(?-u:b)(?u))",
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
        ((!(d_scoped_trail.use_pike) && !(d_scoped_trail.prog.raw_bytes))
            && !(d_scoped_trail.prog.byte_mode))
    );
    assert!(
        (if is_match_bytes(&(d_scoped_trail), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_scoped_trail), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_scoped_trail), b"ab"))
            && let None = (find_bytes(&(d_scoped_trail), b"ab"))
        {
            true
        } else {
            false
        })
    );
    let mut p_scoped_trail: Pike = (pike_unicode("a(?!(?-u:b)(?u))"))?;
    assert!((!(p_scoped_trail.prog.raw_bytes) && !(p_scoped_trail.prog.byte_mode)));
    let mut w_scoped_trail: PikeWork = Pike_work(&(p_scoped_trail));
    assert!(matches!(
        find_first_bytes(&(p_scoped_trail), &mut (w_scoped_trail), a_ff, 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_scoped_trail), &mut (w_scoped_trail), b"ab", 0),
        None
    ));
    let mut d_byte_scoped_u: Matcher = (Matcher_compile(
        "a(?!(?u:b))",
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
        ((!(d_byte_scoped_u.use_pike) && !(d_byte_scoped_u.prog.raw_bytes))
            && d_byte_scoped_u.prog.byte_mode)
    );
    assert!(
        (if !(is_match_bytes(&(d_byte_scoped_u), a_ff))
            && let None = (find_bytes(&(d_byte_scoped_u), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(d_byte_scoped_u), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_byte_scoped_u), b"a"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_byte_scoped_u), b"ab"))
            && let None = (find_bytes(&(d_byte_scoped_u), b"ab"))
        {
            true
        } else {
            false
        })
    );
    let mut p_byte_scoped_u: Pike = (pike_from_parsed(&((parse_runtime_bytes("a(?!(?u:b))"))?)))?;
    assert!((!(p_byte_scoped_u.prog.raw_bytes) && p_byte_scoped_u.prog.byte_mode));
    let mut w_byte_scoped_u: PikeWork = Pike_work(&(p_byte_scoped_u));
    assert!(matches!(
        find_first_bytes(&(p_byte_scoped_u), &mut (w_byte_scoped_u), a_ff, 0),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_byte_scoped_u), &mut (w_byte_scoped_u), b"a", 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_byte_scoped_u), &mut (w_byte_scoped_u), b"ab", 0),
        None
    ));
    let mut d_trail_flag: Matcher = (Matcher_compile(
        "a(?!b(?-u))",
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
        ((!(d_trail_flag.use_pike) && !(d_trail_flag.prog.raw_bytes))
            && !(d_trail_flag.prog.byte_mode))
    );
    assert!(
        (if !(is_match_bytes(&(d_trail_flag), a_ff))
            && let None = (find_bytes(&(d_trail_flag), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(d_trail_flag), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_trail_flag), b"a"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_trail_flag), b"ab"))
            && let None = (find_bytes(&(d_trail_flag), b"ab"))
        {
            true
        } else {
            false
        })
    );
    let mut p_trail_flag: Pike = (pike_unicode("a(?!b(?-u))"))?;
    assert!((!(p_trail_flag.prog.raw_bytes) && !(p_trail_flag.prog.byte_mode)));
    let mut w_trail_flag: PikeWork = Pike_work(&(p_trail_flag));
    assert!(matches!(
        find_first_bytes(&(p_trail_flag), &mut (w_trail_flag), a_ff, 0),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_trail_flag), &mut (w_trail_flag), b"a", 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_trail_flag), &mut (w_trail_flag), b"ab", 0),
        None
    ));
    let mut m_wb_trail: Matcher = (Matcher_compile(
        "\\ba(?!b(?-u))",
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
        ((!(m_wb_trail.use_pike) && !(m_wb_trail.prog.raw_bytes)) && !(m_wb_trail.prog.byte_mode))
    );
    assert!(
        (if !(is_match_bytes(&(m_wb_trail), a_ff))
            && let None = (find_bytes(&(m_wb_trail), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(m_wb_trail), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(m_wb_trail), b"a"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(m_wb_trail), b"ab"))
            && let None = (find_bytes(&(m_wb_trail), b"ab"))
        {
            true
        } else {
            false
        })
    );
    let mut m_lazy_trail: Matcher = (Matcher_compile(
        "a+?(?!b(?-u))",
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
        ((m_lazy_trail.use_pike && !(m_lazy_trail.prog.raw_bytes))
            && !(m_lazy_trail.prog.byte_mode))
    );
    assert!(
        (if !(is_match_bytes(&(m_lazy_trail), a_ff))
            && let None = (find_bytes(&(m_lazy_trail), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(m_lazy_trail), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(m_lazy_trail), b"a"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(m_lazy_trail), b"ab"))
            && let None = (find_bytes(&(m_lazy_trail), b"ab"))
        {
            true
        } else {
            false
        })
    );
    let mut d_byte_trail_u: Matcher = (Matcher_compile(
        "a(?!b(?u))",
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
        ((!(d_byte_trail_u.use_pike) && !(d_byte_trail_u.prog.raw_bytes))
            && d_byte_trail_u.prog.byte_mode)
    );
    assert!(
        (if is_match_bytes(&(d_byte_trail_u), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_byte_trail_u), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_byte_trail_u), b"ab"))
            && let None = (find_bytes(&(d_byte_trail_u), b"ab"))
        {
            true
        } else {
            false
        })
    );
    let mut p_byte_trail_u: Pike = (pike_from_parsed(&((parse_runtime_bytes("a(?!b(?u))"))?)))?;
    assert!((!(p_byte_trail_u.prog.raw_bytes) && p_byte_trail_u.prog.byte_mode));
    let mut w_byte_trail_u: PikeWork = Pike_work(&(p_byte_trail_u));
    assert!(matches!(
        find_first_bytes(&(p_byte_trail_u), &mut (w_byte_trail_u), a_ff, 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_byte_trail_u), &mut (w_byte_trail_u), b"ab", 0),
        None
    ));
    let mut d_inner_byte_retoggle: Matcher = (Matcher_compile(
        "a(?!(?-u)b(?u))",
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
        ((!(d_inner_byte_retoggle.use_pike) && !(d_inner_byte_retoggle.prog.raw_bytes))
            && !(d_inner_byte_retoggle.prog.byte_mode))
    );
    assert!(
        (if is_match_bytes(&(d_inner_byte_retoggle), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_inner_byte_retoggle), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_inner_byte_retoggle), b"ab"))
            && let None = (find_bytes(&(d_inner_byte_retoggle), b"ab"))
        {
            true
        } else {
            false
        })
    );
    let mut p_inner_byte_retoggle: Pike = (pike_unicode("a(?!(?-u)b(?u))"))?;
    assert!((!(p_inner_byte_retoggle.prog.raw_bytes) && !(p_inner_byte_retoggle.prog.byte_mode)));
    let mut w_inner_byte_retoggle: PikeWork = Pike_work(&(p_inner_byte_retoggle));
    assert!(matches!(
        find_first_bytes(
            &(p_inner_byte_retoggle),
            &mut (w_inner_byte_retoggle),
            a_ff,
            0
        ),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        find_first_bytes(
            &(p_inner_byte_retoggle),
            &mut (w_inner_byte_retoggle),
            b"ab",
            0
        ),
        None
    ));
    let mut d_nested_trail: Matcher = (Matcher_compile(
        "a(?!(?u:b(?-u)))",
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
        ((!(d_nested_trail.use_pike) && !(d_nested_trail.prog.raw_bytes))
            && !(d_nested_trail.prog.byte_mode))
    );
    assert!(
        (if !(is_match_bytes(&(d_nested_trail), a_ff))
            && let None = (find_bytes(&(d_nested_trail), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if is_match_bytes(&(d_nested_trail), b"a")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_nested_trail), b"a"))
        {
            true
        } else {
            false
        })
    );
    let mut p_nested_trail: Pike = (pike_unicode("a(?!(?u:b(?-u)))"))?;
    assert!((!(p_nested_trail.prog.raw_bytes) && !(p_nested_trail.prog.byte_mode)));
    let mut w_nested_trail: PikeWork = Pike_work(&(p_nested_trail));
    assert!(matches!(
        find_first_bytes(&(p_nested_trail), &mut (w_nested_trail), a_ff, 0),
        None
    ));
    assert!(matches!(
        find_first_bytes(&(p_nested_trail), &mut (w_nested_trail), b"a", 0),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut d_wb_nested: Matcher = (Matcher_compile(
        "\\ba(?!(?-u:b))",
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
        ((!(d_wb_nested.use_pike) && !(d_wb_nested.prog.raw_bytes))
            && !(d_wb_nested.prog.byte_mode))
    );
    assert!(
        (if is_match_bytes(&(d_wb_nested), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(d_wb_nested), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(d_wb_nested), b"ab"))
            && let None = (find_bytes(&(d_wb_nested), b"ab"))
        {
            true
        } else {
            false
        })
    );
    let mut m_pike_nested: Matcher = (Matcher_compile(
        "a+?(?!(?-u:b))",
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
        ((m_pike_nested.use_pike && !(m_pike_nested.prog.raw_bytes))
            && !(m_pike_nested.prog.byte_mode))
    );
    assert!(
        (if is_match_bytes(&(m_pike_nested), a_ff)
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(m_pike_nested), a_ff))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(m_pike_nested), b"ab"))
            && let None = (find_bytes(&(m_pike_nested), b"ab"))
        {
            true
        } else {
            false
        })
    );
    let mut m_raw_ff: Matcher = (Matcher_compile(
        "a(?!(?-u:\\xff))",
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(
        (if is_match_bytes(&(m_raw_ff), b"a\xfe")
            && let Some(Span { lo: 0, hi: 1 }) = (find_bytes(&(m_raw_ff), b"a\xfe"))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(is_match_bytes(&(m_raw_ff), b"a\xff"))
            && let None = (find_bytes(&(m_raw_ff), b"a\xff"))
        {
            true
        } else {
            false
        })
    );
    Ok(())
}
