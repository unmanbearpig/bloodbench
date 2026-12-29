// Ported from pkg/regex/v015_regex_parity_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/v015_regex_parity_tests.blood:8
pub fn v015_mat(mut pattern: &str) -> Option<Matcher> {
    match (|| -> Result<_, Refused> {
        Ok({
            Some(
                (Matcher_from_parsed(
                    &((parse_runtime(&(pattern)))?),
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

// pkg/regex/v015_regex_parity_tests.blood:15
pub fn v015_whole(mut pattern: &str, mut s: &str) -> bool {
    match v015_mat(&(pattern)) {
        Some(m) => Matcher_matches(&(m), &(s)),
        None => false,
    }
}

// pkg/regex/v015_regex_parity_tests.blood:20
pub fn v015_any(mut pattern: &str, mut s: &str) -> bool {
    match v015_mat(&(pattern)) {
        Some(m) => is_match(&(m), &(s)),
        None => false,
    }
}

// pkg/regex/v015_regex_parity_tests.blood:25
pub fn v015_bytes(mut s: &str) -> Bytes {
    let mut b: Bytes = Vec::<u8>::with_capacity(((*s).len() + 1));
    (b).extend_from_slice((s).as_bytes());
    b.clone()
}

// pkg/regex/v015_regex_parity_tests.blood:32
pub fn v015_word_mat(mut pattern: &str) -> Option<Matcher> {
    match (|| -> Result<_, Refused> {
        Ok({
            Some(
                (Matcher_compile(
                    &(pattern),
                    CompileOptions {
                        word: true,
                        budget: BudgetMode::Runtime,
                        unicode: true,
                        ucp: false,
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

// pkg/regex/v015_regex_parity_tests.blood:39
pub fn v015_raw(mut tag: &str, mut b: u8) -> Bytes {
    let mut out: Bytes = Vec::<u8>::with_capacity(((*tag).len() + 2));
    (out).extend_from_slice((tag).as_bytes());
    (out).push(b);
    out.clone()
}

// pkg/regex/v015_regex_parity_tests.blood:47
pub fn v015_raw_pre(mut b: u8, mut tag: &str) -> Bytes {
    let mut out: Bytes = Vec::<u8>::with_capacity(((*tag).len() + 2));
    (out).push(b);
    (out).extend_from_slice((tag).as_bytes());
    out.clone()
}

// pkg/regex/v015_regex_parity_tests.blood:55
pub fn v015_first_raw(mut pattern: &str, mut d: &[u8]) -> String {
    match v015_mat(&(pattern)) {
        Some(m) => match find_bytes(&(m), d) {
            Some(sp) => {
                format!("{}-{}", sp.lo, sp.hi)
            }
            None => "none".to_owned(),
        },
        None => "refused".to_owned(),
    }
}

// pkg/regex/v015_regex_parity_tests.blood:66
pub fn v015_word_all_raw(mut pattern: &str, mut d: &[u8]) -> String {
    match v015_word_mat(&(pattern)) {
        Some(m) => {
            let mut spans: Vec<Span> = find_all_bytes(&(m), d);
            let mut out: String = "".to_owned();
            for k in 0..(spans).len() {
                if (k > 0) {
                    (out).push((44u8) as char);
                };
                let mut sp: Span = (spans)[k];
                (out).push_str(&(format!("{}-{}", sp.lo, sp.hi)));
            }
            out.to_owned()
        }
        None => "refused".to_owned(),
    }
}

// pkg/regex/v015_regex_parity_tests.blood:83
pub fn v015_word_first_raw(mut pattern: &str, mut d: &[u8]) -> String {
    match v015_word_mat(&(pattern)) {
        Some(m) => match find_bytes(&(m), d) {
            Some(sp) => {
                format!("{}-{}", sp.lo, sp.hi)
            }
            None => "none".to_owned(),
        },
        None => "refused".to_owned(),
    }
}

// pkg/regex/v015_regex_parity_tests.blood:95
pub fn v015_class_alts() -> String {
    let mut out: String = "".to_owned();
    let mut bases: [u8; 3] = [48u8, 65u8, 97u8];
    let mut spans: [u8; 3] = [10u8, 26u8, 26u8];
    let mut first: bool = true;
    for g in 0..3 {
        let mut k: u8 = 0;
        while (k < (spans)[g]) {
            if !(first) {
                (out).push((124u8) as char);
            };
            let mut c: u8 = ((bases)[g] + k);
            if (c < 128u8) {
                (out).push((c) as char);
            } else {
                (out).push_str(&(std_text_from_scalar((c as u32))));
            };
            first = false;
            k = (k + 1u8);
        }
    }
    let mut extras: [u8; 3] = [95u8, 33u8, 45u8];
    for g in 0..3 {
        (out).push((124u8) as char);
        let mut e: u8 = (extras)[g];
        if (e < 128u8) {
            (out).push((e) as char);
        } else {
            (out).push_str(&(std_text_from_scalar((e as u32))));
        };
    }
    (out).push((124u8) as char);
    (out).push_str(
        &(v015_arms(
            &([
                "ab".to_owned(),
                "cd".to_owned(),
                "ef".to_owned(),
                "gh".to_owned(),
                "ij".to_owned(),
            ]),
            5,
        )),
    );
    out.to_owned()
}

// pkg/regex/v015_regex_parity_tests.blood:121
pub fn v015_first(mut pattern: &str, mut s: &str) -> String {
    match v015_mat(&(pattern)) {
        Some(m) => {
            let mut data: Bytes = v015_bytes(&(s));
            match find_bytes(&(m), &((data).as_slice())) {
                Some(sp) => {
                    format!("{}-{}", sp.lo, sp.hi)
                }
                None => "none".to_owned(),
            }
        }
        None => "refused".to_owned(),
    }
}

// pkg/regex/v015_regex_parity_tests.blood:135
pub fn v015_all(mut pattern: &str, mut s: &str) -> String {
    match v015_mat(&(pattern)) {
        Some(m) => {
            let mut data: Bytes = v015_bytes(&(s));
            let mut spans: Vec<Span> = find_all_bytes(&(m), &((data).as_slice()));
            let mut out: String = "".to_owned();
            for k in 0..(spans).len() {
                if (k > 0) {
                    (out).push((44u8) as char);
                };
                let mut sp: Span = (spans)[k];
                (out).push_str(&(format!("{}-{}", sp.lo, sp.hi)));
            }
            out.to_owned()
        }
        None => "refused".to_owned(),
    }
}

// pkg/regex/v015_regex_parity_tests.blood:153
pub fn v015_tag4(mut tag: &str, mut i: usize) -> String {
    let mut out: String = (tag).to_owned();
    (out).push((48u8 + (((i / 1000usize) % 10usize) as u8)) as char);
    (out).push((48u8 + (((i / 100usize) % 10usize) as u8)) as char);
    (out).push((48u8 + (((i / 10usize) % 10usize) as u8)) as char);
    (out).push((48u8 + ((i % 10usize) as u8)) as char);
    out.to_owned()
}

// pkg/regex/v015_regex_parity_tests.blood:163
pub fn v015_alt(mut tag: &str, mut n: usize) -> String {
    let mut out: String = "".to_owned();
    for i in 0..n {
        if (i > 0) {
            (out).push((124u8) as char);
        };
        (out).push_str(&(v015_tag4(&(tag), i)));
    }
    out.to_owned()
}

// pkg/regex/v015_regex_parity_tests.blood:173
pub fn v015_arms(mut arms: &[String], mut n: usize) -> String {
    let mut out: String = "".to_owned();
    for i in 0..arms.len() {
        if (i > 0) {
            (out).push((124u8) as char);
        };
        (out).push_str(&((arms)[i]));
    }
    let mut k: usize = arms.len();
    while (k < n) {
        (out).push((124u8) as char);
        (out).push_str(&(v015_tag4("z", k)));
        k = (k + 1);
    }
    out.to_owned()
}

// pkg/regex/v015_regex_parity_tests.blood:191
/// unbraced \\pL / \\PL and the eight other one-letter categories match \\p{L} exactly
#[test]
fn test_v015_regex_parity_tests_191() -> Result<(), TestError> {
    assert!(((v015_whole("\\pL", "a") && v015_whole("\\pL", "é")) && v015_whole("\\pL", "日")));
    assert!(
        ((v015_whole("\\pL", "𝐀") && !(v015_whole("\\pL", "1"))) && !(v015_whole("\\pL", " ")))
    );
    assert!((v015_whole("\\pL+", "abcé") && !(v015_whole("\\pL+", "a1"))));
    assert!(((v015_whole("\\PL", "1") && v015_whole("\\PL", "-")) && !(v015_whole("\\PL", "a"))));
    assert!(((v015_whole("\\pN", "٣") && v015_whole("\\pN", "7")) && !(v015_whole("\\pN", "a"))));
    assert!((v015_whole("\\PN", "a") && !(v015_whole("\\PN", "7"))));
    assert!((v015_whole("\\pP", "—") && !(v015_whole("\\pP", "a"))));
    assert!((v015_whole("\\pS", "€") && !(v015_whole("\\pS", "a"))));
    assert!((v015_whole("\\pZ", " ") && !(v015_whole("\\pZ", "a"))));
    assert!((v015_whole("\\pM", "\u{0301}") && !(v015_whole("\\pM", "a"))));
    assert!((v015_whole("\\pC", "\u{0007}") && !(v015_whole("\\pC", "a"))));
    assert!((v015_whole("[\\pL]", "é") && !(v015_whole("[\\pL]", "1"))));
    assert!((v015_whole("[^\\pL]", "1") && !(v015_whole("[^\\pL]", "é"))));
    assert!((v015_whole("[\\pL\\pN]", "7") && v015_whole("[\\pL\\pN]", "a")));
    assert!(v015_whole("[\\PL]", "1"));
    assert!((v015_whole("(?i)\\pL", "A") && v015_whole("(?i)[\\pL]", "a")));
    assert!((!(v015_whole("(?i)\\PL", "a")) && !(v015_whole("(?i)[\\PL]", "A"))));
    assert!((v015_whole("\\pL", "é") == v015_whole("\\p{L}", "é")));
    assert!((v015_first("\\pL+", "1ab2") == "1-3"));
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:218
/// an unbraced property is one letter: \\pGreek is unknown, \\p{Is} is empty, \\p1 is not a name
#[test]
fn test_v015_regex_parity_tests_218() -> Result<(), TestError> {
    assert!(matches!(v015_mat("\\pGreek"), None));
    assert!(matches!(v015_mat("\\p{Is}"), None));
    assert!(matches!(v015_mat("\\p{IsNonsense}"), None));
    assert!(matches!(v015_mat("\\p{NotAProperty}"), None));
    assert!(matches!(v015_mat("\\p1"), None));
    assert!(matches!(v015_mat("\\p{"), None));
    assert!((v015_whole("\\pLx", "ax") && !(v015_whole("\\pLx", "a"))));
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:232
/// \\p{Is} resolves scripts, binary properties, and general categories under loose matching
#[test]
fn test_v015_regex_parity_tests_232() -> Result<(), TestError> {
    assert!((v015_whole("\\p{IsGreek}", "α") && !(v015_whole("\\p{IsGreek}", "a"))));
    assert!((v015_whole("\\p{IsLatin}", "a") && !(v015_whole("\\p{IsLatin}", "α"))));
    assert!((v015_whole("\\p{is_Greek}", "Ω") && v015_whole("\\p{ISGREEK}", "ω")));
    assert!((v015_whole("\\p{IsL}", "é") && v015_whole("\\p{IsLu}", "É")));
    assert!(!(v015_whole("\\p{IsLu}", "é")));
    assert!((v015_whole("\\p{IsAlphabetic}", "é") && v015_whole("\\p{IsAlpha}", "日")));
    assert!((v015_whole("\\p{IsASCII}", "a") && !(v015_whole("\\p{IsASCII}", "é"))));
    assert!(
        (v015_whole("\\p{IsWhite_Space}", "\u{00a0}") && !(v015_whole("\\p{IsWhite_Space}", "a")))
    );
    assert!((v015_whole("\\p{IsAny}", "é") && v015_whole("\\p{IsAssigned}", "a")));
    assert!((v015_whole("[\\p{IsGreek}]", "α") && !(v015_whole("[\\p{IsGreek}]", "a"))));
    assert!((v015_whole("\\P{IsGreek}", "a") && !(v015_whole("\\P{IsGreek}", "α"))));
    assert!(v015_whole("[\\P{IsGreek}]", "a"));
    assert!(matches!(v015_mat("\\p{Is=Greek}"), None));
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:253
/// \\b{start} and \\b{end} are \\< and \\>, on ASCII and on Unicode word scalars
#[test]
fn test_v015_regex_parity_tests_253() -> Result<(), TestError> {
    assert!((v015_all("\\b{start}\\w+", "foo bar_baz 12ab") == "0-3,4-11,12-16"));
    assert!((v015_all("\\w+\\b{end}", "foo bar_baz 12ab") == "0-3,4-11,12-16"));
    assert!((v015_all("\\<\\w+", "foo bar_baz 12ab") == "0-3,4-11,12-16"));
    assert!((v015_all("\\w+\\>", "foo bar_baz 12ab") == "0-3,4-11,12-16"));
    assert!((v015_first("\\b{start}b", "ab") == "none"));
    assert!((v015_first("\\b{start}b", " b") == "1-2"));
    assert!((v015_first("\\b{start}é", "xé") == "none"));
    assert!((v015_first("\\b{start}é", " é") == "1-3"));
    assert!((v015_first("é\\b{end}", "é«") == "0-2"));
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:267
/// \\b{start-half} / \\b{end-half} constrain only one side, and the empty side counts
#[test]
fn test_v015_regex_parity_tests_267() -> Result<(), TestError> {
    assert!(!(v015_any("\\b{start} b", "a  b")));
    assert!(v015_any("\\b{start-half} b", "a  b"));
    assert!(!(v015_any("\\b{end} b", ".  b")));
    assert!(v015_any("\\b{end-half} b", ".  b"));
    assert!(v015_any("\\b{start-half}a", "a b"));
    assert!((v015_first("a\\b{end-half}", "a b") == "0-1"));
    assert!((v015_first("a\\b{end-half}", "a") == "0-1"));
    assert!((v015_first("a\\b{end}", "a") == "0-1"));
    assert!((v015_first("\\b{start-half}_", " _") == "1-2"));
    assert!((v015_first("\\b{start}_", " _") == "1-2"));
    assert!((v015_first("_\\b{end-half}", "_ ") == "0-1"));
    assert!((v015_all("(?m)\\b{start}\\w+", "foo bar") == "0-3,4-7"));
    assert!(v015_any("(?m)\\b{start-half} b", "a  b"));
    assert!(v015_any("(?m)\\b{end-half} b", ".  b"));
    assert!(!(v015_any("(?m)\\b{end} b", ".  b")));
    assert!(v015_any("(?-u)\\b{start-half}a", "a"));
    assert!((v015_first("(?-u)a\\b{end-half}", "a.") == "0-1"));
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:292
/// a brace that is not one of the four names stays a repetition bound
#[test]
fn test_v015_regex_parity_tests_292() -> Result<(), TestError> {
    assert!(v015_whole("\\b{2}a", "a"));
    assert!(matches!(v015_mat("\\b{foo}"), None));
    assert!(matches!(v015_mat("\\b{start"), None));
    assert!(matches!(v015_mat("\\b{START}"), None));
    assert!(matches!(v015_mat("[\\b]"), None));
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:303
/// \\p{Script} covers all 170 Unicode 16.0.0 scripts, long names and ISO 15924 codes
#[test]
fn test_v015_regex_parity_tests_303() -> Result<(), TestError> {
    assert!((v015_whole("\\p{Telugu}", "క") && !(v015_whole("\\p{Telugu}", "a"))));
    assert!((v015_whole("\\p{Khmer}", "ក") && !(v015_whole("\\p{Khmer}", "a"))));
    assert!((v015_whole("\\p{Tibetan}", "ཀ") && !(v015_whole("\\p{Tibetan}", "a"))));
    assert!((v015_whole("\\p{Myanmar}", "က") && !(v015_whole("\\p{Myanmar}", "a"))));
    assert!((v015_whole("\\p{Ethiopic}", "ሀ") && !(v015_whole("\\p{Ethiopic}", "a"))));
    assert!((v015_whole("\\p{Georgian}", "ა") && v015_whole("\\p{Georgian}", "Ⴀ")));
    assert!((v015_whole("\\p{Armenian}", "Ա") && !(v015_whole("\\p{Armenian}", "a"))));
    assert!((v015_whole("\\p{Sinhala}", "අ") && !(v015_whole("\\p{Sinhala}", "a"))));
    assert!((v015_whole("\\p{Tamil}", "க") && !(v015_whole("\\p{Tamil}", "a"))));
    assert!(v015_whole("\\p{Adlam}", "𞤀"));
    assert!(v015_whole("\\p{Old_Italic}", "𐌀"));
    assert!((v015_whole("\\p{Nyiakeng_Puachue_Hmong}", "𞄀") && v015_whole("\\p{Hmnp}", "𞄀")));
    assert!(!(v015_whole("\\p{Nyiakeng_Puachue_Hmong}", "a")));
    assert!((v015_whole("\\p{Telu}", "క") && v015_whole("\\p{Khmr}", "ក")));
    assert!((v015_whole("\\p{Tibt}", "ཀ") && v015_whole("\\p{Geor}", "ა")));
    assert!(v015_whole("\\p{IsKhmer}", "ក"));
    assert!(v015_whole("\\p{Script=Telugu}", "క"));
    assert!(v015_whole("\\p{scx=Telugu}", "క"));
    assert!((!(v015_whole("\\p{Telugu}", "ಕ")) && !(v015_whole("\\p{Kannada}", "క"))));
    assert!(v015_whole("\\p{Kannada}", "ಕ"));
    assert!(v015_whole("\\p{Qaai}", "\u{0301}"));
    assert!(v015_whole("\\p{Qaac}", "Ⲁ"));
    assert!((SCRIPT_NAMES.len() == 237));
    for i in 0..170 {
        assert!(has_script(&((SCRIPT_NAMES)[i])));
        assert!(matches!(
            script_table(&(normalize_prop_name(&((SCRIPT_NAMES)[i])))),
            Some(_)
        ));
    }
    assert!((!(has_script("NoSuchScript")) && !(has_script("sc=ASCII"))));
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:339
/// every Unicode 16.0.0 script table is merged, surrogate-free, and disjoint from its peers
#[test]
fn test_v015_regex_parity_tests_339() -> Result<(), TestError> {
    for i in 0..170 {
        let mut name: String = (SCRIPT_NAMES)[i].to_owned();
        let Some(rs) = (lookup_script(&(name))) else {
            assert!(false);
            return Ok(());
        };
        assert!((((rs).len() >= 2) && (((rs).len() % 2) == 0)));
        let mut prev_hi: u32 = 0u32;
        for k in 0..((rs).len() / 2) {
            let mut lo: u32 = (rs)[(k * 2)];
            let mut hi: u32 = (rs)[((k * 2) + 1)];
            assert!(((lo <= hi) && (hi <= 0x10FFFFu32)));
            assert!(((hi < 0xD800u32) || (lo > 0xDFFFu32)));
            if (k > 0) {
                assert!((((prev_hi as usize) + 1) < (lo as usize)));
            };
            prev_hi = hi;
        }
    }
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:359
/// a 1,000-arm literal alternation compiles to one automaton and reports exact spans
#[test]
fn test_v015_regex_parity_tests_359() -> Result<(), TestError> {
    let mut pattern: String = v015_alt("tok", 1000);
    let Some(m) = (v015_mat(&(pattern))) else {
        assert!(false);
        return Ok(());
    };
    match m.wide.clone() {
        Some(ac) => {
            assert!(((AhoCorasick_len(&(ac)) == 1000) && (AhoCorasick_min_len(&(ac)) == 7)));
        }
        None => {
            assert!(false)
        }
    };
    assert!((v015_first(&(v015_alt("tok", 1000)), "xx tok0500 yy") == "3-10"));
    assert!((v015_first(&(v015_alt("tok", 1000)), "xx tok0000 yy tok0500") == "3-10"));
    assert!((v015_first(&(v015_alt("tok", 1000)), "yy tok0999") == "3-10"));
    assert!((v015_first(&(v015_alt("tok", 1000)), "tok1000") == "none"));
    assert!((v015_all(&(v015_alt("tok", 1000)), "tok0001 tok0500 tok0999") == "0-7,8-15,16-23"));
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:377
/// a 5,000-arm literal alternation stays leftmost-first byte-exact
#[test]
fn test_v015_regex_parity_tests_377() -> Result<(), TestError> {
    let mut pattern: String = v015_alt("tok", 5000);
    let Some(m) = (v015_mat(&(pattern))) else {
        assert!(false);
        return Ok(());
    };
    match m.wide.clone() {
        Some(ac) => {
            assert!((AhoCorasick_len(&(ac)) == 5000))
        }
        None => {
            assert!(false)
        }
    };
    assert!((v015_first(&((pattern).to_owned()), "tok4999") == "0-7"));
    assert!((v015_first(&((pattern).to_owned()), "prefix tok4321 suffix") == "7-14"));
    assert!((v015_first(&((pattern).to_owned()), "tok5000 tok") == "none"));
    assert!((v015_all(&(pattern), "tok0000tok4999") == "0-7,7-14"));
    let mut mixed: String = v015_arms(&(["abc".to_owned(), "abcd".to_owned()]), 70);
    assert!((v015_first(&(mixed), "abcd") == "0-3"));
    assert!(
        (v015_first(
            &(v015_arms(&(["abcd".to_owned(), "abc".to_owned()]), 70)),
            "abcd"
        ) == "0-4")
    );
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:394
/// a 4 MB non-matching 5,000-arm scan finishes in milliseconds, not minutes
#[test]
fn test_v015_regex_parity_tests_394() -> Result<(), TestError> {
    let mut pattern: String = v015_alt("tok", 5000);
    let Some(m) = (v015_mat(&(pattern))) else {
        assert!(false);
        return Ok(());
    };
    let mut line: String = "alpha bravo charlie delta echo foxtrot golf hotel\n".to_owned();
    let mut arena: Bytes = Vec::<u8>::with_capacity((((4 * 1024) * 1024) + 128));
    let mut i: usize = 0;
    while (i < 80000) {
        (arena).extend_from_slice((line).as_bytes());
        i = (i + 1);
    }
    let mut before: usize = (arena).len();
    (arena).extend_from_slice(("tail tok4999 tail\n").as_bytes());
    let mut hits: Vec<Span> = find_all_bytes(&(m), &((arena).as_slice()));
    assert!(((hits).len() == 1));
    assert!(((((hits)[0]).lo == (before + 5)) && (((hits)[0]).hi == (before + 12))));
    let mut none: String = v015_first(
        &(pattern),
        "alpha bravo charlie delta echo foxtrot golf hotel",
    );
    assert!((none == "none"));
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:415
/// the wide path leaves 2..=64 arms on Teddy and non-literals on the DFA
#[test]
fn test_v015_regex_parity_tests_415() -> Result<(), TestError> {
    match v015_mat(&(v015_alt("tok", 64))) {
        Some(m64) => {
            assert!(
                (if let Some(_) = (m64.teddy.clone())
                    && let None = (m64.wide.clone())
                {
                    true
                } else {
                    false
                })
            );
        }
        None => {
            assert!(false)
        }
    };
    match v015_mat(&(v015_alt("tok", 65))) {
        Some(m65) => {
            assert!(
                (if let Some(_) = (m65.wide.clone())
                    && let None = (m65.teddy.clone())
                {
                    true
                } else {
                    false
                })
            );
        }
        None => {
            assert!(false)
        }
    };
    let mut cls: String = format!("{}|tok[0-9]{{4}}", v015_alt("tok", 70));
    match v015_mat(&(cls)) {
        Some(mr) => {
            assert!(matches!(mr.wide, None))
        }
        None => {
            assert!(false)
        }
    };
    match v015_mat(&(format!("(?i){}", v015_alt("tok", 70)))) {
        Some(mf) => {
            assert!(matches!(mf.wide, None))
        }
        None => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:448
/// a -w wide alternation keeps every arm at a start its boundary rejected
#[test]
fn test_v015_regex_parity_tests_448() -> Result<(), TestError> {
    assert!(
        (v015_word_first_raw(
            &(v015_arms(&(["a".to_owned(), "ab".to_owned()]), 70)),
            ("ab ").as_bytes()
        ) == "0-2")
    );
    assert!(
        (v015_word_first_raw(
            &(v015_arms(&(["a b".to_owned(), "a".to_owned()]), 70)),
            ("a bc").as_bytes()
        ) == "0-1")
    );
    assert!(
        (v015_word_all_raw(
            &(v015_arms(&(["a".to_owned(), "ab".to_owned()]), 70)),
            ("ab ab").as_bytes()
        ) == "0-2,3-5")
    );
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:459
/// an ill-formed byte beside a -w wide match refuses it, as Prev/NextNotWord do
#[test]
fn test_v015_regex_parity_tests_459() -> Result<(), TestError> {
    let mut pat: String = v015_alt("tok", 70);
    assert!((v015_word_first_raw(&((pat).to_owned()), ("tok0000").as_bytes()) == "0-7"));
    assert!((v015_word_first_raw(&((pat).to_owned()), ("tok0000 ").as_bytes()) == "0-7"));
    assert!(
        (v015_word_all_raw(&((pat).to_owned()), ("tok0000 tok0001 tok0002").as_bytes())
            == "0-7,8-15,16-23")
    );
    let mut trailing: Bytes = v015_raw("tok0000", 0xffu8);
    let mut leading: Bytes = v015_raw_pre(0xffu8, "tok0000");
    assert!((v015_word_first_raw(&((pat).to_owned()), &((trailing).as_slice())) == "none"));
    assert!((v015_word_first_raw(&((pat).to_owned()), &((leading).as_slice())) == "none"));
    assert!(
        (v015_word_first_raw(
            &(format!("(?-u){}", (pat).to_owned())),
            &((trailing).as_slice())
        ) == "none")
    );
    (trailing).push(32u8);
    (trailing).extend_from_slice(("tok0001").as_bytes());
    assert!((v015_word_first_raw(&((pat).to_owned()), &((trailing).as_slice())) == "9-16"));
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:476
/// a 70-arm literal alternation over 65 distinct bytes compiles and matches cleanly
#[test]
fn test_v015_regex_parity_tests_476() -> Result<(), TestError> {
    let mut pat: String = v015_class_alts();
    let Some(m) = (v015_mat(&((pat).to_owned()))) else {
        assert!(false);
        return Ok(());
    };
    assert!(matches!(m.wide, Some(_)));
    assert!((v015_first(&((pat).to_owned()), "h") == "0-1"));
    assert!((v015_first(&((pat).to_owned()), "!") == "0-1"));
    assert!((v015_first(&((pat).to_owned()), " ab") == "1-2"));
    assert!((v015_first(&((pat).to_owned()), "ab") == "0-1"));
    assert!((v015_first(&((pat).to_owned()), "hello h") == "0-1"));
    assert!((v015_all(&((pat).to_owned()), "0A_") == "0-1,1-2,2-3"));
    assert!((Matcher_matches(&(m), "_") && !(Matcher_matches(&(m), "__"))));
    assert!(matches!(Matcher_captures(&(m), "h"), Some(_)));
    assert!((v015_word_first_raw(&((pat).to_owned()), ("h").as_bytes()) == "0-1"));
    assert!((v015_word_first_raw(&((pat).to_owned()), ("hello").as_bytes()) == "none"));
    assert!((v015_word_first_raw(&((pat).to_owned()), ("hello - h").as_bytes()) == "6-7"));
    assert!((v015_word_first_raw(&((pat).to_owned()), ("-").as_bytes()) == "0-1"));
    let mut stray: Bytes = v015_raw("h", 0xffu8);
    assert!((v015_word_first_raw(&((pat).to_owned()), &((stray).as_slice())) == "none"));
    Ok(())
}

// pkg/regex/v015_regex_parity_tests.blood:500
/// the one-sided halves refuse a stray ill-formed byte beside them, on both engines
#[test]
fn test_v015_regex_parity_tests_500() -> Result<(), TestError> {
    let mut bad_pre: Bytes = v015_raw_pre(0xffu8, "foo ");
    let mut bad_post: Bytes = v015_raw(" foo", 0xffu8);
    assert!((v015_first_raw("\\b{start-half}\\w+", &((bad_pre).as_slice())) == "none"));
    assert!((v015_first_raw("\\b{start-half}\\w+", &((bad_post).as_slice())) == "1-4"));
    assert!((v015_first_raw("\\w+\\b{end-half}", &((bad_post).as_slice())) == "none"));
    assert!((v015_first_raw("\\w+\\b{end-half}", &((bad_pre).as_slice())) == "1-4"));
    assert!((v015_first_raw("\\bfoo", &((bad_pre).as_slice())) == "1-4"));
    assert!((v015_first_raw("foo\\b", &((bad_post).as_slice())) == "1-4"));
    assert!((v015_first_raw("\\b{start}foo", &((bad_pre).as_slice())) == "1-4"));
    assert!((v015_first_raw("foo\\b{end}", &((bad_post).as_slice())) == "1-4"));
    let mut both: String = "\\b{start-half}\\w+?\\b{end-half}".to_owned();
    assert!((v015_first_raw(&(both), &((bad_post).as_slice())) == "none"));
    assert!((v015_first_raw(&(both), &((bad_pre).as_slice())) == "none"));
    assert!((v015_first(&(both), " foo ") == "1-4"));
    let mut strays: Bytes = v015_raw_pre(0xffu8, "foo");
    (strays).push(0xffu8);
    let mut ascii: String = "(?-u)\\b{start-half}\\w+?\\b{end-half}".to_owned();
    assert!((v015_first_raw(&(ascii), &((strays).as_slice())) == "1-4"));
    assert!((v015_first_raw("(?-u)\\b{start-half}\\w+", &((strays).as_slice())) == "1-4"));
    assert!((v015_first_raw("(?-u)\\w+\\b{end-half}", &((strays).as_slice())) == "1-4"));
    assert!((v015_first_raw("\\b{start-half}\\w+\\b{end-half}", &((strays).as_slice())) == "none"));
    Ok(())
}
