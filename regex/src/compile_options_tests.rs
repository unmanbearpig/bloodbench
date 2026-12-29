// Ported from pkg/regex/compile_options_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/compile_options_tests.blood:3
pub fn co_is_refused_why(mut pat: &str, mut u: &Unicode, mut want: &str) -> bool {
    match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_runtime_with_unicode(&(pat), &(*u)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { why: why, .. }) => (why == want),
    }
}

// pkg/regex/compile_options_tests.blood:12
pub fn co_parse_refused_why(mut pat: &str, mut u: &Unicode, mut want: &str) -> bool {
    match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse(&(pat), &(*u)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { why: why, .. }) => (why == want),
    }
}

// pkg/regex/compile_options_tests.blood:21
/// CompileOptions defaults: Unicode mode, ASCII POSIX classes, const-bounded DFA, and syntax forms
#[test]
fn test_compile_options_tests_21() -> Result<(), TestError> {
    let mut m_struct: Matcher = (Matcher_compile(
        "\\w+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_inferred: Matcher = (Matcher_compile(
        "\\w+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(&(m_struct), "café"));
    assert!(Matcher_matches(&(m_inferred), "café"));
    let mut m_posix: Matcher = (Matcher_compile(
        "^[[:alpha:]]+$",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(&(m_posix), "abc"));
    assert!(!(Matcher_matches(&(m_posix), "é")));
    let mut refused: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile(
                "(a|b)*a(a|b){20}",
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
    };
    assert!(refused);
    let mut opts = CompileOptions {
        ucp: true,
        unicode: true,
        word: false,
        budget: BudgetMode::ConstBounded,
        longest: false,
        dialect: Dialect::Default,
    };
    let mut m1: Matcher = (Matcher_compile("^[[:alpha:]]+$", opts))?;
    let mut m2: Matcher = (Matcher_compile("[[:digit:]]+", opts))?;
    assert!(Matcher_matches(&(m1), "é"));
    assert!(Matcher_matches(&(m2), "123"));
    Ok(())
}

// pkg/regex/compile_options_tests.blood:49
/// CompileOptions ucp and word options match via struct and trailing labeled args
#[test]
fn test_compile_options_tests_49() -> Result<(), TestError> {
    let mut m_ucp: Matcher = (Matcher_compile(
        "^[[:alpha:]]+$",
        CompileOptions {
            ucp: true,
            unicode: true,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(&(m_ucp), "café"));
    assert!(!(Matcher_matches(&(m_ucp), "123")));
    let mut m_word: Matcher = (Matcher_compile(
        "caf",
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        find(&(m_word), "caf!"),
        Some(Span { lo: 0, hi: 3 })
    ));
    assert!(matches!(find(&(m_word), "café"), None));
    assert!(matches!(find(&(m_word), "xcaf"), None));
    let mut m_word_ascii: Matcher = (Matcher_compile(
        "(?-u)caf",
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        find(&(m_word_ascii), "café"),
        Some(Span { lo: 0, hi: 3 })
    ));
    let mut m_word_struct: Matcher = (Matcher_compile(
        "caf",
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(m_word_struct), "café"), None));
    assert!(matches!(
        find(&(m_word_struct), "caf "),
        Some(Span { lo: 0, hi: 3 })
    ));
    Ok(())
}

// pkg/regex/compile_options_tests.blood:70
/// CompileOptions unicode: false byte mode and runtime budget
#[test]
fn test_compile_options_tests_70() -> Result<(), TestError> {
    let mut m_rt: Matcher = (Matcher_compile(
        "(a|b)*a(a|b){20}",
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_uses_pike(&(m_rt)));
    let mut word21: String = "abbbbbbbbbbbbbbbbbbbb".to_owned();
    assert!(is_match(&(m_rt), &(word21)));
    let mut m_rt_word: Matcher = (Matcher_compile(
        "(a|b)*a(a|b){20}",
        CompileOptions {
            word: true,
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(is_match(&(m_rt_word), &(format!(" {} ", word21))));
    assert!(!(is_match(&(m_rt_word), &(format!("x{}", word21)))));
    let mut m_bytes: Matcher = (Matcher_compile(
        "\\xff",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(is_match_bytes(&(m_bytes), b"\xff"));
    let mut m_bytes_word: Matcher = (Matcher_compile(
        "caf",
        CompileOptions {
            unicode: false,
            word: true,
            budget: BudgetMode::Runtime,
            ucp: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        find_bytes(&(m_bytes_word), b"caf\xc3\xa9"),
        Some(Span { lo: 0, hi: 3 })
    ));
    assert!(matches!(
        find_bytes(&(m_bytes_word), b"\xffcaf\xff"),
        Some(Span { lo: 1, hi: 4 })
    ));
    assert!(matches!(find_bytes(&(m_bytes_word), b"cafx"), None));
    Ok(())
}

// pkg/regex/compile_options_tests.blood:92
/// CompileOptions longest enforces POSIX leftmost-longest on PikeVM paths
#[test]
fn test_compile_options_tests_92() -> Result<(), TestError> {
    let mut parsed: Parsed = (parse_runtime("^a|^ab|zz"))?;
    let mut m_first: Matcher = (Matcher_from_parsed(
        &(parsed),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_uses_pike(&(m_first)));
    assert!(matches!(
        find(&(m_first), "ab"),
        Some(Span { lo: 0, hi: 1 })
    ));
    let mut m_long: Matcher = (Matcher_from_parsed(
        &(parsed),
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_uses_pike(&(m_long)));
    assert!(matches!(find(&(m_long), "ab"), Some(Span { lo: 0, hi: 2 })));
    let mut m_compile_long: Matcher = (Matcher_compile(
        "^a|^ab|zz",
        CompileOptions {
            budget: BudgetMode::Runtime,
            longest: true,
            unicode: true,
            ucp: false,
            word: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_uses_pike(&(m_compile_long)));
    assert!(matches!(
        find(&(m_compile_long), "ab"),
        Some(Span { lo: 0, hi: 2 })
    ));
    Ok(())
}

// pkg/regex/compile_options_tests.blood:107
/// Matcher.compile_with_unicode borrows pinned tables for plain and whole-word matching
#[test]
fn test_compile_options_tests_107() -> Result<(), TestError> {
    let mut u_ascii: Unicode = ascii();
    let mut m_a: Matcher = (Matcher_compile_with_unicode(
        "caf",
        &(u_ascii),
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_a_plain: Matcher = (Matcher_compile_with_unicode(
        "\\w+",
        &(u_ascii),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(m_a.fast);
    assert!(matches!(find(&(m_a), "café"), Some(Span { lo: 0, hi: 3 })));
    assert!(!(Matcher_matches(&(m_a_plain), "café")));
    let mut u_wide: Unicode = wide();
    let mut m_w: Matcher = (Matcher_compile_with_unicode(
        "caf",
        &(u_wide),
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(m_w), "café"), None));
    assert!(matches!(find(&(m_w), "caf!"), Some(Span { lo: 0, hi: 3 })));
    Ok(())
}

// pkg/regex/compile_options_tests.blood:122
/// Matcher.from_parsed supports default, runtime, word on builtin or ASCII trees, and refuses custom word trees
#[test]
fn test_compile_options_tests_122() -> Result<(), TestError> {
    let mut p_plain: Parsed = (parse_unicode("caf"))?;
    let mut m_def: Matcher = (Matcher_from_parsed(
        &(p_plain),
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
        find(&(m_def), "café"),
        Some(Span { lo: 0, hi: 3 })
    ));
    let mut m_word: Matcher = (Matcher_from_parsed(
        &(p_plain),
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(m_word), "café"), None));
    assert!(matches!(
        find(&(m_word), "caf!"),
        Some(Span { lo: 0, hi: 3 })
    ));
    let mut p_has_w: Parsed = (parse_unicode("\\w+"))?;
    let mut m_has_w: Matcher = (Matcher_from_parsed(
        &(p_has_w),
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        find(&(m_has_w), "café!"),
        Some(Span { lo: 0, hi: 5 })
    ));
    let mut p_ascii_mode: Parsed = (parse("(?-u)caf", &(ascii())))?;
    let mut m_ascii_mode: Matcher = (Matcher_from_parsed(
        &(p_ascii_mode),
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        find(&(m_ascii_mode), "café"),
        Some(Span { lo: 0, hi: 3 })
    ));
    let mut p_custom: Parsed = (parse("caf", &(wide())))?;
    let mut custom_refused: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_from_parsed(
                &(p_custom),
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { why: why, .. }) => {
            (why == "whole-word compilation of custom Unicode tables requires Matcher.compile_with_unicode")
        }
    };
    assert!(custom_refused);
    Ok(())
}

// pkg/regex/compile_options_tests.blood:153
/// parse_runtime_with_unicode honors caller tables, runtime budgets, inline flags, and word refusal
#[test]
fn test_compile_options_tests_153() -> Result<(), TestError> {
    let mut p_ascii: Parsed = (parse_runtime_with_unicode("\\w+", &(ascii())))?;
    assert!(!(p_ascii.builtin));
    let mut m_ascii: Matcher = (Matcher_from_parsed(
        &(p_ascii),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(&(m_ascii), "abc"));
    assert!(!(Matcher_matches(&(m_ascii), "é")));
    let mut p_wide: Parsed = (parse_runtime_with_unicode("\\w+", &(wide())))?;
    assert!(!(p_wide.builtin));
    let mut m_wide: Matcher = (Matcher_from_parsed(
        &(p_wide),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(&(m_wide), "abc"));
    assert!(Matcher_matches(&(m_wide), "café"));
    let mut over_bytes: String = "a".repeat((PAT_BYTES + 4usize));
    assert!(((over_bytes).len() > PAT_BYTES));
    assert!(co_parse_refused_why(
        &(over_bytes),
        &(ascii()),
        &(format!("a pattern may be at most {} bytes", PAT_BYTES))
    ));
    let mut p_over_bytes: Parsed = (parse_runtime_with_unicode(&(over_bytes), &(ascii())))?;
    let mut m_over_bytes: Matcher = (Matcher_from_parsed(
        &(p_over_bytes),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(&(m_over_bytes), &(over_bytes)));
    let mut over_caps: String = format!("{}ab", "()".repeat((PAT_CAPTURES + 4usize)));
    assert!(co_parse_refused_why(
        &(over_caps),
        &(ascii()),
        &(format!("a pattern may name at most {} capture groups", PAT_CAPTURES))
    ));
    let mut p_over_caps: Parsed = (parse_runtime_with_unicode(&(over_caps), &(ascii())))?;
    assert!((p_over_caps.captures == (PAT_CAPTURES + 4usize)));
    let mut over_atoms: String = pb_distinct_scalars((PAT_ATOMS + 16usize));
    assert!(co_parse_refused_why(
        &(over_atoms),
        &(wide()),
        &(format!("a pattern may name at most {} distinct atoms", PAT_ATOMS))
    ));
    let mut p_over_atoms: Parsed = (parse_runtime_with_unicode(&(over_atoms), &(wide())))?;
    assert!(((p_over_atoms.sets).len() == (PAT_ATOMS + 16usize)));
    assert!(co_is_refused_why(
        &("a".repeat((PAT_RUNTIME_BYTES + 1usize))),
        &(ascii()),
        &(format!("a pattern may be at most {} bytes", PAT_RUNTIME_BYTES))
    ));
    assert!(co_is_refused_why(
        &("()".repeat((PAT_RUNTIME_CAPTURES + 1usize))),
        &(ascii()),
        &(format!(
            "a pattern may name at most {} capture groups",
            PAT_RUNTIME_CAPTURES
        ))
    ));
    assert!(co_is_refused_why(
        &(pb_distinct_scalars((PAT_RUNTIME_ATOMS + 1usize))),
        &(wide()),
        &(format!(
            "a pattern may name at most {} distinct atoms",
            PAT_RUNTIME_ATOMS
        ))
    ));
    assert!(co_is_refused_why(
        "([a-z])\\1",
        &(ascii()),
        "an unknown escape"
    ));
    let mut p_x: Parsed = (parse_runtime_with_unicode("(?x) a b # comment\n c", &(ascii())))?;
    let mut m_x: Matcher = (Matcher_from_parsed(
        &(p_x),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(&(m_x), "abc"));
    assert!(!(Matcher_matches(&(m_x), "a b")));
    let mut p_nu: Parsed = (parse_runtime_with_unicode("(?-u)\\w+", &(wide())))?;
    let mut m_nu: Matcher = (Matcher_from_parsed(
        &(p_nu),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(&(m_nu), "abc"));
    assert!(!(Matcher_matches(&(m_nu), "é")));
    let mut p_nu_caf: Parsed = (parse_runtime_with_unicode("(?-u)caf", &(wide())))?;
    let mut m_nu_caf: Matcher = (Matcher_from_parsed(
        &(p_nu_caf),
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(
        find(&(m_nu_caf), "café"),
        Some(Span { lo: 0, hi: 3 })
    ));
    let mut p_u: Parsed = (parse_runtime_with_unicode("(?-u)(?u)\\w+", &(wide())))?;
    let mut m_u: Matcher = (Matcher_from_parsed(
        &(p_u),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(&(m_u), "é"));
    let mut p_custom_w: Parsed = (parse_runtime_with_unicode("caf", &(wide())))?;
    let mut custom_word_refused: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_from_parsed(
                &(p_custom_w),
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { why: why, .. }) => {
            (why == "whole-word compilation of custom Unicode tables requires Matcher.compile_with_unicode")
        }
    };
    assert!(custom_word_refused);
    Ok(())
}
