// Ported from pkg/regex/v014_parity_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/v014_parity_tests.blood:9
pub fn v14_span(mut s: Option<Span>, mut lo: usize, mut hi: usize) -> bool {
    match s {
        Some(sp) => ((sp.lo == lo) && (sp.hi == hi)),
        None => false,
    }
}

// pkg/regex/v014_parity_tests.blood:16
pub fn v14_all(mut p: &Pike, mut hay: &str) -> Vec<Span> {
    let mut w: PikeWork = Pike_work(&(*p));
    pike_find_all_first(
        &((*p).prog),
        &((*p).alphabet),
        &mut (w),
        (hay).as_bytes(),
        false,
    )
}

// pkg/regex/v014_parity_tests.blood:21
pub fn v14_find_from(mut p: &Pike, mut hay: &str, mut from: usize) -> Option<Span> {
    let mut w: PikeWork = Pike_work(&(*p));
    find_first_bytes(&(*p), &mut (w), (hay).as_bytes(), from)
}

// pkg/regex/v014_parity_tests.blood:26
pub fn v14_spans_eq(mut got: &Vec<Span>, mut want_lo: &[usize], mut want_hi: &[usize]) -> bool {
    if ((*got).len() != want_lo.len()) {
        return false;
    };
    for i in 0..(*got).len() {
        let mut sp: Span = (*got)[i];
        if ((sp.lo != (want_lo)[i]) || (sp.hi != (want_hi)[i])) {
            return false;
        };
    }
    true
}

