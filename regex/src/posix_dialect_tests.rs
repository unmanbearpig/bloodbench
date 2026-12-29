// Ported from pkg/regex/posix_dialect_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/posix_dialect_tests.blood:3
pub fn posix_refused(mut pattern: &str, mut dialect: Dialect) -> bool {
    match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile(
                &(pattern),
                CompileOptions {
                    dialect: dialect,
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                },
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => true,
    }
}

// pkg/regex/posix_dialect_tests.blood:12
/// Dialect enum derives Copy, Eq, Show and Default leaves syntax unchanged
#[test]
fn test_posix_dialect_tests_12() -> Result<(), TestError> {
    let mut d_def: Dialect = Dialect::Default;
    let mut d_bre: Dialect = Dialect::PosixBre;
    let mut d_ere: Dialect = Dialect::PosixEre;
    let mut d_copy: Dialect = d_bre;
    assert!((d_bre == d_copy));
    assert!((((d_def != d_bre) && (d_def != d_ere)) && (d_bre != d_ere)));
    assert!(
        ((((format!("{}", d_def)).len() > 0) && ((format!("{}", d_bre)).len() > 0))
            && ((format!("{}", d_ere)).len() > 0))
    );
    let mut options: CompileOptions = CompileOptions {
        unicode: true,
        ucp: false,
        word: false,
        budget: BudgetMode::ConstBounded,
        longest: false,
        dialect: Dialect::Default,
    };
    assert!((options.dialect == Dialect::Default));
    let mut m_digit: Matcher = (Matcher_compile(
        "\\d+",
        CompileOptions {
            dialect: Dialect::Default,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(m_digit), "42") && !(Matcher_matches(&(m_digit), "d"))));
    let mut m_nc: Matcher = (Matcher_compile(
        "(?:ab)",
        CompileOptions {
            dialect: Dialect::Default,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(m_nc), "ab") && ((Matcher_capture_names(&(m_nc))).len() == 0)));
    let mut m_lazy: Matcher = (Matcher_compile(
        "a+?",
        CompileOptions {
            dialect: Dialect::Default,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(matches!(
        find(&(m_lazy), "aaa"),
        Some(Span { lo: 0, hi: 1 })
    ));
    Ok(())
}

// pkg/regex/posix_dialect_tests.blood:32
/// PosixBre treats ERE punctuation as literal and escapes groups and bounds
#[test]
fn test_posix_dialect_tests_32() -> Result<(), TestError> {
    let mut lit: Matcher = (Matcher_compile(
        "a+b?c|d(e){1,2}",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(Matcher_matches(&(lit), "a+b?c|d(e){1,2}"));
    assert!(!(Matcher_matches(&(lit), "aaabc")));
    assert!(!(Matcher_matches(&(lit), "a+b?c")));
    assert!(!(Matcher_matches(&(lit), "de")));
    let mut grp: Matcher = (Matcher_compile(
        "\\(ab\\)\\(cd\\)",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    let Some(caps) = (Matcher_captures(&(grp), "xxabcdyy")) else {
        assert!(false);
        return Ok(());
    };
    assert!(matches!(Captures_text(&(caps),"xxabcdyy",0),Some(ref value) if value=="abcd"));
    assert!(matches!(Captures_text(&(caps),"xxabcdyy",1),Some(ref value) if value=="ab"));
    assert!(matches!(Captures_text(&(caps),"xxabcdyy",2),Some(ref value) if value=="cd"));
    let mut nested: Matcher = (Matcher_compile(
        "\\(\\(a\\)\\)",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    let Some(ncaps) = (Matcher_captures(&(nested), "a")) else {
        assert!(false);
        return Ok(());
    };
    assert!(matches!(
        Captures_get(&(ncaps), 1),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        Captures_get(&(ncaps), 2),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut qcolon: Matcher = (Matcher_compile(
        "\\(?:a\\)",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(Matcher_matches(&(qcolon), "?:a"));
    assert!(!(Matcher_matches(&(qcolon), "a")));
    let Some(qcaps) = (Matcher_captures(&(qcolon), "?:a")) else {
        assert!(false);
        return Ok(());
    };
    assert!(matches!(Captures_text(&(qcaps),"?:a",1),Some(ref value) if value=="?:a"));
    let mut b_exact: Matcher = (Matcher_compile(
        "a\\{2\\}",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(
        ((!(Matcher_matches(&(b_exact), "a")) && Matcher_matches(&(b_exact), "aa"))
            && !(Matcher_matches(&(b_exact), "aaa")))
    );
    let mut b_min: Matcher = (Matcher_compile(
        "a\\{2,\\}",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(
        ((!(Matcher_matches(&(b_min), "a")) && Matcher_matches(&(b_min), "aa"))
            && Matcher_matches(&(b_min), "aaaa"))
    );
    let mut b_range: Matcher = (Matcher_compile(
        "a\\{1,3\\}",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(
        (((!(Matcher_matches(&(b_range), "")) && Matcher_matches(&(b_range), "a"))
            && Matcher_matches(&(b_range), "aaa"))
            && !(Matcher_matches(&(b_range), "aaaa")))
    );
    let mut b_zero: Matcher = (Matcher_compile(
        "a\\{0\\}b",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(b_zero), "b") && !(Matcher_matches(&(b_zero), "ab"))));
    let mut b_grp: Matcher = (Matcher_compile(
        "\\(ab\\)\\{2\\}",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(b_grp), "abab") && !(Matcher_matches(&(b_grp), "ab"))));
    let mut esc: Matcher = (Matcher_compile(
        "\\.\\[\\\\\\*\\^\\$",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(Matcher_matches(&(esc), ".[\\*^$"));
    assert!(!(Matcher_matches(&(esc), "x[\\*^$")));
    let mut no_gnu: Matcher = (Matcher_compile(
        "a\\+b\\?c\\|d",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(Matcher_matches(&(no_gnu), "a+b?c|d"));
    assert!(!(Matcher_matches(&(no_gnu), "aab")));
    Ok(())
}

// pkg/regex/posix_dialect_tests.blood:83
/// PosixBre context-sensitive anchors and star plus syntax errors
#[test]
fn test_posix_dialect_tests_83() -> Result<(), TestError> {
    let mut lead_star: Matcher = (Matcher_compile(
        "*a",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(
        ((Matcher_matches(&(lead_star), "*a") && !(Matcher_matches(&(lead_star), "aa")))
            && !(Matcher_matches(&(lead_star), "a")))
    );
    let mut caret_star: Matcher = (Matcher_compile(
        "^*a",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(matches!(
        find(&(caret_star), "*ab"),
        Some(Span { lo: 0, hi: 2 })
    ));
    assert!(matches!(find(&(caret_star), "x*a"), None));
    assert!(matches!(find(&(caret_star), "a"), None));
    let mut dbl_star: Matcher = (Matcher_compile(
        "**a",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(
        ((Matcher_matches(&(dbl_star), "a") && Matcher_matches(&(dbl_star), "*a"))
            && Matcher_matches(&(dbl_star), "***a"))
    );
    let mut caret_dbl_star: Matcher = (Matcher_compile(
        "^**a",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(caret_dbl_star), "a") && Matcher_matches(&(caret_dbl_star), "**a")));
    let mut grp_star: Matcher = (Matcher_compile(
        "\\(*a\\)",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(grp_star), "*a") && !(Matcher_matches(&(grp_star), "aa"))));
    let mut rep_a: Matcher = (Matcher_compile(
        "a*",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(rep_a), "") && Matcher_matches(&(rep_a), "aaa")));
    let mut anc: Matcher = (Matcher_compile(
        "^a$",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(((is_match(&(anc), "a") && !(is_match(&(anc), "ba"))) && !(is_match(&(anc), "ab"))));
    let mut mid_caret: Matcher = (Matcher_compile(
        "a^b",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(mid_caret), "a^b") && !(Matcher_matches(&(mid_caret), "ab"))));
    let mut dbl_caret: Matcher = (Matcher_compile(
        "^^a",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(matches!(
        find(&(dbl_caret), "^a"),
        Some(Span { lo: 0, hi: 2 })
    ));
    assert!(matches!(find(&(dbl_caret), "x^a"), None));
    let mut pat_mid_dol: String = "a$b".to_owned();
    assert!((pat_mid_dol.len() == 3));
    let mut mid_dol: Matcher = (Matcher_compile(
        &(pat_mid_dol),
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(mid_dol), "a$b") && !(Matcher_matches(&(mid_dol), "ab"))));
    let mut pat_dol_star: String = "$*".to_owned();
    assert!((pat_dol_star.len() == 2));
    let mut dol_star: Matcher = (Matcher_compile(
        &(pat_dol_star),
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(dol_star), "") && Matcher_matches(&(dol_star), "$$$")));
    let mut grp_anc: Matcher = (Matcher_compile(
        "\\(^a$\\)",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(
        ((is_match(&(grp_anc), "a") && !(is_match(&(grp_anc), "ba")))
            && !(is_match(&(grp_anc), "ab")))
    );
    assert!(posix_refused("\\(a\\)\\1", Dialect::PosixBre));
    assert!(posix_refused("\\9", Dialect::PosixBre));
    assert!(posix_refused("\\(a", Dialect::PosixBre));
    assert!(posix_refused("a\\)", Dialect::PosixBre));
    assert!(posix_refused("a\\}", Dialect::PosixBre));
    assert!(posix_refused("\\{1\\}", Dialect::PosixBre));
    assert!(posix_refused("^\\{1\\}", Dialect::PosixBre));
    assert!(posix_refused("a\\{3,1\\}", Dialect::PosixBre));
    assert!(posix_refused("a\\{abc\\}", Dialect::PosixBre));
    assert!(posix_refused("a\\{\\}", Dialect::PosixBre));
    assert!(posix_refused("a\\{,2\\}", Dialect::PosixBre));
    assert!(posix_refused("a\\{1", Dialect::PosixBre));
    assert!(posix_refused("a\\{1}", Dialect::PosixBre));
    assert!(posix_refused("a\\{1, 2\\}", Dialect::PosixBre));
    assert!(posix_refused("a**", Dialect::PosixBre));
    assert!(posix_refused("a*\\{2\\}", Dialect::PosixBre));
    assert!(posix_refused("a\\{2\\}*", Dialect::PosixBre));
    assert!(posix_refused("abc\\", Dialect::PosixBre));
    Ok(())
}

// pkg/regex/posix_dialect_tests.blood:150
/// PosixEre grammar, strict anchors, escapes, longest mode, and errors
#[test]
fn test_posix_dialect_tests_150() -> Result<(), TestError> {
    let mut m_ops: Matcher = (Matcher_compile(
        "(ab|cd)+e?f{2}g{1,2}h{2,}",
        CompileOptions {
            dialect: Dialect::PosixEre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(Matcher_matches(&(m_ops), "abcdffgghh"));
    assert!((Matcher_matches(&(m_ops), "abefgghhh") == false));
    assert!(Matcher_matches(&(m_ops), "abeffghhh"));
    let mut mid_caret: Matcher = (Matcher_compile(
        "a^b",
        CompileOptions {
            dialect: Dialect::PosixEre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((!(is_match(&(mid_caret), "a^b")) && !(is_match(&(mid_caret), "ab"))));
    let mut pat_mid_dol: String = "a$b".to_owned();
    let mut mid_dol: Matcher = (Matcher_compile(
        &(pat_mid_dol),
        CompileOptions {
            dialect: Dialect::PosixEre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((!(is_match(&(mid_dol), "a$b")) && !(is_match(&(mid_dol), "ab"))));
    let mut esc: Matcher = (Matcher_compile(
        "\\+\\?\\|\\(\\)\\{",
        CompileOptions {
            dialect: Dialect::PosixEre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(Matcher_matches(&(esc), "+?|(){"));
    let mut m_d: Matcher = (Matcher_compile(
        "\\d",
        CompileOptions {
            dialect: Dialect::PosixEre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((!(is_match(&(m_d), "5")) && Matcher_matches(&(m_d), "d")));
    let mut m_w: Matcher = (Matcher_compile(
        "\\w\\s",
        CompileOptions {
            dialect: Dialect::PosixEre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((!(is_match(&(m_w), "a ")) && Matcher_matches(&(m_w), "ws")));
    let mut unmatched_r: Matcher = (Matcher_compile(
        "a)",
        CompileOptions {
            dialect: Dialect::PosixEre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(Matcher_matches(&(unmatched_r), "a)"));
    let mut bare_rb: Matcher = (Matcher_compile(
        "a}",
        CompileOptions {
            dialect: Dialect::PosixEre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(Matcher_matches(&(bare_rb), "a}"));
    let mut m_long: Matcher = (Matcher_compile(
        "a|ab",
        CompileOptions {
            dialect: Dialect::PosixEre,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
        },
    ))?;
    assert!(matches!(find(&(m_long), "ab"), Some(Span { lo: 0, hi: 2 })));
    let mut m_pike_first: Matcher = (Matcher_compile(
        "^a|^ab|zz",
        CompileOptions {
            dialect: Dialect::PosixEre,
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
        },
    ))?;
    assert!(matches!(
        find(&(m_pike_first), "ab"),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut m_pike_long: Matcher = (Matcher_compile(
        "^a|^ab|zz",
        CompileOptions {
            dialect: Dialect::PosixEre,
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
        },
    ))?;
    assert!(matches!(
        find(&(m_pike_long), "ab"),
        Some(Span { lo: 0, hi: 2 })
    ));
    let mut m_u: Matcher = (Matcher_compile_with_unicode(
        "[[:alpha:]]+",
        &(ascii()),
        CompileOptions {
            dialect: Dialect::PosixEre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(m_u), "abc") && !(Matcher_matches(&(m_u), "é"))));
    let mut m_ucp: Matcher = (Matcher_compile(
        "^[[:alpha:]]+$",
        CompileOptions {
            dialect: Dialect::PosixEre,
            ucp: true,
            unicode: true,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(Matcher_matches(&(m_ucp), "café"));
    let mut m_word: Matcher = (Matcher_compile(
        "cat|dog",
        CompileOptions {
            dialect: Dialect::PosixEre,
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(matches!(find(&(m_word), "catalog"), None));
    assert!(matches!(
        find(&(m_word), "the cat!"),
        Some(Span { lo: 4, hi: 7 })
    ));
    assert!(posix_refused("(?:a)", Dialect::PosixEre));
    assert!(posix_refused("(?i)a", Dialect::PosixEre));
    assert!(posix_refused("(?=a)", Dialect::PosixEre));
    assert!(posix_refused("a*?", Dialect::PosixEre));
    assert!(posix_refused("a+?", Dialect::PosixEre));
    assert!(posix_refused("a??", Dialect::PosixEre));
    assert!(posix_refused("a{1,2}?", Dialect::PosixEre));
    assert!(posix_refused("a++", Dialect::PosixEre));
    assert!(posix_refused("a**", Dialect::PosixEre));
    assert!(posix_refused("a{1}{2}", Dialect::PosixEre));
    assert!(posix_refused("*", Dialect::PosixEre));
    assert!(posix_refused("+", Dialect::PosixEre));
    assert!(posix_refused("?", Dialect::PosixEre));
    assert!(posix_refused("{1}", Dialect::PosixEre));
    assert!(posix_refused("a|*", Dialect::PosixEre));
    assert!(posix_refused("^*", Dialect::PosixEre));
    assert!(posix_refused("(a", Dialect::PosixEre));
    assert!(posix_refused("a{3,1}", Dialect::PosixEre));
    assert!(posix_refused("a{}", Dialect::PosixEre));
    assert!(posix_refused("a{,2}", Dialect::PosixEre));
    assert!(posix_refused("a{1, 2}", Dialect::PosixEre));
    assert!(posix_refused("a{1", Dialect::PosixEre));
    assert!(posix_refused("(a)\\1", Dialect::PosixEre));
    assert!(posix_refused("abc\\", Dialect::PosixEre));
    Ok(())
}

// pkg/regex/posix_dialect_tests.blood:221
/// POSIX bracket expressions in both BRE and ERE
#[test]
fn test_posix_dialect_tests_221() -> Result<(), TestError> {
    let mut dialects: &[Dialect] = &([Dialect::PosixBre, Dialect::PosixEre]);
    for i in 0..(dialects).len() {
        let mut d: Dialect = (dialects)[i];
        let mut bs_d: Matcher = (Matcher_compile(
            "[\\d]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!(
            ((Matcher_matches(&(bs_d), "\\") && Matcher_matches(&(bs_d), "d"))
                && !(Matcher_matches(&(bs_d), "5")))
        );
        let mut bs_rb: Matcher = (Matcher_compile(
            "[\\]]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!((Matcher_matches(&(bs_rb), "\\]") && !(Matcher_matches(&(bs_rb), "]"))));
        let mut lead_rb: Matcher = (Matcher_compile(
            "[]a]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!(
            ((Matcher_matches(&(lead_rb), "]") && Matcher_matches(&(lead_rb), "a"))
                && !(Matcher_matches(&(lead_rb), "b")))
        );
        let mut neg_rb: Matcher = (Matcher_compile(
            "[^]a]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!(
            ((!(Matcher_matches(&(neg_rb), "]")) && !(Matcher_matches(&(neg_rb), "a")))
                && Matcher_matches(&(neg_rb), "b"))
        );
        let mut dash_l: Matcher = (Matcher_compile(
            "[-a]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!(
            ((Matcher_matches(&(dash_l), "-") && Matcher_matches(&(dash_l), "a"))
                && !(Matcher_matches(&(dash_l), "b")))
        );
        let mut dash_r: Matcher = (Matcher_compile(
            "[a-]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!(
            ((Matcher_matches(&(dash_r), "-") && Matcher_matches(&(dash_r), "a"))
                && !(Matcher_matches(&(dash_r), "b")))
        );
        let mut dash_range: Matcher = (Matcher_compile(
            "[--0]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!(
            ((Matcher_matches(&(dash_range), "-") && Matcher_matches(&(dash_range), "."))
                && Matcher_matches(&(dash_range), "0"))
        );
        let mut no_nest: Matcher = (Matcher_compile(
            "[[a]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!(
            ((Matcher_matches(&(no_nest), "[") && Matcher_matches(&(no_nest), "a"))
                && !(Matcher_matches(&(no_nest), "]")))
        );
        let mut no_and: Matcher = (Matcher_compile(
            "[a&&b]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!(
            ((Matcher_matches(&(no_and), "a") && Matcher_matches(&(no_and), "&"))
                && Matcher_matches(&(no_and), "b"))
        );
        assert!(posix_refused("[a--b]", d));
        let mut dig: Matcher = (Matcher_compile(
            "[[:digit:]]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!((Matcher_matches(&(dig), "7") && !(Matcher_matches(&(dig), "a"))));
        let mut alp: Matcher = (Matcher_compile(
            "[[:alpha:]]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!((Matcher_matches(&(alp), "Z") && !(Matcher_matches(&(alp), "7"))));
        let mut xdig: Matcher = (Matcher_compile(
            "[[:xdigit:]]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!(
            ((Matcher_matches(&(xdig), "f") && Matcher_matches(&(xdig), "A"))
                && !(Matcher_matches(&(xdig), "g")))
        );
        let mut aln: Matcher = (Matcher_compile(
            "[[:alnum:]]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!(
            ((Matcher_matches(&(aln), "a") && Matcher_matches(&(aln), "9"))
                && !(Matcher_matches(&(aln), "_")))
        );
        let mut sp: Matcher = (Matcher_compile(
            "[[:space:]]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!(
            ((Matcher_matches(&(sp), " ") && Matcher_matches(&(sp), "\t"))
                && Matcher_matches(&(sp), "\n"))
        );
        let mut blk: Matcher = (Matcher_compile(
            "[[:blank:]]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!(
            ((Matcher_matches(&(blk), " ") && Matcher_matches(&(blk), "\t"))
                && !(Matcher_matches(&(blk), "\n")))
        );
        let mut low: Matcher = (Matcher_compile(
            "[[:lower:]]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!((Matcher_matches(&(low), "z") && !(Matcher_matches(&(low), "Z"))));
        let mut upp: Matcher = (Matcher_compile(
            "[[:upper:]]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!((Matcher_matches(&(upp), "A") && !(Matcher_matches(&(upp), "a"))));
        let mut pun: Matcher = (Matcher_compile(
            "[[:punct:]]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!((Matcher_matches(&(pun), "!") && !(Matcher_matches(&(pun), "a"))));
        let mut prt: Matcher = (Matcher_compile(
            "[[:print:]]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!((Matcher_matches(&(prt), " ") && !(Matcher_matches(&(prt), "\t"))));
        let mut grp: Matcher = (Matcher_compile(
            "[[:graph:]]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!((Matcher_matches(&(grp), "!") && !(Matcher_matches(&(grp), " "))));
        let mut ctl: Matcher = (Matcher_compile(
            "[[:cntrl:]]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!((Matcher_matches(&(ctl), "\t") && !(Matcher_matches(&(ctl), " "))));
        let mut cls_dash: Matcher = (Matcher_compile(
            "[[:digit:]-]",
            CompileOptions {
                dialect: d,
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
            },
        ))?;
        assert!(
            ((Matcher_matches(&(cls_dash), "3") && Matcher_matches(&(cls_dash), "-"))
                && !(Matcher_matches(&(cls_dash), "a")))
        );
        assert!(posix_refused("[[:digit:]-z]", d));
        assert!(posix_refused("[a-[:digit:]]", d));
        assert!(posix_refused("[abc", d));
        assert!(posix_refused("[]", d));
        assert!(posix_refused("[^]", d));
        assert!(posix_refused("[[:alpha]", d));
        assert!(posix_refused("[[:bogus:]]", d));
        assert!(posix_refused("[[:^digit:]]", d));
        assert!(posix_refused("[[.ch.]]", d));
        assert!(posix_refused("[[=a=]]", d));
        assert!(posix_refused("[[.ch.]a]", d));
        assert!(posix_refused("[[=a=]b]", d));
        assert!(posix_refused("[z-a]", d));
    }
    Ok(())
}

// pkg/regex/posix_dialect_tests.blood:302
/// POSIX dialects preserve source spans, byte mode, and extra edge cases
#[test]
fn test_posix_dialect_tests_302() -> Result<(), TestError> {
    let mut bad_ere: (usize, usize) = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile(
                "a*?",
                CompileOptions {
                    dialect: Dialect::PosixEre,
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                },
            ))?;
            (99, 99)
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from, to: to, ..
        }) => (from, to),
    };
    assert!(((bad_ere.0 == 2) && (bad_ere.1 == 3)));
    let mut bad_br: (usize, usize) = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile(
                "\\(a\\)\\1",
                CompileOptions {
                    dialect: Dialect::PosixBre,
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                },
            ))?;
            (99, 99)
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from, to: to, ..
        }) => (from, to),
    };
    assert!(((bad_br.0 == 5) && (bad_br.1 == 7)));
    let mut bad_col: (usize, usize) = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile(
                "[[.ch.]]",
                CompileOptions {
                    dialect: Dialect::PosixEre,
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                },
            ))?;
            (99, 99)
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from, to: to, ..
        }) => (from, to),
    };
    assert!(((bad_col.0 == 1) && (bad_col.1 == 7)));
    let mut emp: Matcher = (Matcher_compile(
        "",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(Matcher_matches(&(emp), ""));
    let mut emp_anc: Matcher = (Matcher_compile(
        "^$",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(emp_anc), "") && !(Matcher_matches(&(emp_anc), "a"))));
    let mut pat_dd: String = "a$$".to_owned();
    assert!((pat_dd.len() == 3));
    let mut m_dd: Matcher = (Matcher_compile(
        &(pat_dd),
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(m_dd), "a$") && !(Matcher_matches(&(m_dd), "a$x"))));
    let mut m_nd: Matcher = (Matcher_compile(
        "\\d\\n",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(m_nd), "dn") && !(Matcher_matches(&(m_nd), "5\n"))));
    let mut m_utf: Matcher = (Matcher_compile(
        "\\é",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!(Matcher_matches(&(m_utf), "é"));
    let mut m_alt_emp: Matcher = (Matcher_compile(
        "a|",
        CompileOptions {
            dialect: Dialect::PosixEre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(m_alt_emp), "a") && Matcher_matches(&(m_alt_emp), "")));
    let mut m_neg_b: Matcher = (Matcher_compile(
        "[^a]",
        CompileOptions {
            dialect: Dialect::PosixEre,
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
        },
    ))?;
    assert!(is_match_bytes(&(m_neg_b), b"\xff"));
    assert!(!(is_match_bytes(&(m_neg_b), b"a")));
    let mut m_asc_b: Matcher = (Matcher_compile(
        "[[:alpha:]]",
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: false,
            ucp: true,
            budget: BudgetMode::Runtime,
            word: false,
            longest: false,
        },
    ))?;
    assert!(is_match_bytes(&(m_asc_b), b"a"));
    assert!(!(is_match_bytes(&(m_asc_b), b"\xc3\xa9")));
    let mut parsed_def: Parsed = (parse_unicode("\\d+"))?;
    let mut m_fp: Matcher = (Matcher_from_parsed(
        &(parsed_def),
        CompileOptions {
            dialect: Dialect::PosixBre,
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
        },
    ))?;
    assert!((Matcher_matches(&(m_fp), "123") && !(Matcher_matches(&(m_fp), "d"))));
    let mut deep_ere: String =
        "((((((((((((((((((((((((((((((((a))))))))))))))))))))))))))))))))".to_owned();
    assert!(posix_refused(&(deep_ere), Dialect::PosixEre));
    let mut deep_bre: String = "".to_owned();
    for _i in 0..32 {
        (deep_bre).push_str("\\(");
    }
    (deep_bre).push_str("a");
    for _i in 0..32 {
        (deep_bre).push_str("\\)");
    }
    assert!(posix_refused(&(deep_bre), Dialect::PosixBre));
    let mut many_bre: String = "".to_owned();
    for _i in 0..65 {
        (many_bre).push_str("\\(a\\)");
    }
    let mut bad_cap: (usize, usize) = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile(
                &(many_bre),
                CompileOptions {
                    dialect: Dialect::PosixBre,
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                },
            ))?;
            (0, 0)
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from, to: to, ..
        }) => (from, to),
    };
    assert!(((bad_cap.0 == 320) && (bad_cap.1 == 322)));
    Ok(())
}
