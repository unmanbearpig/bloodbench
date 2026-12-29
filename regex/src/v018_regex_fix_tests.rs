// Ported from pkg/regex/v018_regex_fix_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/v018_regex_fix_tests.blood:6
pub fn fix_refused(mut p: &str) -> bool {
    match (|| -> Result<_, Refused> {
        Ok({
            let mut _m: Matcher = (Matcher_compile(
                &(p),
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

// pkg/regex/v018_regex_fix_tests.blood:11
pub fn fix_pcre_refused(mut p: &str) -> bool {
    match (|| -> Result<_, Refused> {
        Ok({
            let mut _m: PcreMatcher = (compile_pcre(&(p)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => true,
    }
}

// pkg/regex/v018_regex_fix_tests.blood:16
pub fn fix_pattern_refused(mut p: &str) -> bool {
    match (|| -> Result<_, Refused> {
        Ok({
            let mut _c: Compiled = (pattern_unicode(&(p)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => true,
    }
}

// pkg/regex/v018_regex_fix_tests.blood:21
pub fn fix_runtime_refused(mut p: &str) -> bool {
    match (|| -> Result<_, Refused> {
        Ok({
            let mut _m: Matcher = (Matcher_from_parsed(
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
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => true,
    }
}

// pkg/regex/v018_regex_fix_tests.blood:25
/// pcre plain dollar and Z match before one final newline, crlf pairs included
#[test]
fn test_v018_regex_fix_tests_25() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("foo$"))?;
    assert!(PcreMatcher_is_match(&(m), ("foo").as_bytes()));
    assert!(PcreMatcher_is_match(&(m), ("foo\n").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(m), ("foo\n\n").as_bytes())));
    assert!(matches!(
        PcreMatcher_find(&(m), ("xfoo\n").as_bytes()),
        Some(Span { lo: 1, hi: 4 })
    ));
    let mut z: PcreMatcher = (compile_pcre("foo\\Z"))?;
    assert!(PcreMatcher_is_match(&(z), ("foo\n").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(z), ("foo\r\n").as_bytes())));
    let mut z_crlf: PcreMatcher = (compile_pcre_with(
        "foo\\Z",
        PcreOptions {
            crlf: true,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            need_captures: true,
        },
    ))?;
    assert!(PcreMatcher_is_match(&(z_crlf), ("foo\r\n").as_bytes()));
    let mut d_crlf: PcreMatcher = (compile_pcre_with(
        "foo$",
        PcreOptions {
            crlf: true,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            need_captures: true,
        },
    ))?;
    assert!(PcreMatcher_is_match(&(d_crlf), ("foo\r\n").as_bytes()));
    assert!(pcre_only_semantics("foo$"));
    assert!(!(needs_pcre("foo$")));
    Ok(())
}

// pkg/regex/v018_regex_fix_tests.blood:46
/// pcre_only_semantics sends R recursion to the pcre compiler
#[test]
fn test_v018_regex_fix_tests_46() -> Result<(), TestError> {
    assert!(pcre_only_semantics("^(?:a(?R)b|c)$"));
    assert!(pcre_only_semantics("(?-R)"));
    assert!(!(needs_pcre("(?R)")));
    assert!(fix_pcre_refused("(?R)"));
    assert!(fix_pcre_refused("(?-R)"));
    Ok(())
}

// pkg/regex/v018_regex_fix_tests.blood:54
/// dfa budget reads one state's forks once for a five-branch pattern
#[test]
fn test_v018_regex_fix_tests_54() -> Result<(), TestError> {
    let mut parsed: Parsed =
        (parse_unicode("^(alpha.*|.*beta.*|.*-gamma(.*)|.*delta.*|epsilon-.*)"))?;
    let mut m: Matcher = (Matcher_from_parsed(
        &(parsed),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(&(m), "alpha"));
    assert!(Matcher_matches(&(m), "alpha xyz"));
    assert!(Matcher_matches(&(m), "xxbeta yy"));
    assert!(Matcher_matches(&(m), "-gamma(z)"));
    assert!(Matcher_matches(&(m), "QQdelta!"));
    assert!(Matcher_matches(&(m), "epsilon-7"));
    assert!(!(Matcher_matches(&(m), "zeta")));
    Ok(())
}

// pkg/regex/v018_regex_fix_tests.blood:66
/// huge quantifier bounds are refused instead of silently clamped
#[test]
fn test_v018_regex_fix_tests_66() -> Result<(), TestError> {
    assert!(fix_refused("a{10000000000,1000000000}"));
    assert!(fix_refused("a{1000000000}"));
    assert!(fix_pcre_refused("(?:){10000000009,1000000005}"));
    assert!(fix_pcre_refused("a{10000000000,1000000000}"));
    assert!(fix_runtime_refused("a{10000000000,1000000000}"));
    assert!(fix_runtime_refused("a{4294967296}"));
    let mut p: Parser = pat_parser("4294967295", false);
    assert!(((pat_decimal(&mut (p)))? == 4294967295));
    Ok(())
}

// pkg/regex/v018_regex_fix_tests.blood:78
/// pattern_unicode folds the surrogate block onto U+E000
#[test]
fn test_v018_regex_fix_tests_78() -> Result<(), TestError> {
    let mut any: Compiled = (pattern_unicode("\\p{Any}"))?;
    assert!((pieces(&(any), "ab") == "a|b"));
    let mut assigned: Compiled = (pattern_unicode("\\P{Cn}|\\p{Cn}"))?;
    assert!((pieces(&(assigned), "a") == "a"));
    let mut dot_all: Compiled = (pattern_unicode("(?s)."))?;
    assert!((pieces(&(dot_all), "a\n") == "a|\n"));
    assert!(fix_pattern_refused("\\p{Cs}"));
    assert!(fix_pattern_refused("\\P{Cs}"));
    assert!(fix_pattern_refused("\\p{^Cs}"));
    Ok(())
}

// pkg/regex/v018_regex_fix_tests.blood:90
/// pattern partition coalesces surrogates before the class cap
#[test]
fn test_v018_regex_fix_tests_90() -> Result<(), TestError> {
    let mut p63: String =
        "\\p{Any}0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz[01]".to_owned();
    let mut m63: Matcher = (Matcher_compile(
        &(p63),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(
        &(m63),
        "x0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0"
    ));
    let mut p64: String =
        "\\p{Any}0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz!".to_owned();
    assert!(fix_refused(&(p64)));
    let mut m64: Matcher = (Matcher_from_parsed(
        &((parse_runtime(&(p64)))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(
        &(m64),
        "x0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz!"
    ));
    Ok(())
}

// pkg/regex/v018_regex_fix_tests.blood:100
/// pcre category codes fold case while the regular dialect refuses Cs
#[test]
fn test_v018_regex_fix_tests_100() -> Result<(), TestError> {
    let mut upper: PcreMatcher = (compile_pcre("\\p{lu}+"))?;
    assert!(PcreMatcher_is_match(&(upper), ("ABC").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(upper), ("abc").as_bytes())));
    let mut cased: PcreMatcher = (compile_pcre("\\p{lc}+"))?;
    assert!(PcreMatcher_is_match(&(cased), ("AbC").as_bytes()));
    let mut amp: PcreMatcher = (compile_pcre("\\p{l&}+"))?;
    assert!(PcreMatcher_is_match(&(amp), ("aA").as_bytes()));
    let mut cs: PcreMatcher = (compile_pcre("\\p{cs}"))?;
    assert!(!(PcreMatcher_is_match(&(cs), ("a").as_bytes())));
    let mut not_cs: PcreMatcher = (compile_pcre("\\P{Cs}"))?;
    assert!(PcreMatcher_is_match(&(not_cs), ("a").as_bytes()));
    let mut underscored: PcreMatcher = (compile_pcre("\\p{l_u}"))?;
    assert!(PcreMatcher_is_match(&(underscored), ("A").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(underscored), ("a").as_bytes())));
    let mut dashed: PcreMatcher = (compile_pcre("\\p{l-u}"))?;
    assert!(PcreMatcher_is_match(&(dashed), ("A").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(dashed), ("a").as_bytes())));
    assert!(fix_pcre_refused("\\p{Uppercase_Letter}"));
    assert!(fix_pcre_refused("\\p{gc=Lu}"));
    assert!(fix_pcre_refused("\\p{Is_Lu}"));
    assert!(fix_pcre_refused("\\p{IsGreek}"));
    assert!(fix_refused("\\p{Cs}"));
    assert!(fix_refused("\\P{Cs}"));
    assert!(fix_refused("\\p{^Cs}"));
    Ok(())
}

// pkg/regex/v018_regex_fix_tests.blood:131
/// class-dependent Ahead gates converge onto one Take node
#[test]
fn test_v018_regex_fix_tests_131() -> Result<(), TestError> {
    let mut both: Matcher = (Matcher_compile(
        "(?:\\b|\\B)x",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(&(both), "x"));
    assert!(is_match(&(both), " x"));
    assert!(is_match(&(both), "ax"));
    assert!(matches!(find(&(both), "a x"), Some(Span { lo: 2, hi: 3 })));
    assert!(!(is_match(&(both), "a y")));
    Ok(())
}

// pkg/regex/v018_regex_fix_tests.blood:140
/// needs_pcre reads a bracket inside a class as flat PCRE2 does
#[test]
fn test_v018_regex_fix_tests_140() -> Result<(), TestError> {
    assert!(needs_pcre("([a[])\\1"));
    assert!(!(needs_pcre("[[a](?=b)]")));
    assert!(!(needs_pcre("[[a]{]")));
    assert!(!(needs_pcre("[[a-z]]")));
    assert!(!(needs_pcre("[a[]")));
    Ok(())
}

// pkg/regex/v018_regex_fix_tests.blood:148
/// validate_template reads braced keys exactly as expansion does
#[test]
fn test_v018_regex_fix_tests_148() -> Result<(), TestError> {
    let mut names: &[String] = &(["y".to_owned(), "a-b".to_owned()]);
    (validate_template("${y} $1", &(names), 1))?;
    assert!(match (|| -> Result<_, Refused> {
        Ok({
            (validate_template("${a-b}", &(names), 1))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => {
            true
        }
    });
    let mut why: String = match (|| -> Result<_, Refused> {
        Ok({
            (validate_template("${${1}", &(names), 1))?;
            "".to_owned()
        })
    })() {
        Ok(value) => value,
        Err(Refused { why: why, .. }) => why.to_owned(),
    };
    assert!((why).contains("unclosed"));
    Ok(())
}

// pkg/regex/v018_regex_fix_tests.blood:156
/// pcre literal range scan sees a range that ends at a dash
#[test]
fn test_v018_regex_fix_tests_156() -> Result<(), TestError> {
    assert!((pcre_literal_nl_at("[\\x09--]") == Some(5)));
    assert!((pcre_literal_cr_at("[\\x09--]") == Some(5)));
    assert!(matches!(pcre_literal_nl_at("[[a-z]--[x]]"), None));
    Ok(())
}

// pkg/regex/v018_regex_fix_tests.blood:162
/// smart case reads the resolved general category, not its spelling
#[test]
fn test_v018_regex_fix_tests_162() -> Result<(), TestError> {
    assert!(((analyze_runtime("\\p{Uppercase_Letter}"))?).has_upper_literal);
    assert!(((analyze_runtime("\\p{lu}"))?).has_upper_literal);
    assert!(((analyze_runtime("\\p{LU}"))?).has_upper_literal);
    assert!(((analyze_runtime("\\p{gc=Lu}"))?).has_upper_literal);
    assert!(((analyze_runtime("\\p{General_Category=Uppercase_Letter}"))?).has_upper_literal);
    assert!(((analyze_runtime("\\p{Is_Lu}"))?).has_upper_literal);
    assert!(((analyze_runtime("\\p{Titlecase_Letter}"))?).has_upper_literal);
    assert!(!(((analyze_runtime("(?i)\\p{Uppercase_Letter}"))?).has_upper_literal));
    assert!(!(((analyze_runtime("\\p{Lowercase_Letter}"))?).has_upper_literal));
    Ok(())
}

// pkg/regex/v018_regex_fix_tests.blood:174
/// class ranges spanning LF leave literal_newline_at unset to match rg 16.0.0
#[test]
fn test_v018_regex_fix_tests_174() -> Result<(), TestError> {
    assert!(matches!(
        ((analyze("[\\x00-\\x7f]"))?).literal_newline_at,
        None
    ));
    assert!(matches!(
        ((analyze("[\\x00-\\x1fa]"))?).literal_newline_at,
        None
    ));
    let mut lf_only = (analyze("[\\x09-\\x0b]"))?;
    assert!(
        (if let None = (lf_only.literal_newline_at)
            && let None = (lf_only.literal_cr_at)
        {
            true
        } else {
            false
        })
    );
    let mut both = (analyze("[\\x09-\\x0e]"))?;
    assert!(
        (if let None = (both.literal_newline_at)
            && let Some(5) = (both.literal_cr_at)
        {
            true
        } else {
            false
        })
    );
    let mut edge = (analyze("[\\x0a-\\x0e]"))?;
    assert!(
        (if let Some(1) = (edge.literal_newline_at)
            && let Some(5) = (edge.literal_cr_at)
        {
            true
        } else {
            false
        })
    );
    assert!(matches!(
        ((analyze("[^\\x09-\\x0b]"))?).literal_newline_at,
        None
    ));
    assert!(matches!(
        ((analyze("[\\x09-\\x0e--[\\r]]"))?).literal_cr_at,
        None
    ));
    Ok(())
}

// pkg/regex/v018_regex_fix_tests.blood:191
/// pinned Unicode tables resolve folded, long, gc=, and cased-letter general categories
#[test]
fn test_v018_regex_fix_tests_191() -> Result<(), TestError> {
    assert!((whole_wide("\\p{lu}", "A") && !(whole_wide("\\p{lu}", "a"))));
    assert!((whole_wide("\\p{gc=Lu}", "A") && !(whole_wide("\\p{gc=Lu}", "a"))));
    assert!(
        (whole_wide("\\p{General_Category=Uppercase_Letter}", "A")
            && !(whole_wide("\\p{General_Category=Uppercase_Letter}", "a")))
    );
    assert!(
        (whole_wide("\\p{Uppercase_Letter}", "A") && !(whole_wide("\\p{Uppercase_Letter}", "a")))
    );
    assert!((whole_wide("\\p{Is_Lu}", "A") && !(whole_wide("\\p{Is_Lu}", "a"))));
    assert!(
        (((whole_wide("\\p{LC}", "A") && whole_wide("\\p{LC}", "é"))
            && !(whole_wide("\\p{LC}", "東")))
            && !(whole_wide("\\p{LC}", "1")))
    );
    assert!(
        ((whole_wide("\\p{L&}", "A") && whole_wide("\\p{L&}", "a"))
            && !(whole_wide("\\p{L&}", "東")))
    );
    assert!(Matcher_matches(
        &((Matcher_compile_with_unicode(
            "\\p{lu}",
            &(ascii()),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "Z"
    ));
    assert!(
        !(Matcher_matches(
            &((Matcher_compile_with_unicode(
                "\\p{lu}",
                &(ascii()),
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "z"
        ))
    );
    let mut missing: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile_with_unicode(
                "\\p{NotACategory}",
                &(wide()),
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
    assert!(missing);
    let mut p_fold: Parser = pat_parser("\\p{lu}", false);
    p_fold.pcre_mode = true;
    assert!(((((pat_general(&mut (p_fold), "lu", &(wide())))?).ranges).len() > 0));
    assert!(((((pat_general(&mut (p_fold), "l&", &(wide())))?).ranges).len() > 0));
    assert!(((((pat_general(&mut (p_fold), "Uppercase_Letter", &(wide())))?).ranges).len() == 0));
    Ok(())
}