// pkg/regex/v014_parity_tests.blood:35
/// v014 pike leftmost-first: empty first branch wins in a star
#[test]
fn test_v014_parity_tests_35() -> Result<(), TestError> {
    let mut p: Pike = (pike_unicode("(|a)*"))?;
    let mut two: Vec<Span> = v14_all(&(p), "a");
    assert!(v14_spans_eq(
        &(two),
        &([0usize, 1usize]),
        &([0usize, 1usize])
    ));
    let mut three: Vec<Span> = v14_all(&(p), "ab");
    assert!(v14_spans_eq(
        &(three),
        &([0usize, 1usize, 2usize]),
        &([0usize, 1usize, 2usize])
    ));
    assert!(v14_span(v14_find_from(&(p), "ab", 0), 0, 0));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:44
/// v014 pike leftmost-first: (|ab)* is empty at 0, 1, 2
#[test]
fn test_v014_parity_tests_44() -> Result<(), TestError> {
    let mut p: Pike = (pike_unicode("(|ab)*"))?;
    let mut xs: Vec<Span> = v14_all(&(p), "ab");
    assert!(v14_spans_eq(
        &(xs),
        &([0usize, 1usize, 2usize]),
        &([0usize, 1usize, 2usize])
    ));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:50
/// v014 pike leftmost-first: a-first branch consumes, then empty at EOF
#[test]
fn test_v014_parity_tests_50() -> Result<(), TestError> {
    let mut p: Pike = (pike_unicode("(a|)*"))?;
    let mut xs: Vec<Span> = v14_all(&(p), "a");
    assert!(v14_spans_eq(&(xs), &([0usize]), &([1usize])));
    assert!(v14_span(v14_find_from(&(p), "a", 1), 1, 1));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:57
/// v014 pike leftmost-first: plus and bounded nullable repeats
#[test]
fn test_v014_parity_tests_57() -> Result<(), TestError> {
    let mut plus: Pike = (pike_unicode("(|a)+"))?;
    let mut xs: Vec<Span> = v14_all(&(plus), "a");
    assert!(v14_spans_eq(
        &(xs),
        &([0usize, 1usize]),
        &([0usize, 1usize])
    ));
    let mut bounded: Pike = (pike_unicode("(|a){2,3}"))?;
    let mut ys: Vec<Span> = v14_all(&(bounded), "a");
    assert!(v14_spans_eq(
        &(ys),
        &([0usize, 1usize]),
        &([0usize, 1usize])
    ));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:66
/// v014 pike leftmost-first: x-first star consumes the whole run
#[test]
fn test_v014_parity_tests_66() -> Result<(), TestError> {
    let mut p: Pike = (pike_unicode("(?:x|)*"))?;
    let mut xs: Vec<Span> = v14_all(&(p), "xx");
    assert!(v14_spans_eq(&(xs), &([0usize]), &([2usize])));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:72
/// v014 pcre leftmost-first: empty first branch wins in a star
#[test]
fn test_v014_parity_tests_72() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(|a)*"))?;
    assert!(v14_span(PcreMatcher_find(&(m), ("ab").as_bytes()), 0, 0));
    let mut m2: PcreMatcher = (compile_pcre("(|ab)*"))?;
    assert!(v14_span(PcreMatcher_find(&(m2), ("ab").as_bytes()), 0, 0));
    assert!((PcreMatcher_count_all(&(m2), ("ab").as_bytes(), false) == 3));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:80
/// v014 pcre leftmost-first: a-first branch consumes, then empty
#[test]
fn test_v014_parity_tests_80() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(a|)*"))?;
    assert!(v14_span(PcreMatcher_find(&(m), ("ab").as_bytes()), 0, 1));
    assert!((PcreMatcher_count_all(&(m), ("a").as_bytes(), false) == 1));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:86
/// v014 pcre leftmost-first: plus and bounded nullable repeats
#[test]
fn test_v014_parity_tests_86() -> Result<(), TestError> {
    let mut plus: PcreMatcher = (compile_pcre("(|a)+"))?;
    assert!(v14_span(PcreMatcher_find(&(plus), ("a").as_bytes()), 0, 0));
    assert!((PcreMatcher_count_all(&(plus), ("a").as_bytes(), false) == 2));
    let mut bounded: PcreMatcher = (compile_pcre("(|a){2,3}"))?;
    assert!(v14_span(
        PcreMatcher_find(&(bounded), ("a").as_bytes()),
        0,
        0
    ));
    assert!((PcreMatcher_count_all(&(bounded), ("a").as_bytes(), false) == 2));
    let mut x: PcreMatcher = (compile_pcre("(?:x|)*"))?;
    assert!(v14_span(PcreMatcher_find(&(x), ("xx").as_bytes()), 0, 2));
    assert!((PcreMatcher_count_all(&(x), ("xx").as_bytes(), false) == 1));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:98
/// v014 pcre empty repeat in a required context still backtracks into a non-empty body
#[test]
fn test_v014_parity_tests_98() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(|a)*b"))?;
    assert!(v14_span(PcreMatcher_find(&(m), ("ab").as_bytes()), 0, 2));
    let mut g: PcreMatcher = (compile_pcre("(a*)*b"))?;
    assert!(v14_span(PcreMatcher_find(&(g), ("aab").as_bytes()), 0, 3));
    assert!(!(PcreMatcher_is_match(&(g), ("aaaa").as_bytes())));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:106
/// v014 pcre backref parity: suffix starts, ASCII and UTF-8 identifiers
#[test]
fn test_v014_parity_tests_106() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(\\w+) == \\1"))?;
    assert!(v14_span(
        PcreMatcher_find(&(m), ("ab == b").as_bytes()),
        1,
        7
    ));
    assert!(v14_span(
        PcreMatcher_find(&(m), ("caf\u{e9} == caf\u{e9}").as_bytes()),
        0,
        14
    ));
    assert!(v14_span(
        PcreMatcher_find(&(m), ("\u{3b1}\u{3b2} == \u{3b1}\u{3b2}").as_bytes()),
        0,
        12
    ));
    let mut ws: PcreMatcher = (compile_pcre("(\\w+)\\s+\\1"))?;
    assert!(v14_span(
        PcreMatcher_find(&(ws), ("foo  foo bar").as_bytes()),
        0,
        8
    ));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:116
/// v014 pcre backref parity: optional whitespace equals and lookarounds
#[test]
fn test_v014_parity_tests_116() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(\\w+)\\s*==\\s*\\1"))?;
    assert!(v14_span(
        PcreMatcher_find(&(m), ("ab == b").as_bytes()),
        1,
        7
    ));
    assert!(v14_span(PcreMatcher_find(&(m), ("ab==b").as_bytes()), 1, 5));
    let mut la: PcreMatcher = (compile_pcre("(\\w+)(?=\\s==)"))?;
    assert!(v14_span(
        PcreMatcher_find(&(la), ("xx == xx").as_bytes()),
        0,
        2
    ));
    let mut lb: PcreMatcher = (compile_pcre("(?<=ab)c"))?;
    assert!(v14_span(PcreMatcher_find(&(lb), ("abc").as_bytes()), 2, 3));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:126
pub fn v014_hex_line(mut n: usize) -> String {
    let mut s: String = "".to_owned();
    for _i in 0..n {
        (s).push_str("0");
    }
    (s).push_str(" x == x");
    s.to_owned()
}

// pkg/regex/v014_parity_tests.blood:133
/// v014 pcre anchor skips a huge word run that is not before the literal
#[test]
fn test_v014_parity_tests_133() -> Result<(), TestError> {
    let mut hay: String = v014_hex_line(10000);
    let mut m: PcreMatcher = (compile_pcre("(\\w+) == \\1"))?;
    let mut m2: PcreMatcher = (compile_pcre("(\\w+)\\s*==\\s*\\1"))?;
    let mut t0: usize = std_perf_now_ns();
    let mut a: Option<Span> = PcreMatcher_find(&(m), (hay).as_bytes());
    let mut b: Option<Span> = PcreMatcher_find(&(m2), (hay).as_bytes());
    let mut spent: usize = (std_perf_now_ns() - t0);
    assert!(v14_span(a, 10001, 10007));
    assert!(v14_span(b, 10001, 10007));
    assert!((spent < 100_000_000));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:148
/// v014 pcre run-end skip: optional whitespace before a non-literal follow atom
#[test]
fn test_v014_parity_tests_148() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(\\w+)\\s*[:=]\\s*\\1"))?;
    assert!(v14_span(
        PcreMatcher_find(&(m), ("ab : b").as_bytes()),
        1,
        6
    ));
    let mut eq: PcreMatcher = (compile_pcre("(\\w+)\\s*=+\\s*\\1"))?;
    assert!(v14_span(
        PcreMatcher_find(&(eq), ("ab == b").as_bytes()),
        1,
        7
    ));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:157
/// v014 pcre run-end skip: case-insensitive separator literal
#[test]
fn test_v014_parity_tests_157() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(?i)(\\d+)\\s*x\\s*\\1"))?;
    assert!(v14_span(
        PcreMatcher_find(&(m), ("12 x 2").as_bytes()),
        1,
        6
    ));
    Ok(())
}

// pkg/regex/v014_parity_tests.blood:162
/// v014 pcre first-mask: non-ASCII follow byte never overflows the mask shift
#[test]
fn test_v014_parity_tests_162() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(\\w+)\\s*é\\s*\\1"))?;
    assert!(v14_span(
        PcreMatcher_find(&(m), ("ab é b").as_bytes()),
        1,
        7
    ));
    let mut set: PcreMatcher = (compile_pcre("(\\w+)\\s*[=é]\\s*\\1"))?;
    assert!(v14_span(
        PcreMatcher_find(&(set), ("ab é b").as_bytes()),
        1,
        7
    ));
    Ok(())
}
