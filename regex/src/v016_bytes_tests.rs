// Ported from pkg/regex/v016_bytes_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/v016_bytes_tests.blood:7
pub fn v016_raw(mut xs: &[u8]) -> Bytes {
    let mut b: Bytes = Vec::<u8>::with_capacity((xs.len() + 1));
    for i in 0..xs.len() {
        (b).push((xs)[i]);
    }
    b.clone()
}

// pkg/regex/v016_bytes_tests.blood:14
pub fn v016_bytes_matcher(mut text: &str) -> Option<Matcher> {
    match (|| -> Result<_, Refused> {
        Ok({
            Some(
                (Matcher_compile(
                    &(text),
                    CompileOptions {
                        unicode: false,
                        budget: BudgetMode::Runtime,
                        ucp: false,
                        word: false,
                        longest: false,
                        dialect: Dialect::Default,
                    },
                ))?,
            )
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: _,
            to: _,
            why: _,
        }) => None,
    }
}

// pkg/regex/v016_bytes_tests.blood:21
pub fn v016_uni_matcher(mut text: &str) -> Option<Matcher> {
    match (|| -> Result<_, Refused> {
        Ok({
            Some(
                (Matcher_from_parsed(
                    &((parse_runtime(&(text)))?),
                    CompileOptions {
                        budget: BudgetMode::Runtime,
                        unicode: true,
                        ucp: false,
                        word: false,
                        longest: false,
                        dialect: Dialect::Default,
                    },
                ))?,
            )
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: _,
            to: _,
            why: _,
        }) => None,
    }
}

// pkg/regex/v016_bytes_tests.blood:28
pub fn v016_spans(mut spans: &Vec<Span>) -> String {
    let mut out: String = "".to_owned();
    for i in 0..(*spans).len() {
        let mut sp: Span = (*spans)[i];
        if (i > 0) {
            (out).push_str(",");
        };
        (out).push_str(&(format!("{}-{}", sp.lo, sp.hi)));
    }
    out.to_owned()
}

// pkg/regex/v016_bytes_tests.blood:39
pub fn v016_byte_spans(mut text: &str, mut xs: &[u8]) -> String {
    match v016_bytes_matcher(&(text)) {
        Some(m) => {
            let mut d: Bytes = v016_raw(xs);
            v016_spans(&(find_all_bytes(&(m), &((d).as_slice()))))
        }
        None => "REFUSED".to_owned(),
    }
}

// pkg/regex/v016_bytes_tests.blood:50
pub fn v016_uni_spans(mut text: &str, mut xs: &[u8]) -> String {
    match v016_uni_matcher(&(text)) {
        Some(m) => {
            let mut d: Bytes = v016_raw(xs);
            v016_spans(&(find_all_bytes(&(m), &((d).as_slice()))))
        }
        None => "REFUSED".to_owned(),
    }
}

// pkg/regex/v016_bytes_tests.blood:61
pub fn v016_bytes_whole(mut text: &str, mut s: &str) -> bool {
    match v016_bytes_matcher(&(text)) {
        Some(m) => Matcher_matches(&(m), &(s)),
        None => false,
    }
}

// pkg/regex/v016_bytes_tests.blood:68
/// v0.1.6 bytes: a whole-string match refuses ill-formed UTF-8 in Unicode mode and accepts raw bytes in byte mode
#[test]
fn test_v016_bytes_tests_68() -> Result<(), TestError> {
    let mut dot: Matcher = (Matcher_compile(
        ".",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut negated: Matcher = (Matcher_compile(
        "[^a]",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut empty: Matcher = (Matcher_compile(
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
    let mut byte_dot: Matcher = (Matcher_compile(
        ".",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(!(matches_bytes(&(dot), b"a\x80")));
    assert!(!(matches_bytes(&(dot), b"\xc0\xaf")));
    assert!(!(matches_bytes(&(dot), b"\xff")));
    assert!(!(matches_bytes(&(dot), b"\xf0")));
    assert!(!(matches_bytes(&(negated), b"\xff")));
    assert!(!(matches_bytes(&(empty), b"\x80")));
    assert!(matches_bytes(&(byte_dot), b"\xff"));
    assert!(Matcher_matches(&(dot), "é"));
    assert!(Matcher_matches(&(negated), "é"));
    assert!(Matcher_matches(&(empty), ""));
    Ok(())
}

// pkg/regex/v016_bytes_tests.blood:89
/// next_candidate keeps matches whose required byte sits at or past `to`
#[test]
fn test_v016_bytes_tests_89() -> Result<(), TestError> {
    let mut pair_byte: Matcher = (Matcher_compile(
        "ab",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_next_candidate(&(pair_byte), b"xxab", 0, 3) == 2));
    let mut newline: Matcher = (Matcher_compile(
        "a\nb",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_next_candidate(&(newline), b"a\nb", 0, 1) == 0));
    let mut date: Matcher = (Matcher_compile(
        "[0-9]{4}-[0-9]{2}-[0-9]{2}",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_next_candidate(&(date), b"xx2024-05-03", 0, 8) == 6));
    let mut simd_date: Bytes = Vec::<u8>::new();
    (simd_date).extend_from_slice(("2024-05-03").as_bytes());
    for _i in 0..70 {
        (simd_date).push(b'x');
    }
    assert!((Matcher_next_candidate(&(date), &((simd_date).as_slice()), 0, 8) == 4));
    assert!((Matcher_next_candidate(&(date), &((simd_date).as_slice()), 0, 3) == 2));
    let mut tail_date: Bytes = Vec::<u8>::new();
    for _i in 0..70 {
        (tail_date).push(b'x');
    }
    (tail_date).extend_from_slice(("2024-05-03").as_bytes());
    assert!((Matcher_next_candidate(&(date), &((tail_date).as_slice()), 0, 76) == 74));
    assert!((Matcher_next_candidate(&(date), &((tail_date).as_slice()), 0, 72) == 71));
    let mut mail: Matcher = (Matcher_compile(
        "\\w+@\\w+\\.\\w+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_next_candidate(&(mail), b"a@b.co", 0, 1) == 0));
    assert!((Matcher_next_candidate(&(mail), b"x\ny\na@b.co", 0, 5) == 4));
    assert!((Matcher_next_candidate(&(mail), b"zzzz", 0, 2) == 2));
    let mut folded: Matcher = (Matcher_compile(
        "(?i)\\w+z\\w+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_next_candidate(&(folded), b"abZcd", 0, 2) == 1));
    assert!((Matcher_next_candidate(&(folded), b"abZcd", 0, 5) == 2));
    Ok(())
}

// pkg/regex/v016_bytes_tests.blood:123
/// v0.1.6 bytes: dot and negated classes step single bytes under --no-unicode
#[test]
fn test_v016_bytes_tests_123() -> Result<(), TestError> {
    let mut e_acute: &[u8] = b"\xc3\xa9";
    assert!((v016_uni_spans(".", e_acute) == "0-2"));
    assert!((v016_byte_spans(".", e_acute) == "0-1,1-2"));
    assert!((v016_uni_spans("[^a]", e_acute) == "0-2"));
    assert!((v016_byte_spans("[^a]", e_acute) == "0-1,1-2"));
    let mut raw_ff: &[u8] = b"\xff";
    let mut mb: Matcher = (Matcher_compile(
        ".",
        CompileOptions {
            unicode: false,
            budget: BudgetMode::Runtime,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut mu: Matcher = (Matcher_from_parsed(
        &((parse_runtime("."))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut ff_bytes: Bytes = v016_raw(raw_ff);
    assert!(is_match_bytes(&(mb), &((ff_bytes).as_slice())));
    assert!(!(is_match_bytes(&(mu), &((ff_bytes).as_slice()))));
    assert!(Matcher_matches(&(mu), "é"));
    assert!(!(Matcher_matches(&(mb), "é")));
    assert!(v016_bytes_whole("..", "é"));
    Ok(())
}

// pkg/regex/v016_bytes_tests.blood:143
/// v0.1.6 bytes: an escape above \\x7F names the raw byte under --no-unicode
#[test]
fn test_v016_bytes_tests_143() -> Result<(), TestError> {
    assert!((v016_uni_spans("\\xff", b"\xc3\xbf") == "0-2"));
    assert!((v016_uni_spans("\\xff", b"\xff") == ""));
    assert!((v016_byte_spans("\\xff", b"\xff") == "0-1"));
    assert!((v016_byte_spans("\\xff", b"\xc3\xbf") == ""));
    Ok(())
}

// pkg/regex/v016_bytes_tests.blood:151
/// v0.1.6 bytes: \\w is ASCII until (?u), scoped or group-wide
#[test]
fn test_v016_bytes_tests_151() -> Result<(), TestError> {
    let mut cafe: &[u8] = b"caf\xc3\xa9";
    assert!((v016_byte_spans("\\w+", cafe) == "0-3"));
    assert!((v016_byte_spans("(?u)\\w+", cafe) == "0-5"));
    assert!((v016_byte_spans("(?u:\\w+)", cafe) == "0-5"));
    assert!((v016_uni_spans("\\w+", cafe) == "0-5"));
    assert!((v016_uni_spans("(?-u:.)", b"\xc3\xa9") == "0-1,1-2"));
    assert!((v016_uni_spans("(?u:.)", b"\xc3\xa9") == "0-2"));
    Ok(())
}

// pkg/regex/v016_bytes_tests.blood:162
/// v0.1.6 bytes: Unicode properties are refused in byte mode, NUL spans are tracked
#[test]
fn test_v016_bytes_tests_162() -> Result<(), TestError> {
    assert!(matches!(v016_bytes_matcher("\\p{L}"), None));
    assert!(matches!(v016_bytes_matcher("(?u)\\p{L}"), Some(_)));
    assert!(matches!(((analyze("a\\x00b"))?).literal_nul_at, Some(1)));
    assert!(matches!(((analyze("\\x00"))?).literal_nul_at, Some(0)));
    assert!(matches!(((analyze("[\\x00]"))?).literal_nul_at, Some(1)));
    assert!(matches!(((analyze("[a\\x00]"))?).literal_nul_at, None));
    assert!(matches!(((analyze("[\\x00-\\x01]"))?).literal_nul_at, None));
    assert!(matches!(((analyze("[^\\x00]"))?).literal_nul_at, None));
    assert!(matches!(((analyze("\\n"))?).literal_nul_at, None));
    Ok(())
}
