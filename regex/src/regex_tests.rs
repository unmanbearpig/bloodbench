// Ported from pkg/regex/regex_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/regex_tests.blood:7
pub fn pat(mut text: &str) -> Option<Compiled> {
    match (|| -> Result<_, Refused> { Ok({ Some((pattern(&(text), &(ascii())))?) }) })() {
        Ok(value) => value,
        Err(Refused {
            from: _,
            to: _,
            why: _,
        }) => None,
    }
}

// pkg/regex/regex_tests.blood:14
pub fn mat(mut text: &str) -> Option<Matcher> {
    match (|| -> Result<_, Refused> {
        Ok({
            Some(
                (Matcher_compile_with_unicode(
                    &(text),
                    &(ascii()),
                    CompileOptions {
                        unicode: true,
                        ucp: false,
                        word: false,
                        budget: BudgetMode::ConstBounded,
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

// pkg/regex/regex_tests.blood:21
pub fn compiles(mut p: &str) -> bool {
    match mat(&(p)) {
        Some(_) => true,
        None => false,
    }
}

// pkg/regex/regex_tests.blood:26
pub fn whole(mut p: &str, mut s: &str) -> bool {
    match mat(&(p)) {
        Some(m) => Matcher_matches(&(m), &(s)),
        None => false,
    }
}

// pkg/regex/regex_tests.blood:31
pub fn matches_any(mut p: &str, mut s: &str) -> bool {
    match mat(&(p)) {
        Some(m) => is_match(&(m), &(s)),
        None => false,
    }
}

// pkg/regex/regex_tests.blood:36
pub fn states(mut p: &str) -> usize {
    match mat(&(p)) {
        Some(m) => (m.accepts).len(),
        None => 0,
    }
}

// pkg/regex/regex_tests.blood:41
pub fn bytes_of(mut s: &str) -> Bytes {
    let mut b: Bytes = Vec::<u8>::with_capacity(((*s).len() + 1));
    (b).extend_from_slice((s).as_bytes());
    b.clone()
}

// pkg/regex/regex_tests.blood:48
pub fn raw_bytes(mut xs: &Vec<u8>) -> Bytes {
    let mut b: Bytes = Vec::<u8>::with_capacity(((*xs).len() + 1));
    for i in 0..(*xs).len() {
        (b).push((*xs)[i]);
    }
    b.clone()
}

// pkg/regex/regex_tests.blood:55
pub fn text_buf(mut s: &str) -> Vec<u8> {
    let mut b: Vec<u8> = vec![0; (*s).len()];
    (b).copy_from_str(0, s.to_owned(), 0, (*s).len());
    b.clone()
}

// pkg/regex/regex_tests.blood:62
pub fn wide() -> Unicode {
    Unicode {
        general: text_buf(
            "0041..005A ; Lu\n0061..007A ; Ll\n00E9 ; Ll\n0030..0039 ; Nd\n4EAC ; Lo\n6771 ; Lo\n",
        ),
        properties: text_buf("0009..000D ; White_Space\n0020 ; White_Space\n"),
        folding: text_buf("0053; C; 0073;\n017F; C; 0073;\n004B; C; 006B;\n212A; C; 006B;\n"),
    }
}

// pkg/regex/regex_tests.blood:71
pub fn whole_wide(mut p: &str, mut s: &str) -> bool {
    let mut got: Option<Matcher> = match (|| -> Result<_, Refused> {
        Ok({
            Some(
                (Matcher_compile_with_unicode(
                    &(p),
                    &(wide()),
                    CompileOptions {
                        unicode: true,
                        ucp: false,
                        word: false,
                        budget: BudgetMode::ConstBounded,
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
    };
    match got.clone() {
        Some(m) => Matcher_matches(&(m), &(s)),
        None => false,
    }
}

// pkg/regex/regex_tests.blood:79
pub fn pieces(mut c: &Compiled, mut s: &str) -> String {
    let mut data: Bytes = bytes_of(&(s));
    let mut b: &[u8] = (data).as_slice();
    let mut sc: Scanner = scanner(&(*c));
    let mut out: String = "".to_owned();
    {
        let mut at: usize = 0;
        loop {
            if (at >= b.len()) {
                break out.to_owned();
            };
            let mut hi: usize = end(&(sc), b, at);
            if (at > 0) {
                (out).push_str("|");
            };
            (out).push_str(
                &(match (|| -> Result<_, Malformed> {
                    Ok({ (std_bytes_to_str(&(&(b)[at..hi])))? })
                })() {
                    Ok(value) => value,
                    Err(Malformed { at: _ }) => "?".to_owned(),
                }),
            );
            {
                (at) = (hi);
                continue;
            };
        }
    }
}

// pkg/regex/regex_tests.blood:94
pub fn split(mut p: &str, mut s: &str) -> String {
    match pat(&(p)) {
        Some(c) => pieces(&(c), &(s)),
        None => "REFUSED".to_owned(),
    }
}

// pkg/regex/regex_tests.blood:99
pub fn found(mut p: &str, mut s: &str) -> String {
    match mat(&(p)) {
        Some(m) => span_of(find(&(m), &(s))),
        None => "REFUSED".to_owned(),
    }
}

// pkg/regex/regex_tests.blood:107
pub fn span_of(mut sp: Option<Span>) -> String {
    match sp {
        Some(x) => {
            format!("{}-{}", x.lo, x.hi)
        }
        None => "none".to_owned(),
    }
}

// pkg/regex/regex_tests.blood:115
pub fn found_all(mut p: &str, mut s: &str) -> String {
    match mat(&(p)) {
        Some(m) => {
            let mut spans: Vec<Span> = find_all(&(m), &(s));
            let mut out: String = "".to_owned();
            for i in 0..(spans).len() {
                let mut sp: Span = (spans)[i];
                if (i > 0) {
                    (out).push_str(",");
                };
                (out).push_str(&(format!("{}-{}", sp.lo, sp.hi)));
            }
            out.to_owned()
        }
        None => "REFUSED".to_owned(),
    }
}

// pkg/regex/regex_tests.blood:132
pub fn open_prefix(mut p: &str, mut s: &str, mut n: usize) -> String {
    match pat(&(p)) {
        Some(c) => {
            let mut data: Bytes = bytes_of(&(s));
            let mut all: &[u8] = (data).as_slice();
            let mut b: &[u8] = (&(all)[0..n]);
            match end_open(&(scanner(&(c))), b, 0) {
                Cut::At { end: hi } => {
                    format!("at:{}", hi)
                }
                Cut::Pending => "pending".to_owned(),
            }
        }
        None => "REFUSED".to_owned(),
    }
}

// pkg/regex/regex_tests.blood:150
pub fn open_bytes(mut p: &str, mut xs: &Vec<u8>) -> String {
    match pat(&(p)) {
        Some(c) => {
            let mut data: Bytes = raw_bytes(&(*xs));
            match end_open(&(scanner(&(c))), &((data).as_slice()), 0) {
                Cut::At { end: hi } => {
                    format!("at:{}", hi)
                }
                Cut::Pending => "pending".to_owned(),
            }
        }
        None => "REFUSED".to_owned(),
    }
}

// pkg/regex/regex_tests.blood:163
/// literals match exactly and split as whole pieces
#[test]
fn test_regex_tests_163() -> Result<(), TestError> {
    assert!(whole("abc", "abc"));
    assert!(!(whole("abc", "ab")));
    assert!(!(whole("abc", "abcd")));
    assert!(!(whole("abc", "xabc")));
    assert!(whole("", ""));
    assert!(!(whole("", "a")));
    assert!((split("abc|[\\s\\S]", "abcxabc") == "abc|x|abc"));
    assert!((split("abc|[\\s\\S]", "ab") == "a|b"));
    Ok(())
}

// pkg/regex/regex_tests.blood:174
/// anchors pin the start with ^ and the end with $
#[test]
fn test_regex_tests_174() -> Result<(), TestError> {
    assert!(whole("^abc", "abc"));
    assert!(!(whole("^abc", "xabc")));
    assert!(whole("abc$", "abc"));
    assert!(!(whole("abc$", "abcx")));
    assert!(whole("^abc$", "abc"));
    assert!(!(whole("^b", "ab")));
    assert!((found("^abc", "xabc") == "none"));
    assert!((found("abc$", "xxabc") == "2-5"));
    assert!((matches_any("^abc", "xabc") == false));
    assert!(matches_any("abc$", "xxabc"));
    assert!((found("b", "ab") == "1-2"));
    Ok(())
}

// pkg/regex/regex_tests.blood:188
/// classes read ranges, complements and the digit, word and space escapes
#[test]
fn test_regex_tests_188() -> Result<(), TestError> {
    assert!(whole("[a-z]+", "abc"));
    assert!(!(whole("[a-z]+", "abC")));
    assert!(whole("[^0-9]+", "abc!"));
    assert!(!(whole("[^0-9]+", "ab1")));
    assert!(whole("\\d+", "0123"));
    assert!(!(whole("\\d+", "12a")));
    assert!(whole("\\w+", "a_1"));
    assert!(!(whole("\\w+", "a-b")));
    assert!(whole("\\s+", " \t\n"));
    assert!(!(whole("\\s+", " a")));
    assert!(whole("[abc]+", "cab"));
    assert!(!(whole("[abc]+", "cad")));
    Ok(())
}

// pkg/regex/regex_tests.blood:203
/// quantifiers are greedy over one atom or a group
#[test]
fn test_regex_tests_203() -> Result<(), TestError> {
    assert!(whole("ab*c", "ac"));
    assert!(whole("ab*c", "abbbc"));
    assert!(!(whole("ab*c", "abd")));
    assert!(whole("ab+c", "abc"));
    assert!(!(whole("ab+c", "ac")));
    assert!((whole("ab?c", "ac") && whole("ab?c", "abc")));
    assert!((whole("a{2,3}", "aa") && whole("a{2,3}", "aaa")));
    assert!(!(whole("a{2,3}", "a")));
    assert!(whole("a{2,}", "aaaa"));
    assert!(whole("(ab)+", "abab"));
    assert!(!(whole("(ab)+", "aba")));
    Ok(())
}

// pkg/regex/regex_tests.blood:217
/// alternation prefers the first branch at a position
#[test]
fn test_regex_tests_217() -> Result<(), TestError> {
    assert!(whole("cat|dog", "dog"));
    assert!(whole("cat|dog", "cat"));
    assert!(!(whole("cat|dog", "cow")));
    assert!((split("cat|dog|[\\s\\S]", "catxdog") == "cat|x|dog"));
    assert!(whole("(a|b){3}", "aba"));
    assert!(!(whole("(a|b){3}", "ab")));
    assert!((found("a|ab", "ab") == "0-2"));
    Ok(())
}

// pkg/regex/regex_tests.blood:227
/// find returns the leftmost-longest span and find_all walks them in order
#[test]
fn test_regex_tests_227() -> Result<(), TestError> {
    assert!((found("b+", "abbbc") == "1-4"));
    assert!((found("a+", "baaaab") == "1-5"));
    assert!((found("z", "abc") == "none"));
    assert!((matches_any("b+", "abc") && !(matches_any("z", "abc"))));
    assert!((found_all("[0-9]+", "a12b345c") == "1-3,4-7"));
    assert!((found_all("a", "aaa") == "0-1,1-2,2-3"));
    assert!((found_all("a*", "ba") == "0-0,1-2"));
    assert!((found_all("", "abc") == "0-0,1-1,2-2,3-3"));
    Ok(())
}

// pkg/regex/regex_tests.blood:238
/// end of input and a lookahead read the real next scalar
#[test]
fn test_regex_tests_238() -> Result<(), TestError> {
    assert!((found("abc$", "abcx") == "none"));
    assert!((found("abc$", "abc") == "0-3"));
    assert!((found("$", "abc") == "3-3"));
    assert!((found("^$", "abc") == "none"));
    assert!((found("^$", "") == "0-0"));
    assert!((found("a(?!b)", "ab") == "none"));
    assert!((found("a(?!b)", "ac") == "0-1"));
    assert!((found("(?!a)", "ba") == "0-0"));
    assert!((found("(?!a).", "ba") == "0-1"));
    assert!((found_all("$", "abc") == "3-3"));
    assert!((found_all("a$", "aa") == "1-2"));
    assert!((found_all("a$", "aaa") == "2-3"));
    assert!((found_all("(?!a).", "bab") == "0-1,2-3"));
    assert!((found("(?!x)", "xxa") == "2-2"));
    assert!((found_all("$|x", "xa") == "0-1,2-2"));
    assert!((found_all("$", "") == "0-0"));
    assert!((matches_any("abc$", "abcx") == false));
    assert!(matches_any("abc$", "xabc"));
    Ok(())
}

// pkg/regex/regex_tests.blood:259
/// ^ pins every alternative to the first byte instead of vanishing
#[test]
fn test_regex_tests_259() -> Result<(), TestError> {
    assert!((found("^foo|^bar", "foo") == "0-3"));
    assert!((found("^foo|^bar", "bar") == "0-3"));
    assert!((found("^foo|^bar", "xxxfoo") == "none"));
    assert!((found_all("^a", "aaa") == "0-1"));
    assert!((found("(^foo)bar", "foobar") == "0-6"));
    assert!((found("(^foo)bar", "xxxfoobar") == "none"));
    assert!((found("^(a|b)c", "ac") == "0-2"));
    assert!((compiles("^foo|^bar") && compiles("(^foo)bar")));
    assert!(compiles("^foo|bar"));
    assert!(compiles("(^foo)|bar"));
    assert!(compiles("(a|^b)"));
    assert!(((found("^foo|bar", "foo") == "0-3") && (found("^foo|bar", "xfoo") == "none")));
    assert!((found("^foo|bar", "xbar") == "1-4"));
    Ok(())
}

// pkg/regex/regex_tests.blood:275
/// a case-insensitive class folds before it complements
#[test]
fn test_regex_tests_275() -> Result<(), TestError> {
    assert!(!(whole("(?i:[^a])", "a")));
    assert!(!(whole("(?i:[^a])", "A")));
    assert!(whole("(?i:[^a])", "b"));
    assert!(whole("(?i:[^a])", "B"));
    assert!(!(whole("(?i:[^ab])", "B")));
    assert!(whole("(?i:[^ab])", "c"));
    assert!((found("(?i:[^a])+", "aAab") == "3-4"));
    Ok(())
}

// pkg/regex/regex_tests.blood:285
/// (?-i) turns folding off inside a folded group
#[test]
fn test_regex_tests_285() -> Result<(), TestError> {
    assert!(!(whole("(?-i:a)", "A")));
    assert!(whole("(?-i:a)", "a"));
    assert!(whole("(?i:a(?-i:b))", "Ab"));
    assert!(!(whole("(?i:a(?-i:b))", "AB")));
    assert!(whole("(?i:a(?-i:b))", "ab"));
    assert!(!(whole("(?i:a(?-i:b))", "aB")));
    assert!(whole("(?i:a)b", "Ab"));
    assert!(!(whole("(?i)(?-i)a", "A")));
    assert!(whole("(?i)(?-i)a", "a"));
    Ok(())
}

// pkg/regex/regex_tests.blood:297
/// a nest of bounded repeats is refused instead of exhausting the build
#[test]
fn test_regex_tests_297() -> Result<(), TestError> {
    let mut nest: String = "a".to_owned();
    for _i in 0..11 {
        nest = format!("({}{{64}})", nest);
    }
    assert!(!(compiles(&(nest))));
    assert!((split(&(format!("{}|[\\s\\S]", nest)), "a") == "REFUSED"));
    assert!(compiles("(a{64}){2}"));
    assert!(!(compiles("((a{64}){64}){64}")));
    Ok(())
}

// pkg/regex/regex_tests.blood:306
/// find_all stops as soon as no live start can beat the match
#[test]
fn test_regex_tests_306() -> Result<(), TestError> {
    let mut many: String = "".to_owned();
    for _i in 0..50000 {
        (many).push_str("a");
    }
    match mat("a") {
        Some(m) => {
            let mut spans: Vec<Span> = find_all(&(m), &(many));
            assert!(((spans).len() == 50000));
            let mut last: Span = (spans)[((spans).len() - 1)];
            assert!(((last.lo == 49999) && (last.hi == 50000)));
        }
        None => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/regex/regex_tests.blood:320
/// an irrational backtracking pattern is small in the DFA and linear in the input
#[test]
fn test_regex_tests_320() -> Result<(), TestError> {
    let mut a25: String = "aaaaaaaaaaaaaaaaaaaaaaaaa".to_owned();
    assert!(whole("(a?){25}a{25}", &(a25)));
    assert!(!(whole("(a?){25}a{25}", "aaaaaaaaaaaaaaaaaaaaaaaa")));
    assert!((states("(a?){25}a{25}") == 0));
    assert!(
        (if let Some(m) = (mat("(a?){25}a{25}"))
            && let Some(CountedRun {
                min: 25,
                max: 50,
                single: 97,
                ..
            }) = (m.prog.run.clone())
        {
            true
        } else {
            false
        })
    );
    assert!(((states("(a?){7}a{7}") > 0) && (states("(a?){7}a{7}") < 64)));
    let mut long: String = "".to_owned();
    for _i in 0..2000 {
        (long).push_str("b");
    }
    for _i in 0..25 {
        (long).push_str("a");
    }
    assert!(matches_any("(a?){25}a{25}", &(long)));
    let mut once: String = "aaaaaaaaaaaaaaaaaaaaaaaaa".to_owned();
    (once).push_str("b");
    assert!((split("(a?){25}a{25}|[\\s\\S]", &(once)) == "aaaaaaaaaaaaaaaaaaaaaaaaa|b"));
    Ok(())
}

// pkg/regex/regex_tests.blood:338
/// wide scalars are one symbol and the pinned rows answer \\p and simple folds
#[test]
fn test_regex_tests_338() -> Result<(), TestError> {
    assert!(whole_wide("é", "é"));
    assert!(whole_wide("東京", "東京"));
    assert!(!(whole_wide("東京", "東")));
    assert!(whole_wide(".", "東"));
    assert!(!(whole_wide(".", "\n")));
    assert!(whole_wide("\\p{L}+", "héllo"));
    assert!(!(whole_wide("\\p{L}+", "h3llo")));
    assert!(whole_wide("\\p{Lo}+", "東京"));
    assert!(whole_wide("(?i:s)", "ſ"));
    assert!(!(whole("(?i:s)", "ſ")));
    Ok(())
}

// pkg/regex/regex_tests.blood:351
/// the parser names what it refuses instead of guessing
#[test]
fn test_regex_tests_351() -> Result<(), TestError> {
    assert!(compiles("^abc$"));
    assert!(!(compiles("(")));
    assert!(!(compiles(")")));
    assert!(!(compiles("[a")));
    assert!(!(compiles("*a")));
    assert!(!(compiles("a{3,2}")));
    assert!(compiles("a{70}"));
    assert!(compiles("a{1025}"));
    assert!(compiles("a{1,4096}"));
    assert!(!(compiles("a{4097}")));
    assert!(!(compiles("a{1,4098}")));
    assert!(compiles("a*?"));
    assert!(!(compiles("(?!ab)")));
    assert!(!(compiles("(?<=a)b")));
    assert!(compiles("\\A"));
    assert!(compiles("\\z"));
    assert!(!(compiles("[\\b]")));
    assert!((split("\\ba", "a") == "REFUSED"));
    assert!(!(compiles("\\1")));
    assert!((compiles("a^b") && !(matches_any("a^b", "ab"))));
    assert!(!(compiles("[z-a]")));
    assert!((split("(", "abc") == "REFUSED"));
    assert!((split("ab", "abc") == "REFUSED"));
    assert!((split("^a", "a") == "REFUSED"));
    Ok(())
}

// pkg/regex/regex_tests.blood:379
/// is_match_bytes scans raw lines like find scans a str
#[test]
fn test_regex_tests_379() -> Result<(), TestError> {
    match mat("fn [a-z_]+\\(|[0-9]{4,}") {
        Some(m) => {
            assert!(m.fast);
            let mut hit: Bytes = bytes_of("  fn main(x) {");
            assert!(is_match_bytes(&(m), &((hit).as_slice())));
            let mut miss: Bytes = bytes_of("fn main");
            assert!(!(is_match_bytes(&(m), &((miss).as_slice()))));
            let mut date: Bytes = bytes_of("in 1984 ok");
            assert!(is_match_bytes(&(m), &((date).as_slice())));
            let mut empty: Bytes = bytes_of("");
            assert!(!(is_match_bytes(&(m), &((empty).as_slice()))));
        }
        None => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/regex/regex_tests.blood:396
/// is_match_bytes anchors to the bytes it is given and refuses broken UTF-8
#[test]
fn test_regex_tests_396() -> Result<(), TestError> {
    match mat("^[a-z_]+:") {
        Some(m) => {
            let mut start: Bytes = bytes_of("hello:");
            assert!(is_match_bytes(&(m), &((start).as_slice())));
            let mut late: Bytes = bytes_of(" hello:");
            assert!(!(is_match_bytes(&(m), &((late).as_slice()))));
        }
        None => {
            assert!(false)
        }
    };
    match mat(".") {
        Some(m) => {
            let mut wide: Bytes = bytes_of("é");
            assert!(is_match_bytes(&(m), &((wide).as_slice())));
            let mut broken: Bytes = raw_bytes(&(vec![240u8]));
            assert!(!(is_match_bytes(&(m), &((broken).as_slice()))));
            let mut empty: Bytes = bytes_of("");
            assert!(!(is_match_bytes(&(m), &((empty).as_slice()))));
        }
        None => {
            assert!(false)
        }
    };
    match mat("$") {
        Some(m) => {
            let mut empty: Bytes = bytes_of("");
            assert!(is_match_bytes(&(m), &((empty).as_slice())));
            let mut text: Bytes = bytes_of("abc");
            assert!(is_match_bytes(&(m), &((text).as_slice())));
        }
        None => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/regex/regex_tests.blood:429
pub fn skip_of(mut p: &str) -> String {
    match mat(&(p)) {
        Some(m) => match m.skip {
            SkipKind::Byte { b: b } => {
                format!("byte:{}", b)
            }
            SkipKind::Byte2 { a: a, b: b } => {
                format!("byte2:{},{}", a, b)
            }
            SkipKind::Byte3 { a: a, b: b, c: c } => {
                format!("byte3:{},{},{}", a, b, c)
            }
            SkipKind::Fold2 { a: a, b: b } => {
                format!("fold2:{},{}", a, b)
            }
            SkipKind::Fold3 { a: a, b: b, c: c } => {
                format!("fold3:{},{},{}", a, b, c)
            }
            SkipKind::Range { lo: lo, span: span } => {
                format!("range:{}-{}", lo, span)
            }
            SkipKind::None => "none".to_owned(),
        },
        None => "REFUSED".to_owned(),
    }
}

// pkg/regex/regex_tests.blood:445
pub fn hits_bytes(mut p: &str, mut xs: &Vec<u8>) -> bool {
    match mat(&(p)) {
        Some(m) => {
            let mut data: Bytes = raw_bytes(&(*xs));
            is_match_bytes(&(m), &((data).as_slice()))
        }
        None => false,
    }
}

// pkg/regex/regex_tests.blood:457
/// a search notes the bytes that can begin a match and skips the rest
#[test]
fn test_regex_tests_457() -> Result<(), TestError> {
    assert!((skip_of("[0-9]{4,}") == "range:48-9"));
    assert!((skip_of("[A-Z]{4,}") == "range:65-25"));
    assert!((skip_of("\\d{4}-\\d{2}-\\d{2}") == "range:48-9"));
    assert!((skip_of("fn [a-z_]+\\(") == "byte:102"));
    assert!((skip_of("struct|enum") == "byte2:101,115"));
    assert!((skip_of("error|warn|fatal") == "byte3:101,102,119"));
    assert!((skip_of("(?i)foo|bar|baz") == "fold2:98,102"));
    assert!((skip_of("(?i)error|warn|fatal") == "fold3:101,102,119"));
    assert!((skip_of("[a-zA-Z0-9_]") == "none"));
    assert!((skip_of("fn [a-z_]+\\(|[0-9]{4,}") == "none"));
    assert!((skip_of("é") == "none"));
    assert!((skip_of("a*") == "none"));
    assert!((skip_of(".") == "none"));
    Ok(())
}

// pkg/regex/regex_tests.blood:473
/// a skip finds the same answer the str search does
#[test]
fn test_regex_tests_473() -> Result<(), TestError> {
    let mut pats: Vec<String> = Vec::<String>::new();
    (pats).push("[0-9]{4,}".to_owned());
    (pats).push("[A-Z]{4,}".to_owned());
    (pats).push("[a-z]{3,}".to_owned());
    (pats).push("struct|enum".to_owned());
    (pats).push("fn [a-z_]+\\(".to_owned());
    (pats).push("\\d{4}-\\d{2}-\\d{2}".to_owned());
    (pats).push("[a-zA-Z0-9_]+".to_owned());
    (pats).push(".".to_owned());
    let mut lines: Vec<String> = Vec::<String>::new();
    (lines).push("fn main(x) {".to_owned());
    (lines).push("in 1984 ok".to_owned());
    (lines).push("2026-12-06".to_owned());
    (lines).push("ABCDE and abcde".to_owned());
    (lines).push("ééé 12".to_owned());
    (lines).push("_x9".to_owned());
    (lines).push("emum strum AbCD 198".to_owned());
    for i in 0..(pats).len() {
        match mat(&((pats)[i])) {
            Some(m) => {
                for j in 0..(lines).len() {
                    let mut data: Bytes = bytes_of(&((lines)[j]));
                    assert!(
                        (is_match_bytes(&(m), &((data).as_slice()))
                            == is_match(&(m), &((lines)[j])))
                    );
                }
            }
            None => {
                assert!(false)
            }
        };
    }
    let mut short: Vec<u8> = vec![48u8; 3];
    (short).push(240u8);
    assert!(!(hits_bytes("[0-9]{4,}", &(short))));
    assert!(!(hits_bytes("[0-9]{4,}", &(vec![128u8]))));
    let mut odd: Vec<u8> = vec![65u8; 3];
    (odd).push(192u8);
    (odd).push(175u8);
    assert!(!(hits_bytes("[A-Z]{4,}", &(odd))));
    let mut middle: Vec<u8> = Vec::<u8>::new();
    (middle).push(97u8);
    (middle).push(98u8);
    (middle).push(240u8);
    (middle).push(49u8);
    (middle).push(50u8);
    (middle).push(51u8);
    (middle).push(52u8);
    assert!(hits_bytes("[0-9]{4,}", &(middle)));
    assert!(hits_bytes("[0-9]{4,}", &(text_buf("é1984"))));
    assert!(hits_bytes("[A-Z]{4,}", &(text_buf("éABCD"))));
    assert!(hits_bytes(
        "[0-9]{4,}",
        &(text_buf("abcdefghijklmnop 1984"))
    ));
    assert!(!(hits_bytes("[0-9]{4,}", &(text_buf("abcdefghijklmnop qrstuvwxyz")))));
    assert!(hits_bytes(
        "fn [a-z_]+\\(",
        &(text_buf("aaaaaaaaaaaafn main("))
    ));
    assert!(!(hits_bytes("fn [a-z_]+\\(", &(text_buf("aaaaaaaaaaaaaaaaaaaaa")))));
    let mut lead: Vec<u8> = Vec::<u8>::new();
    (lead).push(240u8);
    (lead).push(102u8);
    (lead).push(110u8);
    (lead).push(32u8);
    assert!(!(hits_bytes("fn [a-z_]+\\(", &(lead))));
    Ok(())
}

// pkg/regex/regex_tests.blood:533
/// end stops at ill-formed UTF-8 instead of trapping or reading an overlong form
#[test]
fn test_regex_tests_533() -> Result<(), TestError> {
    match pat("a/|[\\s\\S]") {
        Some(c) => {
            let mut sc: Scanner = scanner(&(c));
            let mut lead: Vec<u8> = vec![240u8];
            let mut half: Vec<u8> = Vec::<u8>::new();
            (half).push(240u8);
            (half).push(159u8);
            let mut stray: Vec<u8> = vec![128u8];
            let mut overlong: Vec<u8> = Vec::<u8>::new();
            (overlong).push(97u8);
            (overlong).push(192u8);
            (overlong).push(175u8);
            let mut lead_b: Bytes = raw_bytes(&(lead));
            let mut half_b: Bytes = raw_bytes(&(half));
            let mut stray_b: Bytes = raw_bytes(&(stray));
            let mut overlong_b: Bytes = raw_bytes(&(overlong));
            assert!((end(&(sc), &((lead_b).as_slice()), 0) == 1));
            assert!((end(&(sc), &((half_b).as_slice()), 0) == 2));
            assert!((end(&(sc), &((stray_b).as_slice()), 0) == 1));
            assert!((end(&(sc), &((overlong_b).as_slice()), 0) == 1));
            assert!((end(&(sc), &((overlong_b).as_slice()), 1) == 3));
        }
        None => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/regex/regex_tests.blood:556
/// end_open waits for the bytes that decide a piece
#[test]
fn test_regex_tests_556() -> Result<(), TestError> {
    assert!((open_prefix("ab|[\\s\\S]", "ab", 1) == "pending"));
    assert!((open_prefix("ab|[\\s\\S]", "abx", 3) == "at:2"));
    assert!((open_prefix("a+|[\\s\\S]", "aab", 3) == "at:2"));
    assert!((open_prefix("\\s+|\\p{L}+|[\\s\\S]", "Hi there!", 3) == "at:2"));
    assert!((open_prefix("é|[\\s\\S]", "é", 1) == "pending"));
    assert!((open_prefix("é|[\\s\\S]", "éx", 3) == "at:2"));
    Ok(())
}

// pkg/regex/regex_tests.blood:568
/// end_open ends a doomed UTF-8 prefix instead of waiting for an impossible byte
#[test]
fn test_regex_tests_568() -> Result<(), TestError> {
    let mut p: String = "a|[\\s\\S]".to_owned();
    assert!((open_bytes(&(p), &(vec![128u8])) == "at:1"));
    assert!((open_bytes(&(p), &(vec![192u8])) == "at:1"));
    assert!((open_bytes(&(p), &(vec![193u8])) == "at:1"));
    assert!((open_bytes(&(p), &(vec![245u8])) == "at:1"));
    let mut e0: Vec<u8> = Vec::<u8>::new();
    (e0).push(224u8);
    (e0).push(128u8);
    assert!((open_bytes(&(p), &(e0)) == "at:2"));
    let mut e0_9f: Vec<u8> = Vec::<u8>::new();
    (e0_9f).push(224u8);
    (e0_9f).push(159u8);
    assert!((open_bytes(&(p), &(e0_9f)) == "at:2"));
    let mut ed: Vec<u8> = Vec::<u8>::new();
    (ed).push(237u8);
    (ed).push(160u8);
    assert!((open_bytes(&(p), &(ed)) == "at:2"));
    let mut f0_80: Vec<u8> = Vec::<u8>::new();
    (f0_80).push(240u8);
    (f0_80).push(128u8);
    assert!((open_bytes(&(p), &(f0_80)) == "at:2"));
    let mut f4_90: Vec<u8> = Vec::<u8>::new();
    (f4_90).push(244u8);
    (f4_90).push(144u8);
    assert!((open_bytes(&(p), &(f4_90)) == "at:2"));
    let mut e2a: Vec<u8> = Vec::<u8>::new();
    (e2a).push(226u8);
    (e2a).push(97u8);
    assert!((open_bytes(&(p), &(e2a)) == "at:2"));
    let mut f0a: Vec<u8> = Vec::<u8>::new();
    (f0a).push(240u8);
    (f0a).push(159u8);
    (f0a).push(97u8);
    assert!((open_bytes(&(p), &(f0a)) == "at:3"));
    assert!((open_bytes(&(p), &(vec![195u8])) == "pending"));
    assert!((open_bytes(&(p), &(vec![244u8])) == "pending"));
    let mut e0_a0: Vec<u8> = Vec::<u8>::new();
    (e0_a0).push(224u8);
    (e0_a0).push(160u8);
    assert!((open_bytes(&(p), &(e0_a0)) == "pending"));
    let mut ed_9f: Vec<u8> = Vec::<u8>::new();
    (ed_9f).push(237u8);
    (ed_9f).push(159u8);
    assert!((open_bytes(&(p), &(ed_9f)) == "pending"));
    let mut f0_90: Vec<u8> = Vec::<u8>::new();
    (f0_90).push(240u8);
    (f0_90).push(144u8);
    assert!((open_bytes(&(p), &(f0_90)) == "pending"));
    let mut f4_8f: Vec<u8> = Vec::<u8>::new();
    (f4_8f).push(244u8);
    (f4_8f).push(143u8);
    assert!((open_bytes(&(p), &(f4_8f)) == "pending"));
    let mut f0: Vec<u8> = Vec::<u8>::new();
    (f0).push(240u8);
    (f0).push(159u8);
    (f0).push(152u8);
    assert!((open_bytes(&(p), &(f0)) == "pending"));
    Ok(())
}

// pkg/regex/regex_tests.blood:608
/// end_open reports an end at 0 from a table whose first row stops there
#[test]
fn test_regex_tests_608() -> Result<(), TestError> {
    let mut runs = vec![Run { lo: 0, hi: 0 }; 2];
    let mut edges = vec![Edge { raw: 0 }; 512];
    let Some(sc) = (Scanner_from_tables(
        [0u16; 128],
        128,
        edges.clone(),
        Vec::<u16>::new(),
        vec![0],
        runs.clone(),
    )) else {
        assert!(false);
        return Ok(());
    };
    for sample in ([bytes_of("aa"), bytes_of("a")]).iter().cloned() {
        match end_open(&(sc), &((sample).as_slice()), 0) {
            Cut::At { end: hi } => {
                assert!((hi == 0))
            }
            Cut::Pending => {
                assert!(false)
            }
        };
    }
    let mut tail_partial: Vec<u8> = Vec::<u8>::new();
    (tail_partial).push(97u8);
    (tail_partial).push(195u8);
    match end_open(&(sc), &(&(tail_partial)[0..2]), 0) {
        Cut::At { end: hi } => {
            assert!((hi == 0))
        }
        Cut::Pending => {
            assert!(false)
        }
    };
    let mut tail_bad: Vec<u8> = Vec::<u8>::new();
    (tail_bad).push(97u8);
    (tail_bad).push(128u8);
    assert!((end(&(sc), &(&(tail_bad)[0..2]), 0) == 0));
    match end_open(&(sc), &(&(tail_bad)[0..2]), 0) {
        Cut::At { end: hi } => {
            assert!((hi == 0))
        }
        Cut::Pending => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/regex/regex_tests.blood:633
/// end and end_open stop at the buffer for a start past it
#[test]
fn test_regex_tests_633() -> Result<(), TestError> {
    match pat("\\s+|[\\s\\S]") {
        Some(c) => {
            let mut sc: Scanner = scanner(&(c));
            let mut data: Bytes = bytes_of("abc");
            let mut b: &[u8] = (data).as_slice();
            assert!((end(&(sc), b, 3) == 3));
            assert!((end(&(sc), b, 4) == 3));
            assert!((end(&(sc), b, 100) == 3));
            match end_open(&(sc), b, 7) {
                Cut::At { end: hi } => {
                    assert!((hi == 3))
                }
                Cut::Pending => {
                    assert!(false)
                }
            };
        }
        None => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/regex/regex_tests.blood:653
/// reader_tables_valid refuses a table or class map that disagrees
#[test]
fn test_regex_tests_653() -> Result<(), TestError> {
    let mut cols: Vec<u8> = Vec::<u8>::new();
    (cols).push(0);
    (cols).push(1);
    let mut edges: Vec<u16> = vec![0; 4];
    let mut t = Table {
        states: 2,
        stride: 2,
        columns: (cols).clone(),
        edges: (edges).clone(),
    };
    let mut alphabet = Alphabet {
        ascii: [0u8; 128],
        pages: Vec::<u16>::new(),
        cells: vec![1u8],
        raw_ill: false,
    };
    assert!(reader_tables_valid(&(t), &(alphabet)));
    let mut one_col: Vec<u8> = vec![0u8];
    let mut one_table = Table {
        states: 2,
        stride: 1,
        columns: one_col.clone(),
        edges: vec![1; 2],
    };
    let mut one_alphabet = Alphabet {
        ascii: [0u8; 128],
        pages: Vec::<u16>::new(),
        cells: vec![0u8],
        raw_ill: false,
    };
    assert!(reader_tables_valid(&(one_table), &(one_alphabet)));
    let mut wide_cell = Alphabet {
        ascii: [0u8; 128],
        pages: Vec::<u16>::new(),
        cells: vec![2u8],
        raw_ill: false,
    };
    assert!(!(reader_tables_valid(&(t), &(wide_cell))));
    let mut bad_ascii = Alphabet {
        ascii: [0u8; 128],
        pages: Vec::<u16>::new(),
        cells: vec![0u8],
        raw_ill: false,
    };
    (bad_ascii.ascii)[65] = 7u8;
    assert!(!(reader_tables_valid(&(t), &(bad_ascii))));
    let mut bad_cols: Vec<u8> = Vec::<u8>::new();
    (bad_cols).push(0);
    (bad_cols).push(130);
    let mut t_eof = Table {
        states: 2,
        stride: 2,
        columns: bad_cols.clone(),
        edges: (edges).clone(),
    };
    assert!(!(reader_tables_valid(&(t_eof), &(alphabet))));
    let mut short: Vec<u16> = vec![0; 3];
    let mut t_short = Table {
        states: 2,
        stride: 2,
        columns: cols.clone(),
        edges: short.clone(),
    };
    assert!(!(reader_tables_valid(&(t_short), &(alphabet))));
    let mut merged_cols: Vec<u8> = Vec::<u8>::new();
    (merged_cols).push(0);
    (merged_cols).push(0);
    (merged_cols).push(0);
    let mut merged = Table {
        states: 2,
        stride: 1,
        columns: merged_cols.clone(),
        edges: vec![1; 2],
    };
    let mut merged_alphabet = Alphabet {
        ascii: [0u8; 128],
        pages: Vec::<u16>::new(),
        cells: vec![0u8],
        raw_ill: false,
    };
    assert!(reader_tables_valid(&(merged), &(merged_alphabet)));
    let mut huge = Table {
        states: 2,
        stride: usize::MAX,
        columns: vec![0u8],
        edges: vec![1; 2],
    };
    assert!(!(reader_tables_valid(&(huge), &(merged_alphabet))));
    Ok(())
}

// pkg/regex/regex_tests.blood:695
/// independent path witnesses and bounded versus stalled replay
#[test]
fn test_regex_tests_695() -> Result<(), TestError> {
    let mut cols = Vec::<u8>::new();
    (cols).push(0);
    (cols).push(1);
    (cols).push(2);
    let mut edges = vec![1; 12];
    (edges)[3] = 4;
    (edges)[4] = 6;
    (edges)[9] = 0;
    let mut t = Table {
        states: 4,
        stride: 3,
        columns: (cols).clone(),
        edges: edges.clone(),
    };
    let mut alpha = vec![97];
    (alpha).push(98);
    assert!((uncovered(&(t), &(alpha)) == "uncovered class path: 1 0; input: ba"));
    let mut ok = vec![1; 6];
    (ok)[3] = 2;
    (ok)[4] = 2;
    let mut looped = Table {
        states: 2,
        stride: 3,
        columns: (cols).clone(),
        edges: ok.clone(),
    };
    assert!((work_check(&(looped), &(alpha)) == ""));
    let mut bad = vec![0; 6];
    (bad)[3] = 2;
    (bad)[4] = 2;
    let mut stalled = Table {
        states: 2,
        stride: 3,
        columns: (cols).clone(),
        edges: bad.clone(),
    };
    assert!(((work_check(&(stalled), &(alpha))).len() > 0));
    Ok(())
}

// pkg/regex/regex_tests.blood:710
/// closing a frame preserves series and choice order and empty branches
#[test]
fn test_regex_tests_710() -> Result<(), TestError> {
    let mut p = pat_parser("", false);
    let mut f = pat_frame(
        0,
        Flags {
            icase: false,
            unicode: true,
            dotall: false,
            multiline: false,
            crlf: false,
            extended: false,
            swap_greed: false,
        },
        FrameKind::Plain,
    );
    let mut first = (f.alts).pop().expect("nonempty buffer");
    (first).push(17);
    (first).push(29);
    (f.alts).push(first.clone());
    (f.alts).push(vec![31]);
    (f.alts).push(Vec::<usize>::new());
    let mut root = (pat_frame_part(&mut (p), &mut (f)))?;
    assert!(((root == 2) && ((p.parts).len() == 3)));
    let mut seq = match (p.parts)[0].clone() {
        Part::Series { kids: kids } => {
            ((((kids).len() == 2) && ((kids)[0] == 17)) && ((kids)[1] == 29))
        }
        _ => false,
    };
    let mut choice = match (p.parts)[root].clone() {
        Part::Choice { kids: kids } => {
            (((((kids).len() == 3) && ((kids)[0] == 0)) && ((kids)[1] == 31)) && ((kids)[2] == 1))
        }
        _ => false,
    };
    assert!(
        (if seq
            && choice
            && let Part::Nothing = ((p.parts)[1].clone())
        {
            true
        } else {
            false
        })
    );
    Ok(())
}

// pkg/regex/regex_tests.blood:725
pub fn alpha_scanner(mut text: &str, mut u: &Unicode, mut fast: bool) -> Option<Scanner> {
    let mut got: Option<Parsed> =
        match (|| -> Result<_, Refused> { Ok({ Some((parse(&(text), &(*u)))?) }) })() {
            Ok(value) => value,
            Err(Refused {
                from: _,
                to: _,
                why: _,
            }) => None,
        };
    let mut parsed: Parsed = match got.clone() {
        Some(x) => x.clone(),
        None => return None,
    };
    let mut words: usize = pat_sig_words((parsed.sets).len());
    let mut sig: Vec<usize> = vec![0; words];
    let mut split: Vec<Piece> = pat_partition(&(parsed.sets), &mut (sig), words);
    let mut pieces: Vec<Piece> = pat_compact(&(split), &mut (sig), words);
    let mut count: usize = ((sig).len() / words);
    let mut masks: Vec<usize> = pat_masks(&(sig), words, (parsed.sets).len());
    let mut all: usize = if ((count + 1) >= 64) {
        usize::MAX
    } else {
        ((1 << (count + 1)) - 1)
    };
    let mut n: Nfa = nfa();
    let mut done: usize = accept(&mut (n));
    let mut start: usize = pat_lower(
        &mut (n),
        &(parsed.parts),
        parsed.root,
        &(masks),
        (1 << count),
        all,
        pat_strict_not(&(parsed)),
        done,
    );
    let mut compact: Alphabet = pat_alphabet(&(pieces));
    let mut alphabet: Alphabet = if fast {
        compact.clone()
    } else {
        pat_alphabet_pages(&(pieces), compact.ascii)
    };
    let mut reps: String = pat_representatives(&(pieces), count);
    match compile(&(n), start, &(reps)) {
        Build::Ready { table: table } => Some(reader(&(table), &(alphabet))),
        Build::Refused { reason: _ } => None,
    }
}

// pkg/regex/regex_tests.blood:750
pub fn alpha_splits(mut sc: &Scanner, mut b: &[u8]) -> String {
    let mut out: String = "".to_owned();
    let mut at: usize = 0;
    {
        loop {
            if (at >= b.len()) {
                break out.to_owned();
            };
            let mut hi: usize = end(&(*sc), b, at);
            if (at > 0) {
                (out).push_str("|");
            };
            regex_decimal(&mut (out), hi);
            if (hi <= at) {
                (out).push_str("!");
                break out.to_owned();
            };
            at = hi;
        }
    };
    out.to_owned()
}

// pkg/regex/regex_tests.blood:765
pub fn alpha_same(mut p: &str) -> bool {
    let mut fast: Option<Scanner> = alpha_scanner(&(p), &(ascii()), true);
    let mut full: Option<Scanner> = alpha_scanner(&(p), &(ascii()), false);
    match fast.clone() {
        Some(fs) => match full.clone() {
            Some(gs) => {
                let mut texts: Vec<String> = Vec::<String>::new();
                (texts).push("a".to_owned());
                (texts).push("é".to_owned());
                (texts).push("東京".to_owned());
                (texts).push("fn main(x)".to_owned());
                (texts).push("1984-12-06".to_owned());
                (texts).push("hello:".to_owned());
                (texts).push("aAab".to_owned());
                for j in 0..(texts).len() {
                    let mut data: Bytes = bytes_of(&((texts)[j]));
                    if (alpha_splits(&(fs), &((data).as_slice()))
                        != alpha_splits(&(gs), &((data).as_slice())))
                    {
                        return false;
                    };
                }
                let mut lead: Bytes = raw_bytes(&(vec![240u8]));
                let mut stray: Bytes = raw_bytes(&(vec![128u8]));
                let mut overlong: Bytes = Vec::<u8>::with_capacity(4);
                (overlong).push(192u8);
                (overlong).push(175u8);
                let mut truncated: Bytes = Vec::<u8>::with_capacity(4);
                (truncated).push(233u8);
                (truncated).push(97u8);
                if (alpha_splits(&(fs), &((lead).as_slice()))
                    != alpha_splits(&(gs), &((lead).as_slice())))
                {
                    return false;
                };
                if (alpha_splits(&(fs), &((stray).as_slice()))
                    != alpha_splits(&(gs), &((stray).as_slice())))
                {
                    return false;
                };
                if (alpha_splits(&(fs), &((overlong).as_slice()))
                    != alpha_splits(&(gs), &((overlong).as_slice())))
                {
                    return false;
                };
                if (alpha_splits(&(fs), &((truncated).as_slice()))
                    != alpha_splits(&(gs), &((truncated).as_slice())))
                {
                    return false;
                };
                true
            }
            None => false,
        },
        None => false,
    }
}

// pkg/regex/regex_tests.blood:803
/// the compact ASCII alphabet splits UTF-8 exactly like the full page map
#[test]
fn test_regex_tests_803() -> Result<(), TestError> {
    let mut pats: Vec<String> = Vec::<String>::new();
    (pats).push(".|[\\s\\S]".to_owned());
    (pats).push("[^a]|[\\s\\S]".to_owned());
    (pats).push("(?i:[^a])|[\\s\\S]".to_owned());
    (pats).push("fn [a-z_]+\\(|[\\s\\S]".to_owned());
    (pats).push("struct|enum|[\\s\\S]".to_owned());
    (pats).push("[0-9]{4,}|[\\s\\S]".to_owned());
    for i in 0..(pats).len() {
        assert!(alpha_same(&((pats)[i])));
    }
    Ok(())
}

// pkg/regex/regex_tests.blood:814
/// an exploding ordered subset construction refuses instead of interning it all
#[test]
fn test_regex_tests_814() -> Result<(), TestError> {
    assert!(compiles("(a|b)*a"));
    assert!(!(compiles("(a|b)*a(a|b){20}")));
    assert!((split("(a|b)*a(a|b){20}|[\\s\\S]", "a") == "REFUSED"));
    assert!((found(".", "é") == "0-2"));
    assert!((found("[^a]", "é") == "0-2"));
    assert!((found("(?i:[^a])", "é") == "0-2"));
    assert!((found_all(".", "é東") == "0-2,2-5"));
    assert!((found("fn [a-z_]+\\(", "fn main(x)") == "0-8"));
    assert!((found("^[a-z_]+:", "hello:") == "0-6"));
    Ok(())
}

// pkg/regex/regex_tests.blood:826
/// a broken lead byte is never decoded as a wide scalar
#[test]
fn test_regex_tests_826() -> Result<(), TestError> {
    let mut got: Option<Compiled> =
        match (|| -> Result<_, Refused> { Ok({ Some((pattern("é+|[\\s\\S]", &(wide())))?) }) })() {
            Ok(value) => value,
            Err(Refused {
                from: _,
                to: _,
                why: _,
            }) => None,
        };
    match got.clone() {
        Some(comp) => {
            let mut sc: Scanner = scanner(&(comp));
            let mut stray: Bytes = Vec::<u8>::with_capacity(4);
            (stray).push(163u8);
            (stray).push(169u8);
            (stray).push(98u8);
            let mut spur: Bytes = Vec::<u8>::with_capacity(6);
            (spur).push(248u8);
            (spur).push(144u8);
            (spur).push(128u8);
            (spur).push(128u8);
            (spur).push(98u8);
            let mut good: Bytes = Vec::<u8>::with_capacity(3);
            (good).push(195u8);
            (good).push(169u8);
            assert!((wide_class(&(sc), &((stray).as_slice()), 0, 2) == WIDE_NONE));
            assert!((wide_class(&(sc), &((spur).as_slice()), 0, 4) == WIDE_NONE));
            assert!((wide_class(&(sc), &((good).as_slice()), 0, 2) != WIDE_NONE));
            assert!((end(&(sc), &((stray).as_slice()), 0) == 3));
        }
        None => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/regex/regex_tests.blood:855
/// a repeat at the node cap refuses instead of writing past the NFA
#[test]
fn test_regex_tests_855() -> Result<(), TestError> {
    assert!(!(compiles("(((a{64}){64}){4})*")));
    assert!(!(compiles("((((a{64}){64}){4})*|[\\s\\S])")));
    Ok(())
}

// pkg/regex/regex_tests.blood:860
/// an oversized or surrogate \\x{...} is refused, not trapped
#[test]
fn test_regex_tests_860() -> Result<(), TestError> {
    assert!(!(compiles("\\x{10000000000000000}")));
    assert!(!(compiles("\\x{110000}")));
    assert!(!(compiles("\\x{D800}")));
    assert!(!(compiles("\\x{DFFF}")));
    assert!(compiles("\\x{E000}"));
    assert!(compiles("\\x{1F600}"));
    assert!(!(compiles("a{}")));
    assert!(!(compiles("a{,}")));
    assert!(compiles("a{0}"));
    assert!(compiles("a{0,}"));
    Ok(())
}

// pkg/regex/regex_tests.blood:874
pub fn mat_wide(mut p: &str) -> Option<Matcher> {
    match (|| -> Result<_, Refused> {
        Ok({
            Some(
                (Matcher_compile_with_unicode(
                    &(p),
                    &(wide()),
                    CompileOptions {
                        unicode: true,
                        ucp: false,
                        word: false,
                        budget: BudgetMode::ConstBounded,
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

// pkg/regex/regex_tests.blood:881
pub fn hits_wide(mut p: &str, mut s: &str) -> bool {
    match mat_wide(&(p)) {
        Some(m) => {
            let mut data: Bytes = bytes_of(&(s));
            is_match_bytes(&(m), &((data).as_slice()))
        }
        None => false,
    }
}

// pkg/regex/regex_tests.blood:892
pub fn search_wide(mut p: &str, mut s: &str) -> bool {
    match mat_wide(&(p)) {
        Some(m) => is_match(&(m), &(s)),
        None => false,
    }
}

// pkg/regex/regex_tests.blood:898
pub fn byte_parity(mut p: &str, mut lines: &Vec<String>) -> bool {
    match mat(&(p)) {
        Some(m) => {
            for i in 0..(*lines).len() {
                let mut data: Bytes = bytes_of(&((*lines)[i]));
                if (is_match_bytes(&(m), &((data).as_slice())) != is_match(&(m), &((*lines)[i]))) {
                    return false;
                };
            }
            true
        }
        None => false,
    }
}

// pkg/regex/regex_tests.blood:911
/// a pattern holding a wide scalar never takes the flat byte scan
#[test]
fn test_regex_tests_911() -> Result<(), TestError> {
    let mut pats: Vec<String> = Vec::<String>::new();
    (pats).push("é".to_owned());
    (pats).push("[^é]".to_owned());
    (pats).push("é|東".to_owned());
    (pats).push("é+".to_owned());
    let mut lines: Vec<String> = Vec::<String>::new();
    (lines).push("é".to_owned());
    (lines).push("xéy".to_owned());
    (lines).push("e".to_owned());
    (lines).push("ab".to_owned());
    (lines).push("東京".to_owned());
    (lines).push("東 and é".to_owned());
    (lines).push("".to_owned());
    for i in 0..(pats).len() {
        match mat(&((pats)[i])) {
            Some(m) => {
                assert!(!(m.fast))
            }
            None => {
                assert!(false)
            }
        };
        assert!(byte_parity(&((pats)[i]), &(lines)));
    }
    assert!(hits_bytes("é", &(text_buf("xéy"))));
    assert!(!(hits_bytes("é", &(text_buf("e")))));
    assert!(hits_bytes("é", &(text_buf("é"))));
    assert!(!(hits_bytes("[^é]", &(text_buf("é")))));
    assert!(hits_bytes("[^é]", &(text_buf("ab"))));
    assert!(!(hits_bytes("é|東", &(text_buf("x")))));
    assert!(hits_bytes("é|東", &(text_buf("東"))));
    Ok(())
}

// pkg/regex/regex_tests.blood:941
/// a wide class map answers \\p through the byte scan too
#[test]
fn test_regex_tests_941() -> Result<(), TestError> {
    let mut pats: Vec<String> = Vec::<String>::new();
    (pats).push("\\p{L}+".to_owned());
    (pats).push("\\p{Lo}+".to_owned());
    let mut lines: Vec<String> = Vec::<String>::new();
    (lines).push("héllo".to_owned());
    (lines).push("h3llo".to_owned());
    (lines).push("東京".to_owned());
    (lines).push("東1".to_owned());
    for i in 0..(pats).len() {
        match mat_wide(&((pats)[i])) {
            Some(m) => {
                assert!(!(m.fast));
                for j in 0..(lines).len() {
                    let mut data: Bytes = bytes_of(&((lines)[j]));
                    assert!(
                        (is_match_bytes(&(m), &((data).as_slice()))
                            == is_match(&(m), &((lines)[j])))
                    );
                }
            }
            None => {
                assert!(false)
            }
        };
    }
    assert!(hits_wide("\\p{L}+", "héllo"));
    assert!(hits_wide("\\p{L}+", "h3llo"));
    assert!(!(hits_wide("\\p{L}+", "123")));
    assert!(search_wide("\\p{L}+", "héllo"));
    Ok(())
}

// pkg/regex/regex_tests.blood:968
/// the wide column reaches the scanner's own row, not an ASCII slot
#[test]
fn test_regex_tests_968() -> Result<(), TestError> {
    assert!((split(".|[\\s\\S]", "é") == "é"));
    assert!((split("é|[\\s\\S]", "éxé") == "é|x|é"));
    assert!((split("[\\s\\S]", "é東京") == "é|東|京"));
    assert!((split("é+|[\\s\\S]", "ééx") == "éé|x"));
    assert!((split("[^x]|[\\s\\S]", "é金") == "é|金"));
    assert!((split_wide("\\p{L}+|[\\s\\S]", "hé!") == "hé|!"));
    Ok(())
}

// pkg/regex/regex_tests.blood:978
pub fn split_wide(mut p: &str, mut s: &str) -> String {
    let mut got: Option<Compiled> =
        match (|| -> Result<_, Refused> { Ok({ Some((pattern(&(p), &(wide())))?) }) })() {
            Ok(value) => value,
            Err(Refused {
                from: _,
                to: _,
                why: _,
            }) => None,
        };
    match got.clone() {
        Some(c) => pieces(&(c), &(s)),
        None => "REFUSED".to_owned(),
    }
}

// pkg/regex/regex_tests.blood:988
/// a flat scan matches valid prefixes before invalid UTF-8 without consuming broken bytes
#[test]
fn test_regex_tests_988() -> Result<(), TestError> {
    let mut early: Vec<u8> = Vec::<u8>::new();
    (early).push(97u8);
    (early).push(128u8);
    assert!(hits_bytes("a*", &(early)));
    assert!(!(hits_bytes("a+$", &(early))));
    assert!(!(hits_bytes("^a*$", &(early))));
    assert!(matches!(
        find_bytes(
            &((Matcher_compile_with_unicode(
                "a*$",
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
            &((early).as_slice())
        ),
        Some(Span { lo: 2, hi: 2 })
    ));
    let mut pure: Vec<u8> = Vec::<u8>::new();
    (pure).push(97u8);
    (pure).push(98u8);
    (pure).push(128u8);
    assert!(hits_bytes("a.*", &(pure)));
    assert!(hits_bytes("a[\\s\\S]*", &(pure)));
    assert!(!(hits_bytes("a.*$", &(pure))));
    let mut m_dot: Matcher = (Matcher_compile_with_unicode(
        "a.*",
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
    let mut sp: Option<Span> = find_bytes(&(m_dot), &((pure).as_slice()));
    assert!(matches!(sp, Some(Span { lo: 0, hi: 2 })));
    let mut tail: Vec<u8> = Vec::<u8>::new();
    (tail).push(97u8);
    (tail).push(240u8);
    (tail).push(159u8);
    assert!(hits_bytes("a*", &(tail)));
    assert!(hits_bytes("a*", &(text_buf("aaa"))));
    assert!(hits_bytes("a.*", &(text_buf("abc"))));
    let mut good: Vec<u8> = Vec::<u8>::new();
    (good).push(97u8);
    (good).push(195u8);
    (good).push(169u8);
    assert!(hits_bytes("a*", &(good)));
    Ok(())
}

// pkg/regex/regex_tests.blood:1021
/// prefilter extracts fixed-gap pairs, rare single bytes with masks, and stays None when optional
#[test]
fn test_regex_tests_1021() -> Result<(), TestError> {
    let mut dm: Matcher = (Matcher_compile_with_unicode(
        "[0-9]{4}-[0-9]{2}-[0-9]{2}",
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
    match dm.prefilter {
        Prefilter::Pair {
            first: first,
            b2: b2,
            fold2: fold2,
            gap: gap,
            min_after2: min_after2,
            prev2: prev2,
            next2: next2,
        } => {
            assert!(((((first.b == b'-') && !(first.fold)) && (b2 == 45u8)) && !(fold2)));
            assert!((((gap == 3) && (first.min_before == 4)) && (min_after2 == 2)));
            assert!(
                ((ByteMask_allows(first.prev, 48u8) && ByteMask_allows(first.prev, 57u8))
                    && !(ByteMask_allows(first.prev, 45u8)))
            );
            assert!(
                ((ByteMask_allows(prev2, 53u8) && ByteMask_allows(next2, 49u8))
                    && !(ByteMask_allows(next2, 97u8)))
            );
        }
        _ => {
            assert!(false)
        }
    };
    let mut rm: Matcher = (Matcher_compile_with_unicode(
        "([0-9]{2}-){2}",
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
    assert!(matches!(rm.prefilter, Prefilter::Pair { .. }));
    let mut vm: Matcher = (Matcher_compile_with_unicode(
        ".*[0-9]{4}-[0-9]{2}-[0-9]{2}",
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
    match vm.prefilter {
        Prefilter::Pair {
            first: first,
            b2: b2,
            fold2: _,
            gap: gap,
            min_after2: _,
            prev2: _,
            next2: _,
        } => {
            assert!((((first.b == b'-') && (b2 == 45u8)) && (gap == 3)));
        }
        _ => {
            assert!(false)
        }
    };
    let mut em: Matcher = (Matcher_compile_with_unicode(
        "\\w+@\\w+\\.\\w+",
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
    match em.prefilter {
        Prefilter::Byte {
            anchor: anchor,
            has_after: has_after,
            after_b: after_b,
            after_fold: after_fold,
            after_gap: after_gap,
        } => {
            assert!(
                ((((anchor.b == b'@') && !(anchor.fold)) && (anchor.min_before == 1))
                    && (anchor.min_after == 3))
            );
            assert!((ByteMask_allows(anchor.prev, 97u8) && !(ByteMask_allows(anchor.prev, 32u8))));
            assert!((((has_after && (after_b == 46u8)) && !(after_fold)) && (after_gap == 2)));
        }
        _ => {
            assert!(false)
        }
    };
    let mut um: Matcher = (Matcher_compile_with_unicode(
        "[a-f0-9]{8}-[a-f0-9]{4}",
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
    match um.prefilter {
        Prefilter::Byte {
            anchor: anchor,
            has_after: has_after,
            after_b: _,
            after_fold: _,
            after_gap: _,
        } => {
            assert!(
                ((((anchor.b == b'-') && !(has_after)) && (anchor.min_before == 8))
                    && (anchor.min_after == 4))
            );
            assert!((ByteMask_allows(anchor.prev, 102u8) && !(ByteMask_allows(anchor.prev, 62u8))));
            assert!((ByteMask_allows(anchor.next, 48u8) && !(ByteMask_allows(anchor.next, 62u8))));
        }
        _ => {
            assert!(false)
        }
    };
    let mut fm: Matcher = (Matcher_compile_with_unicode(
        "(?i)[0-9]+foo[0-9]+",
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
    match fm.prefilter {
        Prefilter::Pair {
            first: first,
            b2: b2,
            fold2: fold2,
            gap: _,
            min_after2: _,
            prev2: _,
            next2: _,
        } => {
            assert!(((first.fold && fold2) && ((first.b == b'f') || (b2 == 102u8))));
        }
        _ => {
            assert!(false)
        }
    };
    let mut om: Matcher = (Matcher_compile_with_unicode(
        "[0-9]{4}x?-[0-9]{2}",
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
    match om.prefilter {
        Prefilter::Byte {
            anchor: anchor,
            has_after: _,
            after_b: _,
            after_fold: _,
            after_gap: _,
        } => {
            assert!((anchor.b == b'-'));
            assert!(
                ((ByteMask_allows(anchor.prev, 57u8) && ByteMask_allows(anchor.prev, 120u8))
                    && !(ByteMask_allows(anchor.prev, 121u8)))
            );
        }
        _ => {
            assert!(false)
        }
    };
    assert!(matches!(
        ((Matcher_compile_with_unicode(
            "[0-9]{4,}",
            &(ascii()),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?)
        .prefilter,
        Prefilter::None
    ));
    assert!(matches!(
        ((Matcher_compile_with_unicode(
            "a*",
            &(ascii()),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?)
        .prefilter,
        Prefilter::None
    ));
    assert!(matches!(
        ((Matcher_compile_with_unicode(
            "foo|bar",
            &(ascii()),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?)
        .prefilter,
        Prefilter::None
    ));
    assert!(matches!(
        ((Matcher_compile_with_unicode(
            "a{0}",
            &(ascii()),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?)
        .prefilter,
        Prefilter::None
    ));
    Ok(())
}

// pkg/regex/regex_tests.blood:1095
/// case-insensitive single-scalar escapes fold while class escapes stay unfolded
#[test]
fn test_regex_tests_1095() -> Result<(), TestError> {
    assert!((whole("\\x6A", "j") && !(whole("\\x6A", "J"))));
    assert!(((whole("(?i)\\x6A", "j") && whole("(?i)\\x6A", "J")) && !(whole("(?i)\\x6A", "k"))));
    assert!((whole("(?i)\\x4A", "j") && whole("(?i)\\x4A", "J")));
    assert!((whole("(?i)\\x{006A}", "j") && whole("(?i)\\x{006A}", "J")));
    assert!((whole("(?i)\\x6A(?-i)\\x6A", "Jj") && !(whole("(?i)\\x6A(?-i)\\x6A", "JJ"))));
    assert!(
        ((whole("(?i)[\\x61-\\x63]", "A") && whole("(?i)[\\x61-\\x63]", "b"))
            && !(whole("(?i)[\\x61-\\x63]", "d")))
    );
    assert!((whole("(?i)\\d", "5") && !(whole("(?i)\\d", "a"))));
    assert!((whole("(?i)\\s", " ") && !(whole("(?i)\\s", "a"))));
    assert!(((whole("(?i)\\w", "Z") && whole("(?i)\\w", "z")) && !(whole("(?i)\\w", "-"))));
    let mut m: Matcher = (Matcher_compile_with_unicode(
        "(?i)[0-9]+\\x6A[0-9]+",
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
    assert!(((is_match(&(m), "1j2") && is_match(&(m), "1J2")) && !(is_match(&(m), "1k2"))));
    Ok(())
}

// pkg/regex/regex_tests.blood:1114
/// transitive simple case folding closes S<->ſ and K<->K
#[test]
fn test_regex_tests_1114() -> Result<(), TestError> {
    assert!((whole_wide("(?i)s", "S") && whole_wide("(?i)s", "ſ")));
    assert!((whole_wide("(?i)S", "s") && whole_wide("(?i)S", "ſ")));
    assert!((whole_wide("(?i)ſ", "s") && whole_wide("(?i)ſ", "S")));
    assert!((whole_wide("(?i)[S]", "ſ") && whole_wide("(?i)[ſ]", "S")));
    assert!((whole_wide("(?i)k", "K") && whole_wide("(?i)k", "K")));
    assert!((whole_wide("(?i)K", "k") && whole_wide("(?i)K", "K")));
    assert!((whole_wide("(?i)K", "k") && whole_wide("(?i)K", "K")));
    Ok(())
}

// pkg/regex/regex_tests.blood:1124
/// refused spans stay within pattern text bounds on truncated inputs
#[test]
fn test_regex_tests_1124() -> Result<(), TestError> {
    let mut cases: [String; 9] = [
        "(?<".to_owned(),
        "(?P".to_owned(),
        "\\x".to_owned(),
        "\\x1".to_owned(),
        "\\x{".to_owned(),
        "\\x{110000".to_owned(),
        "\\".to_owned(),
        "a{".to_owned(),
        "a{1,".to_owned(),
    ];
    for i in 0..9 {
        let mut pat: String = (cases)[i].clone();
        let mut ok: bool = match (|| -> Result<_, Refused> {
            Ok({
                let _ = (parse(&(pat), &(ascii())))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(Refused {
                from: from,
                to: to,
                why: _,
            }) => ((from <= to) && (to <= pat.len())),
        };
        assert!(ok);
    }
    Ok(())
}

// pkg/regex/regex_tests.blood:1139
pub fn mat_uni(mut text: &str) -> Option<Matcher> {
    match (|| -> Result<_, Refused> {
        Ok({
            Some(
                (Matcher_compile(
                    &(text),
                    CompileOptions {
                        unicode: true,
                        ucp: false,
                        word: false,
                        budget: BudgetMode::ConstBounded,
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

// pkg/regex/regex_tests.blood:1146
pub fn whole_uni(mut p: &str, mut s: &str) -> bool {
    match mat_uni(&(p)) {
        Some(m) => Matcher_matches(&(m), &(s)),
        None => false,
    }
}

// pkg/regex/regex_tests.blood:1150
/// POSIX bracket classes: ASCII by default (rg), Unicode properties on request (jq)
#[test]
fn test_regex_tests_1150() -> Result<(), TestError> {
    assert!(!(whole_uni("[[:alpha:]]+", "é")));
    assert!(!(whole_uni("[[:digit:]]+", "٣")));
    let mut m: Matcher = (Matcher_compile(
        "[[:alpha:]]+",
        CompileOptions {
            ucp: true,
            unicode: true,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(
        ((Matcher_matches(&(m), "é") && Matcher_matches(&(m), "Éñ日本"))
            && Matcher_matches(&(m), "abc"))
    );
    assert!(
        !(Matcher_matches(
            &((Matcher_compile(
                "^[[:alpha:]]+$",
                CompileOptions {
                    ucp: true,
                    unicode: true,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "ab1"
        ))
    );
    assert!(Matcher_matches(
        &((Matcher_compile(
            "^[[:digit:]]+$",
            CompileOptions {
                ucp: true,
                unicode: true,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "٣"
    ));
    assert!(Matcher_matches(
        &((Matcher_compile(
            "^[[:upper:]]$",
            CompileOptions {
                ucp: true,
                unicode: true,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "É"
    ));
    assert!(Matcher_matches(
        &((Matcher_compile(
            "^[[:lower:]]$",
            CompileOptions {
                ucp: true,
                unicode: true,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "é"
    ));
    assert!(Matcher_matches(
        &((Matcher_compile(
            "^[[:space:]]$",
            CompileOptions {
                ucp: true,
                unicode: true,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "\u{00a0}"
    ));
    assert!(Matcher_matches(
        &((Matcher_compile(
            "^[[:^alpha:]]+$",
            CompileOptions {
                ucp: true,
                unicode: true,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "12"
    ));
    assert!(
        !(Matcher_matches(
            &((Matcher_compile(
                "^[[:^alpha:]]+$",
                CompileOptions {
                    ucp: true,
                    unicode: true,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "é"
        ))
    );
    assert!(
        !(Matcher_matches(
            &((Matcher_compile(
                "^[[:ascii:]]$",
                CompileOptions {
                    ucp: true,
                    unicode: true,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "é"
        ))
    );
    let mut search: Matcher = (Matcher_compile(
        "[[:alpha:]]",
        CompileOptions {
            ucp: true,
            unicode: true,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(is_match(&(search), "1é"));
    let mut bad: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile(
                "[[:nope:]]",
                CompileOptions {
                    ucp: true,
                    unicode: true,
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
    assert!(bad);
    Ok(())
}

// pkg/regex/regex_tests.blood:1174
/// builtin UCD 16.0.0 supports Unicode \\w \\d \\s general categories and case folding
#[test]
fn test_regex_tests_1174() -> Result<(), TestError> {
    assert!(whole_uni("\\w+", "café"));
    assert!(whole_uni("\\w+", "naïve"));
    assert!(whole_uni("\\w+", "Привет"));
    assert!(whole_uni("\\w+", "Σωκράτης"));
    assert!(whole_uni("\\w+", "日本語"));
    assert!(whole_uni("\\w+", "٠١٢٣"));
    assert!(whole_uni("\\w", "＿"));
    assert!(whole_uni("\\w+", "e\u{0301}"));
    assert!(whole_uni("\\w", "\u{200d}"));
    assert!(whole_uni("\\w", "Ⓐ"));
    assert!(!(whole_uni("\\w", "²")));
    assert!(!(whole_uni("\\w", "—")));
    assert!(whole_uni("\\w+@\\w+\\.\\w+", "café@résumé.fr"));
    assert!(whole_uni("\\w+@\\w+\\.\\w+", "иван@пример.рф"));
    assert!(whole_uni("\\w+@\\w+\\.\\w+", "太郎@日本.jp"));
    assert!(whole_uni("\\d+", "0123٠١٢٣"));
    assert!(!(whole_uni("\\d", "²")));
    assert!(!(whole_uni("\\d", "Ⅱ")));
    assert!(((whole_uni("\\s", " ") && whole_uni("\\s", "\t")) && whole_uni("\\s", "\u{000b}")));
    assert!(
        ((whole_uni("\\s", "\u{0085}") && whole_uni("\\s", "\u{00a0}"))
            && whole_uni("\\s", "\u{3000}"))
    );
    assert!(!(whole_uni("\\s", "a")));
    assert!(whole_uni("(?i)café", "CAFÉ"));
    assert!(whole_uni("(?i)привет", "ПРИВЕТ"));
    assert!(((whole_uni("(?i)σ", "Σ") && whole_uni("(?i)σ", "ς")) && whole_uni("(?i)Σ", "ς")));
    assert!((whole_uni("(?i)s", "ſ") && whole_uni("(?i)ſ", "S")));
    assert!((whole_uni("(?i)k", "K") && whole_uni("(?i)K", "K")));
    assert!(!(whole_uni("(?i)ss", "ß")));
    assert!((whole_uni("\\p{Lu}", "É") && !(whole_uni("\\p{Lu}", "é"))));
    assert!(whole_uni("\\p{L}+", "日本語café"));
    assert!((whole_uni("\\p{Nd}", "٠") && !(whole_uni("\\p{Nd}", "Ⅱ"))));
    assert!((whole_uni("\\p{P}", "—") && !(whole_uni("\\p{P}", "a"))));
    assert!((whole_uni("\\p{Sc}", "€") && !(whole_uni("\\p{Sc}", "a"))));
    assert!((whole_uni("\\p{Greek}+", "ΑβΓδ") && !(whole_uni("\\p{Greek}", "a"))));
    assert!((whole_uni("\\p{Emoji}", "😀") && !(whole_uni("\\p{Emoji}", "a"))));
    assert!((whole_uni("\\p{Letter}", "é") && !(whole_uni("\\p{Letter}", "7"))));
    assert!(matches!(mat_uni("\\p{NotAProperty}"), None));
    assert!(((is_word_scalar(95u32) && is_word_scalar(0x00E9u32)) && is_word_scalar(0x0410u32)));
    assert!(
        ((is_word_scalar(0x4E2Du32) && is_word_scalar(0xFF3Fu32)) && is_word_scalar(0x1D400u32))
    );
    assert!(
        ((is_word_scalar(0xE0100u32) && !(is_word_scalar(0x00B2u32)))
            && !(is_word_scalar(0x2014u32)))
    );
    assert!((!(is_word_scalar(0x1F600u32)) && !(is_word_scalar(0x0020u32))));
    Ok(())
}

// pkg/regex/regex_tests.blood:1223
/// inline (?-u) and (?u) flags scope ASCII vs Unicode classes and folding
#[test]
fn test_regex_tests_1223() -> Result<(), TestError> {
    assert!((!(whole_uni("(?-u)\\w", "é")) && whole_uni("(?-u)\\w", "a")));
    assert!((!(whole_uni("(?-u)\\d", "٠")) && whole_uni("(?-u)\\d", "7")));
    assert!(
        ((!(whole_uni("(?-u)\\s", "\u{00a0}")) && whole_uni("(?-u)\\s", "\t"))
            && whole_uni("(?-u)\\s", "\u{000b}"))
    );
    assert!(
        ((whole_uni("(?-u)\\W", "é") && whole_uni("(?-u)\\D", "٠"))
            && whole_uni("(?-u)\\S", "\u{00a0}"))
    );
    assert!((whole_uni("(?-u)\\w(?u)\\w", "aé") && !(whole_uni("(?-u)\\w(?u)\\w", "éa"))));
    assert!((whole_uni("(?-u:\\w)\\w", "aé") && !(whole_uni("(?-u:\\w)\\w", "éa"))));
    assert!(
        (whole_uni("(?-u:\\w(?u:\\w)\\w)", "aéb") && !(whole_uni("(?-u:\\w(?u:\\w)\\w)", "aéé")))
    );
    assert!((whole_uni("(?i-u)s", "S") && !(whole_uni("(?i-u)s", "ſ"))));
    assert!((whole_uni("(?i-u)k", "K") && !(whole_uni("(?i-u)k", "K"))));
    assert!((!(whole_uni("(?i-u)é", "É")) && whole_uni("(?iu)é", "É")));
    assert!((whole_uni("(?i)(?-u)s", "S") && !(whole_uni("(?i)(?-u)s", "ſ"))));
    assert!((!(whole_uni("(?i)(?-u:s)", "ſ")) && whole_uni("(?i)(?-u:s)s", "Sſ")));
    assert!(
        ((!(whole_uni("(?u-i)É", "é")) && !(whole_uni("(?-iu)S", "s")))
            && !(whole_uni("(?-ui)S", "s")))
    );
    let mut m_asc: Matcher = (Matcher_compile(
        "(?-u)\\w+@\\w+\\.\\w+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(m_asc.fast);
    assert!((is_match(&(m_asc), "a@b.c") && !(is_match(&(m_asc), "café@résumé.fr"))));
    assert!(matches!(mat_uni("(?-)a"), None));
    assert!(matches!(mat_uni("(?-:a)"), None));
    assert!(matches!(mat_uni("(?--u)a"), None));
    assert!(matches!(mat_uni("(?-u)\\p{Lu}"), None));
    assert!(matches!(mat_uni("(?-u:\\P{L})"), None));
    assert!(whole_uni("(?m)a", "a"));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "(?m)^a",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "b\na"
        ),
        Some(Span { lo: 2, hi: 3 })
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "(?m)a$",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "a\nb"
        ),
        Some(Span { lo: 0, hi: 1 })
    ));
    Ok(())
}

// pkg/regex/regex_tests.blood:1254
/// pattern_unicode compiles o200k and cl100k splitters with exact tables
#[test]
fn test_regex_tests_1254() -> Result<(), TestError> {
    let mut o200k: String = "[^\\r\\n\\p{L}\\p{N}]?[\\p{Lu}\\p{Lt}\\p{Lm}\\p{Lo}\\p{M}]*[\\p{Ll}\\p{Lm}\\p{Lo}\\p{M}]+(?i:'s|'t|'re|'ve|'m|'ll|'d)?|[^\\r\\n\\p{L}\\p{N}]?[\\p{Lu}\\p{Lt}\\p{Lm}\\p{Lo}\\p{M}]+[\\p{Ll}\\p{Lm}\\p{Lo}\\p{M}]*(?i:'s|'t|'re|'ve|'m|'ll|'d)?|\\p{N}{1,3}| ?[^\\s\\p{L}\\p{N}]+[\\r\\n/]*|\\s*[\\r\\n]+|\\s+(?!\\S)|\\s+".to_owned();
    let mut cl100k: String = "'(?i:[sdmt]|ll|ve|re)|[^\\r\\n\\p{L}\\p{N}]?+\\p{L}++|\\p{N}{1,3}+| ?[^\\s\\p{L}\\p{N}]++[\\r\\n]*+|\\s++$|\\s*[\\r\\n]|\\s+(?!\\S)|\\s".to_owned();
    let mut oc: Compiled = (pattern_unicode(&(o200k)))?;
    let mut cc: Compiled = (pattern_unicode(&(cl100k)))?;
    assert!((pieces(&(oc), "It's it'ſ 1234 東京  \n") == "It's| it'ſ| |123|4| 東京|  \n"));
    assert!((pieces(&(cc), "It's it'ſ 1234 東京  \n") == "It|'s| it|'ſ| |123|4| 東京|  \n"));
    let mut os: Scanner = scanner(&(oc));
    let mut cs: Scanner = scanner(&(cc));
    assert!(
        ((((os.runs).len() == 20) && ((os.edges).len() == (20 * 256))) && (os.eof == (128 + 19)))
    );
    assert!(
        ((((cs.runs).len() == 17) && ((cs.edges).len() == (17 * 256))) && (cs.eof == (128 + 11)))
    );
    let mut bad_anchor: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (pattern_unicode("^a|."))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: _,
            to: _,
            why: _,
        }) => true,
    };
    let mut bad_empty: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (pattern_unicode("a*"))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: _,
            to: _,
            why: _,
        }) => true,
    };
    assert!((bad_anchor && bad_empty));
    Ok(())
}

// pkg/regex/regex_tests.blood:1271
/// cached decode_gc matches general_ranges for categories, Cn, and unknown names
#[test]
fn test_regex_tests_1271() -> Result<(), TestError> {
    let mut tbl: Vec<usize> = decode_gc();
    let mut names: [String; 15] = [
        "L".to_owned(),
        "Lu".to_owned(),
        "Ll".to_owned(),
        "Lt".to_owned(),
        "Lm".to_owned(),
        "Lo".to_owned(),
        "M".to_owned(),
        "N".to_owned(),
        "Nd".to_owned(),
        "P".to_owned(),
        "S".to_owned(),
        "Z".to_owned(),
        "C".to_owned(),
        "Cn".to_owned(),
        "Latin".to_owned(),
    ];
    {
        let mut ts: &[usize] = (&(tbl)[0..(tbl).len()]);
        for k in 0..15 {
            let mut name: String = (names)[k].clone();
            let mut mask: usize = gc_mask(&(name));
            let mut want: Vec<Chars> = general_ranges(&(name));
            let mut got: Vec<Chars> = general_ranges_from(&(ts), mask);
            assert!(((got).len() == (want).len()));
            for i in 0..(want).len() {
                assert!(((((got)[i]).lo == ((want)[i]).lo) && (((got)[i]).hi == ((want)[i]).hi)));
            }
        }
    };
    assert!((gc_mask("Latin") == 0));
    Ok(())
}

// pkg/regex/regex_tests.blood:1290
/// unicode flat DFA accelerates caf\\w+ with exact skip, leftmost-longest, and UTF-8 checks
#[test]
fn test_regex_tests_1290() -> Result<(), TestError> {
    let mut mc: Matcher = (Matcher_compile(
        "caf\\w+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((!(mc.fast) && ((mc.fwd.trans).len() > 0)) && ((mc.un.trans).len() > 0)));
    assert!(matches!(mc.skip, SkipKind::Byte { b: 99u8 }));
    let mut mi: Matcher = (Matcher_compile(
        "(?i)caf\\w+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(mi.skip, SkipKind::Byte2 { a: 67u8, b: 99u8 }));
    let mut ms: Matcher = (Matcher_compile(
        "(?i)saf\\w+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(ms.skip, SkipKind::None));
    let mut sf_bytes: Vec<u8> = text_buf("xxxxxxxxxxxxxxxxſafé");
    assert!(is_match_bytes(&(ms), &((sf_bytes).as_slice())));
    let mut me: Matcher = (Matcher_compile(
        "é\\w+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(((!(me.fast) && ((me.un.trans).len() > 0)) && (matches!(me.skip, SkipKind::None))));
    let mut samples: [String; 8] = [
        "served café latte résumé naïve über München".to_owned(),
        "checked caf-bar non-word dash caf! end".to_owned(),
        "service latency client café 東京 caf42".to_owned(),
        "café".to_owned(),
        "caf".to_owned(),
        "prefix 東京 café tail".to_owned(),
        "CAFÉ and Café and café".to_owned(),
        "".to_owned(),
    ];
    for i in 0..8 {
        let mut s: String = (samples)[i].clone();
        let mut b: Vec<u8> = text_buf(&(s));
        let mut slow: Option<Span> = search_slow(&(mc), &(s), 0);
        let mut fast: Option<Span> = find(&(mc), &(s));
        match (slow, fast) {
            (None, None) => {
                assert!((!(is_match(&(mc), &(s))) && !(is_match_bytes(&(mc), &((b).as_slice())))))
            }
            (Some(a), Some(c)) => {
                assert!(
                    ((((a.lo == c.lo) && (a.hi == c.hi)) && is_match(&(mc), &(s)))
                        && is_match_bytes(&(mc), &((b).as_slice())))
                );
            }
            _ => {
                assert!(false)
            }
        };
    }
    let mut all: Vec<Span> = find_all(&(mc), "service café and caf-no and caf99!");
    assert!(
        ((((((all).len() == 2) && (((all)[0]).lo == 8)) && (((all)[0]).hi == 13))
            && (((all)[1]).lo == 29))
            && (((all)[1]).hi == 34))
    );
    let mut bad_pre: Vec<u8> = text_buf("xxxxxxxxxxxxxxxx");
    (bad_pre).push(0xffu8);
    let mut caf_b: Vec<u8> = text_buf("café");
    for k in 0..(caf_b).len() {
        (bad_pre).push((caf_b)[k]);
    }
    assert!(is_match_bytes(&(mc), &((bad_pre).as_slice())));
    assert!(matches!(
        find_bytes(&(mc), &((bad_pre).as_slice())),
        Some(Span { lo: 17, hi: 22 })
    ));
    let mut bad_mid: Vec<u8> = text_buf("caf");
    (bad_mid).push(0xc3u8);
    (bad_mid).push(0x28u8);
    assert!(!(is_match_bytes(&(mc), &((bad_mid).as_slice()))));
    assert!(matches!(find_bytes(&(mc), &((bad_mid).as_slice())), None));
    let mut bad_post: Vec<u8> =
        text_buf("café latte résumé xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx");
    (bad_post).push(0xe0u8);
    (bad_post).push(0x80u8);
    (bad_post).push(0x80u8);
    assert!(is_match_bytes(&(mc), &((bad_post).as_slice())));
    assert!(matches!(
        find_bytes(&(mc), &((bad_post).as_slice())),
        Some(Span { lo: 0, hi: 5 })
    ));
    Ok(())
}

// pkg/regex/regex_tests.blood:1348
/// flat search_fast matches search_slow on overlapping leftmost-longest, lookahead, and budget fallback
#[test]
fn test_regex_tests_1348() -> Result<(), TestError> {
    let mut pats: [String; 6] = [
        "abcd|bc".to_owned(),
        "a(?!b)".to_owned(),
        "b|$".to_owned(),
        "a*".to_owned(),
        "^$".to_owned(),
        "a+b|c".to_owned(),
    ];
    let mut long_ac: String = "".to_owned();
    for _i in 0..100 {
        (long_ac).push_str("a");
    }
    (long_ac).push_str("c");
    let mut inputs: [String; 7] = [
        "abcd".to_owned(),
        "abce".to_owned(),
        "aba".to_owned(),
        "x".to_owned(),
        "bbb".to_owned(),
        "".to_owned(),
        long_ac.to_owned(),
    ];
    for pi in 0..6 {
        let mut m: Matcher = (Matcher_compile(
            &((pats)[pi]),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        for ii in 0..7 {
            let mut s: String = (inputs)[ii].clone();
            let mut a: Option<Span> = search_slow(&(m), &(s), 0);
            let mut b: Option<Span> = find(&(m), &(s));
            match (a, b) {
                (None, None) => {
                    assert!(!(is_match(&(m), &(s))))
                }
                (Some(x), Some(y)) => {
                    assert!((((x.lo == y.lo) && (x.hi == y.hi)) && is_match(&(m), &(s))))
                }
                _ => {
                    assert!(false)
                }
            };
        }
    }
    Ok(())
}

// pkg/regex/regex_tests.blood:1370
pub fn span_eq(mut a: Option<Span>, mut b: Option<Span>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => ((x.lo == y.lo) && (x.hi == y.hi)),
        _ => false,
    }
}

// pkg/regex/regex_tests.blood:1378
pub fn push_str_bytes(mut dst: &mut Vec<u8>, mut s: &str) -> () {
    for i in 0..(*s).len() {
        (*dst).push((s).as_bytes()[i]);
    }
}

// pkg/regex/regex_tests.blood:1382
/// search_fast preserves exact P*Q and P?Q prefix spans against search_slow oracle
#[test]
fn test_regex_tests_1382() -> Result<(), TestError> {
    let mut ma: Matcher = (Matcher_compile(
        "a*b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(ma), "aaab"), Some(Span { lo: 0, hi: 4 })));
    assert!(matches!(
        find(&(ma), "xxxaaab"),
        Some(Span { lo: 3, hi: 7 })
    ));
    assert!(matches!(find(&(ma), "b"), Some(Span { lo: 0, hi: 1 })));
    let mut row: u32 = (1u32 << (ma.un.shift as u32));
    let mut cls_a: usize = ((ma.alphabet.ascii)[97] as usize);
    assert!((((ma.un.trans)[((row as usize) + cls_a)] & STATE_MASK) != row));
    let mut mq: Matcher = (Matcher_compile(
        "a?b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(mq), "ab"), Some(Span { lo: 0, hi: 2 })));
    assert!(matches!(find(&(mq), "aab"), Some(Span { lo: 1, hi: 3 })));
    assert!(matches!(find(&(mq), "b"), Some(Span { lo: 0, hi: 1 })));
    let mut mnum: Matcher = (Matcher_compile(
        "[0-9]*\\.[0-9]+",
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
        find(&(mnum), "123.45"),
        Some(Span { lo: 0, hi: 6 })
    ));
    assert!(matches!(find(&(mnum), "x.5"), Some(Span { lo: 1, hi: 3 })));
    let mut pats: [String; 14] = [
        "a*b".to_owned(),
        "a?b".to_owned(),
        "(ab)*c".to_owned(),
        "(ab)?c".to_owned(),
        "[0-9]*foo".to_owned(),
        "[0-9]*\\.[0-9]+".to_owned(),
        "\\s*fn".to_owned(),
        "(a|b)*c".to_owned(),
        "a*b|c".to_owned(),
        "a*$".to_owned(),
        "x*y?z*w".to_owned(),
        "caf\\w+".to_owned(),
        "(?i)caf\\w+".to_owned(),
        "é*\\w+".to_owned(),
    ];
    let mut long_a: String = "".to_owned();
    for _i in 0..80 {
        (long_a).push_str("a");
    }
    (long_a).push_str("b");
    let mut long_pad: String = "zzzzzzzzzzzzzzzzzzzz".to_owned();
    for _i in 0..25 {
        (long_pad).push_str("a");
    }
    (long_pad).push_str("c");
    let mut inputs: [String; 12] = [
        "".to_owned(),
        "b".to_owned(),
        "ab".to_owned(),
        "aab".to_owned(),
        "aaab".to_owned(),
        "xxxaaab".to_owned(),
        "xababc".to_owned(),
        "abababac".to_owned(),
        "123.45  007foo   fn café CAFÉ ééword".to_owned(),
        "xxxyzzzw".to_owned(),
        long_a.to_owned(),
        long_pad.to_owned(),
    ];
    for pi in 0..14 {
        let mut m: Matcher = (Matcher_compile(
            &((pats)[pi]),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        for ii in 0..12 {
            let mut s: String = (inputs)[ii].clone();
            let mut slow: Option<Span> = search_slow(&(m), &(s), 0);
            let mut fast: Option<Span> = find(&(m), &(s));
            assert!(span_eq(slow, fast));
            let mut b: Vec<u8> = text_buf(&(s));
            assert!((is_match(&(m), &(s)) == (matches!(slow, Some(_)))));
            assert!((is_match_bytes(&(m), &((b).as_slice())) == (matches!(slow, Some(_)))));
            assert!(span_eq(find_bytes(&(m), &((b).as_slice())), slow));
        }
    }
    Ok(())
}

// pkg/regex/regex_tests.blood:1430
/// bytes search matches valid UTF-8 spans across invalid bytes without matching broken bytes
#[test]
fn test_regex_tests_1430() -> Result<(), TestError> {
    let mut mfoo: Matcher = (Matcher_compile(
        "foo[0-9]+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut d1: Vec<u8> = Vec::<u8>::new();
    (d1).push(0xffu8);
    push_str_bytes(&mut (d1), " foo123");
    assert!(is_match_bytes(&(mfoo), &((d1).as_slice())));
    assert!(matches!(
        find_bytes(&(mfoo), &((d1).as_slice())),
        Some(Span { lo: 2, hi: 8 })
    ));
    let mut latin: Vec<u8> = Vec::<u8>::new();
    push_str_bytes(&mut (latin), "/* M");
    (latin).push(0xfcu8);
    push_str_bytes(&mut (latin), "ller */ foo42 ");
    (latin).push(0xfeu8);
    push_str_bytes(&mut (latin), " foo99");
    let mut spans: Vec<Span> = find_all_bytes(&(mfoo), &((latin).as_slice()));
    assert!(((spans).len() == 2));
    assert!(((((spans)[0]).lo == 13) && (((spans)[0]).hi == 18)));
    assert!(((((spans)[1]).lo == 21) && (((spans)[1]).hi == 26)));
    let mut class_pats: [String; 8] = [
        ".".to_owned(),
        "\\w".to_owned(),
        "\\W".to_owned(),
        "\\s".to_owned(),
        "\\S".to_owned(),
        "\\d".to_owned(),
        "\\D".to_owned(),
        "[^a]".to_owned(),
    ];
    let mut bad_sur: Vec<u8> = Vec::<u8>::new();
    (bad_sur).push(0xedu8);
    (bad_sur).push(0xa0u8);
    (bad_sur).push(0x80u8);
    let mut bad_ov2: Vec<u8> = Vec::<u8>::new();
    (bad_ov2).push(0xc0u8);
    (bad_ov2).push(0xafu8);
    let mut bad_ov3: Vec<u8> = Vec::<u8>::new();
    (bad_ov3).push(0xe0u8);
    (bad_ov3).push(0x80u8);
    (bad_ov3).push(0xafu8);
    let mut bad_hi: Vec<u8> = Vec::<u8>::new();
    (bad_hi).push(0xf4u8);
    (bad_hi).push(0x90u8);
    (bad_hi).push(0x80u8);
    (bad_hi).push(0x80u8);
    let mut bad_tr: Vec<u8> = Vec::<u8>::new();
    (bad_tr).push(0xf0u8);
    (bad_tr).push(0x9fu8);
    (bad_tr).push(0x98u8);
    let mut bad_ff: Vec<u8> = vec![0xffu8];
    let mut bad_cont: Vec<u8> = vec![0x80u8];
    for pi in 0..8 {
        let mut m: Matcher = (Matcher_compile(
            &((class_pats)[pi]),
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
            (!(is_match_bytes(&(m), &((bad_ff).as_slice())))
                && (matches!(find_bytes(&(m), &((bad_ff).as_slice())), None)))
        );
        assert!(
            (!(is_match_bytes(&(m), &((bad_cont).as_slice())))
                && (matches!(find_bytes(&(m), &((bad_cont).as_slice())), None)))
        );
        assert!(
            (!(is_match_bytes(&(m), &((bad_sur).as_slice())))
                && (matches!(find_bytes(&(m), &((bad_sur).as_slice())), None)))
        );
        assert!(
            (!(is_match_bytes(&(m), &((bad_ov2).as_slice())))
                && (matches!(find_bytes(&(m), &((bad_ov2).as_slice())), None)))
        );
        assert!(
            (!(is_match_bytes(&(m), &((bad_ov3).as_slice())))
                && (matches!(find_bytes(&(m), &((bad_ov3).as_slice())), None)))
        );
        assert!(
            (!(is_match_bytes(&(m), &((bad_hi).as_slice())))
                && (matches!(find_bytes(&(m), &((bad_hi).as_slice())), None)))
        );
        assert!(
            (!(is_match_bytes(&(m), &((bad_tr).as_slice())))
                && (matches!(find_bytes(&(m), &((bad_tr).as_slice())), None)))
        );
    }
    let mut bridge: Vec<u8> = Vec::<u8>::new();
    (bridge).push(97u8);
    (bridge).push(0xffu8);
    (bridge).push(98u8);
    let mut bridge_pats: [String; 4] = [
        "a.b".to_owned(),
        "a[^x]b".to_owned(),
        "a\\Sb".to_owned(),
        "a\\Wb".to_owned(),
    ];
    for pi in 0..4 {
        let mut mb: Matcher = (Matcher_compile(
            &((bridge_pats)[pi]),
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
            (!(is_match_bytes(&(mb), &((bridge).as_slice())))
                && (matches!(find_bytes(&(mb), &((bridge).as_slice())), None)))
        );
    }
    let mut pre_bad: Vec<u8> = vec![0xffu8];
    push_str_bytes(&mut (pre_bad), "foo");
    let mut post_bad: Vec<u8> = text_buf("foo");
    (post_bad).push(0xffu8);
    let mut m_hat: Matcher = (Matcher_compile(
        "^foo",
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
        (!(is_match_bytes(&(m_hat), &((pre_bad).as_slice())))
            && (matches!(find_bytes(&(m_hat), &((pre_bad).as_slice())), None)))
    );
    assert!(
        (is_match_bytes(&(m_hat), &((post_bad).as_slice()))
            && (matches!(
                find_bytes(&(m_hat), &((post_bad).as_slice())),
                Some(Span { lo: 0, hi: 3 })
            )))
    );
    let mut m_dol: Matcher = (Matcher_compile(
        "foo$",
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
        (is_match_bytes(&(m_dol), &((pre_bad).as_slice()))
            && (matches!(
                find_bytes(&(m_dol), &((pre_bad).as_slice())),
                Some(Span { lo: 1, hi: 4 })
            )))
    );
    assert!(
        (!(is_match_bytes(&(m_dol), &((post_bad).as_slice())))
            && (matches!(find_bytes(&(m_dol), &((post_bad).as_slice())), None)))
    );
    let mut m_eof: Matcher = (Matcher_compile(
        "$",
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
        (is_match_bytes(&(m_eof), &((bad_ff).as_slice()))
            && (matches!(
                find_bytes(&(m_eof), &((bad_ff).as_slice())),
                Some(Span { lo: 1, hi: 1 })
            )))
    );
    let mut m_emp: Matcher = (Matcher_compile(
        "^$",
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
        (!(is_match_bytes(&(m_emp), &((bad_ff).as_slice())))
            && (matches!(find_bytes(&(m_emp), &((bad_ff).as_slice())), None)))
    );
    let mut m_star: Matcher = (Matcher_compile(
        "a*",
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
        (is_match_bytes(&(m_star), &((bad_ff).as_slice()))
            && (matches!(
                find_bytes(&(m_star), &((bad_ff).as_slice())),
                Some(Span { lo: 0, hi: 0 })
            )))
    );
    let mut m_neg: Matcher = (Matcher_compile(
        "(?!a)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut nb: Vec<u8> = vec![0xffu8];
    (nb).push(98u8);
    assert!(
        (is_match_bytes(&(m_neg), &((nb).as_slice()))
            && (matches!(
                find_bytes(&(m_neg), &((nb).as_slice())),
                Some(Span { lo: 1, hi: 1 })
            )))
    );
    Ok(())
}

// pkg/regex/regex_tests.blood:1506
/// parser deduplicates sets and lifts the 60-atom cliff with multi-word signatures
#[test]
fn test_regex_tests_1506() -> Result<(), TestError> {
    let mut rep: String = "".to_owned();
    for _i in 0..100 {
        (rep).push_str("a");
    }
    let mut pr: Parsed = (parse_unicode(&(rep)))?;
    assert!(((pr.sets).len() == 1));
    let mut mr: Matcher = (Matcher_compile(
        &(rep),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(mr), &(rep)), Some(Span { lo: 0, hi: 100 })));
    let mut long_pat: String = "service=[a-z0-9_-]+ status=[0-9]{3} latency=[0-9]+\\.[0-9]+ms trace=[0-9a-f]{8}-[0-9a-f]{4} host=[a-z0-9.-]+ region=[a-z]{2}-[a-z]+-[0-9]".to_owned();
    assert!((long_pat.len() > 120));
    let mut ml: Matcher = (Matcher_compile(
        &(long_pat),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut line: String = "ok service=api-v2 status=500 latency=12.34ms trace=deadbeef-0123 host=edge.local region=us-east-1 end".to_owned();
    assert!(matches!(find(&(ml), &(line)), Some(Span { lo: 3, hi: 97 })));
    let mut alt12: String = "alpha_one|beta_two|gamma_three|delta_four|epsilon_five|zeta_six|eta_seven|theta_eight|iota_nine|kappa_ten|lambda_eleven|mu_twelve".to_owned();
    let mut ma12: Matcher = (Matcher_compile(
        &(alt12),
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
        find(&(ma12), "hit lambda_eleven ok"),
        Some(Span { lo: 4, hi: 17 })
    ));
    assert!(matches!(
        find(&(ma12), "hit alpha_one ok"),
        Some(Span { lo: 4, hi: 13 })
    ));
    assert!(matches!(
        find(&(ma12), "hit mu_twelve ok"),
        Some(Span { lo: 4, hi: 13 })
    ));
    assert!(matches!(find(&(ma12), "none here"), None));
    let mut letters: [String; 7] = [
        "a".to_owned(),
        "b".to_owned(),
        "c".to_owned(),
        "d".to_owned(),
        "e".to_owned(),
        "f".to_owned(),
        "g".to_owned(),
    ];
    let mut multi: String = "".to_owned();
    for mask in 1..76 {
        if (mask > 1) {
            (multi).push_str("|");
        };
        (multi).push_str("[");
        for bit in 0..7 {
            if (((mask >> bit) & 1) != 0) {
                (multi).push_str(&((letters)[bit]));
            };
        }
        (multi).push_str("]z");
    }
    let mut pm: Parsed = (parse_unicode(&(multi)))?;
    assert!(((pm.sets).len() == 76));
    let mut mm: Matcher = (Matcher_compile(
        &(multi),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(mm), "xxgz"), Some(Span { lo: 2, hi: 4 })));
    assert!(matches!(find(&(mm), "xxaz"), Some(Span { lo: 2, hi: 4 })));
    assert!(matches!(find(&(mm), "xxhz"), None));
    let mut too_many: String = "".to_owned();
    for c in 192..270 {
        (too_many).push_str(&(std_text_from_scalar((c as u32))));
    }
    let mut refused_many: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile(
                &(too_many),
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
    assert!(refused_many);
    Ok(())
}

// pkg/regex/regex_tests.blood:1554
/// word boundaries \\b and \\B match ASCII, Unicode 16.0, inline (?-u), and invalid UTF-8
#[test]
fn test_regex_tests_1554() -> Result<(), TestError> {
    let mut mfoo: Matcher = (Matcher_compile(
        "\\bfoo\\b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_matches(&(mfoo), "foo"));
    assert!(!(Matcher_matches(&(mfoo), "foobar")));
    assert!(matches!(
        find(&(mfoo), "foobar barfoo foo!"),
        Some(Span { lo: 14, hi: 17 })
    ));
    assert!(matches!(find(&(mfoo), "foo_bar"), None));
    let mut mcaf_u: Matcher = (Matcher_compile(
        "\\bcaf\\b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(mcaf_u), "café"), None));
    assert!(matches!(
        find(&(mcaf_u), "caf-bar"),
        Some(Span { lo: 0, hi: 3 })
    ));
    let mut mcafe: Matcher = (Matcher_compile(
        "\\bcafé\\b",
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
        find(&(mcafe), "xx café! yy"),
        Some(Span { lo: 3, hi: 8 })
    ));
    let mut mcaf_a: Matcher = (Matcher_compile(
        "(?-u)\\bcaf\\b",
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
        find(&(mcaf_a), "café"),
        Some(Span { lo: 0, hi: 3 })
    ));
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
    assert!(matches!(find(&(mb), ""), None));
    let mut b_spans: Vec<Span> = find_all(&(mb), "foo bar");
    assert!(((b_spans).len() == 4));
    assert!(
        ((((((b_spans)[0]).lo == 0) && (((b_spans)[1]).lo == 3)) && (((b_spans)[2]).lo == 4))
            && (((b_spans)[3]).lo == 7))
    );
    let mut mB: Matcher = (Matcher_compile(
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
    assert!(matches!(find(&(mB), ""), Some(Span { lo: 0, hi: 0 })));
    let mut B_spans: Vec<Span> = find_all(&(mB), "foo");
    assert!(((((B_spans).len() == 2) && (((B_spans)[0]).lo == 1)) && (((B_spans)[1]).lo == 2)));
    let mut mbad: Matcher = (Matcher_compile(
        "\\b\\B",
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
        (if let None = (find(&(mbad), "foo bar"))
            && let None = (find(&(mbad), ""))
        {
            true
        } else {
            false
        })
    );
    let mut mix_ref: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile(
                "\\b(?-u:\\b)",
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
    assert!(mix_ref);
    let mut wrapped: Vec<u8> = vec![0xffu8];
    push_str_bytes(&mut (wrapped), "foo");
    (wrapped).push(0xffu8);
    assert!(is_match_bytes(&(mfoo), &((wrapped).as_slice())));
    assert!(matches!(
        find_bytes(&(mfoo), &((wrapped).as_slice())),
        Some(Span { lo: 1, hi: 4 })
    ));
    let mut mf_end: Matcher = (Matcher_compile(
        "foo\\b$",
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
        (!(is_match_bytes(&(mf_end), &((wrapped).as_slice())))
            && (matches!(find_bytes(&(mf_end), &((wrapped).as_slice())), None)))
    );
    let mut msp_b: Matcher = (Matcher_compile(
        " \\b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut sp_bad: Vec<u8> = text_buf(" ");
    (sp_bad).push(0xffu8);
    assert!(
        (!(is_match_bytes(&(msp_b), &((sp_bad).as_slice())))
            && (matches!(find_bytes(&(msp_b), &((sp_bad).as_slice())), None)))
    );
    let mut wpats: [String; 8] = [
        "\\bfoo\\b".to_owned(),
        "\\Bbar".to_owned(),
        "foo\\b".to_owned(),
        "^\\bfoo".to_owned(),
        "^\\B ".to_owned(),
        "\\b\\w+\\b".to_owned(),
        "\\b(cat|dog)\\b".to_owned(),
        "\\w++\\b".to_owned(),
    ];
    let mut winputs: [String; 6] = [
        "".to_owned(),
        "foo".to_owned(),
        "foobar".to_owned(),
        " foo bar café ".to_owned(),
        "catdog dog cat".to_owned(),
        "x_foo foo_x".to_owned(),
    ];
    for pi in 0..8 {
        let mut m: Matcher = (Matcher_compile(
            &((wpats)[pi]),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        for ii in 0..6 {
            let mut s: String = (winputs)[ii].clone();
            let mut slow: Option<Span> = search_slow(&(m), &(s), 0);
            let mut fast: Option<Span> = find(&(m), &(s));
            assert!(span_eq(slow, fast));
            let mut b: Vec<u8> = text_buf(&(s));
            assert!((is_match(&(m), &(s)) == (matches!(slow, Some(_)))));
            assert!((is_match_bytes(&(m), &((b).as_slice())) == (matches!(slow, Some(_)))));
            assert!(span_eq(find_bytes(&(m), &((b).as_slice())), slow));
        }
    }
    Ok(())
}

// pkg/regex/regex_tests.blood:1618
pub fn spans_eq(mut a: &Vec<Span>, mut b: &Vec<Span>) -> bool {
    if ((*a).len() != (*b).len()) {
        return false;
    };
    for i in 0..(*a).len() {
        if ((((*a)[i]).lo != ((*b)[i]).lo) || (((*a)[i]).hi != ((*b)[i]).hi)) {
            return false;
        };
    }
    true
}

// pkg/regex/regex_tests.blood:1626
pub fn find_all_slow_str(mut m: &Matcher, mut s: &str) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::<Span>::new();
    {
        let mut at: usize = 0;
        let mut last_end: Option<usize> = None;
        loop {
            if (at > (*s).len()) {
                break out.clone();
            };
            match search_slow(&(*m), &(s), at) {
                Some(sp) => {
                    if (sp.lo == sp.hi) && (last_end == Some(sp.hi)) {
                        let mut step: usize = if (sp.lo < (*s).len()) {
                            (sp.lo + std_text_scalar_len((s).as_bytes()[sp.lo]))
                        } else {
                            ((*s).len() + 1)
                        };
                        {
                            (at, last_end) = (step, last_end);
                            continue;
                        };
                    } else {
                        (out).push(sp);
                        let mut next: usize = if (sp.hi > sp.lo) {
                            sp.hi
                        } else if (sp.lo < (*s).len()) {
                            (sp.lo + std_text_scalar_len((s).as_bytes()[sp.lo]))
                        } else {
                            ((*s).len() + 1)
                        };
                        {
                            (at, last_end) = (next, Some(sp.hi));
                            continue;
                        };
                    };
                }
                None => break out.clone(),
            };
        }
    }
}

// pkg/regex/regex_tests.blood:1646
pub fn find_all_slow_bytes(mut m: &Matcher, mut d: &[u8]) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::<Span>::new();
    {
        let mut at: usize = 0;
        let mut last_end: Option<usize> = None;
        loop {
            if (at > d.len()) {
                break out.clone();
            };
            match bytes_search_slow(&(*m), d, at) {
                Some(sp) => {
                    if (sp.lo == sp.hi) && (last_end == Some(sp.hi)) {
                        {
                            (at, last_end) = (
                                pike_step_empty_mode(d, sp.lo, (*m).prog.byte_mode),
                                last_end,
                            );
                            continue;
                        };
                    } else {
                        (out).push(sp);
                        {
                            (at, last_end) =
                                (pike_advance_mode(d, sp, (*m).prog.byte_mode), Some(sp.hi));
                            continue;
                        };
                    };
                }
                None => break out.clone(),
            };
        }
    }
}

// pkg/regex/regex_tests.blood:1664
pub fn str_oracle_ok(mut m: &Matcher, mut s: &str) -> bool {
    let mut slow_one: Option<Span> = search_slow(&(*m), &(s), 0);
    let mut slow_all: Vec<Span> = find_all_slow_str(&(*m), &(s));
    let mut b: Vec<u8> = text_buf(&(s));
    (((((span_eq(find(&(*m), &(s)), slow_one)
        && span_eq(find_bytes(&(*m), &((b).as_slice())), slow_one))
        && spans_eq(&(find_all(&(*m), &(s))), &(slow_all)))
        && spans_eq(&(find_all_bytes(&(*m), &((b).as_slice()))), &(slow_all)))
        && (is_match(&(*m), &(s)) == (matches!(slow_one, Some(_)))))
        && (is_match_bytes(&(*m), &((b).as_slice())) == (matches!(slow_one, Some(_)))))
}

// pkg/regex/regex_tests.blood:1676
/// lead prefilter extracts exact, folded-pair, and Unicode s/k fold twins soundly
#[test]
fn test_regex_tests_1676() -> Result<(), TestError> {
    let mut m_code: Matcher = (Matcher_compile(
        "\"code\":50[0-9]",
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
        ((matches!(m_code.lead, LeadSkip::Exact { full: false, .. }))
            && (m_code.prog.lead_lit == "\"code\":50"))
    );
    let mut m_caf: Matcher = (Matcher_compile(
        "caf\\w+",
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
        ((matches!(m_caf.lead, LeadSkip::Exact { full: false, .. }))
            && (m_caf.prog.lead_lit == "caf"))
    );
    let mut m_rep: Matcher = (Matcher_compile(
        "a{3,}b",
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
        ((matches!(m_rep.lead, LeadSkip::Exact { full: false, .. }))
            && (m_rep.prog.lead_lit == "aaa"))
    );
    let mut m_rep_eq: Matcher = (Matcher_compile(
        "a{3}b",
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
        ((matches!(m_rep_eq.lead, LeadSkip::Exact { full: true, .. }))
            && (m_rep_eq.prog.lead_lit == "aaab"))
    );
    let mut m_mix_ex: Matcher = (Matcher_compile(
        "foo(?i)bar",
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
        ((matches!(m_mix_ex.lead, LeadSkip::Exact { full: false, .. }))
            && (m_mix_ex.prog.lead_lit == "foo"))
    );
    let mut m_fatal: Matcher = (Matcher_compile(
        "(?i)fatal_error",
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
        ((matches!(
            m_fatal.lead,
            LeadSkip::Fold {
                full: true,
                o1: 5,
                c1: 95u8,
                m1: 0u8,
                o2: 0,
                c2: 102u8,
                m2: 32u8,
                ..
            }
        )) && (m_fatal.prog.lead_lit == "fatal_error"))
    );
    let mut m_wb_fatal: Matcher = (Matcher_compile(
        "(?i)\\b(?:fatal_error)\\b",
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
        ((matches!(m_wb_fatal.lead, LeadSkip::Fold { full: false, .. }))
            && (m_wb_fatal.prog.lead_lit == "fatal_error"))
    );
    let mut m_one: Matcher = (Matcher_compile(
        "(?i)f",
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
        ((matches!(m_one.lead, LeadSkip::Fold { full: true, .. })) && (m_one.prog.lead_lit == "f"))
    );
    let mut m_st_u: Matcher = (Matcher_compile(
        "(?i)status",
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
        m_st_u.lead,
        LeadSkip::Byte3 {
            a: 83u8,
            b: 115u8,
            c: 0xc5u8
        }
    ));
    let mut m_kv_u: Matcher = (Matcher_compile(
        "(?i)kelvin",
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
        m_kv_u.lead,
        LeadSkip::Byte3 {
            a: 75u8,
            b: 107u8,
            c: 0xe2u8
        }
    ));
    let mut m_st_a: Matcher = (Matcher_compile(
        "(?-u)(?i)status",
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
        ((matches!(m_st_a.lead, LeadSkip::Fold { full: true, .. }))
            && (m_st_a.prog.lead_lit == "status"))
    );
    let mut m_kv_a: Matcher = (Matcher_compile(
        "(?-u)(?i)kelvin",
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
        ((matches!(m_kv_a.lead, LeadSkip::Fold { full: true, .. }))
            && (m_kv_a.prog.lead_lit == "kelvin"))
    );
    let mut m_err_st: Matcher = (Matcher_compile(
        "(?i)error_status",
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
        ((matches!(m_err_st.lead, LeadSkip::Fold { full: false, .. }))
            && (m_err_st.prog.lead_lit == "error_"))
    );
    assert!(matches!(
        ((Matcher_compile(
            "a*foo",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?)
        .lead,
        LeadSkip::None
    ));
    assert!(matches!(
        ((Matcher_compile(
            "a?foo",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?)
        .lead,
        LeadSkip::None
    ));
    assert!(matches!(
        ((Matcher_compile(
            "foo|bar",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?)
        .lead,
        LeadSkip::None
    ));
    assert!(matches!(
        ((Matcher_compile(
            "[0-9]{4}",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?)
        .lead,
        LeadSkip::None
    ));
    assert!(matches!(
        ((Matcher_compile(
            "",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?)
        .lead,
        LeadSkip::None
    ));
    assert!(matches!(
        ((Matcher_compile(
            "^\"code\":50[0-9]",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?)
        .lead,
        LeadSkip::None
    ));
    assert!(matches!(
        ((Matcher_compile(
            "a{0}foo",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?)
        .lead,
        LeadSkip::None
    ));
    Ok(())
}

// pkg/regex/regex_tests.blood:1712
/// differential: lead prefilter matches search_slow across exact, icase, twins, overlaps, and \\\\b
#[test]
fn test_regex_tests_1712() -> Result<(), TestError> {
    let mut pats: [String; 14] = [
        "\"code\":50[0-9]".to_owned(),
        "(?i)fatal_error".to_owned(),
        "(?i)status".to_owned(),
        "(?i)kelvin".to_owned(),
        "(?-u)(?i)status".to_owned(),
        "(?i)error_status".to_owned(),
        "(?i)f".to_owned(),
        "(?i)f(?-i)BAR".to_owned(),
        "aaaaab".to_owned(),
        "(?i)aaaaab".to_owned(),
        "(?i)ababa".to_owned(),
        "\\bfoo\\b".to_owned(),
        "(?i)\\b(?:fatal_error)\\b".to_owned(),
        "\\Bfoo".to_owned(),
    ];
    let mut pad60: String = "".to_owned();
    for _i in 0..6 {
        (pad60).push_str("{\"k_1\":200}");
    }
    let mut pad130: String = "".to_owned();
    for _i in 0..10 {
        (pad130).push_str("latency_ms=12 ");
    }
    let mut run_a: String = "".to_owned();
    for _i in 0..40 {
        (run_a).push_str("aA");
    }
    (run_a).push_str("baaaaab");
    let mut inputs: [String; 12] = [
        "".to_owned(),
        "\"code\":50".to_owned(),
        "\"a\":\"b\",\"code\":50x,\"code\":50\"code\":503,\"code\":509".to_owned(),
        format!("{}\"code\":500{}\"code\":507\"code\":50", pad60, pad130),
        "fatal_erro FATAL_ERROR Fatal_Error fAtAl_ErRoR xfatal_error fatal_error_y".to_owned(),
        format!(
            "{}req_id=1 false foo FATAL_ERROR {}Fatal_Error",
            pad130, pad60
        ),
        "Łódź ſtatus STATUS ſtatUſ status — Kelvin KELVIN kelvin KELVIN".to_owned(),
        format!("{}Łódź ERROR_ſtatuſ {}—Kelvin error_status", pad60, pad130),
        format!("fbar Fbar fBAR FBAR {}fBAR {}FBAR", pad60, pad60),
        format!(
            "aaaaaxaaaaab aAaAaAb xbABaBaBAba abABaBa {}aAaAaAaAb",
            pad60
        ),
        run_a.to_owned(),
        format!("foo foobar barfoo caféfoo fooé xfoo foo {}foo xfoo", pad60),
    ];
    for pi in 0..14 {
        let mut m: Matcher = (Matcher_compile(
            &((pats)[pi]),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        for ii in 0..12 {
            assert!(str_oracle_ok(&(m), &((inputs)[ii])));
        }
    }
    let mut mf: Matcher = (Matcher_compile(
        "(?i)fatal_error",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut mc: Matcher = (Matcher_compile(
        "\"code\":50[0-9]",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut prefix: String = "".to_owned();
    for off in 0..78 {
        if (off >= 50) {
            assert!(str_oracle_ok(
                &(mf),
                &(format!("{}FaTaL_eRrOr_tail", prefix))
            ));
            assert!(str_oracle_ok(&(mf), &(format!("{}FaTaL_eRrOr", prefix))));
            assert!(str_oracle_ok(&(mc), &(format!("{}\"code\":504", prefix))));
        };
        (prefix).push_str(
            &(if ((off % 7) == 0) {
                "_".to_owned()
            } else if ((off % 5) == 0) {
                "f".to_owned()
            } else {
                "\"".to_owned()
            }),
        );
    }
    let mut mnul: Matcher = (Matcher_compile(
        "a\\x00b[0-9]",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut nul_in: Vec<u8> = text_buf(&(format!("{}a", pad60)));
    (nul_in).push(0u8);
    push_str_bytes(&mut (nul_in), "b7x");
    assert!(span_eq(
        find_bytes(&(mnul), &((nul_in).as_slice())),
        bytes_search_slow(&(mnul), &((nul_in).as_slice()), 0)
    ));
    assert!(spans_eq(
        &(find_all_bytes(&(mnul), &((nul_in).as_slice()))),
        &(find_all_slow_bytes(&(mnul), &((nul_in).as_slice())))
    ));
    assert!(matches!(
        find_bytes(&(mnul), &((nul_in).as_slice())),
        Some(Span { lo: 66, hi: 70 })
    ));
    Ok(())
}

// pkg/regex/regex_tests.blood:1776
/// differential: lead prefilter skips invalid UTF-8 segments identically to bytes_search_slow
#[test]
fn test_regex_tests_1776() -> Result<(), TestError> {
    let mut pats: [String; 8] = [
        "\"code\":50[0-9]".to_owned(),
        "(?i)fatal_error".to_owned(),
        "(?i)status".to_owned(),
        "(?i)kelvin".to_owned(),
        "aaaaab".to_owned(),
        "(?i)\\b(?:fatal_error)\\b".to_owned(),
        "\\bfoo\\b".to_owned(),
        "\\Bfoo".to_owned(),
    ];
    let mut pad: String = "".to_owned();
    for _i in 0..8 {
        (pad).push_str("latency_ms ");
    }
    let mut d1: Vec<u8> = vec![0xffu8];
    push_str_bytes(&mut (d1), "\"code\":");
    (d1).push(0xffu8);
    push_str_bytes(&mut (d1), "503 ");
    push_str_bytes(&mut (d1), &(pad));
    (d1).push(0x80u8);
    push_str_bytes(&mut (d1), "\"code\":504");
    (d1).push(0xffu8);
    push_str_bytes(&mut (d1), " fatal_");
    (d1).push(0xc3u8);
    push_str_bytes(&mut (d1), "error ");
    (d1).push(0xffu8);
    push_str_bytes(&mut (d1), "FATAL_ERROR");
    (d1).push(0xffu8);
    let mut d2: Vec<u8> = vec![0xc5u8];
    push_str_bytes(&mut (d2), "tatus ");
    (d2).push(0xc5u8);
    (d2).push(0xc5u8);
    push_str_bytes(&mut (d2), "ſtatus");
    (d2).push(0xffu8);
    (d2).push(0xe2u8);
    push_str_bytes(&mut (d2), "elvin ");
    (d2).push(0xe2u8);
    (d2).push(0x84u8);
    push_str_bytes(&mut (d2), "Kelvin");
    (d2).push(0x80u8);
    push_str_bytes(&mut (d2), &(pad));
    push_str_bytes(&mut (d2), "STATUS ");
    (d2).push(0xc0u8);
    (d2).push(0xafu8);
    push_str_bytes(&mut (d2), "kelvin");
    let mut d3: Vec<u8> = text_buf("aaaa");
    (d3).push(0xffu8);
    push_str_bytes(&mut (d3), "aaaaab café");
    (d3).push(0xffu8);
    push_str_bytes(&mut (d3), "foo café");
    (d3).push(0x80u8);
    push_str_bytes(&mut (d3), "foo ");
    (d3).push(0xc3u8);
    push_str_bytes(&mut (d3), "foo xfoo");
    (d3).push(0xffu8);
    push_str_bytes(&mut (d3), "x");
    (d3).push(0xffu8);
    push_str_bytes(&mut (d3), "fatal_error");
    for pi in 0..8 {
        let mut m: Matcher = (Matcher_compile(
            &((pats)[pi]),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        assert!(span_eq(
            find_bytes(&(m), &((d1).as_slice())),
            bytes_search_slow(&(m), &((d1).as_slice()), 0)
        ));
        assert!(spans_eq(
            &(find_all_bytes(&(m), &((d1).as_slice()))),
            &(find_all_slow_bytes(&(m), &((d1).as_slice())))
        ));
        assert!(span_eq(
            find_bytes(&(m), &((d2).as_slice())),
            bytes_search_slow(&(m), &((d2).as_slice()), 0)
        ));
        assert!(spans_eq(
            &(find_all_bytes(&(m), &((d2).as_slice()))),
            &(find_all_slow_bytes(&(m), &((d2).as_slice())))
        ));
        assert!(span_eq(
            find_bytes(&(m), &((d3).as_slice())),
            bytes_search_slow(&(m), &((d3).as_slice()), 0)
        ));
        assert!(spans_eq(
            &(find_all_bytes(&(m), &((d3).as_slice()))),
            &(find_all_slow_bytes(&(m), &((d3).as_slice())))
        ));
    }
    Ok(())
}

// pkg/regex/regex_tests.blood:1820
pub fn lits_eq(mut got: &Vec<String>, mut want: &Vec<String>) -> bool {
    if ((*got).len() != (*want).len()) {
        return false;
    };
    for i in 0..(*want).len() {
        if ((*got)[i] != (*want)[i]) {
            return false;
        };
    }
    true
}

// pkg/regex/regex_tests.blood:1828
pub fn ref_word_at(mut d: &[u8], mut pos: usize, mut uni: bool) -> bool {
    if (pos >= d.len()) {
        return false;
    };
    let mut b: u8 = (d)[pos];
    if (b < 128u8) {
        return (((((b >= b'0') && (b <= b'9')) || ((b >= b'A') && (b <= b'Z')))
            || ((b >= b'a') && (b <= b'z')))
            || (b == b'_'));
    };
    if !(uni) {
        return false;
    };
    let mut w: usize = match_utf8(d, pos);
    if (w == 0) {
        return false;
    };
    let mut c1: u32 = (((d)[(pos + 1)] & 63u8) as u32);
    let mut sc: u32 = if (w == 2) {
        ((((b & 31u8) as u32) << 6u32) | c1)
    } else if (w == 3) {
        (((((b & 15u8) as u32) << 12u32) | (c1 << 6u32)) | (((d)[(pos + 2)] & 63u8) as u32))
    } else {
        ((((((b & 7u8) as u32) << 18u32) | (c1 << 12u32))
            | ((((d)[(pos + 2)] & 63u8) as u32) << 6u32))
            | (((d)[(pos + 3)] & 63u8) as u32))
    };
    is_word_scalar(sc)
}

// pkg/regex/regex_tests.blood:1842
pub fn ref_word_left_ok(mut d: &[u8], mut pos: usize, mut uni: bool) -> bool {
    if (pos == 0) {
        return true;
    };
    let mut p: usize = (pos - 1);
    let mut back: usize = 0;
    while (p > 0) && (back < 3) && (((d)[p] & 192u8) == 128u8) {
        p = (p - 1);
        back = (back + 1);
    }
    let mut w: usize = match_utf8(d, p);
    !((w == (pos - p)) && ref_word_at(d, p, uni))
}

// pkg/regex/regex_tests.blood:1850
pub fn ref_word_spans(mut base: &Matcher, mut d: &[u8], mut uni: bool) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::<Span>::new();
    let mut at: usize = 0;
    let mut last_end: Option<usize> = None;
    while (at <= d.len()) {
        if (*base).anchored && (at > 0) {
            break;
        };
        match find_bytes(&(*base), &(&(d)[at..d.len()])) {
            None => break,
            Some(sp) => {
                let mut start: usize = (at + sp.lo);
                let mut end: usize = (at + sp.hi);
                let mut best: usize = usize::MAX;
                if ref_word_left_ok(d, start, uni) {
                    if !(ref_word_at(d, end, uni)) {
                        best = end;
                    } else {
                        let mut st: usize = 1;
                        let mut pos: usize = start;
                        while (pos < end) {
                            let mut w: usize = match_utf8(d, pos);
                            if (w == 0) {
                                break;
                            };
                            let mut cls: usize = if ((d)[pos] < 128u8) {
                                (((*base).alphabet.ascii)[((d)[pos] as usize)] as usize)
                            } else {
                                (match_wide_step(&(*base), d, pos)).cls
                            };
                            if ((((*base).accepts)[st] & (1usize << cls)) != 0)
                                && !(ref_word_at(d, pos, uni))
                            {
                                best = pos;
                            };
                            st = (((*base).next)[((st * (*base).stride) + cls)] as usize);
                            if (st == 0) {
                                break;
                            };
                            pos = (pos + w);
                        }
                    };
                };
                if (best != usize::MAX) {
                    if (best == start) && (last_end == Some(best)) {
                        if (best < d.len()) {
                            at = pike_step_empty(d, best);
                        } else {
                            break;
                        };
                    } else {
                        (out).push(Span {
                            lo: start,
                            hi: best,
                        });
                        last_end = Some(best);
                        if (best > start) {
                            at = best;
                        } else if (best < d.len()) {
                            at = pike_step_empty(d, best);
                        } else {
                            break;
                        };
                    };
                } else if (start < d.len()) {
                    let mut w: usize = match_utf8(d, start);
                    at = (start + (if (w == 0) { 1 } else { w }));
                } else {
                    break;
                };
            }
        };
    }
    out.clone()
}

// pkg/regex/regex_tests.blood:1894
/// analyze: has_upper_literal covers literals, classes, hex escapes, \\p{Lu}/\\p{Lt}, and (?i) scopes
#[test]
fn test_regex_tests_1894() -> Result<(), TestError> {
    assert!(((analyze("A"))?).has_upper_literal);
    assert!(((analyze("fooBar"))?).has_upper_literal);
    assert!(((analyze("É"))?).has_upper_literal);
    assert!(((analyze("Ω"))?).has_upper_literal);
    assert!(((analyze("K"))?).has_upper_literal);
    assert!(((analyze("ǅ"))?).has_upper_literal);
    assert!(((analyze("[a-zA-Z]"))?).has_upper_literal);
    assert!(((analyze("[éÉ]"))?).has_upper_literal);
    assert!(((analyze("[^A]"))?).has_upper_literal);
    assert!(((analyze("\\x41"))?).has_upper_literal);
    assert!(((analyze("\\x4a"))?).has_upper_literal);
    assert!(((analyze("\\x4A"))?).has_upper_literal);
    assert!(((analyze("\\x{00C9}"))?).has_upper_literal);
    assert!(((analyze("\\p{Lu}"))?).has_upper_literal);
    assert!(((analyze("[\\p{Lu}]"))?).has_upper_literal);
    assert!(((analyze("\\p{Lt}"))?).has_upper_literal);
    assert!(((analyze("[\\p{Lt}]"))?).has_upper_literal);
    assert!(((analyze("\\P{Lu}"))?).has_upper_literal);
    assert!(((analyze("(?i:foo)Bar"))?).has_upper_literal);
    assert!(((analyze("(?i:a(?-i:B))"))?).has_upper_literal);
    assert!(((analyze("\\\\p\\{Lu\\}"))?).has_upper_literal);
    assert!(!(((analyze(""))?).has_upper_literal));
    assert!(!(((analyze("abc"))?).has_upper_literal));
    assert!(!(((analyze("é"))?).has_upper_literal));
    assert!(!(((analyze("ſ"))?).has_upper_literal));
    assert!(!(((analyze("(?i)a"))?).has_upper_literal));
    assert!(!(((analyze("(?i)FOO"))?).has_upper_literal));
    assert!(!(((analyze("(?i:FOO)bar"))?).has_upper_literal));
    assert!(!(((analyze("(?i)[\\p{Lu}]"))?).has_upper_literal));
    assert!(!(((analyze("\\d"))?).has_upper_literal));
    assert!(!(((analyze("\\D"))?).has_upper_literal));
    assert!(!(((analyze("\\w"))?).has_upper_literal));
    assert!(!(((analyze("\\W"))?).has_upper_literal));
    assert!(!(((analyze("\\s"))?).has_upper_literal));
    assert!(!(((analyze("\\S"))?).has_upper_literal));
    assert!(!(((analyze("\\x66"))?).has_upper_literal));
    assert!(!(((analyze("\\x6A"))?).has_upper_literal));
    assert!(!(((analyze("\\x{00E9}"))?).has_upper_literal));
    assert!(!(((analyze("[^a]"))?).has_upper_literal));
    assert!(!(((analyze("[ -~]"))?).has_upper_literal));
    assert!(!(((analyze("\\p{L}"))?).has_upper_literal));
    assert!(!(((analyze("\\p{Nd}"))?).has_upper_literal));
    assert!(((analyze("\\p{Uppercase}"))?).has_upper_literal);
    assert!(((analyze("\\p{Upper}"))?).has_upper_literal);
    assert!(!(((analyze("(?i)\\p{Uppercase}"))?).has_upper_literal));
    assert!(((analyze("[[:upper:]]"))?).has_upper_literal);
    Ok(())
}

// pkg/regex/regex_tests.blood:1946
/// analyze: allows_ascii_fast, can_match_newline, dotall (?s), and anchored_start
#[test]
fn test_regex_tests_1946() -> Result<(), TestError> {
    assert!(((analyze("foo[0-9]+"))?).allows_ascii_fast);
    assert!(((analyze("\\w+@\\w+\\.\\w+"))?).allows_ascii_fast);
    assert!(((analyze("\\d+\\s+\\bfoo\\b"))?).allows_ascii_fast);
    assert!(((analyze("(?i)status"))?).allows_ascii_fast);
    assert!(((analyze("\\x7f"))?).allows_ascii_fast);
    assert!(((analyze("\\\\p\\{Lu\\}"))?).allows_ascii_fast);
    assert!(!(((analyze("café"))?).allows_ascii_fast));
    assert!(!(((analyze("(?i)ſ"))?).allows_ascii_fast));
    assert!(!(((analyze("(?i)K"))?).allows_ascii_fast));
    assert!(!(((analyze("\\x80"))?).allows_ascii_fast));
    assert!(!(((analyze("\\x{00ff}"))?).allows_ascii_fast));
    assert!(!(((analyze("\\p{Lu}"))?).allows_ascii_fast));
    assert!(!(((analyze("[\\p{Lu}]"))?).allows_ascii_fast));
    assert!(!(((analyze("\\P{Nd}"))?).allows_ascii_fast));
    assert!(!(((analyze("abc"))?).can_match_newline));
    assert!(!(((analyze("."))?).can_match_newline));
    assert!(((analyze("(?s)."))?).can_match_newline);
    assert!(((analyze("(?s:.)"))?).can_match_newline);
    assert!(!(((analyze("(?s)(?-s)."))?).can_match_newline));
    assert!(!(((analyze("(?s:(?-s:.))"))?).can_match_newline));
    assert!(((analyze("\\s"))?).can_match_newline);
    assert!(!(((analyze("\\S"))?).can_match_newline));
    assert!(((analyze("[^a]"))?).can_match_newline);
    assert!(!(((analyze("[^\\n]+"))?).can_match_newline));
    assert!(((analyze("\\n"))?).can_match_newline);
    assert!(((analyze("a\nb"))?).can_match_newline);
    assert!(((analyze("\\x0a"))?).can_match_newline);
    assert!(((analyze("\\x{a}"))?).can_match_newline);
    assert!(((analyze("[\\x09-\\x0b]"))?).can_match_newline);
    assert!(!(((analyze("a\\\\nb"))?).can_match_newline));
    assert!(!(((analyze("(?!\\n)a"))?).can_match_newline));
    assert!(!(((analyze("\\n{0}a"))?).can_match_newline));
    assert!(((analyze("\\D"))?).can_match_newline);
    assert!(!(((analyze("\\d"))?).can_match_newline));
    assert!(((analyze("\\p{Cc}"))?).can_match_newline);
    let mut mdot: Matcher = (Matcher_compile(
        "(?s)a.b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_matches(&(mdot), "a\nb") && Matcher_matches(&(mdot), "axb")));
    let mut mndot: Matcher = (Matcher_compile(
        "(?s)a(?-s:.)b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((!(Matcher_matches(&(mndot), "a\nb")) && Matcher_matches(&(mndot), "axb")));
    let mut p_anc: Parsed = (parse_unicode("^fn "))?;
    assert!((Parsed_info(&(p_anc))).anchored_start);
    assert!(lits_eq(
        &((Parsed_info(&(p_anc))).lead_literals),
        &(vec!["fn ".to_owned()])
    ));
    let mut m_anc: Matcher = (Matcher_from_parsed(
        &(p_anc),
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
        find(&(m_anc), "fn main"),
        Some(Span { lo: 0, hi: 3 })
    ));
    assert!(matches!(find(&(m_anc), "x fn main"), None));
    assert!(!(((analyze("fn "))?).anchored_start));
    assert!(((analyze("^foo|^bar"))?).anchored_start);
    let mut p_mix: Parsed = (parse_unicode("^foo|bar"))?;
    assert!(
        (((!(p_mix.anchored) && p_mix.mixed_anchor) && p_mix.has_choice)
            && !((Parsed_info(&(p_mix))).anchored_start))
    );
    let mut m_mix: Matcher = (Matcher_from_parsed(
        &(p_mix),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(!(Matcher_has_flat_dfa(&(m_mix))));
    assert!(matches!(find(&(m_mix), "foo"), Some(Span { lo: 0, hi: 3 })));
    assert!(matches!(find(&(m_mix), "xfoo"), None));
    assert!(matches!(
        find(&(m_mix), "xbar"),
        Some(Span { lo: 1, hi: 4 })
    ));
    Ok(())
}

// pkg/regex/regex_tests.blood:2005
/// analyze: lead_literals extracts exact AST prefixes across groups, repeats, and 64-branch cap
#[test]
fn test_regex_tests_2005() -> Result<(), TestError> {
    assert!(lits_eq(
        &(((analyze("(foo|bar)[0-9]+"))?).lead_literals),
        &(vec!["foo".to_owned(), "bar".to_owned()])
    ));
    assert!(((((analyze("(foo|bar)?"))?).lead_literals).len() == 0));
    assert!(lits_eq(
        &(((analyze("(?:a|b|c)"))?).lead_literals),
        &(vec!["a".to_owned(), "b".to_owned(), "c".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("((a|b)|c)x"))?).lead_literals),
        &(vec!["ax".to_owned(), "bx".to_owned(), "cx".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("pre_(foo|bar)_suf"))?).lead_literals),
        &(vec!["pre_foo_suf".to_owned(), "pre_bar_suf".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("https?://"))?).lead_literals),
        &(vec!["http".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("a+b"))?).lead_literals),
        &(vec!["a".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("a{3}b"))?).lead_literals),
        &(vec!["aaab".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("a{3,}b"))?).lead_literals),
        &(vec!["aaa".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("a{0}foo"))?).lead_literals),
        &(vec!["foo".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("foo\\.bar"))?).lead_literals),
        &(vec!["foo.bar".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("\\x66oo"))?).lead_literals),
        &(vec!["foo".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("^foo|^bar"))?).lead_literals),
        &(vec!["foo".to_owned(), "bar".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("\\bfoo\\b"))?).lead_literals),
        &(vec!["foo".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("(foo|)bar"))?).lead_literals),
        &(vec!["foobar".to_owned(), "bar".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("foo(?i)bar"))?).lead_literals),
        &(vec!["foo".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("café"))?).lead_literals),
        &(vec!["café".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("a[\\[]b|c"))?).lead_literals),
        &(vec!["a[b".to_owned(), "c".to_owned()])
    ));
    assert!(((((analyze("(?i)foo"))?).lead_literals).len() == 0));
    assert!(((((analyze("(?i)(foo|bar)"))?).lead_literals).len() == 0));
    assert!(((((analyze("(?i:foo)|bar"))?).lead_literals).len() == 0));
    assert!(((((analyze("(?i)s"))?).lead_literals).len() == 0));
    assert!(((((analyze("(?i)k"))?).lead_literals).len() == 0));
    assert!(((((analyze("a*b"))?).lead_literals).len() == 0));
    assert!(((((analyze("foo|"))?).lead_literals).len() == 0));
    assert!(((((analyze(""))?).lead_literals).len() == 0));
    assert!(((((analyze("[0-9]+foo"))?).lead_literals).len() == 0));
    assert!(((((analyze("^"))?).lead_literals).len() == 0));
    let mut b64: String = "x0".to_owned();
    for i in 1..64 {
        b64.push_str(&(format!("|x{}", i)));
    }
    assert!(((((analyze(&(b64)))?).lead_literals).len() == 64));
    b64.push_str("|x64");
    assert!(((((analyze(&(b64)))?).lead_literals).len() == 0));
    assert!(((((analyze("(a|b){6}"))?).lead_literals).len() == 64));
    assert!(((((analyze("(a|b){7}"))?).lead_literals).len() == 64));
    Ok(())
}

// pkg/regex/regex_tests.blood:2045
/// analyze: required_literal_sets extracts exact ASCII alt runs from AST
#[test]
fn test_regex_tests_2045() -> Result<(), TestError> {
    let mut g1: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}"))?));
    assert!(
        (((g1).len() == 1)
            && lits_eq(
                &(((g1)[0]).clone()),
                &(vec!["ms=8".to_owned(), "ms=9".to_owned()])
            ))
    );
    let mut g2: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("svc-(0[0-9]|1[0-5]).*ms=[8-9][0-9]{2}"))?));
    assert!(
        (((g2).len() == 1)
            && lits_eq(
                &(((g2)[0]).clone()),
                &(vec!["ms=8".to_owned(), "ms=9".to_owned()])
            ))
    );
    let mut g3: Vec<Vec<String>> = Parsed_required_literal_sets(
        &((parse_runtime("svc-(0[0-9]|1[0-5]).*ms=(?:8|9)[0-9]{2}"))?),
    );
    assert!(
        (((g3).len() == 1)
            && lits_eq(
                &(((g3)[0]).clone()),
                &(vec!["ms=8".to_owned(), "ms=9".to_owned()])
            ))
    );
    let mut g4: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("svc-[01][0-9].*ms=[89][0-9]{2}"))?));
    assert!(((g4).len() == 2));
    assert!(
        (lits_eq(
            &(((g4)[0]).clone()),
            &(vec!["svc-0".to_owned(), "svc-1".to_owned()])
        ) && lits_eq(
            &(((g4)[1]).clone()),
            &(vec!["ms=8".to_owned(), "ms=9".to_owned()])
        ))
    );
    let mut g5: Vec<Vec<String>> = Parsed_required_literal_sets(&((parse_runtime("ms=[89]+x"))?));
    assert!(
        (((g5).len() == 1)
            && lits_eq(
                &(((g5)[0]).clone()),
                &(vec!["ms=8".to_owned(), "ms=9".to_owned()])
            ))
    );
    let mut g6: Vec<Vec<String>> = Parsed_required_literal_sets(&((parse_runtime("ms=[89]{2}x"))?));
    assert!(
        (((g6).len() == 1)
            && lits_eq(
                &(((g6)[0]).clone()),
                &(vec![
                    "ms=88x".to_owned(),
                    "ms=89x".to_owned(),
                    "ms=98x".to_owned(),
                    "ms=99x".to_owned()
                ])
            ))
    );
    let mut g7: Vec<Vec<String>> = Parsed_required_literal_sets(&((parse_runtime("a(bc|de)+"))?));
    assert!(
        (((g7).len() == 1)
            && lits_eq(
                &(((g7)[0]).clone()),
                &(vec!["abc".to_owned(), "ade".to_owned()])
            ))
    );
    let mut g8: Vec<Vec<String>> = Parsed_required_literal_sets(&((parse_runtime("ab[--a]"))?));
    assert!(
        (((g8).len() == 1)
            && lits_eq(
                &(((g8)[0]).clone()),
                &(vec!["ab-".to_owned(), "aba".to_owned()])
            ))
    );
    let mut g9: Vec<Vec<String>> = Parsed_required_literal_sets(
        &((parse_runtime("(?x) svc- (0[0-9]|1[0-5]) .* ms=[89][0-9]{2}"))?),
    );
    assert!(
        (((g9).len() == 1)
            && lits_eq(
                &(((g9)[0]).clone()),
                &(vec!["ms=8".to_owned(), "ms=9".to_owned()])
            ))
    );
    let mut g10: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("((?:foo|bar).*)+"))?));
    assert!(
        (((g10).len() == 1)
            && lits_eq(
                &(((g10)[0]).clone()),
                &(vec!["foo".to_owned(), "bar".to_owned()])
            ))
    );
    assert!(((Parsed_required_literal_sets(&((parse_runtime("((?:foo|bar).*)*"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("ms=[89]?"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("ms=[89]*"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("ms=[89]{0,2}"))?))).len() == 0));
    assert!(matches!((parse_runtime("ms=[89]{,2}")), Err(_)));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("ms=[0-9]"))?))).len() == 0));
    assert!(
        ((Parsed_required_literal_sets(&((parse_runtime("svc-.*ms=[89]|other"))?))).len() == 0)
    );
    assert!(((Parsed_required_literal_sets(&((parse_runtime("(?:foo|)"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("foo(?![89])"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("ab(?![89])cd"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("ab(?![0-9])[89]"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("ms=[\\n8]"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("(?i:ms)=[89]"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("(?i:ok)=[89]"))?))).len() == 0));
    let mut g_fold: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("(?-u:(?i:ab))=[89]"))?));
    assert!((((g_fold).len() == 1) && (((g_fold)[0]).len() == 8)));
    let mut g_x38: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime_bytes("ms=[\\x38\\x39]"))?));
    assert!(
        (((g_x38).len() == 1)
            && lits_eq(
                &(((g_x38)[0]).clone()),
                &(vec!["ms=8".to_owned(), "ms=9".to_owned()])
            ))
    );
    assert!(
        ((Parsed_required_literal_sets(&((parse_runtime_bytes("ms=[\\x80\\x81]"))?))).len() == 0)
    );
    assert!(
        ((Parsed_required_literal_sets(&((parse_runtime("ab(?:foo|bar){2}{0}z"))?))).len() == 0)
    );
    assert!(
        ((Parsed_required_literal_sets(&((parse_runtime("ab(?:foo|bar){ 0,1}z"))?))).len() == 0)
    );
    let mut g_dig: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("ab[[:digit:]](?:foo|bar)"))?));
    assert!(
        (((g_dig).len() == 1)
            && lits_eq(
                &(((g_dig)[0]).clone()),
                &(vec!["foo".to_owned(), "bar".to_owned()])
            ))
    );
    let mut g_msg: Vec<Vec<String>> = Parsed_required_literal_sets(
        &((parse_runtime("\"msg\":\"[^\"]*(?:failed|timeout|error)[^\"]*\""))?),
    );
    assert!(
        (((g_msg).len() == 1)
            && lits_eq(
                &(((g_msg)[0]).clone()),
                &(vec![
                    "failed".to_owned(),
                    "timeout".to_owned(),
                    "error".to_owned()
                ])
            ))
    );
    let mut g_r1: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("(?:foo|bar)+"))?));
    assert!(
        (((g_r1).len() == 1)
            && lits_eq(
                &(((g_r1)[0]).clone()),
                &(vec!["foo".to_owned(), "bar".to_owned()])
            ))
    );
    let mut g_r2: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("((?:foo|bar)){2,5}"))?));
    assert!(
        (((g_r2).len() == 1)
            && lits_eq(
                &(((g_r2)[0]).clone()),
                &(vec!["foo".to_owned(), "bar".to_owned()])
            ))
    );
    let mut g_r3: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("(?:err|warn|fail){2}"))?));
    assert!(
        (((g_r3).len() == 1)
            && lits_eq(
                &(((g_r3)[0]).clone()),
                &(vec!["err".to_owned(), "warn".to_owned(), "fail".to_owned()])
            ))
    );
    let mut g_r3b: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("(?:err|warn|fail){2,3}"))?));
    assert!(
        (((g_r3b).len() == 1)
            && lits_eq(
                &(((g_r3b)[0]).clone()),
                &(vec!["err".to_owned(), "warn".to_owned(), "fail".to_owned()])
            ))
    );
    let mut g_r4: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("((?:err|warn|fail){2})+"))?));
    assert!(
        (((g_r4).len() == 1)
            && lits_eq(
                &(((g_r4)[0]).clone()),
                &(vec!["err".to_owned(), "warn".to_owned(), "fail".to_owned()])
            ))
    );
    assert!(((Parsed_required_literal_sets(&((parse_runtime("(?:foo|bar)*"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("(?:foo|bar){0,2}"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("(?:foo|bar){0}"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("(?:a|b)+"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("(?:a|b|c){2}"))?))).len() == 0));
    let mut g_r5: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("((?:ab|cd){2})+"))?));
    let mut g_r5a: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("^((?:ab|cd){2})+"))?));
    assert!(
        (((g_r5).len() == 1)
            && lits_eq(
                &(((g_r5)[0]).clone()),
                &(vec![
                    "abab".to_owned(),
                    "abcd".to_owned(),
                    "cdab".to_owned(),
                    "cdcd".to_owned()
                ])
            ))
    );
    assert!((((g_r5a).len() == 1) && lits_eq(&(((g_r5a)[0]).clone()), &(((g_r5)[0]).clone()))));
    let mut g_r6: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("([ab]{3})+"))?));
    let mut g_r6a: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("^([ab]{3})+"))?));
    assert!(
        (((g_r6).len() == 1)
            && lits_eq(
                &(((g_r6)[0]).clone()),
                &(vec![
                    "aaa".to_owned(),
                    "aab".to_owned(),
                    "aba".to_owned(),
                    "abb".to_owned(),
                    "baa".to_owned(),
                    "bab".to_owned(),
                    "bba".to_owned(),
                    "bbb".to_owned()
                ])
            ))
    );
    assert!((((g_r6a).len() == 1) && lits_eq(&(((g_r6a)[0]).clone()), &(((g_r6)[0]).clone()))));
    let mut g_r7: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("((?:foo|bar){2}){2}"))?));
    let mut g_r7a: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("^((?:foo|bar){2}){2}"))?));
    assert!(
        (((g_r7).len() == 1)
            && lits_eq(
                &(((g_r7)[0]).clone()),
                &(vec![
                    "foofoo".to_owned(),
                    "foobar".to_owned(),
                    "barfoo".to_owned(),
                    "barbar".to_owned()
                ])
            ))
    );
    assert!((((g_r7a).len() == 1) && lits_eq(&(((g_r7a)[0]).clone()), &(((g_r7)[0]).clone()))));
    let mut g_r8: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("((?:foo|bar){2})+"))?));
    assert!(
        (((g_r8).len() == 1)
            && lits_eq(
                &(((g_r8)[0]).clone()),
                &(vec![
                    "foofoo".to_owned(),
                    "foobar".to_owned(),
                    "barfoo".to_owned(),
                    "barbar".to_owned()
                ])
            ))
    );
    assert!(((Parsed_required_literal_sets(&((parse_runtime("((?:a|b){2})+"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("((?:ab|cd){2})*"))?))).len() == 0));
    assert!(((Parsed_required_literal_sets(&((parse_runtime("((?:foo){3})+"))?))).len() == 0));
    let mut g_c1: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("svc-.*(?:err|warn|fail){2}"))?));
    assert!(
        (((g_c1).len() == 1)
            && lits_eq(
                &(((g_c1)[0]).clone()),
                &(vec!["err".to_owned(), "warn".to_owned(), "fail".to_owned()])
            ))
    );
    let mut g_c1b: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("svc-.*(?:err|warn|fail){2,3}"))?));
    assert!(
        (((g_c1b).len() == 1)
            && lits_eq(
                &(((g_c1b)[0]).clone()),
                &(vec!["err".to_owned(), "warn".to_owned(), "fail".to_owned()])
            ))
    );
    let mut g_c2: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("svc-.*(?:foo|bar){4}"))?));
    assert!(
        (((g_c2).len() == 1)
            && lits_eq(
                &(((g_c2)[0]).clone()),
                &(vec!["foo".to_owned(), "bar".to_owned()])
            ))
    );
    let mut g_c2b: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("svc-.*(?:foo|bar){4,5}"))?));
    assert!(
        (((g_c2b).len() == 1)
            && lits_eq(
                &(((g_c2b)[0]).clone()),
                &(vec!["foo".to_owned(), "bar".to_owned()])
            ))
    );
    let mut g_c3: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("svc-.*(?:foo|bar){9}"))?));
    assert!(
        (((g_c3).len() == 1)
            && lits_eq(
                &(((g_c3)[0]).clone()),
                &(vec!["foo".to_owned(), "bar".to_owned()])
            ))
    );
    let mut g_c3b: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("svc-.*(?:foo|bar){9,10}"))?));
    assert!(
        (((g_c3b).len() == 1)
            && lits_eq(
                &(((g_c3b)[0]).clone()),
                &(vec!["foo".to_owned(), "bar".to_owned()])
            ))
    );
    let mut g_c4: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("ab(?:err|warn|fail){2}"))?));
    assert!(
        (((g_c4).len() == 1)
            && lits_eq(
                &(((g_c4)[0]).clone()),
                &(vec!["aberr".to_owned(), "abwarn".to_owned(), "abfail".to_owned()])
            ))
    );
    let mut g_c4b: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("ab(?:err|warn|fail){2,3}"))?));
    assert!(
        (((g_c4b).len() == 1)
            && lits_eq(
                &(((g_c4b)[0]).clone()),
                &(vec!["aberr".to_owned(), "abwarn".to_owned(), "abfail".to_owned()])
            ))
    );
    let mut g_c5: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("ab(?:err|warn|fail){2}z"))?));
    assert!(
        (((g_c5).len() == 1)
            && lits_eq(
                &(((g_c5)[0]).clone()),
                &(vec!["aberr".to_owned(), "abwarn".to_owned(), "abfail".to_owned()])
            ))
    );
    let mut g_c6: Vec<Vec<String>> =
        Parsed_required_literal_sets(&((parse_runtime("(?:foo|bar|baz)(?:err|warn|fail){2}"))?));
    assert!(((g_c6).len() == 2));
    assert!(
        (lits_eq(
            &(((g_c6)[0]).clone()),
            &(vec!["foo".to_owned(), "bar".to_owned(), "baz".to_owned()])
        ) && lits_eq(
            &(((g_c6)[1]).clone()),
            &(vec!["err".to_owned(), "warn".to_owned(), "fail".to_owned()])
        ))
    );
    let mut long_a: String = "a".repeat(35usize);
    let mut long_b: String = "b".repeat(35usize);
    let mut g_lim: Vec<Vec<String>> = Parsed_required_literal_sets(
        &((parse_runtime(&(format!("ab(?:{}|{}){{2}}", long_a, long_b))))?),
    );
    assert!(
        (((g_lim).len() == 1)
            && lits_eq(
                &(((g_lim)[0]).clone()),
                &(vec![format!("ab{}", long_a), format!("ab{}", long_b)])
            ))
    );
    Ok(())
}

// pkg/regex/regex_tests.blood:2156
/// word option: Unicode, ASCII (?-u), case folding, and differential parity with bgrep -w
#[test]
fn test_regex_tests_2156() -> Result<(), TestError> {
    let mut mcaf: Matcher = (Matcher_compile(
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
    assert!(matches!(find(&(mcaf), "café"), None));
    assert!(matches!(
        find(&(mcaf), "caf-bar"),
        Some(Span { lo: 0, hi: 3 })
    ));
    let mut mfoo: Matcher = (Matcher_compile(
        "foo",
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(mfoo), "éfoo"), None));
    assert!(matches!(find(&(mfoo), "fooé"), None));
    assert!(matches!(
        find(&(mfoo), "—foo—"),
        Some(Span { lo: 3, hi: 6 })
    ));
    let mut mcafe: Matcher = (Matcher_compile(
        "café",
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
        find(&(mcafe), "xx café! yy"),
        Some(Span { lo: 3, hi: 8 })
    ));
    assert!(matches!(find(&(mcafe), "caféx"), None));
    let mut mst: Matcher = (Matcher_compile(
        "(?i)status",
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
        find(&(mst), "STATUS!"),
        Some(Span { lo: 0, hi: 6 })
    ));
    assert!(matches!(
        find(&(mst), "ſtatus!"),
        Some(Span { lo: 0, hi: 7 })
    ));
    assert!(matches!(find(&(mst), "STATUSx"), None));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "(?i)caf",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "CAFÉ"
        ),
        None
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "(?i)caf",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "CAF!"
        ),
        Some(Span { lo: 0, hi: 3 })
    ));
    let mut mfoo_a: Matcher = (Matcher_compile(
        "(?-u)foo",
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
        find(&(mfoo_a), "éfoo"),
        Some(Span { lo: 2, hi: 5 })
    ));
    assert!(matches!(
        find(&(mfoo_a), "fooé"),
        Some(Span { lo: 0, hi: 3 })
    ));
    let mut mcaf_a: Matcher = (Matcher_compile_with_unicode(
        "caf",
        &(ascii()),
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(mcaf_a.fast);
    assert!(matches!(
        find(&(mcaf_a), "café"),
        Some(Span { lo: 0, hi: 3 })
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "\\bfoo\\b",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "foo!"
        ),
        Some(Span { lo: 0, hi: 3 })
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "(?-u)\\bcaf\\b",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "café"
        ),
        Some(Span { lo: 0, hi: 3 })
    ));
    assert!(match (|| -> Result<_, Refused> {
        Ok({
            let _ = (Matcher_compile(
                "(?-u:\\bcaf\\b)",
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
        Err(Refused { .. }) => {
            true
        }
    });
    let mut pats: [String; 13] = [
        "foo".to_owned(),
        "foo|foo-".to_owned(),
        "foo-|foo".to_owned(),
        "foo|foo-?".to_owned(),
        "[a-z]+-?".to_owned(),
        "a+|a+-".to_owned(),
        "foo([^)]+bar)?".to_owned(),
        "a|a-|a-b|a-b-".to_owned(),
        "^foo-?".to_owned(),
        "-?".to_owned(),
        "a*".to_owned(),
        ".".to_owned(),
        "b?".to_owned(),
    ];
    let mut inputs: [String; 12] = [
        "".to_owned(),
        "foo".to_owned(),
        "foo-bar".to_owned(),
        "foo-".to_owned(),
        "foo- bar".to_owned(),
        "xfoo-bar".to_owned(),
        "abc-def".to_owned(),
        "a-b-c".to_owned(),
        "-bar".to_owned(),
        "a ".to_owned(),
        "-a-".to_owned(),
        "éx —x café éfoo fooé".to_owned(),
    ];
    for pi in 0..13 {
        let mut base: Matcher = (Matcher_compile(
            &((pats)[pi]),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        let mut mw: Matcher = (Matcher_compile(
            &((pats)[pi]),
            CompileOptions {
                word: true,
                unicode: true,
                ucp: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        for ii in 0..12 {
            let mut b: Vec<u8> = text_buf(&((inputs)[ii]));
            let mut want: Vec<Span> = ref_word_spans(&(base), &((b).as_slice()), true);
            let mut got: Vec<Span> = find_all_bytes(&(mw), &((b).as_slice()));
            assert!(spans_eq(&(got), &(want)));
            assert!((is_match_bytes(&(mw), &((b).as_slice())) == ((want).len() > 0)));
            assert!((is_match(&(mw), &((inputs)[ii])) == ((want).len() > 0)));
        }
    }
    assert!(matches!(
        find(&(mst), "aSTATUS! STATUS!"),
        Some(Span { lo: 9, hi: 15 })
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "^foo|^bar",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "bar!"
        ),
        Some(Span { lo: 0, hi: 3 })
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "^foo|^bar",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "barx"
        ),
        None
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "^foo|^bar",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            " bar"
        ),
        None
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "a|ab",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "ab "
        ),
        Some(Span { lo: 0, hi: 2 })
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "a|ab",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "abc"
        ),
        None
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            ""
        ),
        Some(Span { lo: 0, hi: 0 })
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "a"
        ),
        None
    ));
    let mut dashes: String = "————————————————————x".to_owned();
    let mut md: Matcher = (Matcher_compile(
        ".",
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut bd: Vec<u8> = text_buf(&(dashes));
    assert!(spans_eq(
        &(find_all_bytes(&(md), &((bd).as_slice()))),
        &(ref_word_spans(
            &((Matcher_compile(
                ".",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            &((bd).as_slice()),
            true
        ))
    ));
    let mut mwa: Matcher = (Matcher_compile_with_unicode(
        "foo|foo-?",
        &(ascii()),
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut bu: Vec<u8> = text_buf("éfoo fooé foo-bar foo- é");
    assert!(spans_eq(
        &(find_all_bytes(&(mwa), &((bu).as_slice()))),
        &(ref_word_spans(
            &((Matcher_compile_with_unicode(
                "foo|foo-?",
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
            &((bu).as_slice()),
            false
        ))
    ));
    let mut bad: Vec<u8> = vec![0xffu8];
    push_str_bytes(&mut (bad), "foo");
    (bad).push(0xffu8);
    assert!(matches!(find_bytes(&(mfoo), &((bad).as_slice())), None));
    assert!(matches!(
        find_bytes(
            &((Matcher_compile(
                "\\bfoo\\b",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            &((bad).as_slice())
        ),
        Some(Span { lo: 1, hi: 4 })
    ));
    assert!(matches!(
        find_bytes(
            &((Matcher_compile(
                "foo$",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            &((bad).as_slice())
        ),
        None
    ));
    let mut a_bad: Vec<u8> = text_buf("a");
    (a_bad).push(0xffu8);
    push_str_bytes(&mut (a_bad), "foo");
    assert!(matches!(find_bytes(&(mfoo), &((a_bad).as_slice())), None));
    let mut a_sp_bad: Vec<u8> = text_buf("a");
    (a_sp_bad).push(0xffu8);
    push_str_bytes(&mut (a_sp_bad), " foo");
    assert!(matches!(
        find_bytes(&(mfoo), &((a_sp_bad).as_slice())),
        Some(Span { lo: 3, hi: 6 })
    ));
    Ok(())
}

// pkg/regex/regex_tests.blood:2249
pub fn parse_fails(mut text: &str) -> bool {
    match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_unicode(&(text)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => true,
    }
}

// pkg/regex/regex_tests.blood:2253
/// lane1: capture groups numbered, named (?P<n>)/(?<n>), non-capturing, limits, and duplicates
#[test]
fn test_regex_tests_2253() -> Result<(), TestError> {
    let mut p0: Parsed = (parse_unicode("(?:foo)bar"))?;
    assert!((((p0.captures == 0) && ((p0.capture_names).len() == 0)) && !(p0.has_choice)));
    let mut p1: Parsed = (parse_unicode("(?<a>(?<b>x)(c))(?P<tail>y)"))?;
    assert!(((p1.captures == 4) && ((p1.capture_names).len() == 4)));
    assert!((((p1.capture_names)[0] == "a") && ((p1.capture_names)[1] == "b")));
    assert!((((p1.capture_names)[2] == "") && ((p1.capture_names)[3] == "tail")));
    let mut seen: usize = 0;
    for i in 0..(p1.parts).len() {
        if let Part::Capture {
            idx: idx,
            name: name,
            body: _,
        } = ((p1.parts)[i].clone())
        {
            seen = (seen + 1);
            if (idx == 1) {
                assert!((name == "a"));
            } else if (idx == 2) {
                assert!((name == "b"));
            } else if (idx == 3) {
                assert!((name == ""));
            } else if (idx == 4) {
                assert!((name == "tail"));
            } else {
                assert!(false);
            };
        };
    }
    assert!((seen == 4));
    let mut m: Matcher = (Matcher_from_parsed(
        &(p1),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_matches(&(m), "xcy") && !(Matcher_matches(&(m), "xy"))));
    assert!(matches!(find(&(m), "zzxcyqq"), Some(Span { lo: 2, hi: 5 })));
    assert!(lits_eq(
        &(((analyze("(?P<FOO>bar|baz)_1"))?).lead_literals),
        &(vec!["bar_1".to_owned(), "baz_1".to_owned()])
    ));
    assert!(!(((analyze("(?P<FOO>bar)"))?).has_upper_literal));
    assert!(((analyze("(?P<foo>Bar)"))?).has_upper_literal);
    assert!(whole_uni("(?<_id_1>ab)(?:cd)(?P<X9>ef)", "abcdef"));
    assert!(((((parse_unicode("()"))?).captures == 1) && whole_uni("()", "")));
    assert!(parse_fails("(?<x>a)(?<x>b)"));
    assert!(parse_fails("(?P<x>a)(?<x>b)"));
    assert!(parse_fails("(?<a>(?<a>x))"));
    assert!(parse_fails("(?<>a)"));
    assert!(parse_fails("(?P<>a)"));
    assert!(parse_fails("(?<1a>a)"));
    assert!(parse_fails("(?<a-b>a)"));
    assert!(parse_fails("(?<foo"));
    assert!(parse_fails("(?P=foo)"));
    assert!(parse_fails("(?<=a)b"));
    assert!(parse_fails("(?<!a)b"));
    assert!(parse_fails("(?=a)b"));
    let mut g64: String = "".to_owned();
    for _i in 0..64 {
        g64.push_str("(a)");
    }
    let mut g64_nc: String = (g64).to_owned();
    g64_nc.push_str("(?:b)");
    assert!((((parse_unicode(&(g64)))?).captures == 64));
    assert!((((parse_unicode(&(g64_nc)))?).captures == 64));
    g64.push_str("(a)");
    assert!(parse_fails(&(g64)));
    Ok(())
}

// pkg/regex/regex_tests.blood:2310
/// lane1: lazy quantifiers and (?U) swap-greed AST flags and refusal in flat DFA
#[test]
fn test_regex_tests_2310() -> Result<(), TestError> {
    let mut pats: [String; 6] = [
        "a*?".to_owned(),
        "a+?".to_owned(),
        "a??".to_owned(),
        "a{1,3}?".to_owned(),
        "a{2,}?".to_owned(),
        "a{3}?".to_owned(),
    ];
    for i in 0..6 {
        let mut p: Parsed = (parse_unicode(&((pats)[i])))?;
        assert!(p.has_lazy);
        assert!(matches!((p.parts)[p.root], Part::Repeat { lazy: true, .. }));
        let mut ml: Matcher = (Matcher_compile(
            &((pats)[i]),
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
    }
    let mut pu: Parsed = (parse_unicode("(?U)a*"))?;
    assert!(
        (if pu.has_lazy
            && let Part::Repeat { lazy: true, .. } = ((pu.parts)[pu.root].clone())
        {
            true
        } else {
            false
        })
    );
    let mut pu_flip: Parsed = (parse_unicode("(?U)a*?"))?;
    assert!(
        (if !(pu_flip.has_lazy)
            && let Part::Repeat { lazy: false, .. } = ((pu_flip.parts)[pu_flip.root].clone())
        {
            true
        } else {
            false
        })
    );
    assert!(whole_uni("(?U)a*?", "aaa"));
    let mut pu_pos: Parsed = (parse_unicode("(?U)a++"))?;
    assert!(
        (if !(pu_pos.has_lazy)
            && let Part::Repeat {
                possessive: true,
                lazy: false,
                ..
            } = ((pu_pos.parts)[pu_pos.root].clone())
        {
            true
        } else {
            false
        })
    );
    assert!(whole_uni("(?U)(?-U)a+", "aaa"));
    let mut pu_scope: Parsed = (parse_unicode("(?U:a*)b*"))?;
    assert!(pu_scope.has_lazy);
    match (pu_scope.parts)[pu_scope.root].clone() {
        Part::Series { kids: kids } => {
            assert!(((kids).len() == 2));
            assert!(matches!(
                (pu_scope.parts)[(kids)[0]],
                Part::Repeat { lazy: true, .. }
            ));
            assert!(matches!(
                (pu_scope.parts)[(kids)[1]],
                Part::Repeat { lazy: false, .. }
            ));
        }
        _ => {
            assert!(false)
        }
    };
    assert!(!(((parse_unicode("(?U)abc"))?).has_lazy));
    assert!(((parse_fails("a*??") && parse_fails("a*+?")) && parse_fails("a*?+")));
    let mut c_min: Compiled = (pattern_unicode("a+?|[\\s\\S]"))?;
    assert!((pieces(&(c_min), "aaa") == "a|a|a"));
    let mut c_bnd: Compiled = (pattern_unicode("a{1,3}?|[\\s\\S]"))?;
    assert!((pieces(&(c_bnd), "aaa") == "a|a|a"));
    let mut c_ug: Compiled = (pattern_unicode("(?U)a+|[\\s\\S]"))?;
    assert!((pieces(&(c_ug), "aaa") == "a|a|a"));
    Ok(())
}

// pkg/regex/regex_tests.blood:2351
/// lane1: inline (?m), (?x) free-spacing, combined flags, and comments
#[test]
fn test_regex_tests_2351() -> Result<(), TestError> {
    let mut pm: Parsed = (parse_unicode("(?m)^foo$"))?;
    assert!(((pm.has_multiline && !(pm.anchored)) && !(pm.mixed_anchor)));
    match (pm.parts)[pm.root].clone() {
        Part::Series { kids: kids } => {
            assert!(((kids).len() == 5));
            assert!(matches!((pm.parts)[(kids)[0]], Part::LineStart { .. }));
            assert!(matches!((pm.parts)[(kids)[4]], Part::LineEnd { .. }));
        }
        _ => {
            assert!(false)
        }
    };
    let mut mm: Matcher = (Matcher_compile(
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
    assert!(!(Matcher_has_flat_dfa(&(mm))));
    assert!(matches!(
        find(&(mm), "bar\nfoo\nbaz"),
        Some(Span { lo: 4, hi: 7 })
    ));
    assert!((split("(?m)^a|.", "a") == "REFUSED"));
    assert!(((parse_unicode("(?m)a\n^b"))?).has_multiline);
    assert!(
        (!(is_match(
            &((Matcher_compile(
                "a^b",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "ab"
        )) && !(is_match(
            &((Matcher_compile(
                "a\\Ab",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "ab"
        )))
    );
    let mut p_az: Parsed = (parse_unicode("(?m)\\Afoo\\z"))?;
    assert!((!(p_az.has_multiline) && p_az.anchored));
    assert!(Matcher_matches(
        &((Matcher_from_parsed(
            &(p_az),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "foo"
    ));
    let mut p_unm: Parsed = (parse_unicode("(?m)(?-m:^foo$)"))?;
    assert!((!(p_unm.has_multiline) && p_unm.anchored));
    assert!(Matcher_matches(
        &((Matcher_from_parsed(
            &(p_unm),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default
            }
        ))?),
        "foo"
    ));
    let mut mx: Matcher = (Matcher_compile(
        "(?x)\n  foo   # first word\n  \\    # literal space\n  \\#    # literal hash\n  bar { 2 , 3 } # EOF comment",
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
        ((Matcher_matches(&(mx), "foo #barrr") && !(Matcher_matches(&(mx), "foo#barrr")))
            && !(Matcher_matches(&(mx), "foo #bar")))
    );
    assert!(whole_uni("(?x) a + b ?", "aaab"));
    assert!(((parse_unicode("(?x) a * ?"))?).has_lazy);
    let mut mxc: Matcher = (Matcher_compile(
        "(?x)[a b#c]+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_matches(&(mxc), "a b#c") && !(Matcher_matches(&(mxc), "d"))));
    assert!((whole_uni("(?x: a b ) c", "ab c") && !(whole_uni("(?x: a b ) c", "abc"))));
    assert!(
        (whole_uni("(?x)foo(?-x) bar", "foo bar") && !(whole_uni("(?x)foo(?-x) bar", "foobar")))
    );
    let mut p_all: Parsed = (parse_unicode("(?imsxU) ^ a . * $ # all flags"))?;
    assert!(((p_all.has_multiline && p_all.has_lazy) && (Parsed_info(&(p_all))).can_match_newline));
    assert!(whole_uni("(?isx) a . b ", "A\nB"));
    assert!((whole_uni("(?i)(?-i)a", "a") && !(whole_uni("(?i)(?-i)a", "A"))));
    assert!((parse_fails("(?q)a") && parse_fails("(?i-q)a")));
    Ok(())
}

// pkg/regex/regex_tests.blood:2396
pub fn posix_want(mut name: &str, mut b: usize) -> bool {
    let mut is_d: bool = ((b >= 48) && (b <= 57));
    let mut is_u: bool = ((b >= 65) && (b <= 90));
    let mut is_l: bool = ((b >= 97) && (b <= 122));
    let mut is_a: bool = (is_u || is_l);
    let mut is_g: bool = ((b >= 33) && (b <= 126));
    if (name == "alnum") {
        (is_a || is_d)
    } else if (name == "alpha") {
        is_a
    } else if (name == "ascii") {
        (b < 128)
    } else if (name == "blank") {
        ((b == 9) || (b == 32))
    } else if (name == "cntrl") {
        ((b < 32) || (b == 127))
    } else if (name == "digit") {
        is_d
    } else if (name == "graph") {
        is_g
    } else if (name == "lower") {
        is_l
    } else if (name == "print") {
        ((b >= 32) && (b <= 126))
    } else if (name == "punct") {
        ((is_g && !(is_a)) && !(is_d))
    } else if (name == "space") {
        (((b >= 9) && (b <= 13)) || (b == 32))
    } else if (name == "upper") {
        is_u
    } else if (name == "word") {
        ((is_a || is_d) || (b == 95))
    } else if (name == "xdigit") {
        ((is_d || ((b >= 65) && (b <= 70))) || ((b >= 97) && (b <= 102)))
    } else {
        false
    }
}

// pkg/regex/regex_tests.blood:2419
/// lane1: all 14 ASCII POSIX bracket classes, negation, smart-case, and leading ]
#[test]
fn test_regex_tests_2419() -> Result<(), TestError> {
    let mut names: [String; 14] = [
        "alnum".to_owned(),
        "alpha".to_owned(),
        "ascii".to_owned(),
        "blank".to_owned(),
        "cntrl".to_owned(),
        "digit".to_owned(),
        "graph".to_owned(),
        "lower".to_owned(),
        "print".to_owned(),
        "punct".to_owned(),
        "space".to_owned(),
        "upper".to_owned(),
        "word".to_owned(),
        "xdigit".to_owned(),
    ];
    for ni in 0..14 {
        let mut nm: String = (names)[ni].clone();
        let mut pos: Matcher = (Matcher_compile(
            &(format!("[[:{}:]]", nm)),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        let mut neg_u: Matcher = (Matcher_compile(
            &(format!("[[:^{}:]]", nm)),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        for b in 0..128 {
            let mut s: String = std_text_from_scalar((b as u32));
            let mut w: bool = posix_want(&(nm), b);
            assert!((Matcher_matches(&(pos), &(s)) == w));
            assert!((Matcher_matches(&(neg_u), &(s)) == !(w)));
        }
        assert!((!(Matcher_matches(&(pos), "é")) && Matcher_matches(&(neg_u), "é")));
        if (nm != "ascii") {
            let mut neg_a: Matcher = (Matcher_compile(
                &(format!("(?-u)[[:^{}:]]", nm)),
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?;
            assert!(!(Matcher_matches(&(neg_a), "é")));
            assert!((Matcher_matches(&(neg_a), "a") == !(posix_want(&(nm), 97))));
            assert!((Matcher_matches(&(neg_a), "5") == !(posix_want(&(nm), 53))));
        };
    }
    assert!((!(whole_uni("(?-u)[[:^ascii:]]", "a")) && !(whole_uni("(?-u)[[:^ascii:]]", "é"))));
    assert!((whole_uni("(?-u)[[:^ascii:]a]", "a") && !(whole_uni("(?-u)[[:^ascii:]a]", "é"))));
    assert!((whole_uni("(?i)[[:upper:]]", "a") && whole_uni("(?i)[[:lower:]]", "A")));
    assert!(((analyze("[[:upper:]]"))?).has_upper_literal);
    assert!(((analyze("[[:^upper:]]"))?).has_upper_literal);
    assert!(!(((analyze("(?i)[[:upper:]]"))?).has_upper_literal));
    assert!(!(((analyze("[[:lower:]]"))?).has_upper_literal));
    assert!(!(((analyze("[[:alpha:]]"))?).has_upper_literal));
    assert!(((analyze("[[:space:]]"))?).can_match_newline);
    assert!(matches!(
        ((analyze("[[:space:]]"))?).literal_newline_at,
        None
    ));
    assert!(!(((analyze("[[:^space:]]"))?).can_match_newline));
    assert!(((analyze("[[:digit:]]"))?).allows_ascii_fast);
    assert!(((parse_fails("[[:foo:]]") && parse_fails("[[::]]")) && parse_fails("[[:^:]]")));
    assert!(parse_fails("[a-[:digit:]]"));
    assert!((parse_fails("[[:]") && parse_fails("[[:a]")));
    assert!(
        ((whole_uni("[[:a]]", ":") && whole_uni("[[:a]]", "a")) && !(whole_uni("[[:a]]", "[")))
    );
    assert!((whole_uni("[\\[:]", "[") && whole_uni("[\\[:]", ":")));
    assert!(((whole_uni("[]a]", "]") && whole_uni("[]a]", "a")) && !(whole_uni("[]a]", "b"))));
    assert!(
        ((!(whole_uni("[^]a]", "]")) && !(whole_uni("[^]a]", "a"))) && whole_uni("[^]a]", "b"))
    );
    assert!((whole_uni("[]]", "]") && !(whole_uni("[]]", "a"))));
    assert!((!(whole_uni("[^]]", "]")) && whole_uni("[^]]", "a")));
    assert!(((whole_uni("[]-a]", "]") && whole_uni("[]-a]", "^")) && whole_uni("[]-a]", "a")));
    assert!(((whole_uni("[]-]", "]") && whole_uni("[]-]", "-")) && !(whole_uni("[]-]", "a"))));
    assert!(
        (whole_uni("[[:digit:][:lower:]_]+", "a0_z9")
            && !(whole_uni("[[:digit:][:lower:]_]+", "A")))
    );
    assert!((parse_fails("[]") && parse_fails("[^]")));
    assert!(((analyze("[]\\p{Lu}]"))?).has_upper_literal);
    assert!(((analyze("[^]\\p{Lu}]"))?).has_upper_literal);
    Ok(())
}

// pkg/regex/regex_tests.blood:2473
/// lane1: unicode hex escapes, \\a, \\A, \\z, and surrogate/range checks
#[test]
fn test_regex_tests_2473() -> Result<(), TestError> {
    assert!(whole_uni("\\a", &(std_text_from_scalar(7u32))));
    assert!(
        ((whole_uni("\\u0041", "A") && whole_uni("\\u00e9", "é")) && whole_uni("\\u6771", "東"))
    );
    assert!(
        ((whole_uni("\\u{41}", "A") && whole_uni("\\u{000041}", "A"))
            && whole_uni("\\u{1F600}", "😀"))
    );
    assert!((whole_uni("\\U00000041", "A") && whole_uni("\\U0001F600", "😀")));
    assert!((((parse_unicode("\\uD7FF\\uE000\\U0010FFFF"))?).text_len == 22));
    assert!((whole_uni("[\\u0041-\\u005A]", "M") && !(whole_uni("[\\u0041-\\u005A]", "m"))));
    assert!((whole_uni("(?i)\\u0061", "A") && whole_uni("(?i)\\u{73}", "ſ")));
    assert!(
        (((analyze("\\u0041"))?).has_upper_literal && !(((analyze("\\u0061"))?).has_upper_literal))
    );
    assert!(
        (((analyze("\\u007f"))?).allows_ascii_fast && !(((analyze("\\u0080"))?).allows_ascii_fast))
    );
    assert!(!(((analyze("\\U0001F600"))?).allows_ascii_fast));
    assert!((parse_fails("\\uD800") && parse_fails("\\uDFFF")));
    assert!((parse_fails("\\u{D800}") && parse_fails("\\u{DFFF}")));
    assert!((parse_fails("\\U0000D800") && parse_fails("\\U0000DFFF")));
    assert!((parse_fails("\\u{110000}") && parse_fails("\\u{10000000000000000}")));
    assert!((parse_fails("\\U00110000") && parse_fails("\\UFFFFFFFF")));
    assert!(
        (((parse_fails("\\u12") && parse_fails("\\u123g")) && parse_fails("\\u{}"))
            && parse_fails("\\u{41"))
    );
    assert!((parse_fails("\\U1234567") && parse_fails("\\U1234567g")));
    let mut maz: Matcher = (Matcher_compile(
        "\\Afoo\\z",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(maz), "foo"), Some(Span { lo: 0, hi: 3 })));
    assert!(
        (if let None = (find(&(maz), "xfoo"))
            && let None = (find(&(maz), "foox"))
        {
            true
        } else {
            false
        })
    );
    assert!((parse_fails("[\\A]") && parse_fails("[\\z]")));
    Ok(())
}

// pkg/regex/regex_tests.blood:2499
/// lane1: {m,n} up to 4096 with pat_node_cost <= 16384 and mixed anchors
#[test]
fn test_regex_tests_2499() -> Result<(), TestError> {
    let mut s200: String = "".to_owned();
    for _i in 0..200 {
        s200.push_str("a");
    }
    let mut m200: Matcher = (Matcher_compile(
        "a{200}",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_matches(&(m200), &(s200)) && !(Matcher_matches(&(m200), "aaa"))));
    let mut m_hex: Matcher = (Matcher_compile(
        "[0-9a-f]{36,255}",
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
        (Matcher_matches(&(m_hex), "0123456789abcdef0123456789abcdef0123")
            && !(Matcher_matches(&(m_hex), "0123")))
    );
    assert!((((parse_unicode("a{1024}"))?).text_len == 7));
    assert!((((parse_unicode("a{0,1024}"))?).text_len == 9));
    assert!((((parse_unicode("a{500,1524}"))?).text_len == 11));
    assert!((((parse_unicode("a{1024,}"))?).text_len == 8));
    assert!((((parse_unicode("a{4096}"))?).text_len == 7));
    assert!((((parse_unicode("a{1,4096}"))?).text_len == 9));
    assert!(((parse_fails("a{4097}") && parse_fails("a{0,4097}")) && parse_fails("a{4097,}")));
    assert!(parse_fails("a{1,4098}"));
    assert!((parse_fails("(a{130}){130}") && parse_fails("(a{200}){200}")));
    assert!((parse_fails("((a{100}){100}){2}") && parse_fails("(((?:){100}){100}){100}")));
    assert!(parse_fails("((a{64}){64}){64}"));
    let mut pm1: Parsed = (parse_unicode("^foo|bar"))?;
    let mut pm2: Parsed = (parse_unicode("foo|^bar"))?;
    let mut pm3: Parsed = (parse_unicode("(^foo|bar)baz"))?;
    assert!(((pm1.mixed_anchor && !(pm1.anchored)) && pm1.has_choice));
    assert!(((pm2.mixed_anchor && !(pm2.anchored)) && pm2.has_choice));
    assert!(((pm3.mixed_anchor && !(pm3.anchored)) && pm3.has_choice));
    assert!(((parse_unicode("\\Afoo|bar"))?).mixed_anchor);
    assert!(((parse_unicode("\\Afoo|\\Abar"))?).anchored);
    assert!(!(((parse_unicode("\\Afoo|\\Abar"))?).mixed_anchor));
    Ok(())
}

// pkg/regex/regex_tests.blood:2531
/// lane1: PatternInfo.literal_newline_at matches raw/escaped newlines outside [^...]
#[test]
fn test_regex_tests_2531() -> Result<(), TestError> {
    assert!(matches!(((analyze("a\nb"))?).literal_newline_at, Some(1)));
    assert!(matches!(((analyze("a\\nb"))?).literal_newline_at, Some(1)));
    assert!(matches!(
        ((analyze("a\\x0ab"))?).literal_newline_at,
        Some(1)
    ));
    assert!(matches!(
        ((analyze("a\\x{0a}b"))?).literal_newline_at,
        Some(1)
    ));
    assert!(matches!(
        ((analyze("a\\u000ab"))?).literal_newline_at,
        Some(1)
    ));
    assert!(matches!(
        ((analyze("a\\u{a}b"))?).literal_newline_at,
        Some(1)
    ));
    assert!(matches!(
        ((analyze("a\\U0000000ab"))?).literal_newline_at,
        Some(1)
    ));
    assert!(matches!(((analyze("[\\n]"))?).literal_newline_at, Some(1)));
    assert!(matches!(((analyze("[a\nb]"))?).literal_newline_at, Some(2)));
    assert!(matches!(((analyze("[^\\n]+"))?).literal_newline_at, None));
    assert!(matches!(((analyze("[^a\nb]"))?).literal_newline_at, None));
    assert!(matches!(((analyze("[^]\\n]"))?).literal_newline_at, None));
    assert!(matches!(
        ((analyze("a\nb\nc"))?).literal_newline_at,
        Some(1)
    ));
    assert!(matches!(
        ((analyze("[^\\n]\\n"))?).literal_newline_at,
        Some(5)
    ));
    assert!(matches!(((analyze("a\\\\nb"))?).literal_newline_at, None));
    assert!(matches!(((analyze("\\s+"))?).literal_newline_at, None));
    assert!(matches!(((analyze("(?s)."))?).literal_newline_at, None));
    assert!(matches!(
        ((analyze("(?x)a\nb # comment\nc"))?).literal_newline_at,
        None
    ));
    assert!(matches!(
        ((analyze("(?x)a\\nb"))?).literal_newline_at,
        Some(5)
    ));
    assert!(matches!(
        ((analyze("(?x)[a\nb]"))?).literal_newline_at,
        Some(6)
    ));
    Ok(())
}

// pkg/regex/regex_tests.blood:2558
/// analyze_options folds in place so offsets and refusals index the caller's pattern
#[test]
fn test_regex_tests_2558() -> Result<(), TestError> {
    assert!(matches!(
        ((analyze_options("a\n", true))?).literal_newline_at,
        Some(1)
    ));
    assert!(matches!(
        ((analyze_options("a\\n", true))?).literal_newline_at,
        Some(1)
    ));
    assert!(matches!(
        ((analyze_options("a\\r", true))?).literal_cr_at,
        Some(1)
    ));
    assert!(matches!(
        ((analyze_options("a\\x00", true))?).literal_nul_at,
        Some(1)
    ));
    assert!(((analyze("A"))?).has_upper_literal);
    assert!(((analyze_options("A", false))?).has_upper_literal);
    assert!(!(((analyze_options("A", true))?).has_upper_literal));
    assert!(((analyze_options("(?-i:A)b", true))?).has_upper_literal);
    assert!(((analyze_options("(?-i)A", true))?).has_upper_literal);
    assert!(!(((analyze_options("(?-i:a)B", true))?).has_upper_literal));
    let mut bracket: String = "[".to_owned();
    let mut bad: Refused = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (analyze_options(&(bracket), true))?;
            Refused {
                from: 9,
                to: 9,
                why: "".to_owned(),
            }
        })
    })() {
        Ok(value) => value,
        Err(e) => e.clone(),
    };
    assert!(((bad.from == 0) && (bad.to == 1)));
    assert!(((&(bracket)[bad.from..bad.to]) == "["));
    Ok(())
}

// pkg/regex/regex_tests.blood:2579
/// laneA: PatternInfo.literal_cr_at matches raw/escaped/range CR outside [^...] and (?x)
#[test]
fn test_regex_tests_2579() -> Result<(), TestError> {
    assert!(matches!(((analyze("a\\rb"))?).literal_cr_at, Some(1)));
    assert!(matches!(((analyze("a\\x0db"))?).literal_cr_at, Some(1)));
    assert!(matches!(((analyze("a\\x{d}b"))?).literal_cr_at, Some(1)));
    assert!(matches!(((analyze("a\\u000db"))?).literal_cr_at, Some(1)));
    assert!(matches!(
        ((analyze("a\\U0000000db"))?).literal_cr_at,
        Some(1)
    ));
    assert!(matches!(((analyze("[\\r]"))?).literal_cr_at, Some(1)));
    assert!(matches!(
        ((analyze("[\\x0b-\\x0f]"))?).literal_cr_at,
        Some(5)
    ));
    assert!(matches!(((analyze("[\\r\\n]"))?).literal_cr_at, Some(1)));
    assert!(matches!(((analyze("\\n"))?).literal_cr_at, None));
    assert!(matches!(((analyze("[^\\r]+"))?).literal_cr_at, None));
    assert!(matches!(((analyze("[^a\\rb]"))?).literal_cr_at, None));
    assert!(matches!(((analyze("\\s"))?).literal_cr_at, None));
    assert!(matches!(((analyze("(?x)a\rb"))?).literal_cr_at, None));
    assert!(matches!(((analyze("a\\\\rb"))?).literal_cr_at, None));
    assert!(matches!(((analyze("[a-z]+Z\\r"))?).literal_cr_at, Some(7)));
    Ok(())
}

// pkg/regex/regex_tests.blood:2597
/// laneA: PatternInfo.literal_alts is a choice of plain literal runs only
#[test]
fn test_regex_tests_2597() -> Result<(), TestError> {
    assert!(lits_eq(
        &(((analyze("foo|bar"))?).literal_alts),
        &(vec!["foo".to_owned(), "bar".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("abc"))?).literal_alts),
        &(vec!["abc".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("(?:ab)"))?).literal_alts),
        &(vec!["ab".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("(foo|bar)"))?).literal_alts),
        &(vec!["foo".to_owned(), "bar".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("a|b|c"))?).literal_alts),
        &(vec!["a".to_owned(), "b".to_owned(), "c".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("\\x66oo|bar"))?).literal_alts),
        &(vec!["foo".to_owned(), "bar".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("café|naïve"))?).literal_alts),
        &(vec!["café".to_owned(), "naïve".to_owned()])
    ));
    assert!(lits_eq(
        &(((analyze("[a]bc|de"))?).literal_alts),
        &(vec!["abc".to_owned(), "de".to_owned()])
    ));
    assert!(((((analyze("a|"))?).literal_alts).len() == 0));
    assert!(((((analyze(""))?).literal_alts).len() == 0));
    assert!(((((analyze("(?i)a|b"))?).literal_alts).len() == 0));
    assert!(((((analyze("a+b"))?).literal_alts).len() == 0));
    assert!(((((analyze("a.b"))?).literal_alts).len() == 0));
    assert!(((((analyze("\\p{Greek}|a"))?).literal_alts).len() == 0));
    assert!(((((analyze("^foo|bar"))?).literal_alts).len() == 0));
    Ok(())
}

// pkg/regex/regex_tests.blood:2615
/// laneA: PatternInfo.required_non_ascii_atom is one mandatory atom holding no ASCII scalar
#[test]
fn test_regex_tests_2615() -> Result<(), TestError> {
    assert!(((analyze("\\p{Greek}"))?).required_non_ascii_atom);
    assert!(((analyze("\\p{Greek}+"))?).required_non_ascii_atom);
    assert!(((analyze("\\p{Han}{2,3}"))?).required_non_ascii_atom);
    assert!(!(((analyze("\\p{Greek}*"))?).required_non_ascii_atom));
    assert!(!(((analyze("\\p{Greek}?"))?).required_non_ascii_atom));
    assert!(!(((analyze("\\p{Latin}+"))?).required_non_ascii_atom));
    assert!(!(((analyze("\\p{^Greek}+"))?).required_non_ascii_atom));
    assert!(!(((analyze("a\\p{Greek}+"))?).required_non_ascii_atom));
    assert!(!(((analyze("[\\p{Greek}a]+"))?).required_non_ascii_atom));
    assert!(!(((analyze("\\s"))?).required_non_ascii_atom));
    assert!(!(((analyze(""))?).required_non_ascii_atom));
    assert!(!(((analyze("\\n"))?).required_non_ascii_atom));
    assert!(!(((analyze("\\n{2}"))?).required_non_ascii_atom));
    assert!(!(((analyze("[\\n\\p{Greek}]+"))?).required_non_ascii_atom));
    assert!(((analyze("\\p{Han}{2}"))?).required_non_ascii_atom);
    assert!(!(((analyze_options("ſ{2}", true))?).required_non_ascii_atom));
    assert!(!(((analyze_options("K{2}", true))?).required_non_ascii_atom));
    assert!(((analyze_options("\\p{Greek}{2}", false))?).required_non_ascii_atom);
    assert!(((analyze_options("\\p{Greek}{2}", true))?).required_non_ascii_atom);
    Ok(())
}

// pkg/regex/regex_tests.blood:2639
/// laneA: pcre literal breaks read quoting, comments, nested classes and ranges
#[test]
fn test_regex_tests_2639() -> Result<(), TestError> {
    assert!(matches!(pcre_literal_nl_at("[[a-z]--[x]]"), None));
    assert!(matches!(pcre_literal_nl_at("[^a[b]\n]"), Some(6)));
    assert!(matches!(pcre_literal_nl_at("[^a[b\n]"), None));
    assert!(matches!(
        pcre_literal_nl_at("(?x) foo # comment\n bar"),
        None
    ));
    assert!(matches!(pcre_literal_nl_at("a\\nb"), Some(1)));
    assert!(matches!(pcre_literal_nl_at("[\\x0a-\\x0e]"), Some(1)));
    assert!(matches!(pcre_literal_nl_at("\\Q\\n\\E"), None));
    assert!(matches!(pcre_literal_nl_at("(?#\\n)a"), None));
    assert!(matches!(pcre_literal_nl_at("\\p{Cc}"), None));
    assert!(matches!(pcre_literal_cr_at("a\\rb"), Some(1)));
    assert!(matches!(pcre_literal_cr_at("[\\x0b-\\x0f]"), Some(5)));
    assert!(matches!(pcre_literal_cr_at("[^\\r]+"), None));
    assert!(matches!(pcre_literal_cr_at("(?x)a\rb"), None));
    assert!(matches!(pcre_literal_cr_at("\\Q\\r\\E"), None));
    assert!(matches!(pcre_literal_cr_at("(?#\\r)a"), None));
    assert!(matches!(pcre_literal_cr_at("\\s\\W"), None));
    assert!(matches!(pcre_literal_cr_at("[\\Q[^\\E\\r]"), Some(7)));
    assert!(matches!(pcre_literal_cr_at("[\\Q\\r\\E]"), None));
    assert!(matches!(pcre_literal_cr_at("[^\\Q]\\E\\n]"), None));
    assert!(matches!(pcre_literal_cr_at("[^a[b\\r]c]"), None));
    assert!(matches!(pcre_literal_cr_at("[a[b\\r]c]"), Some(4)));
    assert!(matches!(pcre_literal_nl_at("[\\Q[^\\E\\n]"), Some(7)));
    Ok(())
}

// pkg/regex/regex_tests.blood:2667
/// perf parity: SkipKind Byte2/Byte3/Fold2/Fold3, InnerSkip bounded/line_bound & fwd64 match slow oracle
#[test]
fn test_regex_tests_2667() -> Result<(), TestError> {
    let mut pats: [String; 14] = [
        "foo|bar|baz".to_owned(),
        "error|warn|fatal".to_owned(),
        "(?i)foo|bar|baz".to_owned(),
        "(?i)error|warn|fatal".to_owned(),
        "\\b(?:foo|bar|baz)\\b".to_owned(),
        "alpha|beta|gamma|delta|omega".to_owned(),
        "[0-9]{4}-[0-9]{2}-[0-9]{2}".to_owned(),
        "[A-Z]{4}[0-9]{3}".to_owned(),
        "[a-z0-9._]+@[a-z0-9.]+\\.[a-z]{2,4}".to_owned(),
        "(?s)[a-z]+@[a-z]+".to_owned(),
        "(?i)service".to_owned(),
        "(?i)kelvin".to_owned(),
        "(?i:foo)BAR".to_owned(),
        "[a-z_][a-z0-9_]{12,}".to_owned(),
    ];
    let mut pad: String = "".to_owned();
    for _i in 0..20 {
        (pad).push_str("zzzz 0123456789 _=- ");
    }
    let mut s_long: String = (pad).to_owned();
    (s_long).push_str("\nline two 2026-12-08 alice.smith@example.org ſervice Kelvin ");
    (s_long).push_str(&((pad).to_owned()));
    (s_long)
        .push_str("FOOBAR foobar xfoo foo WARN error FATAL omega ABCD987 gateway_router_id_42\n");
    let mut s_nonl: String = (pad).to_owned();
    (s_nonl).push_str("bob_42@sub.io");
    let mut hays: [String; 6] = [
        "".to_owned(),
        "x".to_owned(),
        "fooBAR FOOBAR foobar foo bar baz ſervice Kelvin".to_owned(),
        "2026-12-08 billing-worker 12-34-5678".to_owned(),
        s_long.to_owned(),
        s_nonl.to_owned(),
    ];
    for pi in 0..14 {
        let mut m: Matcher = (Matcher_compile(
            &((pats)[pi]),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        for hi in 0..6 {
            let mut h: String = (hays)[hi].clone();
            let mut slow: Option<Span> = bytes_search_slow(&(m), (h).as_bytes(), 0);
            let mut fast: Option<Span> = find_bytes(&(m), (h).as_bytes());
            let mut same_opt: bool = match (slow, fast) {
                (None, None) => true,
                (Some(a), Some(b)) => ((a.lo == b.lo) && (a.hi == b.hi)),
                _ => false,
            };
            assert!(same_opt);
            assert!((is_match(&(m), &(h)) == (matches!(slow, Some(_)))));
            assert!((is_match_bytes(&(m), (h).as_bytes()) == (matches!(slow, Some(_)))));
            assert!(
                (Matcher_matches(&(m), &(h))
                    == (match slow {
                        Some(sp) => {
                            ((sp.lo == 0) && (sp.hi == h.len()))
                        }
                        None => {
                            false
                        }
                    }))
            );
        }
    }
    let mut raw: Bytes = Vec::<u8>::new();
    for _i in 0..80 {
        (raw).push(120u8);
    }
    (raw).push(0xffu8);
    (raw).extend_from_slice(("2026-12-08").as_bytes());
    (raw).push(0x80u8);
    (raw).extend_from_slice(("alpha_beta_gamma_123 foo ").as_bytes());
    (raw).push(0xc0u8);
    (raw).extend_from_slice(("a@b.co").as_bytes());
    let mut d: &[u8] = (raw).as_slice();
    for pi in 0..14 {
        let mut m: Matcher = (Matcher_compile(
            &((pats)[pi]),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        let mut slow: Option<Span> = bytes_search_slow(&(m), d, 0);
        let mut fast: Option<Span> = find_bytes(&(m), d);
        let mut same_opt: bool = match (slow, fast) {
            (None, None) => true,
            (Some(a), Some(b)) => ((a.lo == b.lo) && (a.hi == b.hi)),
            _ => false,
        };
        assert!(same_opt);
        assert!((is_match_bytes(&(m), d) == (matches!(slow, Some(_)))));
    }
    Ok(())
}

// pkg/regex/regex_tests.blood:2741
/// regression: inner_start_floor aligns UTF-8, find_at guards from>len, and Refused spans keep UTF-8 boundaries
#[test]
fn test_regex_tests_2741() -> Result<(), TestError> {
    let mut m_wb: Matcher = (Matcher_compile(
        "\\ba?q",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_nwb: Matcher = (Matcher_compile(
        "\\Ba?q",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_cw: Matcher = (Matcher_compile(
        "a?q",
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_pair_wb: Matcher = (Matcher_compile(
        "\\b[a-z]{0,3}q0z",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_pair_nwb: Matcher = (Matcher_compile(
        "\\B[a-z]{0,3}q0z",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut word_hays: [String; 5] = [
        "αq".to_owned(),
        "éq".to_owned(),
        "ſq".to_owned(),
        "Kq".to_owned(),
        "中q".to_owned(),
    ];
    for i in 0..5 {
        let mut h: String = (word_hays)[i].clone();
        assert!((!(is_match(&(m_wb), &(h))) && (matches!(find(&(m_wb), &(h)), None))));
        assert!((is_match(&(m_nwb), &(h)) && (matches!(find(&(m_nwb), &(h)), Some(_)))));
        assert!((!(is_match(&(m_cw), &(h))) && (matches!(find(&(m_cw), &(h)), None))));
        let mut w1: PikeWork = pike_work_for(&(m_wb.prog));
        let mut w2: PikeWork = pike_work_for(&(m_nwb.prog));
        let mut w3: PikeWork = pike_work_for(&(m_cw.prog));
        assert!(matches!(
            pike_find_first_bytes(&(m_wb.prog), &(m_wb.alphabet), &mut (w1), (h).as_bytes(), 0),
            None
        ));
        assert!(matches!(
            pike_find_first_bytes(
                &(m_nwb.prog),
                &(m_nwb.alphabet),
                &mut (w2),
                (h).as_bytes(),
                0
            ),
            Some(_)
        ));
        assert!(matches!(
            pike_find_first_bytes(&(m_cw.prog), &(m_cw.alphabet), &mut (w3), (h).as_bytes(), 0),
            None
        ));
    }
    assert!(
        (is_match(&(m_wb), "😀q") && (matches!(find(&(m_wb), "😀q"), Some(Span { lo: 4, hi: 5 }))))
    );
    assert!((!(is_match(&(m_nwb), "😀q")) && (matches!(find(&(m_nwb), "😀q"), None))));
    assert!((!(is_match(&(m_pair_wb), "é中q0z")) && is_match(&(m_pair_nwb), "é中q0z")));
    let mut m_over: Matcher = (Matcher_compile(
        "[a-z_][a-z0-9_]{12,}|",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(!(Matcher_has_flat_dfa(&(m_over))));
    assert!(matches!(find_at(&(m_over), "abc", 4), None));
    assert!(matches!(find_at(&(m_over), "abc", 100), None));
    assert!(matches!(search_slow(&(m_over), "abc", 10), None));
    assert!(matches!(
        bytes_search_slow(&(m_over), ("abc").as_bytes(), 10),
        None
    ));
    assert!(matches!(
        bytes_search_fwd64(&(m_over), ("abc").as_bytes(), 10),
        None
    ));
    let mut m_over_wb: Matcher = (Matcher_compile(
        "a[ab]{10}\\b|\\b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find_at(&(m_over_wb), "abc", 10), None));
    assert!(matches!(
        bytes_search_slow(&(m_over_wb), ("abc").as_bytes(), 10),
        None
    ));
    let mut bad_pats: [String; 4] = [
        "(?-ſ".to_owned(),
        "\\x{É".to_owned(),
        "\\é".to_owned(),
        "\\xaK".to_owned(),
    ];
    for i in 0..4 {
        let mut p: String = (bad_pats)[i].clone();
        let mut got_ref: bool = false;
        match (|| -> Result<_, Refused> {
            Ok({
                let _ = (parse_unicode(&(p)))?;
            })
        })() {
            Ok(value) => value,
            Err(Refused {
                from: from,
                to: to,
                why: _,
            }) => {
                got_ref = true;
                assert!(((from <= to) && (to <= p.len())));
                assert!(((from == p.len()) || (((p).as_bytes()[from] & 192u8) != 128u8)));
                assert!(((to == p.len()) || (((p).as_bytes()[to] & 192u8) != 128u8)));
                let mut _slice: String = (p)[from..to].to_owned();
            }
        };
        assert!(got_ref);
    }
    let mut big: String = "".to_owned();
    for _i in 0..4095 {
        (big).push_str("a");
    }
    (big).push_str("é");
    let mut got_4k: bool = false;
    match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_unicode(&(big)))?;
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            to: to,
            why: _,
        }) => {
            got_4k = true;
            assert!(((from == 4095) && (to == 4097)));
            assert!(((&(big)[from..to]) == "é"));
        }
    };
    assert!(got_4k);
    Ok(())
}

// pkg/regex/regex_tests.blood:2808
/// pattern length refusals name the active byte limit
#[test]
fn test_regex_tests_2808() -> Result<(), TestError> {
    let mut text = "a".repeat(1_048_577);
    let mut bounded = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_unicode(&(text)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            to: to,
            why: why,
        }) => {
            (((from == 4096) && (to == text.len()))
                && (why == "a pattern may be at most 4096 bytes"))
        }
    };
    assert!(bounded);
    let mut runtime = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_runtime(&(text)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            to: to,
            why: why,
        }) => {
            (((from == 1_048_576) && (to == text.len()))
                && (why == "a pattern may be at most 1048576 bytes"))
        }
    };
    assert!(runtime);
    Ok(())
}

// pkg/regex/regex_tests.blood:2822
/// find_all suppresses empty matches adjacent to previous non-empty match
#[test]
fn test_regex_tests_2822() -> Result<(), TestError> {
    assert!((found_all("a*", "aba") == "0-1,2-3"));
    assert!((found_all("a*", "ba") == "0-0,1-2"));
    assert!((found_all("a*", "abba") == "0-1,2-2,3-4"));
    assert!((found_all("a*", "aa") == "0-2"));
    assert!((found_all("a*", "b") == "0-0,1-1"));
    assert!((found_all("a*", "bb") == "0-0,1-1,2-2"));
    assert!((found_all("a*", "") == "0-0"));
    assert!((found_all("b*", "aba") == "0-0,1-2,3-3"));
    assert!((found_all("a?b?", "aba") == "0-2,2-3"));
    assert!((found_all("$|a", "xa") == "1-2"));
    assert!((found_all("$|x", "xa") == "0-1,2-2"));
    assert!((found_all("a|$", "a") == "0-1"));
    assert!((found_all("a|\\b", "ab") == "0-1,2-2"));
    assert!((found_all("a*?", "ab") == "0-0,1-1,2-2"));
    assert!((found_all("", "abc") == "0-0,1-1,2-2,3-3"));
    let mut ma: Matcher = (Matcher_compile(
        "a*",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut aea: Vec<Span> = find_all(&(ma), "aéa");
    assert!(
        ((((((aea).len() == 2) && (((aea)[0]).lo == 0)) && (((aea)[0]).hi == 1))
            && (((aea)[1]).lo == 3))
            && (((aea)[1]).hi == 4))
    );
    let mut bad: Vec<u8> = vec![97u8];
    (bad).push(0xffu8);
    (bad).push(97u8);
    let mut bs: Vec<Span> = find_all_bytes(&(ma), &((bad).as_slice()));
    assert!(
        ((((((bs).len() == 2) && (((bs)[0]).lo == 0)) && (((bs)[0]).hi == 1))
            && (((bs)[1]).lo == 2))
            && (((bs)[1]).hi == 3))
    );
    Ok(())
}

// pkg/regex/regex_tests.blood:2850
/// pike_captures_all_bytes, pike_find_all_bytes, Captures.span, and template_needs_captures
#[test]
fn test_regex_tests_2850() -> Result<(), TestError> {
    let mut m_ab_star: Matcher = (Matcher_compile(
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
    let mut caps_aba: Vec<Captures> = pike_captures_all_bytes(&(m_ab_star), ("aba").as_bytes());
    let mut spans_aba: Vec<Span> = pike_find_all_bytes(&(m_ab_star), ("aba").as_bytes());
    assert!((((caps_aba).len() == 2) && ((spans_aba).len() == 2)));
    assert!(
        ((((((spans_aba)[0]).lo == 0) && (((spans_aba)[0]).hi == 1))
            && (((spans_aba)[1]).lo == 2))
            && (((spans_aba)[1]).hi == 3))
    );
    assert!(matches!(
        Captures_get(&((caps_aba)[0]), 1),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        Captures_get(&((caps_aba)[1]), 1),
        Some(Span { lo: 2, hi: 3 })
    ));
    let mut m_alt: Matcher = (Matcher_compile(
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
    let mut caps_ab: Vec<Captures> = pike_captures_all_bytes(&(m_alt), ("abab").as_bytes());
    let mut spans_ab: Vec<Span> = pike_find_all_bytes(&(m_alt), ("abab").as_bytes());
    assert!((((caps_ab).len() == 2) && ((spans_ab).len() == 2)));
    assert!(
        ((((((spans_ab)[0]).lo == 0) && (((spans_ab)[0]).hi == 1)) && (((spans_ab)[1]).lo == 2))
            && (((spans_ab)[1]).hi == 3))
    );
    assert!(matches!(
        Captures_get(&((caps_ab)[0]), 1),
        Some(Span { lo: 0, hi: 1 })
    ));
    assert!(matches!(
        Captures_get(&((caps_ab)[1]), 1),
        Some(Span { lo: 2, hi: 3 })
    ));
    let mut bad: Bytes = Vec::<u8>::new();
    (bad).push(b'a');
    (bad).push(0xffu8);
    (bad).push(b'b');
    let mut m_named: Matcher = (Matcher_compile(
        "(?P<ch>a|b)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut bad_caps: Vec<Captures> = pike_captures_all_bytes(&(m_named), &((bad).as_slice()));
    assert!(((bad_caps).len() == 2));
    let mut exp0: Bytes = Vec::<u8>::new();
    expand_template_into(
        "[$1:${ch}]",
        &((bad).as_slice()),
        &((bad_caps)[0]),
        &mut (exp0),
    );
    let mut exp1: Bytes = Vec::<u8>::new();
    expand_template_into(
        "[$1:${ch}]",
        &((bad).as_slice()),
        &((bad_caps)[1]),
        &mut (exp1),
    );
    assert!(((utf8(&(exp0)))? == "[a:a]"));
    assert!(((utf8(&(exp1)))? == "[b:b]"));
    let mut sp0: Captures = Captures_span(3, 6);
    let mut hay: &[u8] = ("xx foo yy").as_bytes();
    assert!(
        ((utf8(
            &(expand_template(
                "$0|${0}|$00|${00}|$0a|$1|${1}|$name|$$|${}|${a-b}|${$0}|${unclosed|$",
                hay,
                &(sp0)
            ))
        ))? == "foo|foo|foo|foo|||||$|${}|${a-b}|${foo}|${unclosed|$")
    );
    assert!(!(template_needs_captures("")));
    assert!(!(template_needs_captures("plain")));
    assert!(!(template_needs_captures("$$ $0 ${0} $00 ${00} ${000} ${} ${a-b} ${unclosed $")));
    assert!(template_needs_captures("$1"));
    assert!(template_needs_captures("$10"));
    assert!(template_needs_captures("${1}"));
    assert!(template_needs_captures("${01}"));
    assert!(template_needs_captures("$0a"));
    assert!(template_needs_captures("$name"));
    assert!(template_needs_captures("${name}"));
    let mut m_az: Matcher = (Matcher_compile(
        "\\Afoo\\z",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_matches(&(m_az), "foo") && !(is_match(&(m_az), "foo\nbar"))));
    assert!(match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_unicode("foo\\Z"))?;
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
            let _ = (parse_unicode("\\yfoo"))?;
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
            let _ = (parse_unicode("\\Yfoo"))?;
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

// pkg/regex/regex_tests.blood:2909
/// case-insensitive negated POSIX and Unicode property classes fold before negation
#[test]
fn test_regex_tests_2909() -> Result<(), TestError> {
    assert!((!(whole_uni("(?i)[[:^lower:]]", "a")) && !(whole_uni("(?i)[[:^lower:]]", "A"))));
    assert!((!(whole_uni("(?i)[[:^lower:]]", "ſ")) && !(whole_uni("(?i)[[:^lower:]]", "K"))));
    assert!(whole_uni("(?i)[[:^lower:]]", "1"));
    assert!((!(whole_uni("(?i-u)[[:^lower:]]", "a")) && !(whole_uni("(?i-u)[[:^lower:]]", "A"))));
    assert!((whole_uni("(?i-u)[[:^lower:]]", "1") && !(whole_uni("(?i-u)[[:^lower:]]", "é"))));
    assert!((!(whole_uni("(?i)[[:^upper:]]", "a")) && !(whole_uni("(?i)[[:^upper:]]", "A"))));
    assert!(whole_uni("(?i)[[:^upper:]]", "1"));
    assert!((whole_uni("(?i)\\p{Lu}", "a") && whole_uni("(?i)[\\p{Lu}]", "a")));
    assert!(
        ((!(whole_uni("(?i)\\P{Lu}", "a")) && !(whole_uni("(?i)\\P{Lu}", "A")))
            && whole_uni("(?i)\\P{Lu}", "1"))
    );
    assert!(
        ((!(whole_uni("(?i)[\\P{Lu}]", "a")) && !(whole_uni("(?i)[\\P{Lu}]", "A")))
            && whole_uni("(?i)[\\P{Lu}]", "1"))
    );
    assert!(
        (!(whole_uni("(?i)[\\p{^Uppercase}]", "a")) && !(whole_uni("(?i)[\\p{^Lowercase}]", "A")))
    );
    assert!((!(whole_uni("(?i)\\p{sc!=Greek}", "μ")) && !(whole_uni("(?i)[\\p{sc!=Greek}]", "μ"))));
    assert!((!(whole_uni("(?i)[\\p{sc!=Greek}]", "µ")) && whole_uni("(?i)[\\p{sc!=Greek}]", "a")));
    assert!(
        ((whole_uni("(?i)[[:^alpha:]a]", "a") && whole_uni("(?i)[[:^alpha:]a]", "A"))
            && !(whole_uni("(?i)[[:^alpha:]a]", "b")))
    );
    Ok(())
}

// pkg/regex/regex_tests.blood:2926
/// hostile empty character classes compile consistently across Matcher and Pike
#[test]
fn test_regex_tests_2926() -> Result<(), TestError> {
    let mut empty_pats: &[String] = &([
        "[^\\s\\S]".to_owned(),
        "[^\\d\\D]".to_owned(),
        "[^\\w\\W]".to_owned(),
        "\\P{Any}".to_owned(),
        "[\\P{Any}]".to_owned(),
    ]);
    for i in 0..empty_pats.len() {
        let mut m: Matcher = (Matcher_compile(
            &((empty_pats)[i]),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        let mut p: Pike = (pike_unicode(&((empty_pats)[i])))?;
        let mut w: PikeWork = Pike_work(&(p));
        assert!(
            ((!(Matcher_matches(&(m), "")) && !(Matcher_matches(&(m), "a")))
                && !(Matcher_matches(&(m), "é")))
        );
        assert!(!(is_match(&(m), "abc 123 café\n")));
        assert!(matches!(find(&(m), "abc"), None));
        assert!(((find_all(&(m), "abc")).len() == 0));
        assert!(((pike_find_all_bytes(&(m), ("abc").as_bytes())).len() == 0));
        assert!(matches!(
            find_first_bytes(&(p), &mut (w), ("abc").as_bytes(), 0),
            None
        ));
    }
    let mut m_na: Matcher = (Matcher_compile(
        "(?-u)[[:^ascii:]]",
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
        ((!(Matcher_matches(&(m_na), "a")) && !(Matcher_matches(&(m_na), "é")))
            && !(is_match(&(m_na), "abc")))
    );
    let mut m_cna: Matcher = (Matcher_compile(
        "(?-u)[^[:^ascii:]]",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_matches(&(m_cna), "a") && Matcher_matches(&(m_cna), "é")));
    let mut m_star: Matcher = (Matcher_compile(
        "[^\\s\\S]*",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_matches(&(m_star), "") && !(Matcher_matches(&(m_star), "a"))));
    let mut m_neg: Matcher = (Matcher_compile(
        "(?![^\\s\\S])a",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_matches(&(m_neg), "a") && !(Matcher_matches(&(m_neg), "b"))));
    let mut m_alt: Matcher = (Matcher_compile(
        "[^\\s\\S]|foo",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_matches(&(m_alt), "foo") && !(Matcher_matches(&(m_alt), "bar"))));
    assert!(match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_unicode("[]"))?;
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
            let _ = (parse_unicode("[^]"))?;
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
            let _ = (parse_unicode("[z-a]"))?;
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
            let _ = (parse_unicode("[a-\\d]"))?;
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

// pkg/regex/regex_tests.blood:2964
/// hostile nesting, budget caps, ReDoS patterns, and epsilon loops stay bounded
#[test]
fn test_regex_tests_2964() -> Result<(), TestError> {
    let mut open31: String = "".to_owned();
    let mut close31: String = "".to_owned();
    for _i in 0..31 {
        (open31).push_str("(?:");
        (close31).push_str(")");
    }
    let mut ok31: String = format!("{}a{}", open31, close31);
    let mut bad32: String = format!("(?:{})", ok31);
    let mut m31: Matcher = (Matcher_compile(
        &(ok31),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_matches(&(m31), "a") && !(Matcher_matches(&(m31), "b"))));
    let mut ref32: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_unicode(&(bad32)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from, to: to, ..
        }) => ((from <= to) && (to <= bad32.len())),
    };
    assert!(ref32);
    let mut nested_rep: String = "a".to_owned();
    for _i in 0..16 {
        nested_rep = format!("(?:{}){{2}}", nested_rep);
    }
    assert!(match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_unicode(&(nested_rep)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => {
            true
        }
    });
    let mut p4096: String = String::with_capacity(4096);
    for _i in 0..4096 {
        (p4096).push_str("a");
    }
    let _ = (parse_unicode(&(p4096)))?;
    let mut p4097: String = format!("{}é", p4096);
    let mut ref_len: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_unicode(&(p4097)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from, to: to, ..
        }) => ((from == 4096) && (to == p4097.len())),
    };
    assert!(ref_len);
    for ep in ([
        "()*".to_owned(),
        "((?:)*)*".to_owned(),
        "(?m)(^|$)*".to_owned(),
        "a{0,0}".to_owned(),
    ])
    .iter()
    .cloned()
    {
        let mut m: Matcher = (Matcher_compile(
            &(ep),
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?;
        let mut p: Pike = (pike_unicode(&(ep)))?;
        let mut w: PikeWork = Pike_work(&(p));
        assert!(matches!(find(&(m), "ab"), Some(_)));
        assert!(((pike_find_all_bytes(&(m), ("ab").as_bytes())).len() > 0));
        assert!(matches!(
            find_first_bytes(&(p), &mut (w), ("ab").as_bytes(), 0),
            Some(_)
        ));
    }
    let mut evil_hay: String = String::with_capacity(4001);
    for _i in 0..4000 {
        (evil_hay).push_str("a");
    }
    (evil_hay).push_str("c");
    for pat in ([
        "(a+)+b".to_owned(),
        "(a|aa)+b".to_owned(),
        "([a-zA-Z]+)*b".to_owned(),
        "(a*)*b".to_owned(),
        "(?:a|a?)+b".to_owned(),
    ])
    .iter()
    .cloned()
    {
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
        assert!(!(is_match(&(m), &(evil_hay))));
        assert!(matches!(find(&(m), &(evil_hay)), None));
        assert!(matches!(
            find_first_bytes(&(p), &mut (w), (evil_hay).as_bytes(), 0),
            None
        ));
    }
    Ok(())
}

// pkg/regex/regex_tests.blood:3016
/// hostile fuzz: seeded invalid UTF-8 byte streams match identically across Matcher and Pike
#[test]
fn test_regex_tests_3016() -> Result<(), TestError> {
    let mut pats: &[String] = &([
        "\\w+".to_owned(),
        "\\S+".to_owned(),
        ".+".to_owned(),
        "[^a]+".to_owned(),
        "(?i)foo".to_owned(),
        "\\b\\w+\\b".to_owned(),
        "(?-u)[a-z]+".to_owned(),
        "café|[0-9]+".to_owned(),
    ]);
    let mut ms: Vec<Matcher> = Vec::<Matcher>::new();
    let mut ps: Vec<Pike> = Vec::<Pike>::new();
    for pi in 0..pats.len() {
        (ms).push(
            (Matcher_compile(
                &((pats)[pi]),
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default,
                },
            ))?,
        );
        (ps).push((pike_unicode(&((pats)[pi])))?);
    }
    let mut rng: std_rand_Rng = std_rand_seeded(0x9e37_79b9_7f4a_7c15usize);
    for _case in 0..40 {
        let mut target: usize = ((rng).below(64usize) + 1);
        let mut b: Bytes = Vec::<u8>::with_capacity((target + 8));
        while ((b).len() < target) {
            let mut r: usize = (rng).below(16usize);
            if (r == 0) {
                (b).push(0x00u8);
            } else if (r == 1) {
                (b).push(0x80u8);
            } else if (r == 2) {
                (b).push(0xffu8);
            } else if (r == 3) {
                (b).push(0xfeu8);
            } else if (r == 4) {
                (b).push(0xc0u8);
                (b).push(0xafu8);
            } else if (r == 5) {
                (b).push(0xedu8);
                (b).push(0xa0u8);
                (b).push(0x80u8);
            } else if (r == 6) {
                (b).push(0xf4u8);
                (b).push(0x90u8);
                (b).push(0x80u8);
                (b).push(0x80u8);
            } else if (r == 7) {
                (b).push(0xe2u8);
                (b).push(0x82u8);
            } else if (r == 8) {
                (b).extend_from_slice(("café").as_bytes());
            } else if (r == 9) {
                (b).extend_from_slice(("FoO").as_bytes());
            } else if (r == 10) {
                (b).extend_from_slice(("😀").as_bytes());
            } else if (r == 11) {
                (b).push(b'\n');
            } else if (r == 12) {
                (b).push(b' ');
            } else if (r == 13) {
                (b).push(b'a');
            } else if (r == 14) {
                (b).push(b'z');
            } else {
                (b).push(b'7');
            };
        }
        {
            let mut d: &[u8] = (b).as_slice();
            for pi in 0..pats.len() {
                let mut w: PikeWork = Pike_work(&((ps)[pi]));
                let mut ma: Vec<Span> = find_all_bytes(&((ms)[pi]), d);
                let mut pa: Vec<Span> = pike_find_all_bytes(&((ms)[pi]), d);
                assert!(((ma).len() == (pa).len()));
                let mut pf: Option<Span> = find_first_bytes(&((ps)[pi]), &mut (w), d, 0);
                if ((ma).len() == 0) {
                    assert!(matches!(pf, None));
                } else {
                    let mut s0: Span = (ma)[0];
                    assert!(
                        (if let Some(Span { lo: lo, hi: hi }) = (pf)
                            && (lo == s0.lo)
                            && (hi == s0.hi)
                        {
                            true
                        } else {
                            false
                        })
                    );
                };
                for k in 0..(ma).len() {
                    let mut sm: Span = (ma)[k];
                    let mut sp: Span = (pa)[k];
                    assert!(((sm.lo == sp.lo) && (sm.hi == sp.hi)));
                    assert!(std_bytes_is_valid_utf8(&(&(d)[sm.lo..sm.hi])));
                }
                assert!((is_match_bytes(&((ms)[pi]), d) == ((ma).len() > 0)));
            }
        };
    }
    Ok(())
}

// pkg/regex/regex_tests.blood:3073
/// P1-7: {,N} quantifier with empty lower bound is refused like Rust regex
#[test]
fn test_regex_tests_3073() -> Result<(), TestError> {
    for bad in ([
        "a{,2}".to_owned(),
        "a{,0}".to_owned(),
        "a{,3}".to_owned(),
        "a{,}".to_owned(),
        "a{}".to_owned(),
        "(?x)a{ , 2 }".to_owned(),
        "a{,2".to_owned(),
        "a{,".to_owned(),
        "a{2,1}".to_owned(),
    ])
    .iter()
    .cloned()
    {
        assert!(parse_fails(&(bad)));
        let mut ok: bool = match (|| -> Result<_, Refused> {
            Ok({
                let _ = (parse_unicode(&(bad)))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(Refused {
                from: from,
                to: to,
                why: _,
            }) => ((from <= to) && (to <= bad.len())),
        };
        assert!(ok);
    }
    assert!(
        ((whole_uni("a{0,2}", "") && whole_uni("a{0,2}", "aa")) && !(whole_uni("a{0,2}", "aaa")))
    );
    assert!(
        ((whole_uni("a{2,}", "aa") && whole_uni("a{2,}", "aaaa")) && !(whole_uni("a{2,}", "a")))
    );
    assert!((whole_uni("a{2}", "aa") && !(whole_uni("a{2}", "a"))));
    Ok(())
}

// pkg/regex/regex_tests.blood:3089
/// nested character-class set operations (&&, --, ~~) and nested [...] match Rust regex-syntax
#[test]
fn test_regex_tests_3089() -> Result<(), TestError> {
    let mut m_cons: Matcher = (Matcher_compile(
        "[a-z&&[^aeiou]]+",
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
        find(&(m_cons), "alpha"),
        Some(Span { lo: 1, hi: 4 })
    ));
    assert!(matches!(find(&(m_cons), "aeiou"), None));
    assert!(whole_uni("[a-z&&[^aeiou]]+", "lph"));
    let mut m_diff: Matcher = (Matcher_compile(
        "[a-z--[aeiou]]",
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
        (((Matcher_matches(&(m_diff), "b") && Matcher_matches(&(m_diff), "z"))
            && !(Matcher_matches(&(m_diff), "a")))
            && !(Matcher_matches(&(m_diff), "e")))
    );
    let mut m_sym: Matcher = (Matcher_compile(
        "[a-z~~[m-z]]",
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
        (((Matcher_matches(&(m_sym), "a") && Matcher_matches(&(m_sym), "l"))
            && !(Matcher_matches(&(m_sym), "m")))
            && !(Matcher_matches(&(m_sym), "z")))
    );
    assert!(
        ((whole_uni("[a-d~~[c-f]]", "a") && whole_uni("[a-d~~[c-f]]", "f"))
            && !(whole_uni("[a-d~~[c-f]]", "c")))
    );
    let mut m_chain1: Matcher = (Matcher_compile(
        "[a-f--c-e&&d-z]",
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
        (((Matcher_matches(&(m_chain1), "f") && !(Matcher_matches(&(m_chain1), "a")))
            && !(Matcher_matches(&(m_chain1), "d")))
            && !(Matcher_matches(&(m_chain1), "e")))
    );
    let mut m_chain2: Matcher = (Matcher_compile(
        "[a-d~~c-f&&b-e]",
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
        (((Matcher_matches(&(m_chain2), "b") && Matcher_matches(&(m_chain2), "e"))
            && !(Matcher_matches(&(m_chain2), "a")))
            && !(Matcher_matches(&(m_chain2), "c")))
    );
    assert!(
        (whole_uni("[[a-z]&&[^aeiou]]+", "rhythm") && !(whole_uni("[[a-z]&&[^aeiou]]+", "area")))
    );
    assert!(
        (whole_uni("[a-z&&[a-z&&[^aeiou]]]", "b") && !(whole_uni("[a-z&&[a-z&&[^aeiou]]]", "a")))
    );
    assert!(
        ((whole_uni("[^a-z&&[^aeiou]]", "a") && whole_uni("[^a-z&&[^aeiou]]", "1"))
            && !(whole_uni("[^a-z&&[^aeiou]]", "b")))
    );
    assert!(
        ((whole_uni("(?i)[a-z&&[^aeiou]]", "B") && !(whole_uni("(?i)[a-z&&[^aeiou]]", "A")))
            && !(whole_uni("(?i)[a-z&&[^aeiou]]", "E")))
    );
    assert!((whole_uni("(?i)[a-z--[aeiou]]", "F") && !(whole_uni("(?i)[a-z--[aeiou]]", "A"))));
    assert!(
        ((whole_uni("(?i)[a-z&&[^s]]", "A") && !(whole_uni("(?i)[a-z&&[^s]]", "S")))
            && !(whole_uni("(?i)[a-z&&[^s]]", "ſ")))
    );
    assert!(
        ((whole_uni("[[:alpha:]&&[^aeiou]]", "b") && !(whole_uni("[[:alpha:]&&[^aeiou]]", "a")))
            && !(whole_uni("[[:alpha:]&&[^aeiou]]", "1")))
    );
    assert!((whole_uni("[\\w&&\\d]", "5") && !(whole_uni("[\\w&&\\d]", "a"))));
    assert!(
        ((whole_uni("[\\w--\\d]", "a") && whole_uni("[\\w--\\d]", "_"))
            && !(whole_uni("[\\w--\\d]", "5")))
    );
    assert!((whole_uni("[\\w~~\\d]", "a") && !(whole_uni("[\\w~~\\d]", "5"))));
    assert!(((whole_uni("[--a]", "-") && whole_uni("[--a]", "a")) && !(whole_uni("[--a]", "0"))));
    assert!(((whole_uni("[---]", "-") && whole_uni("[a---]", "a")) && !(whole_uni("[a---]", "-"))));
    assert!((whole_uni("[]--a]", "]") && !(whole_uni("[]--a]", "a"))));
    assert!(
        !(is_match(
            &((Matcher_compile(
                "[a-z--[a-z]]",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "abc"
        ))
    );
    assert!(
        !(is_match(
            &((Matcher_compile(
                "[a-z&&[^a-z]]",
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "abc"
        ))
    );
    assert!((whole_uni("[^a-z--[a-z]]", "a") && whole_uni("[^a-z--[a-z]]", "é")));
    let mut info_ws: PatternInfo = (analyze("[\\s--[\\n]]"))?;
    assert!((!(info_ws.can_match_newline) && (matches!(info_ws.literal_newline_at, None))));
    assert!((whole_uni("[\\s--[\\n]]", " ") && !(whole_uni("[\\s--[\\n]]", "\n"))));
    assert!(
        (((parse_fails("[[]") && parse_fails("[[]]")) && parse_fails("[[a]"))
            && parse_fails("[a-[b]]"))
    );
    let mut deep_open: String = "".to_owned();
    let mut deep_close: String = "".to_owned();
    for _i in 0..33 {
        (deep_open).push_str("[");
        (deep_close).push_str("]");
    }
    assert!(parse_fails(&(format!("{}a{}", deep_open, deep_close))));
    Ok(())
}

// pkg/regex/regex_tests.blood:3142
/// non-leading, repeated, and quantified anchors compile and match identically across Matcher and Pike
#[test]
fn test_regex_tests_3142() -> Result<(), TestError> {
    let mut m_hat2: Matcher = (Matcher_compile(
        "^^alpha",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_matches(&(m_hat2), "alpha") && !(Matcher_matches(&(m_hat2), "xalpha"))));
    assert!(matches!(
        find(&(m_hat2), "alpha"),
        Some(Span { lo: 0, hi: 5 })
    ));
    assert!(matches!(find(&(m_hat2), "xalpha"), None));
    let mut m_ahat: Matcher = (Matcher_compile(
        "a^",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((!(Matcher_matches(&(m_ahat), "a")) && !(is_match(&(m_ahat), "aaa"))));
    let mut m_qfoo: Matcher = (Matcher_compile(
        "^?foo",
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
        find(&(m_qfoo), "foo"),
        Some(Span { lo: 0, hi: 3 })
    ));
    assert!(matches!(
        find(&(m_qfoo), "xfoo"),
        Some(Span { lo: 1, hi: 4 })
    ));
    let mut m_pfoo: Matcher = (Matcher_compile(
        "^+foo",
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
        find(&(m_pfoo), "foo"),
        Some(Span { lo: 0, hi: 3 })
    ));
    assert!(matches!(find(&(m_pfoo), "xfoo"), None));
    let mut m_aq: Matcher = (Matcher_compile(
        "a?^foo",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(m_aq), "foo"), Some(Span { lo: 0, hi: 3 })));
    assert!(
        (if let None = (find(&(m_aq), "afoo"))
            && let None = (find(&(m_aq), "xfoo"))
        {
            true
        } else {
            false
        })
    );
    let mut pat_dd: String = "$$".to_owned();
    assert!((pat_dd.len() == 2));
    let mut m_dd: Matcher = (Matcher_compile(
        &(pat_dd),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_matches(&(m_dd), "") && !(Matcher_matches(&(m_dd), "a"))));
    assert!(matches!(find(&(m_dd), "abc"), Some(Span { lo: 3, hi: 3 })));
    let mut m_dq: Matcher = (Matcher_compile(
        "$?",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(m_dq), "abc"), Some(Span { lo: 0, hi: 0 })));
    assert!(((find_all(&(m_dq), "ab")).len() == 3));
    let mut anchor_pats: &[String] = &([
        "^^alpha".to_owned(),
        "a^".to_owned(),
        "a^b".to_owned(),
        "a\\Ab".to_owned(),
        "^?foo".to_owned(),
        "^+foo".to_owned(),
        "^*foo".to_owned(),
        "^{0}foo".to_owned(),
        "^{1,3}foo".to_owned(),
        "^{0,3}foo".to_owned(),
        "a?^foo".to_owned(),
        "(^a)+".to_owned(),
        "(^a)*".to_owned(),
        "(^|a)foo".to_owned(),
        "^(?:^?foo)$".to_owned(),
        "^(?:^+foo)$".to_owned(),
        "$$".to_owned(),
        "$?".to_owned(),
        "$+".to_owned(),
        "$*".to_owned(),
        "foo$$".to_owned(),
        "foo$?".to_owned(),
        "foo$+".to_owned(),
        "foo$a".to_owned(),
        "(?m)^^alpha".to_owned(),
        "(?m)^?foo".to_owned(),
    ]);
    let mut hays: &[String] = &([
        "".to_owned(),
        "a".to_owned(),
        "aa".to_owned(),
        "ab".to_owned(),
        "alpha".to_owned(),
        "xalpha".to_owned(),
        "foo".to_owned(),
        "xfoo".to_owned(),
        "afoo".to_owned(),
        "foobar".to_owned(),
        "fooa".to_owned(),
        "x\nalpha".to_owned(),
    ]);
    for pi in 0..anchor_pats.len() {
        let mut pat: String = (anchor_pats)[pi].clone();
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
        for hi in 0..hays.len() {
            let mut h: String = (hays)[hi].clone();
            let mut mf: Option<Span> = find(&(m), &(h));
            let mut pf: Option<Span> = find_first_bytes(&(p), &mut (w), (h).as_bytes(), 0);
            assert!((is_match(&(m), &(h)) == (matches!(pf, Some(_)))));
            match (mf, pf) {
                (Some(a), Some(b)) => {
                    assert!(((a.lo == b.lo) && (a.hi == b.hi)))
                }
                (None, None) => (),
                _ => {
                    assert!(false)
                }
            };
            let mut ma: Vec<Span> = find_all(&(m), &(h));
            let mut pa: Vec<Span> = find_all_first_bytes(&(p), &mut (w), (h).as_bytes());
            assert!(((ma).len() == (pa).len()));
            for k in 0..(ma).len() {
                assert!(((((ma)[k]).lo == ((pa)[k]).lo) && (((ma)[k]).hi == ((pa)[k]).hi)));
            }
        }
    }
    assert!(matches!(
        find(
            &((Matcher_compile(
                "^^alpha",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "alpha!"
        ),
        Some(Span { lo: 0, hi: 5 })
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "^^alpha",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "alphaX"
        ),
        None
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "^?foo",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            " foo "
        ),
        Some(Span { lo: 1, hi: 4 })
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "^+foo",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            " foo "
        ),
        None
    ));
    assert!(matches!(
        find(
            &((Matcher_compile(
                "a^",
                CompileOptions {
                    word: true,
                    unicode: true,
                    ucp: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "a"
        ),
        None
    ));
    Ok(())
}

// pkg/regex/regex_tests.blood:3214
/// v0.1.1 Fix 3, 4, 5: runtime (?-u) raw bytes, -w invalid-UTF-8 boundaries, >1024 bounds & chained quantifiers
#[test]
fn test_regex_tests_3214() -> Result<(), TestError> {
    let mut m_ff: Matcher = (Matcher_from_parsed(
        &((parse_runtime("(?-u:\\xff)"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut h_ff: Vec<u8> = text_buf("a");
    (h_ff).push(0xffu8);
    push_str_bytes(&mut (h_ff), "b");
    assert!(is_match_bytes(&(m_ff), &((h_ff).as_slice())));
    assert!(matches!(
        find_bytes(&(m_ff), &((h_ff).as_slice())),
        Some(Span { lo: 1, hi: 2 })
    ));
    let mut m_rng: Matcher = (Matcher_from_parsed(
        &((parse_runtime("(?-u:[\\x7f-\\x80]+)"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut h_rng: Vec<u8> = vec![0x7fu8];
    (h_rng).push(0x80u8);
    assert!(matches!(
        find_bytes(&(m_rng), &((h_rng).as_slice())),
        Some(Span { lo: 0, hi: 2 })
    ));
    let mut m_neg: Matcher = (Matcher_from_parsed(
        &((parse_runtime("(?-u)[^ab\\n]"))?),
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
        find_bytes(&(m_neg), &((h_ff).as_slice())),
        Some(Span { lo: 1, hi: 2 })
    ));
    let mut m_dot: Matcher = (Matcher_from_parsed(
        &((parse_runtime("(?-u)a.b"))?),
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
        find_bytes(&(m_dot), &((h_ff).as_slice())),
        Some(Span { lo: 0, hi: 3 })
    ));
    let mut m_nw: Matcher = (Matcher_from_parsed(
        &((parse_runtime("(?-u)\\W"))?),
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
        find_bytes(&(m_nw), &((h_ff).as_slice())),
        Some(Span { lo: 1, hi: 2 })
    ));
    let mut m_na: Matcher = (Matcher_from_parsed(
        &((parse_runtime("(?-u)[[:^ascii:]]"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut h_e: Vec<u8> = text_buf("é");
    assert!(((find_all_bytes(&(m_na), &((h_e).as_slice()))).len() == 2));
    let mut ref_e: bool = (parse_runtime("(?-u)[é]")).is_err();
    let mut ref_xb: bool = (parse_runtime("(?-u)[\\x{ff}]")).is_err();
    assert!((ref_e && ref_xb));
    let mut m_fast_asc: Matcher = (Matcher_from_parsed(
        &((parse_runtime("(?-u)\\w+"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((m_fast_asc.fast && !(Matcher_uses_pike(&(m_fast_asc)))));
    let mut m_mix: Matcher = (Matcher_from_parsed(
        &((parse_runtime("é(?-u:\\xff)ন"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut h_mix: Vec<u8> = text_buf("é");
    (h_mix).push(0xffu8);
    push_str_bytes(&mut (h_mix), "ন");
    assert!(
        (if let Some(Span { lo: 0, hi: hi }) = (find_bytes(&(m_mix), &((h_mix).as_slice())))
            && (hi == (h_mix).len())
        {
            true
        } else {
            false
        })
    );
    let mut mw_b: Matcher = (Matcher_compile(
        "b",
        CompileOptions {
            word: true,
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut mw_b_lazy: Matcher = (Matcher_compile(
        "b+?",
        CompileOptions {
            word: true,
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut h_cont: Vec<u8> = text_buf("a");
    (h_cont).push(0x80u8);
    push_str_bytes(&mut (h_cont), "b c");
    assert!(matches!(find_bytes(&(mw_b), &((h_cont).as_slice())), None));
    assert!(matches!(
        find_bytes(&(mw_b_lazy), &((h_cont).as_slice())),
        None
    ));
    let mut h_rbad: Vec<u8> = text_buf("a b");
    (h_rbad).push(0xffu8);
    push_str_bytes(&mut (h_rbad), "c");
    assert!(matches!(find_bytes(&(mw_b), &((h_rbad).as_slice())), None));
    assert!(matches!(
        find_bytes(&(mw_b_lazy), &((h_rbad).as_slice())),
        None
    ));
    let mut m_1025: Matcher = (Matcher_from_parsed(
        &((parse_runtime("x{1025}"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut xs_1025: String = "".to_owned();
    for _i in 0..1025 {
        (xs_1025).push_str("x");
    }
    assert!(!(is_match(&(m_1025), &(&(xs_1025)[0..1024]))));
    assert!(matches!(
        find(&(m_1025), &(xs_1025)),
        Some(Span { lo: 0, hi: 1025 })
    ));
    let mut m_w1500: Matcher = (Matcher_from_parsed(
        &((parse_runtime("\\w{1500}"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut ws_1500: String = "".to_owned();
    for _i in 0..1500 {
        (ws_1500).push_str("a");
    }
    assert!((is_match(&(m_w1500), &(ws_1500)) && !(is_match(&(m_w1500), &(&(ws_1500)[0..1499])))));
    let mut m_c23: Matcher = (Matcher_from_parsed(
        &((parse_runtime("x{2}{3}"))?),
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
        find(&(m_c23), "xxxxxx"),
        Some(Span { lo: 0, hi: 6 })
    ));
    assert!(!(is_match(&(m_c23), "xxxxx")));
    let mut m_pp: Matcher = (Matcher_from_parsed(
        &((parse_runtime("a++a"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(is_match(&(m_pp), "aa"));
    let mut m_1m: Matcher = (Matcher_from_parsed(
        &((parse_runtime("x{1000}{1000}"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(!(is_match(&(m_1m), "x")));
    Ok(())
}

// pkg/regex/regex_tests.blood:3289
/// aho find_at folds the scanned byte under aho_build_fold
#[test]
fn test_regex_tests_3289() -> Result<(), TestError> {
    let mut m: Matcher = (Matcher_compile_with_unicode(
        "alpha",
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
    let mut folded: Vec<String> = vec!["alpha".to_owned(), "alphabet".to_owned()];
    let mut folded_ac: Option<AhoCorasick> = aho_build_fold(&(folded), true);
    assert!(matches!(folded_ac, Some(_)));
    if let Some(ac) = (folded_ac.clone()) {
        let mut upper: Vec<u8> = ("XXALPHABET").as_bytes().to_vec();
        assert!(matches!(
            AhoCorasick_find_at(&(ac), &(m), &((upper).as_slice()), 0),
            Some(Span { lo: 2, hi: 7 })
        ));
        assert!(matches!(
            AhoCorasick_find_at(&(ac), &(m), &((upper).as_slice()), 2),
            Some(Span { lo: 2, hi: 7 })
        ));
        assert!(matches!(
            AhoCorasick_find_at(&(ac), &(m), &((upper).as_slice()), 3),
            None
        ));
    };
    let mut plain: Vec<String> = vec!["alpha".to_owned(), "alphabet".to_owned()];
    let mut direct: Option<AhoCorasick> = aho_build(&(plain));
    assert!(matches!(direct, Some(_)));
    if let Some(ac) = (direct.clone()) {
        let mut upper: Vec<u8> = ("XXALPHABET").as_bytes().to_vec();
        let mut lower: Vec<u8> = ("xxalphabet").as_bytes().to_vec();
        assert!(matches!(
            AhoCorasick_find_at(&(ac), &(m), &((upper).as_slice()), 0),
            None
        ));
        assert!(matches!(
            AhoCorasick_find_at(&(ac), &(m), &((lower).as_slice()), 0),
            Some(Span { lo: 2, hi: 7 })
        ));
    };
    Ok(())
}

// pkg/regex/regex_tests.blood:3314
/// Refused derives std.Eq and std.Show for interpolation and std.text.show
#[test]
fn test_regex_tests_3314() -> Result<(), TestError> {
    let mut err: Refused = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (parse_unicode("[z-a]"))?;
            Refused {
                from: 0,
                to: 0,
                why: "".to_owned(),
            }
        })
    })() {
        Ok(value) => value,
        Err(e) => e.clone(),
    };
    let mut shown: String = format!("{:?}", err.clone());
    let mut interp: String = format!("{}", err);
    assert!((shown == interp));
    assert!(((shown).contains("Refused") && (shown).contains("in order")));
    assert!(
        (err == Refused {
            from: err.from,
            to: err.to,
            why: (err.why).to_owned()
        })
    );
    Ok(())
}

// pkg/regex/regex_tests.blood:3326
/// a marked scanner run cannot skip a different save bit or transition
#[test]
fn test_regex_tests_3326() -> Result<(), TestError> {
    let mut runs = vec![Run { lo: 0, hi: 0 }; 2];
    (runs)[1] = Run {
        lo: 0x6161616161616161,
        hi: 0x6363636363636363,
    };
    let mut edges = vec![Edge { raw: 0 }; 512];
    (edges)[(256 + ('a' as usize))] = Edge { raw: 258 };
    (edges)[(256 + ('b' as usize))] = Edge { raw: 259 };
    (edges)[(256 + ('c' as usize))] = Edge { raw: 258 };
    assert!(matches!(
        Scanner_from_tables(
            [0u16; 128],
            128,
            (edges).clone(),
            Vec::<u16>::new(),
            vec![0],
            (runs).clone()
        ),
        None
    ));
    (edges)[(256 + ('b' as usize))] = Edge { raw: 0 };
    assert!(matches!(
        Scanner_from_tables(
            [0u16; 128],
            128,
            (edges).clone(),
            Vec::<u16>::new(),
            vec![0],
            (runs).clone()
        ),
        None
    ));
    (edges)[(256 + ('b' as usize))] = Edge { raw: 256 };
    assert!(matches!(
        Scanner_from_tables(
            [0u16; 128],
            128,
            edges.clone(),
            Vec::<u16>::new(),
            vec![0],
            runs.clone()
        ),
        Some(_)
    ));
    Ok(())
}

// pkg/regex/regex_tests.blood:3340
/// malformed pinned Unicode rows refuse compilation instead of changing the pattern
#[test]
fn test_regex_tests_3340() -> Result<(), TestError> {
    let mut bad = wide();
    bad.general = text_buf("oops");
    assert!(
        (match (|| -> Result<_, Refused> {
            Ok({
                let _ = (Matcher_compile_with_unicode(
                    "\\p{Greek}",
                    &(bad),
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
            Err(Refused { .. }) => {
                true
            }
        })
    );
    let mut props = wide();
    props.properties = text_buf("0020 ? White_Space");
    assert!(
        (match (|| -> Result<_, Refused> {
            Ok({
                let _ = (Matcher_compile_with_unicode(
                    "\\p{Greek}",
                    &(props),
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
            Err(Refused { .. }) => {
                true
            }
        })
    );
    let mut folds = wide();
    folds.folding = text_buf("0041 ? C; 0061;");
    assert!(
        (match (|| -> Result<_, Refused> {
            Ok({
                let _ = (Matcher_compile_with_unicode(
                    "(?i)a",
                    &(folds),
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
            Err(Refused { .. }) => {
                true
            }
        })
    );
    Ok(())
}

// pkg/regex/regex_tests.blood:3353
pub fn search_slow(mut m: &Matcher, mut s: &str, mut from: usize) -> Option<Span> {
    if (from > (*s).len()) {
        return None;
    };
    let mut states: usize = ((*m).accepts).len();
    let mut live: Vec<usize> = vec![usize::MAX; states];
    let mut next: Vec<usize> = vec![usize::MAX; states];
    let mut hit: Option<Span> = None;
    let mut best: usize = usize::MAX;
    let mut prev_w: bool = (((*m).word_start != 1) && match_prev_word_str(&(*m), &(s), from));
    let mut at: usize = from;
    while (at < (*s).len()) {
        let mut b: u8 = (s).as_bytes()[at];
        let mut width: usize = std_text_scalar_len(b);
        if ((b & 192) != 128) {
            let mut class: usize = match_class(&(*m), &(s), at, b);
            let mut init: usize = if prev_w { (*m).word_start } else { 1 };
            let mut fresh: bool = ((at == from) || !((*m).anchored));
            if fresh && ((((*m).accepts)[init] & (1 << class)) != 0) {
                hit = better(hit, Span { lo: at, hi: at });
                if (at < best) {
                    best = at;
                };
            };
            for i in 0..states {
                (next)[i] = usize::MAX;
            }
            for st in 1..states {
                let mut lo: usize = (live)[st];
                if (lo != usize::MAX) {
                    seed(
                        &mut (next),
                        (((*m).next)[((st * (*m).stride) + class)] as usize),
                        lo,
                    );
                };
            }
            if fresh {
                seed(
                    &mut (next),
                    (((*m).next)[((init * (*m).stride) + class)] as usize),
                    at,
                );
            };
            let mut stop: usize = (at + width);
            let mut ahead: usize = next_bit(&(*m), &(s), stop);
            let mut low: usize = usize::MAX;
            for st in 1..states {
                let mut lo: usize = (next)[st];
                if (lo != usize::MAX) {
                    if (lo < low) {
                        low = lo;
                    };
                    if ((((*m).accepts)[st] & ahead) != 0) {
                        hit = better(hit, Span { lo: lo, hi: stop });
                        if (lo < best) {
                            best = lo;
                        };
                    };
                };
            }
            for i in 0..states {
                (live)[i] = (next)[i];
            }
            prev_w = (((*m).word_start != 1) && ((((*m).word_mask >> class) & 1) != 0));
            if (low > best) {
                break;
            };
        };
        at = (at + width);
    }
    if (!((*m).anchored) || ((from == 0) && ((*s).len() == 0))) {
        let mut init_eof: usize = if prev_w { (*m).word_start } else { 1 };
        let mut bit: usize = next_bit(&(*m), &(s), (*s).len());
        if ((((*m).accepts)[init_eof] & bit) != 0) {
            hit = better(
                hit,
                Span {
                    lo: (*s).len(),
                    hi: (*s).len(),
                },
            );
        };
    };
    hit
}

// pkg/regex/regex_tests.blood:3407
pub fn match_prev_word_str(mut m: &Matcher, mut s: &str, mut pos: usize) -> bool {
    if ((pos == 0) || ((*m).word_mask == 0)) {
        return false;
    };
    let mut p: usize = (pos - 1);
    while (p > 0) && (((s).as_bytes()[p] & 192u8) == 128u8) {
        p = (p - 1);
    }
    ((((*m).word_mask >> match_class(&(*m), &(s), p, (s).as_bytes()[p])) & 1) != 0)
}

// pkg/regex/regex_tests.blood:3416
pub fn next_bit(mut m: &Matcher, mut s: &str, mut at: usize) -> usize {
    if (at >= (*s).len()) {
        (1 << (*m).stride)
    } else {
        (1 << match_class(&(*m), &(s), at, (s).as_bytes()[at]))
    }
}

// pkg/regex/regex_tests.blood:3421
pub fn seed(mut next: &mut Vec<usize>, mut to: usize, mut lo: usize) -> () {
    if (to != 0) && (to < (*next).len()) && (((*next)[to] == usize::MAX) || (lo < (*next)[to])) {
        (*next)[to] = lo;
    };
}

// pkg/regex/regex_tests.blood:3427
#[inline]
pub fn match_class(mut m: &Matcher, mut s: &str, mut at: usize, mut b: u8) -> usize {
    if (b < 128) {
        (((*m).alphabet.ascii)[(b as usize)] as usize)
    } else {
        let mut c: usize = ((s).scalar_at(at) as usize);
        if (((*m).alphabet.pages).len() == 0) {
            (((*m).alphabet.cells)[0] as usize)
        } else {
            (((*m).alphabet.cells)[(((((*m).alphabet.pages)[(c >> 8)] as usize) << 8) | (c & 255))]
                as usize)
        }
    }
}

// pkg/regex/regex_tests.blood:3440
/// Scanner.from_tables rejects eof below 128 and above 255
#[test]
fn test_regex_tests_3440() -> Result<(), TestError> {
    let mut runs = vec![Run { lo: 0, hi: 0 }; 2];
    let mut edges = vec![Edge { raw: 0 }; 512];
    assert!(matches!(
        Scanner_from_tables(
            [0u16; 128],
            0,
            (edges).clone(),
            Vec::<u16>::new(),
            vec![0],
            (runs).clone()
        ),
        None
    ));
    assert!(matches!(
        Scanner_from_tables(
            [0u16; 128],
            65,
            (edges).clone(),
            Vec::<u16>::new(),
            vec![0],
            (runs).clone()
        ),
        None
    ));
    assert!(matches!(
        Scanner_from_tables(
            [0u16; 128],
            127,
            (edges).clone(),
            Vec::<u16>::new(),
            vec![0],
            (runs).clone()
        ),
        None
    ));
    assert!(matches!(
        Scanner_from_tables(
            [0u16; 128],
            256,
            (edges).clone(),
            Vec::<u16>::new(),
            vec![0],
            (runs).clone()
        ),
        None
    ));
    assert!(matches!(
        Scanner_from_tables(
            [0u16; 128],
            usize::MAX,
            (edges).clone(),
            Vec::<u16>::new(),
            vec![0],
            (runs).clone()
        ),
        None
    ));
    assert!(matches!(
        Scanner_from_tables(
            [0u16; 128],
            128,
            (edges).clone(),
            Vec::<u16>::new(),
            vec![0],
            (runs).clone()
        ),
        Some(_)
    ));
    assert!(matches!(
        Scanner_from_tables(
            [0u16; 128],
            255,
            edges.clone(),
            Vec::<u16>::new(),
            vec![0],
            runs.clone()
        ),
        Some(_)
    ));
    Ok(())
}

// pkg/regex/regex_tests.blood:3452
pub fn folds_malformed(mut raw: &str) -> bool {
    let mut data: &[u8] = (raw).as_bytes();
    match (|| -> Result<_, Malformed> {
        Ok({
            let _ = (folds(data))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Malformed { .. }) => true,
    }
}

// pkg/regex/regex_tests.blood:3457
pub fn folds_malformed_at(mut raw: &str) -> Option<usize> {
    let mut data: &[u8] = (raw).as_bytes();
    match (|| -> Result<_, Malformed> {
        Ok({
            let _ = (folds(data))?;
            None
        })
    })() {
        Ok(value) => value,
        Err(Malformed { at: at }) => Some(at),
    }
}

// pkg/regex/regex_tests.blood:3462
/// ucd.folds rejects malformed C/S rows and unknown status while skipping F/T
#[test]
fn test_regex_tests_3462() -> Result<(), TestError> {
    let mut valid: &[u8] = ("0041; C; 0061; # A\n00DF; F; 0073 0073;\n0049; T; 0131;\n017F; S; 0073\n0042; C; 0062 # comment\n0061; C; 0061;\n0043; C; 0063;  \n0044; C; 0064; # ok\r\n").as_bytes();
    let mut rows = (folds(valid))?;
    assert!(((rows).len() == 5));
    assert!(((((rows)[0]).plain == 0x0041) && (((rows)[0]).folded == 0x0061)));
    assert!(((((rows)[1]).plain == 0x017F) && (((rows)[1]).folded == 0x0073)));
    assert!(((((rows)[2]).plain == 0x0042) && (((rows)[2]).folded == 0x0062)));
    assert!(((((rows)[3]).plain == 0x0043) && (((rows)[3]).folded == 0x0063)));
    assert!(((((rows)[4]).plain == 0x0044) && (((rows)[4]).folded == 0x0064)));
    let mut only_ft: &[u8] = ("00DF; F; 0073 0073;\n0049; T;\n").as_bytes();
    assert!((((folds(only_ft))?).len() == 0));
    assert!(folds_malformed("0041; C;\n"));
    assert!(folds_malformed("0041; C;   \n"));
    assert!(folds_malformed("0041; C; ;\n"));
    assert!(folds_malformed("0041; C; # missing\n"));
    assert!((folds_malformed_at("0041; C; 0061 junk\n") == Some(14)));
    assert!((folds_malformed_at("0041; C; 0061; junk\n") == Some(15)));
    assert!((folds_malformed_at("0041; C; 0061;;\n") == Some(14)));
    assert!(folds_malformed("0041; S; 0061 0062;\n"));
    assert!(folds_malformed("0041; C; 00G1;\n"));
    assert!(folds_malformed("0041; X; 0061;\n"));
    assert!(folds_malformed("0041; c; 0061;\n"));
    Ok(())
}

// pkg/regex/regex_tests.blood:3488
/// Scanner.empty satisfies scanner_tables_valid and stops without trapping
#[test]
fn test_regex_tests_3488() -> Result<(), TestError> {
    let mut sc: Scanner = Scanner_empty();
    assert!(scanner_tables_valid(&(sc)));
    assert!((((sc.eof == 128) && ((sc.edges).len() == 512)) && ((sc.runs).len() == 2)));
    assert!((((sc.pages).len() == 0) && ((sc.cells).len() == 1)));
    assert!(matches!(
        Scanner_from_tables(
            sc.first,
            sc.eof,
            (sc.edges).clone(),
            (sc.pages).clone(),
            (sc.cells).clone(),
            (sc.runs).clone()
        ),
        Some(_)
    ));
    let mut empty_b: &[u8] = ("").as_bytes();
    let mut ascii_b: &[u8] = ("abc").as_bytes();
    let mut wide_b: &[u8] = ("éa").as_bytes();
    let mut partial: [u8; 1] = [0xc3u8];
    let mut bad: [u8; 2] = [0x80u8, 0x61u8];
    assert!((end(&(sc), empty_b, 0) == 0));
    assert!((end(&(sc), ascii_b, 0) == 0));
    assert!((end(&(sc), ascii_b, 2) == 2));
    assert!((end(&(sc), ascii_b, 99) == 3));
    assert!((end(&(sc), wide_b, 0) == 0));
    assert!((end(&(sc), &(bad), 0) == 2));
    assert!(matches!(end_open(&(sc), empty_b, 0), Cut::Pending));
    assert!(matches!(end_open(&(sc), ascii_b, 0), Cut::At { end: 0 }));
    assert!(matches!(end_open(&(sc), ascii_b, 99), Cut::At { end: 3 }));
    assert!(matches!(end_open(&(sc), wide_b, 0), Cut::At { end: 0 }));
    assert!(matches!(end_open(&(sc), &(partial), 0), Cut::Pending));
    assert!(matches!(end_open(&(sc), &(bad), 0), Cut::At { end: 2 }));
    Ok(())
}

// pkg/regex/regex_tests.blood:3516
/// Parsed.clear_lazy allows flat DFA routing while keeping lazy prog spans
#[test]
fn test_regex_tests_3516() -> Result<(), TestError> {
    let mut orig: Parsed = (parse_unicode("a+?"))?;
    let mut p: Parsed = (orig).clone();
    assert!((orig.has_lazy && p.has_lazy));
    Parsed_clear_lazy(&mut (p));
    assert!((!(p.has_lazy) && orig.has_lazy));
    let mut m_lazy: Matcher = (Matcher_from_parsed(
        &(orig),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_dfa: Matcher = (Matcher_from_parsed(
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
    assert!((Matcher_uses_pike(&(m_lazy)) && !(Matcher_uses_pike(&(m_dfa)))));
    assert!((is_match(&(m_dfa), "aaa") && !(is_match(&(m_dfa), "bbb"))));
    let mut hay: &[u8] = ("aaa").as_bytes();
    let mut spans: Vec<Span> = pike_find_all_bytes_raw(&(m_dfa), hay);
    assert!(((spans).len() == 3));
    assert!(((((spans)[0]).lo == 0) && (((spans)[0]).hi == 1)));
    assert!(((((spans)[1]).lo == 1) && (((spans)[1]).hi == 2)));
    assert!(((((spans)[2]).lo == 2) && (((spans)[2]).hi == 3)));
    let mut greedy: Parsed = (parse_unicode("a+"))?;
    assert!(!(greedy.has_lazy));
    Parsed_clear_lazy(&mut (greedy));
    assert!(!(greedy.has_lazy));
    Ok(())
}
