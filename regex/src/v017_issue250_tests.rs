// Ported from pkg/regex/v017_issue250_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/v017_issue250_tests.blood:8
pub fn i250_rep(mut s: &str, mut n: usize) -> String {
    let mut out: String = String::with_capacity(((*s).len() * n));
    for _i in 0..n {
        (out).push_str(&(s));
    }
    out.to_owned()
}

// pkg/regex/v017_issue250_tests.blood:15
pub fn i250_compiles(mut p: &str, mut u: &Unicode) -> bool {
    match (|| -> Result<_, Refused> {
        Ok({
            let mut _m: Matcher = (Matcher_compile_with_unicode(
                &(p),
                &(*u),
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?;
            true
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: _,
            to: _,
            why: _,
        }) => false,
    }
}

// pkg/regex/v017_issue250_tests.blood:22
pub fn i250_whole(mut p: &str, mut s: &str, mut u: &Unicode) -> bool {
    let mut m: Matcher = match (|| -> Result<_, Refused> {
        Ok({
            (Matcher_compile_with_unicode(
                &(p),
                &(*u),
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: _,
            to: _,
            why: _,
        }) => return false,
    };
    Matcher_matches(&(m), &(s))
}

// pkg/regex/v017_issue250_tests.blood:30
pub fn i250_found(mut p: &str, mut s: &str, mut u: &Unicode) -> String {
    let mut m: Matcher = match (|| -> Result<_, Refused> {
        Ok({
            (Matcher_compile_with_unicode(
                &(p),
                &(*u),
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: _,
            to: _,
            why: _,
        }) => return "REFUSED".to_owned(),
    };
    span_of(find(&(m), &(s)))
}

// pkg/regex/v017_issue250_tests.blood:37
/// issue 250: a leading (?!X) reads the scalar at offset 0 instead of passing for free
#[test]
fn test_v017_issue250_tests_37() -> Result<(), TestError> {
    assert!(!(whole("(?!a)", "a")));
    assert!(!(whole("(?!a)", "ab")));
    assert!((found("(?!a)", "a") == "1-1"));
    assert!((found("(?!a)", "ab") == "1-1"));
    assert!((found("(?!a)", "ba") == "0-0"));
    assert!((found_all("(?!a)", "a") == "1-1"));
    assert!((found("^(?!a)", "a") == "none"));
    assert!((found("^(?!a)", "b") == "0-0"));
    assert!(!(matches_any("^(?!a)", "a")));
    assert!((found("(?!a)b", "ab") == "1-2"));
    assert!((found("(?!a)a", "ba") == "none"));
    assert!((found("(?!a)a", "b") == "none"));
    let mut pm: PcreMatcher = (compile_pcre("(?!a)"))?;
    let mut a: Bytes = bytes_of("a");
    assert!(matches!(
        PcreMatcher_find(&(pm), &((a).as_slice())),
        Some(Span { lo: 1, hi: 1 })
    ));
    let mut b: Bytes = bytes_of("ba");
    assert!(matches!(
        PcreMatcher_find(&(pm), &((b).as_slice())),
        Some(Span { lo: 0, hi: 0 })
    ));
    assert!((Parsed_info(&((parse("(?!a)", &(ascii())))?))).has_lookaround);
    assert!(((analyze("x(?!y)"))?).has_lookaround);
    assert!(!((Parsed_info(&((parse("a", &(ascii())))?))).has_lookaround));
    assert!(!(((analyze("ab"))?).has_lookaround));
    Ok(())
}

// pkg/regex/v017_issue250_tests.blood:67
/// issue 250: bounded repetitions up to 4096 compile and match, and the cap still refuses
#[test]
fn test_v017_issue250_tests_67() -> Result<(), TestError> {
    let mut a1024: String = i250_rep("a", 1024);
    let mut a4096: String = i250_rep("a", 4096);
    assert!(compiles("a{1,1023}"));
    assert!(compiles("a{1,1024}"));
    assert!(compiles("a{1024}"));
    assert!(compiles("a{1,4096}"));
    assert!(compiles("\\d{1,2000}"));
    assert!(compiles("(ab){1,600}"));
    assert!(whole("a{1,1024}", &(a1024)));
    assert!(whole("a{1,1024}", &(i250_rep("a", 1023))));
    assert!(!(whole("a{1024}", &(i250_rep("a", 1023)))));
    assert!(whole("a{1024}", &(a1024)));
    assert!(whole("a{1,4096}", &(a4096)));
    assert!(!(whole("a{1,4096}", &(i250_rep("a", 4097)))));
    assert!(whole("\\d{1,2000}", &(i250_rep("7", 2000))));
    assert!(whole("(ab){1,600}", &(i250_rep("ab", 600))));
    assert!((found("a{1,4096}", &(a4096)) == "0-4096"));
    assert!((found("x+a{1,1024}", "xxaa") == "0-4"));
    assert!(compiles("a{1,4097}"));
    assert!(!(compiles("a{1,4098}")));
    assert!(!(compiles("a{4097}")));
    assert!(!(compiles("(a{130}){130}")));
    Ok(())
}

// pkg/regex/v017_issue250_tests.blood:94
/// issue 250: script properties resolve against the builtin UCD even when ASCII rows are pinned
#[test]
fn test_v017_issue250_tests_94() -> Result<(), TestError> {
    assert!(i250_compiles("\\p{Greek}", &(ascii())));
    assert!(i250_whole("\\p{Greek}", "α", &(ascii())));
    assert!(!(i250_whole("\\p{Greek}", "a", &(ascii()))));
    assert!((i250_found("\\p{Greek}+", "aαβc", &(ascii())) == "1-5"));
    assert!(i250_whole("\\p{Latin}", "a", &(ascii())));
    assert!(i250_whole("\\p{Latin}", "é", &(ascii())));
    assert!(i250_whole("\\p{Han}", "東", &(ascii())));
    assert!(i250_whole("\\p{Cyrillic}", "д", &(ascii())));
    assert!(i250_whole("\\p{Script=Greek}", "α", &(ascii())));
    assert!(i250_whole("\\p{scx=Greek}", "α", &(ascii())));
    assert!(i250_whole("\\p{Alphabetic}", "α", &(ascii())));
    assert!(i250_whole("\\p{Age=6.0}", "α", &(ascii())));
    assert!(i250_whole("\\p{IsGreek}", "α", &(ascii())));
    assert!(whole_wide("\\p{Ll}", "é"));
    assert!(!(i250_compiles("\\p{NotAScript}", &(ascii()))));
    assert!((split("\\p{Greek}|[\\s\\S]", "aαb") == "a|α|b"));
    Ok(())
}

// pkg/regex/v017_issue250_tests.blood:118
pub fn i250_refusal(mut p: &str) -> Option<String> {
    match (|| -> Result<_, Refused> {
        Ok({
            let mut _m: Matcher = (Matcher_compile_with_unicode(
                &(p),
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
            None
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: _,
            to: _,
            why: why,
        }) => Some(why.to_owned()),
    }
}

// pkg/regex/v017_issue250_tests.blood:124
/// issue 250: the over-cap refusal names the real 4096 cap, not the retired 1024 one
#[test]
fn test_v017_issue250_tests_124() -> Result<(), TestError> {
    let mut why: String = (i250_refusal("a{1,4098}")).unwrap_or_else(|| "".to_owned());
    assert!(((why).contains("4096") && !((why).contains("1024"))));
    let mut why2: String = (i250_refusal("a{4097}")).unwrap_or_else(|| "".to_owned());
    assert!(((why2).contains("4096") && !((why2).contains("1024"))));
    Ok(())
}
