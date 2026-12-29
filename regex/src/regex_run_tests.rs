// Ported from pkg/regex/regex_run_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/regex_run_tests.blood:3
/// a counted byte run crosses SIMD blocks but never a broken byte
#[test]
fn test_regex_run_tests_3() -> Result<(), TestError> {
    let mut m = (Matcher_from_parsed(
        &((parse_runtime("a{1000}"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut block = i250_rep("a", 1000);
    let mut d = Vec::<u8>::new();
    (d).extend_from_slice((&(block)[0..999]).as_bytes());
    (d).push(0xff);
    (d).extend_from_slice((block).as_bytes());
    (d).extend_from_slice((block).as_bytes());
    (d).push(0x80);
    assert!(Matcher_matches(&(m), &(block)));
    assert!(!(Matcher_matches(&(m), &(&(block)[0..999]))));
    assert!(!(Matcher_matches(&(m), &(format!("{}{}", block, block)))));
    assert!(matches!(
        find_bytes(&(m), &((d).as_slice())),
        Some(Span { lo: 1000, hi: 2000 })
    ));
    let mut hits = find_all_bytes_raw(&(m), &((d).as_slice()));
    assert!(((hits).len() == 2));
    assert!((span_of(Some((hits)[1])) == "2000-3000"));
    assert!(((pike_find_all_bytes_raw(&(m), &((d).as_slice()))).len() == 2));
    assert!(matches!(
        find_at(&(m), &(format!("{}{}", block, block)), 1001),
        None
    ));
    Ok(())
}

// pkg/regex/regex_run_tests.blood:23
/// a repeated literal can overlap a failed unit and captures the last whole unit
#[test]
fn test_regex_run_tests_23() -> Result<(), TestError> {
    let mut p = (parse_runtime("(?P<all>(?P<unit>aba){16,20})"))?;
    let mut m = (Matcher_from_parsed(
        &(p),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut hay = format!("ab{}ab", i250_rep("aba", 18));
    assert!((span_of(find(&(m), &(hay))) == "2-56"));
    let mut caps = Matcher_captures_all(&(m), &(hay));
    assert!(((caps).len() == 1));
    assert!(matches!(Captures_named(&((caps)[0]), "all"), Some((2, 56))));
    assert!(matches!(
        Captures_named(&((caps)[0]), "unit"),
        Some((53, 56))
    ));
    let mut vm = (pike_from_parsed(&(p)))?;
    let mut w = Pike_work(&(vm));
    let mut raw = captures_all_bytes(&(vm), &mut (w), (hay).as_bytes());
    assert!(matches!(
        Captures_named(&((raw)[0]), "unit"),
        Some((53, 56))
    ));
    assert!(matches!(
        find_first_bytes(&(vm), &mut (w), (hay).as_bytes(), 3),
        Some(Span { lo: 5, hi: 56 })
    ));
    let mut lazy = (Matcher_compile(
        "(ab){16,100}?",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut many = i250_rep("ab", 100);
    assert!(Matcher_matches(&(lazy), &(many)));
    assert!((span_of(find(&(lazy), &(many))) == "0-32"));
    assert!(!(Matcher_matches(&(lazy), &(format!("{}!ab", many)))));
    let mut partial = (Matcher_compile(
        "(éx){16,}",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((span_of(find(&(partial), &(format!("{}é", i250_rep("éx", 18))))) == "0-54"));
    Ok(())
}

// pkg/regex/regex_run_tests.blood:46
/// class runs count scalars, and retain UTF-8 byte offsets and case-fold twins
#[test]
fn test_regex_run_tests_46() -> Result<(), TestError> {
    let mut letters = i250_rep("a", 200);
    let mut m = (Matcher_compile(
        "[a-z]{200,203}",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut h = format!("{}!{}abcde", (&(letters)[0..199]), letters);
    assert!((span_of(find(&(m), &(h))) == "200-403"));
    assert!(!(Matcher_matches(&(m), &(h))));
    let mut greek = (Matcher_compile(
        "(\\p{Greek}){16,18}",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut g = i250_rep("α", 17);
    assert!(Matcher_matches(&(greek), &(g)));
    assert!(!(Matcher_matches(&(greek), &(i250_rep("α", 19)))));
    assert!((span_of(find_at(&(greek), &(g), 1)) == "2-34"));
    assert!(matches!(
        Captures_group(
            &((Matcher_captures_all(&(greek), &(format!("!{}", g))))[0]),
            1
        ),
        Some((33, 35))
    ));
    let mut folded = (Matcher_compile(
        "(?i)(k){20}",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut mixed = format!("{}KK", i250_rep("Kk", 9));
    assert!(Matcher_matches(&(folded), &(mixed)));
    assert!(matches!(
        Captures_group(&((Matcher_captures_all(&(folded), &(mixed)))[0]), 1),
        Some((21, 24))
    ));
    let mut word = (Matcher_compile(
        "(\\w){16,}",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut value = format!("{}é𝟟", i250_rep("a", 14));
    assert!(Matcher_matches(&(word), &(value)));
    assert!(matches!(
        Captures_group(&((Matcher_captures_all(&(word), &(value)))[0]), 1),
        Some((16, 20))
    ));
    assert!(!(is_match_bytes(&(word), b"aaaaaaaaaaaaaaa\xffaaaaa")));
    Ok(())
}

// pkg/regex/regex_run_tests.blood:69
/// a long sequence of optionals reserves its mandatory suffix without backtracking
#[test]
fn test_regex_run_tests_69() -> Result<(), TestError> {
    let mut all = i250_rep("a", 4096);
    let mut p = format!("{}{}", i250_rep("a?", 4096), all);
    let mut m = (Matcher_from_parsed(
        &((parse_runtime(&(p)))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(&(m), &(all)));
    assert!(!(Matcher_matches(&(m), &(&(all)[1..4096]))));
    assert!((span_of(find(&(m), &(format!("{}!{}", (&(all)[1..4096]), all)))) == "4096-8192"));
    let mut chain = (Matcher_from_parsed(
        &((parse_runtime("((a?){4096})a{4096}"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut few = Matcher_captures_all(&(chain), &(format!("!aa{}", all)));
    assert!(matches!(Captures_group(&((few)[0]), 1), Some((1, 3))));
    assert!(matches!(Captures_group(&((few)[0]), 2), Some((3, 3))));
    let mut full = Matcher_captures_all(&(chain), &(format!("{}{}", all, all)));
    assert!(matches!(
        Captures_group(&((full)[0]), 2),
        Some((4095, 4096))
    ));
    assert!(
        !(Matcher_matches(
            &((Matcher_compile(
                "(aa)?a{64}",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            &(i250_rep("a", 65))
        ))
    );
    Ok(())
}

// pkg/regex/regex_run_tests.blood:86
/// an overflowing unanchored table keeps later starts and respects mandatory byte filters
#[test]
fn test_regex_run_tests_86() -> Result<(), TestError> {
    let mut block = i250_rep("a", 1000);
    let mut text = format!("{}x{}", block, block);
    for pat in ([
        "a{1000}b".to_owned(),
        "[a-z]{1000}b".to_owned(),
        "a{999}ab".to_owned(),
        "(aa){500}b".to_owned(),
    ])
    .iter()
    .cloned()
    {
        let mut m = (Matcher_from_parsed(
            &((parse_runtime(&(pat)))?),
            CompileOptions {
                budget: BudgetMode::Runtime,
                unicode: true,
                ucp: false,
                word: false,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        assert!(!(is_match(&(m), &(text))));
        let mut hit = format!("{}b", text);
        assert!((span_of(find(&(m), &(hit))) == "1001-2002"));
        assert!((Matcher_next_candidate(&(m), (hit).as_bytes(), 1001, 2002) < 2002));
        assert!((span_of(Some((pike_find_all_bytes(&(m), (hit).as_bytes()))[0])) == "1001-2002"));
    }
    let mut m = (Matcher_from_parsed(
        &((parse_runtime("[a-z]{200}(A|AB)"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut h = format!("{}AB", i250_rep("a", 201));
    assert!((span_of(find(&(m), &(h))) == "1-203"));
    assert!((span_of(Some((pike_find_all_bytes(&(m), (h).as_bytes()))[0])) == "1-202"));
    assert!(matches!(
        Captures_group(&((Matcher_captures_all(&(m), &(h)))[0]), 1),
        Some((201, 202))
    ));
    Ok(())
}

// pkg/regex/regex_run_tests.blood:104
/// a nullable plus cannot erase the last consuming capture at the same byte
#[test]
fn test_regex_run_tests_104() -> Result<(), TestError> {
    for pat in ([
        "(a*)+".to_owned(),
        "(a*){1,}".to_owned(),
        "((a)*)+".to_owned(),
        "(a*)+b".to_owned(),
        "(?-u:([^b]*)+)b".to_owned(),
    ])
    .iter()
    .cloned()
    {
        let mut m = (Matcher_compile(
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
        assert!(matches!(
            Captures_group(&((Matcher_captures_all(&(m), "aab"))[0]), 1),
            Some((0, 2))
        ));
    }
    let mut raw = (Matcher_compile(
        "([^b]*)+b",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        Captures_group(&((pike_captures_all_bytes(&(raw), b"a\xffb"))[0]), 1),
        Some((0, 2))
    ));
    let mut twice = (Matcher_compile(
        "(a*){2,}",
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
        Captures_group(&((Matcher_captures_all(&(twice), "aa"))[0]), 1),
        Some((2, 2))
    ));
    let mut opt = (Matcher_compile(
        "(a?)+b",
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
        Captures_group(&((Matcher_captures_all(&(opt), "ab"))[0]), 1),
        Some((0, 1))
    ));
    assert!(matches!(
        Captures_group(&((Matcher_captures_all(&(opt), "b"))[0]), 1),
        Some((0, 0))
    ));
    Ok(())
}

// pkg/regex/regex_run_tests.blood:118
/// a large alphabet falls back without changing scalar boundaries or capture priority
#[test]
fn test_regex_run_tests_118() -> Result<(), TestError> {
    let mut abc = "0123456789_ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz".to_owned();
    let mut p = (parse_runtime(&(format!("({})|(é)", abc))))?;
    let mut m = (Matcher_from_parsed(
        &(p),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut hay = format!("é{}", abc);
    assert!(Matcher_matches(&(m), &(abc)));
    assert!(matches!(
        Captures_group(&((Matcher_captures_all(&(m), &(hay)))[1]), 1),
        Some((2, 65))
    ));
    let mut vm = (pike_from_parsed(&(p)))?;
    let mut w = Pike_work(&(vm));
    assert!(matches!(
        find_first_bytes(&(vm), &mut (w), (hay).as_bytes(), 1),
        Some(Span { lo: 2, hi: 65 })
    ));
    let mut opt = (Matcher_from_parsed(
        &((parse_runtime(&(format!("({})?", abc))))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((find_all(&(opt), "é")).len() == 2));
    assert!(((find_all_bytes_raw(&(opt), ("é").as_bytes())).len() == 3));
    assert!((span_of(find_at(&(opt), "é", 1)) == "2-2"));
    Ok(())
}

// pkg/regex/regex_run_tests.blood:134
/// R keeps CRLF together for scoped line anchors, dot, and raw byte searches
#[test]
fn test_regex_run_tests_134() -> Result<(), TestError> {
    assert!((found_all("(?mR)^a$", "a\r\na\rb\na") == "0-1,3-4,7-8"));
    assert!(
        !(is_match(
            &((Matcher_compile(
                "(?mR)^\\n",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "\r\n"
        ))
    );
    assert!(
        !(is_match(
            &((Matcher_compile(
                "(?mR)\\r$",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "\r\n"
        ))
    );
    assert!(
        !(Matcher_matches(
            &((Matcher_compile(
                "(?R).",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "\r"
        ))
    );
    assert!(Matcher_matches(
        &((Matcher_compile(
            "(?Rs).",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "\r"
    ));
    assert!(Matcher_matches(
        &((Matcher_compile(
            "(?R:.).",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "a\r"
    ));
    let mut raw = (Matcher_compile(
        "(?mR)^[^x\\r\\n]$",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((span_of(find_bytes(&(raw), b"x\r\n\xff\r\n")) == "3-4"));
    Ok(())
}

// pkg/regex/regex_run_tests.blood:145
/// capture names use Unicode syntax and braced replacement references
#[test]
fn test_regex_run_tests_145() -> Result<(), TestError> {
    let mut m = (Matcher_compile(
        "(?P<値.年[2]>a+)(?<x①>b)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut cs = Matcher_captures_all(&(m), "aaab");
    assert!(matches!(
        Captures_named(&((cs)[0]), "値.年[2]"),
        Some((0, 3))
    ));
    let mut fmt = "${x①}:${値.年[2]}".to_owned();
    assert!(template_needs_captures(&(fmt)));
    (validate_template(&(fmt), &(Matcher_capture_names(&(m))), 2))?;
    assert!(((utf8(&(expand_template(&(fmt), ("aaab").as_bytes(), &((cs)[0])))))? == "b:aaa"));
    for bad in ([
        "(?P<.x>a)".to_owned(),
        "(?<1x>a)".to_owned(),
        "(?<x😀>a)".to_owned(),
        "(?<値>a)(?<値>b)".to_owned(),
    ])
    .iter()
    .cloned()
    {
        assert!((parse_runtime(&(bad))).is_err());
    }
    Ok(())
}

// pkg/regex/regex_run_tests.blood:158
/// bound whitespace, duplicate flags, class endpoints and stacked quantifier limits
#[test]
fn test_regex_run_tests_158() -> Result<(), TestError> {
    assert!(Matcher_matches(
        &((Matcher_compile(
            "a{ 2 , 3 }",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "aaa"
    ));
    assert!(Matcher_matches(
        &((Matcher_compile(
            "a{\u{a0}2 }",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "aa"
    ));
    assert!(Matcher_matches(
        &((Matcher_compile(
            "(?x)a{1 2}",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        &(i250_rep("a", 12))
    ));
    assert!(Matcher_matches(
        &((Matcher_compile(
            "(?x)a{2, }",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "aaa"
    ));
    assert!(Matcher_matches(
        &((Matcher_compile(
            "[\\w-]",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "-"
    ));
    assert!(Matcher_matches(
        &((Matcher_compile(
            "[\\w--\\d]",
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
    ));
    for bad in ([
        "a{2, }".to_owned(),
        "(?ii)a".to_owned(),
        "(?i-i)a".to_owned(),
        "(?uu:a)".to_owned(),
        "[\\w-z]".to_owned(),
        "[\\pL-z]".to_owned(),
    ])
    .iter()
    .cloned()
    {
        assert!((parse_runtime(&(bad))).is_err());
    }
    let mut deep = i250_rep("*", 126);
    assert!((parse_runtime(&(format!("(a{}){}", deep, deep)))).is_err());
    assert!((parse_runtime(&(format!("a{}", i250_rep("*", 5000))))).is_err());
    Ok(())
}

// pkg/regex/regex_run_tests.blood:173
/// a raw-byte class counts high bytes separately even inside UTF-8
#[test]
fn test_regex_run_tests_173() -> Result<(), TestError> {
    let mut m = (Matcher_compile(
        "([\\x80-\\xff]){16,17}",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut eight = i250_rep("é", 8);
    assert!(Matcher_matches(&(m), &(eight)));
    let mut two = format!("{}{}", eight, eight);
    let mut hits = find_all_bytes(&(m), (two).as_bytes());
    assert!((((hits).len() == 1) && (span_of(Some((hits)[0])) == "0-17")));
    assert!(matches!(
        Captures_group(&((Matcher_captures_all(&(m), &(two)))[0]), 1),
        Some((16, 17))
    ));
    let mut dot = (Matcher_compile(
        "(?s)(.){16}",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut raw = b"\x80\x81\x82\x83\x84\x85\x86\x87\x88\x89\n\x8b\x8c\x8d\x8e\xff";
    assert!(matches!(
        Captures_group(&((pike_captures_all_bytes(&(dot), raw))[0]), 1),
        Some((15, 16))
    ));
    let mut nested = (Matcher_from_parsed(
        &((parse_runtime("((a{64}){16}){4}"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut cs = Matcher_captures_all(&(nested), &(i250_rep("a", 4096)));
    assert!(matches!(Captures_group(&((cs)[0]), 1), Some((3072, 4096))));
    assert!(matches!(Captures_group(&((cs)[0]), 2), Some((4032, 4096))));
    Ok(())
}

// pkg/regex/regex_run_tests.blood:190
/// runtime extended mode skips Unicode space and comments between class, property and hex tokens
#[test]
fn test_regex_run_tests_190() -> Result<(), TestError> {
    assert!(Matcher_matches(
        &((Matcher_from_parsed(
            &((parse_runtime("(?x)[ a - c && [^ b ] ]+"))?),
            CompileOptions {
                budget: BudgetMode::Runtime,
                unicode: true,
                ucp: false,
                word: false,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "ac"
    ));
    assert!(
        !(Matcher_matches(
            &((Matcher_from_parsed(
                &((parse_runtime("(?x)[ a b ]+"))?),
                CompileOptions {
                    budget: BudgetMode::Runtime,
                    unicode: true,
                    ucp: false,
                    word: false,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            " a "
        ))
    );
    assert!(Matcher_matches(
        &((Matcher_from_parsed(
            &((parse_runtime("(?x)[ a # b\n c ]+\\ \\#"))?),
            CompileOptions {
                budget: BudgetMode::Runtime,
                unicode: true,
                ucp: false,
                word: false,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "ac #"
    ));
    assert!(Matcher_matches(
        &((Matcher_from_parsed(
            &((parse_runtime("(?x)[ \\w - ]"))?),
            CompileOptions {
                budget: BudgetMode::Runtime,
                unicode: true,
                ucp: false,
                word: false,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "-"
    ));
    assert!(Matcher_matches(
        &((Matcher_from_parsed(
            &((parse_runtime("(?x)\\p {Gr# comment\neek}\\x 6 1\\U { 1 F600 }"))?),
            CompileOptions {
                budget: BudgetMode::Runtime,
                unicode: true,
                ucp: false,
                word: false,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "Ωa😀"
    ));
    assert!(Matcher_matches(
        &((Matcher_from_parsed(
            &((parse_runtime("(?x:a\u{a0}b) c"))?),
            CompileOptions {
                budget: BudgetMode::Runtime,
                unicode: true,
                ucp: false,
                word: false,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "ab c"
    ));
    assert!(matches!(
        ((analyze_runtime("(?x)[a\nb]"))?).literal_newline_at,
        None
    ));
    for bad in ([
        "(?x)[ \\d - a ]".to_owned(),
        "(?x)\\x { }".to_owned(),
        "(?x)[ ]".to_owned(),
        "\\U{D800}".to_owned(),
    ])
    .iter()
    .cloned()
    {
        assert!((parse_runtime(&(bad))).is_err());
    }
    Ok(())
}

// pkg/regex/regex_run_tests.blood:203
pub fn required_at(mut h: &[u8], mut at: usize, mut a: ReqByte) -> bool {
    if ((at < a.min_before) || (((h).len() - at) <= a.min_after)) {
        return false;
    };
    if (a.min_before > 0) && !(ByteMask_allows(a.prev, (h)[(at - 1)])) {
        return false;
    };
    if (a.min_after > 0) && !(ByteMask_allows(a.next, (h)[(at + 1)])) {
        return false;
    };
    ((if a.fold { ((h)[at] | 32) } else { (h)[at] }) == a.b)
}

// pkg/regex/regex_run_tests.blood:211
pub fn admits_match(mut pf: Prefilter, mut h: &[u8]) -> bool {
    match pf {
        Prefilter::None => return true,
        Prefilter::Byte {
            anchor: anchor,
            has_after: has_after,
            after_b: after_b,
            after_fold: after_fold,
            after_gap: after_gap,
        } => {
            for at in 0..(h).len() {
                if !(required_at(h, at, anchor)) {
                    continue;
                };
                if !(has_after) {
                    return true;
                };
                for i in (at + after_gap)..(h).len() {
                    if ((if after_fold { ((h)[i] | 32) } else { (h)[i] }) == after_b) {
                        return true;
                    };
                }
            }
        }
        Prefilter::Pair {
            first: first,
            b2: b2,
            fold2: fold2,
            gap: gap,
            min_after2: min_after2,
            prev2: prev2,
            next2: next2,
        } => {
            let mut second = ReqByte {
                b: b2,
                fold: fold2,
                min_before: (first.min_before + gap),
                min_after: min_after2,
                prev: prev2,
                next: next2,
            };
            for at in 0..(h).len() {
                if ((at + gap) < (h).len())
                    && required_at(h, at, first)
                    && required_at(h, (at + gap), second)
                {
                    return true;
                };
            }
        }
    };
    false
}

// pkg/regex/regex_run_tests.blood:235
/// required bytes, gaps and neighbor masks admit every known complete match
#[test]
fn test_regex_run_tests_235() -> Result<(), TestError> {
    let mut run = i250_rep("a", 1000);
    let mut pad = i250_rep("-", 255);
    let mut cases: Vec<(String, String)> = vec![
        ("a{1000}b".to_owned(), format!("{}b", run)),
        ("[a-z]{1000}X".to_owned(), format!("{}X", run)),
        ("(ab){100}Z".to_owned(), format!("{}Z", i250_rep("ab", 100))),
        (
            "(?i)(?:ab){100}z".to_owned(),
            format!("{}Z", i250_rep("aB", 100)),
        ),
        ("(aa){16,90}z".to_owned(), format!("{}z", (&(run)[0..64]))),
        (
            "q(?:[ab]c){90}!".to_owned(),
            format!("q{}!", i250_rep("bc", 90)),
        ),
        (
            "q(?:[ab]c){16,}!".to_owned(),
            format!("q{}!", i250_rep("ac", 35)),
        ),
        ("(?s:.{65})Z".to_owned(), format!("{}Z", i250_rep("\n", 65))),
        ("[a-z]+e[a-z]+".to_owned(), format!("{}eb", run)),
        ("[a-z]+o[a-z]+".to_owned(), format!("{}ob", run)),
        ("\\w+@\\w+".to_owned(), "文@字".to_owned()),
        ("\\w{100}X".to_owned(), format!("{}X", i250_rep("é", 100))),
        ("[a-z]+Z".to_owned(), "xyzZ".to_owned()),
        ("q.*@".to_owned(), "qαα@".to_owned()),
        ("q.{1,7}Z".to_owned(), "qαZ".to_owned()),
        ("(?i)k[^0-9]+X".to_owned(), "Kaax".to_owned()),
        ("(?i:foo)\\d+!".to_owned(), "FoO99!".to_owned()),
        (
            "(one|two|three)[a-z]{1000}".to_owned(),
            format!("two{}", run),
        ),
        (
            "[a-z]{180}(A|AB)".to_owned(),
            format!("{}AB", (&(run)[0..180])),
        ),
        (
            "(?:ab|cd){64}X!".to_owned(),
            format!("{}X!", i250_rep("cd", 64)),
        ),
    ];
    for (pat, word) in (cases).iter().cloned() {
        let mut m = (Matcher_from_parsed(
            &((parse_runtime(&(pat)))?),
            CompileOptions {
                budget: BudgetMode::Runtime,
                unicode: true,
                ucp: false,
                word: false,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        assert!(Matcher_matches(&(m), &(word)));
        assert!(admits_match(m.prefilter, (word).as_bytes()));
        let mut h = format!("{}{}{}", pad, word, pad);
        assert!(
            (Matcher_next_candidate(
                &(m),
                (h).as_bytes(),
                (pad).len(),
                ((pad).len() + (word).len())
            ) < ((pad).len() + (word).len()))
        );
        assert!((span_of(find(&(m), &(h))) == format!("255-{}", (255 + (word).len()))));
    }
    Ok(())
}

// pkg/regex/regex_run_tests.blood:260
/// a live loop at the entry outranks new starts and keeps the winning group zero
#[test]
fn test_regex_run_tests_260() -> Result<(), TestError> {
    let mut vm = (pike_from_parsed(&((parse_runtime("[ab]*(a)([ab]{13})"))?)))?;
    let mut work = Pike_work(&(vm));
    let mut prefix = i250_rep("b", 8192);
    let mut tail = i250_rep("a", 14);
    let mut h = format!("!{}{}!{}", prefix, tail, tail);
    let mut cs = captures_all_bytes(&(vm), &mut (work), (h).as_bytes());
    assert!(((cs).len() == 2));
    assert!(matches!(Captures_group(&((cs)[0]), 0), Some((1, 8207))));
    assert!(matches!(Captures_group(&((cs)[0]), 1), Some((8193, 8194))));
    assert!(matches!(Captures_group(&((cs)[1]), 0), Some((8208, 8222))));
    assert!(matches!(Captures_group(&((cs)[1]), 2), Some((8209, 8222))));
    assert!((span_of(find_first_bytes(&(vm), &mut (work), (h).as_bytes(), 8000)) == "8000-8207"));
    let mut raw = (pike_from_parsed(&((parse_runtime_bytes("[^!]*(a)(b+|$)"))?)))?;
    let mut w = Pike_work(&(raw));
    let mut hits = captures_all_bytes(&(raw), &mut (w), b"!b\xffaabbb!a");
    assert!(((hits).len() == 2));
    assert!(matches!(Captures_group(&((hits)[0]), 0), Some((1, 8))));
    assert!(matches!(Captures_group(&((hits)[0]), 1), Some((4, 5))));
    assert!(matches!(Captures_group(&((hits)[1]), 0), Some((9, 10))));
    assert!(matches!(Captures_group(&((hits)[1]), 2), Some((10, 10))));
    Ok(())
}
