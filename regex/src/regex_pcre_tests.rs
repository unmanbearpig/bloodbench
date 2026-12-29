// Ported from pkg/regex/regex_pcre_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/regex_pcre_tests.blood:4
pub fn pcre_refused(mut pat: &str) -> bool {
    match (|| -> Result<_, Refused> {
        Ok({
            let _ = (compile_pcre(&(pat)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => true,
    }
}

// pkg/regex/regex_pcre_tests.blood:13
pub fn pcre_span_eq(mut got: Option<Span>, mut lo: usize, mut hi: usize) -> bool {
    match got {
        Some(sp) => ((sp.lo == lo) && (sp.hi == hi)),
        None => false,
    }
}

// pkg/regex/regex_pcre_tests.blood:20
pub fn pcre_repeat_str(mut ch: &str, mut count: usize) -> String {
    let mut s: String = "".to_owned();
    for _i in 0..count {
        (s).push_str(&(ch));
    }
    s.to_owned()
}

// pkg/regex/regex_pcre_tests.blood:26
/// pcre needs_pcre detects lookarounds and backrefs without false positives
#[test]
fn test_regex_pcre_tests_26() -> Result<(), TestError> {
    assert!(needs_pcre("(?=foo)bar"));
    assert!(needs_pcre("(?!foo)bar"));
    assert!(needs_pcre("(?<=foo)bar"));
    assert!(needs_pcre("(?<!foo)bar"));
    assert!(needs_pcre("(\\w+)\\s+\\1"));
    assert!(needs_pcre("(a)(b)\\2\\1"));
    assert!(needs_pcre("(a)(b)(c)(d)(e)(f)(g)(h)(i)\\9"));
    assert!(needs_pcre("(?<w>\\w+)\\k<w>"));
    assert!(needs_pcre("[a\\\\]\\1"));
    assert!(!(needs_pcre("foo|bar+")));
    assert!(!(needs_pcre("(?:foo)bar")));
    assert!(!(needs_pcre("(?i)foo")));
    assert!(!(needs_pcre("(?<name>foo)")));
    assert!(!(needs_pcre("(?P<name>foo)")));
    assert!(!(needs_pcre("\\(?=foo\\)")));
    assert!(!(needs_pcre("\\\\1")));
    assert!(!(needs_pcre("foo\\0bar")));
    assert!(!(needs_pcre("[\\1(?=a)(?!b)(?<=c)(?<!d)]")));
    assert!(!(needs_pcre("[]\\1(?=a)]")));
    assert!(!(needs_pcre("[^]\\1(?=a)]")));
    assert!(!(needs_pcre("[[:alpha:]\\1]")));
    assert!(!(needs_pcre("(?#(?=comment\\)\\1)abc")));
    assert!(needs_pcre("(?#comment)\\1"));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:54
/// pcre positive lookahead basic and chained assertions
#[test]
fn test_regex_pcre_tests_54() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("foo(?=bar)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("foobar").as_bytes()),
        0,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("xxfoobaz foobar").as_bytes()),
        9,
        12
    ));
    assert!(!(PcreMatcher_is_match(&(m), ("foobaz").as_bytes())));
    let mut pw: PcreMatcher = (compile_pcre("^(?=.*[a-z])(?=.*[A-Z])(?=.*\\d).{8,}$"))?;
    assert!(PcreMatcher_is_match(&(pw), ("Abcdef12").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(pw), ("abcdef12").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(pw), ("ABCDEF12").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(pw), ("Abcdefgh").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(pw), ("Ab1").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:69
/// pcre negative lookahead excludes multi-character suffixes without leaking captures
#[test]
fn test_regex_pcre_tests_69() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("foo(?!bar)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("foobaz").as_bytes()),
        0,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("foobar foobaz").as_bytes()),
        7,
        10
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("foo").as_bytes()),
        0,
        3
    ));
    assert!(!(PcreMatcher_is_match(&(m), ("foobar").as_bytes())));
    let mut c: PcreMatcher = (compile_pcre("(?!(ab)c)(a.)"))?;
    match PcreMatcher_captures_at(&(c), ("abd").as_bytes(), 0) {
        Some(groups) => {
            assert!(((groups).len() == 3));
            assert!(pcre_span_eq((groups)[0], 0, 2));
            assert!(matches!((groups)[1], None));
            assert!(pcre_span_eq((groups)[2], 0, 2));
        }
        None => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:89
/// pcre positive lookbehind fixed-width including find_at context
#[test]
fn test_regex_pcre_tests_89() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(?<=foo)bar"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("foobar").as_bytes()),
        3,
        6
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("bar foobar").as_bytes()),
        7,
        10
    ));
    assert!(!(PcreMatcher_is_match(&(m), ("bar").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(m), ("fobar").as_bytes())));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(m), ("foobar").as_bytes(), 3),
        3,
        6
    ));
    assert!(matches!(
        PcreMatcher_find_at(&(m), ("foobar").as_bytes(), 4),
        None
    ));
    let mut digits: PcreMatcher = (compile_pcre("(?<=\\d\\d)[a-z]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(digits), ("x9a 42hello").as_bytes()),
        6,
        11
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:104
/// pcre negative lookbehind fixed-width including start of text
#[test]
fn test_regex_pcre_tests_104() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(?<!foo)bar"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("bar").as_bytes()),
        0,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("foobar bazbar").as_bytes()),
        10,
        13
    ));
    assert!(!(PcreMatcher_is_match(&(m), ("foobar").as_bytes())));
    let mut not_esc: PcreMatcher = (compile_pcre("(?<!\\\\)\""))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(not_esc), ("\\\"hello\"").as_bytes()),
        7,
        8
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(not_esc), ("\"hi\"").as_bytes()),
        0,
        1
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:115
/// pcre positive lookbehind bounded variable-width
#[test]
fn test_regex_pcre_tests_115() -> Result<(), TestError> {
    let mut alt_lb: PcreMatcher = (compile_pcre("(?<=foo|barbaz)X"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(alt_lb), ("fooX").as_bytes()),
        3,
        4
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(alt_lb), ("barbazX").as_bytes()),
        6,
        7
    ));
    assert!(!(PcreMatcher_is_match(&(alt_lb), ("barX").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(alt_lb), ("X").as_bytes())));
    let mut opt_lb: PcreMatcher = (compile_pcre("(?<=ab?c)Z"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(opt_lb), ("acZ").as_bytes()),
        2,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(opt_lb), ("abcZ").as_bytes()),
        3,
        4
    ));
    assert!(!(PcreMatcher_is_match(&(opt_lb), ("abbcZ").as_bytes())));
    let mut opt_empty_lb: PcreMatcher = (compile_pcre("(?<=foo|)bar"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(opt_empty_lb), ("bar").as_bytes()),
        0,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(opt_empty_lb), ("foobar").as_bytes()),
        3,
        6
    ));
    let mut rep_lb: PcreMatcher = (compile_pcre("(?<=a{1,4})b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(rep_lb), ("ab").as_bytes()),
        1,
        2
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(rep_lb), ("aaaab").as_bytes()),
        4,
        5
    ));
    assert!(!(PcreMatcher_is_match(&(rep_lb), ("b").as_bytes())));
    let mut cap_lb: PcreMatcher = (compile_pcre("(?<=(\\d{1,3}))x"))?;
    match PcreMatcher_captures_at(&(cap_lb), ("123x").as_bytes(), 0) {
        Some(groups) => {
            assert!(pcre_span_eq((groups)[0], 3, 4));
            assert!(pcre_span_eq((groups)[1], 0, 3));
        }
        None => {
            assert!(false)
        }
    };
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:147
/// pcre negative lookbehind bounded variable-width
#[test]
fn test_regex_pcre_tests_147() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(?<!foo|barbaz)qux"))?;
    assert!(!(PcreMatcher_is_match(&(m), ("fooqux").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(m), ("barbazqux").as_bytes())));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("barqux").as_bytes()),
        3,
        6
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("qux").as_bytes()),
        0,
        3
    ));
    let mut m2: PcreMatcher = (compile_pcre("(?<!a{1,3})b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("b").as_bytes()),
        0,
        1
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("xb").as_bytes()),
        1,
        2
    ));
    assert!(!(PcreMatcher_is_match(&(m2), ("ab").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(m2), ("aaab").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:161
/// pcre unbounded lookbehind is refused cleanly
#[test]
fn test_regex_pcre_tests_161() -> Result<(), TestError> {
    assert!(pcre_refused("(?<=a+)b"));
    assert!(pcre_refused("(?<!a*)b"));
    assert!(pcre_refused("(?<=a{1,})b"));
    assert!(pcre_refused("(?<=a{0,300})b"));
    assert!(pcre_refused("(\\w+)(?<=\\1)"));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:169
/// pcre backreference \\1 matches repeated words and delimited strings
#[test]
fn test_regex_pcre_tests_169() -> Result<(), TestError> {
    let mut dup: PcreMatcher = (compile_pcre("\\b(\\w+)\\s+\\1\\b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(dup), ("the quick brown brown fox").as_bytes()),
        10,
        21
    ));
    assert!(!(PcreMatcher_is_match(&(dup), ("the quick brown fox").as_bytes())));
    let mut tag: PcreMatcher = (compile_pcre("<(\\w+)>.*?</\\1>"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(tag), ("<b>one</b><i>two</i>").as_bytes()),
        0,
        10
    ));
    assert!(!(PcreMatcher_is_match(&(tag), ("<b>mismatch</i>").as_bytes())));
    let mut quoted: PcreMatcher = (compile_pcre("(['\"]).*?\\1"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(quoted), ("say 'it\"s ok' now").as_bytes()),
        4,
        13
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(quoted), ("say \"it's ok\" now").as_bytes()),
        4,
        13
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:183
/// pcre multiple backreferences \\1 and \\2 with palindrome and reorder
#[test]
fn test_regex_pcre_tests_183() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(\\w+)-(\\d+)-\\2-\\1"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("foo-42-42-foo").as_bytes()),
        0,
        13
    ));
    assert!(!(PcreMatcher_is_match(&(m), ("foo-42-43-foo").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(m), ("foo-42-42-bar").as_bytes())));
    let mut pal: PcreMatcher = (compile_pcre("(.)(.)\\2\\1"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(pal), ("xyzabba123").as_bytes()),
        3,
        7
    ));
    assert!(!(PcreMatcher_is_match(&(pal), ("abcd").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:194
/// pcre named captures and \\k<name> backreferences
#[test]
fn test_regex_pcre_tests_194() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("(?<tag>[a-z]+)=\\k<tag>"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("x foo=foo y").as_bytes()),
        2,
        9
    ));
    assert!(!(PcreMatcher_is_match(&(m1), ("foo=bar").as_bytes())));
    let mut m2: PcreMatcher = (compile_pcre("(?P<a>\\d+):(?P<b>[a-z]+):\\k<b>:\\k<a>"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("12:ab:ab:12").as_bytes()),
        0,
        11
    ));
    assert!(!(PcreMatcher_is_match(&(m2), ("12:ab:cd:12").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:204
/// pcre case-insensitive backreferences via PcreOptions and inline flags
#[test]
fn test_regex_pcre_tests_204() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre_with(
        "\\b(\\w+)\\s+\\1\\b",
        PcreOptions {
            case_insensitive: true,
            multi_line: false,
            dot_all: false,
            crlf: false,
            need_captures: true,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("Hello hElLo").as_bytes()),
        0,
        11
    ));
    assert!(!(PcreMatcher_is_match(&(m), ("Hello world").as_bytes())));
    let mut inline_on: PcreMatcher = (compile_pcre("(?i)(\\w+)-\\1"))?;
    assert!(PcreMatcher_is_match(&(inline_on), ("AbC-aBc").as_bytes()));
    let mut scoped_off: PcreMatcher = (compile_pcre("(?i)(foo)-(?-i:\\1)"))?;
    assert!(PcreMatcher_is_match(&(scoped_off), ("FOO-FOO").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(scoped_off), ("FOO-foo").as_bytes())));
    let mut ascii_only: PcreMatcher = (compile_pcre("(?i-u)(abc)-\\1"))?;
    assert!(PcreMatcher_is_match(&(ascii_only), ("AbC-aBc").as_bytes()));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:221
/// pcre unicode case-insensitive backreferences including cross-width folds
#[test]
fn test_regex_pcre_tests_221() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre_with(
        "(\\w+)=\\1",
        PcreOptions {
            case_insensitive: true,
            multi_line: false,
            dot_all: false,
            crlf: false,
            need_captures: true,
        },
    ))?;
    assert!(PcreMatcher_is_match(&(m), ("café=CAFÉ").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(m), ("café=cafe").as_bytes())));
    assert!(PcreMatcher_is_match(&(m), ("k=\u{212A}").as_bytes()));
    assert!(PcreMatcher_is_match(&(m), ("\u{212A}=K").as_bytes()));
    assert!(PcreMatcher_is_match(&(m), ("S=\u{017F}").as_bytes()));
    assert!(PcreMatcher_is_match(&(m), ("\u{017F}=s").as_bytes()));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:234
/// pcre unmatched optional capture backreference vs empty capture
#[test]
fn test_regex_pcre_tests_234() -> Result<(), TestError> {
    let mut opt_group: PcreMatcher = (compile_pcre("^(a)?\\1$"))?;
    assert!(PcreMatcher_is_match(&(opt_group), ("aa").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(opt_group), ("").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(opt_group), ("a").as_bytes())));
    let mut empty_cap: PcreMatcher = (compile_pcre("^(a?)\\1$"))?;
    assert!(PcreMatcher_is_match(&(empty_cap), ("").as_bytes()));
    assert!(PcreMatcher_is_match(&(empty_cap), ("aa").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(empty_cap), ("a").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:246
/// pcre invalid backreferences are refused cleanly
#[test]
fn test_regex_pcre_tests_246() -> Result<(), TestError> {
    assert!(pcre_refused("\\1"));
    assert!(pcre_refused("(a)\\2"));
    assert!(pcre_refused("(?<a>x)\\k<b>"));
    assert!(pcre_refused("\\k<>"));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:253
/// pcre backreferences combined with lookahead and bounded lookbehind
#[test]
fn test_regex_pcre_tests_253() -> Result<(), TestError> {
    let mut la: PcreMatcher = (compile_pcre("(?=(\\w+))\\w+\\s+\\1"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(la), ("cat cat").as_bytes()),
        0,
        7
    ));
    assert!(!(PcreMatcher_is_match(&(la), ("cat dog").as_bytes())));
    let mut lb: PcreMatcher = (compile_pcre("([a-z]{2})(?<=\\1)!"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(lb), ("ab!").as_bytes()),
        0,
        3
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:264
/// pcre greedy vs lazy vs possessive quantifiers
#[test]
fn test_regex_pcre_tests_264() -> Result<(), TestError> {
    let mut greedy: PcreMatcher = (compile_pcre("a.*b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(greedy), ("axbxb").as_bytes()),
        0,
        5
    ));
    let mut lazy: PcreMatcher = (compile_pcre("a.*?b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(lazy), ("axbxb").as_bytes()),
        0,
        3
    ));
    let mut lazy_plus: PcreMatcher = (compile_pcre("a+?b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(lazy_plus), ("aaab").as_bytes()),
        0,
        4
    ));
    let mut lazy_opt: PcreMatcher = (compile_pcre("ab??"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(lazy_opt), ("ab").as_bytes()),
        0,
        1
    ));
    let mut lazy_rng: PcreMatcher = (compile_pcre("a{1,4}?"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(lazy_rng), ("aaaa").as_bytes()),
        0,
        1
    ));
    let mut greedy_rng: PcreMatcher = (compile_pcre("a{1,4}"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(greedy_rng), ("aaaa").as_bytes()),
        0,
        4
    ));
    let mut swap: PcreMatcher = (compile_pcre("(?U)a.*b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(swap), ("axbxb").as_bytes()),
        0,
        3
    ));
    let mut poss: PcreMatcher = (compile_pcre("a++a"))?;
    assert!(!(PcreMatcher_is_match(&(poss), ("aaa").as_bytes())));
    let mut poss_group: PcreMatcher = (compile_pcre("(?:ab)++ab"))?;
    assert!(!(PcreMatcher_is_match(&(poss_group), ("abab").as_bytes())));
    let mut poss_ok: PcreMatcher = (compile_pcre("a++b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(poss_ok), ("aaab").as_bytes()),
        0,
        4
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:295
/// pcre multiline ^ and $ versus \\A \\z \\Z anchors
#[test]
fn test_regex_pcre_tests_295() -> Result<(), TestError> {
    let mut ml: PcreMatcher = (compile_pcre_with(
        "^bar$",
        PcreOptions {
            multi_line: true,
            case_insensitive: false,
            dot_all: false,
            crlf: false,
            need_captures: true,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(ml), ("foo\nbar\nbaz").as_bytes()),
        4,
        7
    ));
    assert!(!(PcreMatcher_is_match(&(ml), ("foo\nxbar\nbaz").as_bytes())));
    let mut single: PcreMatcher = (compile_pcre("^bar$"))?;
    assert!(!(PcreMatcher_is_match(&(single), ("foo\nbar\nbaz").as_bytes())));
    assert!(PcreMatcher_is_match(&(single), ("bar").as_bytes()));
    let mut inline_ml: PcreMatcher = (compile_pcre("(?m)^\\w+(?=$)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(inline_ml), ("\nhello\nworld").as_bytes()),
        1,
        6
    ));
    let mut az: PcreMatcher = (compile_pcre_with(
        "\\Abar\\z",
        PcreOptions {
            multi_line: true,
            case_insensitive: false,
            dot_all: false,
            crlf: false,
            need_captures: true,
        },
    ))?;
    assert!(!(PcreMatcher_is_match(&(az), ("foo\nbar\nbaz").as_bytes())));
    assert!(PcreMatcher_is_match(&(az), ("bar").as_bytes()));
    let mut opt_nl: PcreMatcher = (compile_pcre("bar\\Z"))?;
    assert!(PcreMatcher_is_match(&(opt_nl), ("bar").as_bytes()));
    assert!(PcreMatcher_is_match(&(opt_nl), ("bar\n").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(opt_nl), ("bar\n\n").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:318
/// pcre dot-all flag via PcreOptions and inline (?s)
#[test]
fn test_regex_pcre_tests_318() -> Result<(), TestError> {
    let mut no_s: PcreMatcher = (compile_pcre("a.b"))?;
    assert!(!(PcreMatcher_is_match(&(no_s), ("a\nb").as_bytes())));
    let mut opt_s: PcreMatcher = (compile_pcre_with(
        "a.b",
        PcreOptions {
            dot_all: true,
            case_insensitive: false,
            multi_line: false,
            crlf: false,
            need_captures: true,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(opt_s), ("a\nb").as_bytes()),
        0,
        3
    ));
    let mut inline_s: PcreMatcher = (compile_pcre("(?s)a.*?b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(inline_s), ("a\n\nb\nb").as_bytes()),
        0,
        4
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:329
/// pcre word boundaries \\b and \\B including inside lookarounds
#[test]
fn test_regex_pcre_tests_329() -> Result<(), TestError> {
    let mut wb: PcreMatcher = (compile_pcre("\\bcat\\b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(wb), ("concatenate cat!").as_bytes()),
        12,
        15
    ));
    assert!(!(PcreMatcher_is_match(&(wb), ("concatenate").as_bytes())));
    let mut nwb: PcreMatcher = (compile_pcre("\\Bcat\\B"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(nwb), ("cat scatter").as_bytes()),
        5,
        8
    ));
    assert!(!(PcreMatcher_is_match(&(nwb), ("cat").as_bytes())));
    let mut lb_wb: PcreMatcher = (compile_pcre("(?<=\\bfoo)bar"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(lb_wb), ("xfoobar foobar").as_bytes()),
        11,
        14
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:342
/// pcre character classes POSIX Unicode properties and literal PCRE2 operators
#[test]
fn test_regex_pcre_tests_342() -> Result<(), TestError> {
    let mut amp: PcreMatcher = (compile_pcre("[a&&b]+(?=!)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(amp), ("xyz a&b!").as_bytes()),
        4,
        7
    ));
    assert!(pcre_refused("[a--b]"));
    let mut posix: PcreMatcher = (compile_pcre("(?<=[[:alpha:]])[[:digit:]]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(posix), ("123 a456").as_bytes()),
        5,
        8
    ));
    let mut ucd: PcreMatcher = (compile_pcre("(?<=\\p{Lu})\\p{Ll}+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(ucd), ("abc Hello").as_bytes()),
        5,
        9
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:355
/// pcre UTF-8 multi-byte scalars across lookahead lookbehind backrefs and find_at
#[test]
fn test_regex_pcre_tests_355() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(?<=é)(.)(?=😀)"))?;
    let mut hay: String = "é中😀".to_owned();
    assert!(pcre_span_eq(PcreMatcher_find(&(m), (hay).as_bytes()), 2, 5));
    let mut vlb: PcreMatcher = (compile_pcre("(?<=é|é中)😀"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(vlb), (hay).as_bytes()),
        5,
        9
    ));
    let mut br: PcreMatcher = (compile_pcre("(😀|中)-\\1"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(br), ("😀-😀").as_bytes()),
        0,
        9
    ));
    assert!(!(PcreMatcher_is_match(&(br), ("😀-中").as_bytes())));
    let mut dot: PcreMatcher = (compile_pcre("."))?;
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(dot), (hay).as_bytes(), 1),
        2,
        5
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:376
/// pcre invalid UTF-8 bytes in raw byte haystack are skipped safely
#[test]
fn test_regex_pcre_tests_376() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(?<=ok)123"))?;
    let mut raw: Vec<u8> = Vec::<u8>::new();
    (raw).push(0xffu8);
    (raw).push(0x80u8);
    (raw).push(b'o');
    (raw).push(b'k');
    (raw).push(b'1');
    (raw).push(b'2');
    (raw).push(b'3');
    (raw).push(0xc0u8);
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), &(&(raw)[0..(raw).len()])),
        4,
        7
    ));
    let mut m2: PcreMatcher = (compile_pcre("(?<=.)x"))?;
    let mut bad: Vec<u8> = Vec::<u8>::new();
    (bad).push(0xffu8);
    (bad).push(b'x');
    assert!(!(PcreMatcher_is_match(&(m2), &(&(bad)[0..(bad).len()]))));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:397
/// pcre nested lookarounds across all four directions
#[test]
fn test_regex_pcre_tests_397() -> Result<(), TestError> {
    let mut lb_lb: PcreMatcher = (compile_pcre("(?<=(?<=a)b)c"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(lb_lb), ("xbc abc").as_bytes()),
        6,
        7
    ));
    assert!(!(PcreMatcher_is_match(&(lb_lb), ("xbc").as_bytes())));
    let mut la_lb: PcreMatcher = (compile_pcre("(?<=a(?=b))b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(la_lb), ("ab").as_bytes()),
        1,
        2
    ));
    assert!(!(PcreMatcher_is_match(&(la_lb), ("ac").as_bytes())));
    let mut lb_la: PcreMatcher = (compile_pcre("(?=(?<=f)oo)oo"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(lb_la), ("boo foo").as_bytes()),
        5,
        7
    ));
    assert!(!(PcreMatcher_is_match(&(lb_la), ("boo").as_bytes())));
    let mut la_la: PcreMatcher = (compile_pcre("(?=.{3}(?=d))abc"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(la_la), ("abcd").as_bytes()),
        0,
        3
    ));
    assert!(!(PcreMatcher_is_match(&(la_la), ("abce").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:419
/// pcre empty matches and zero-width repetition loops terminate cleanly
#[test]
fn test_regex_pcre_tests_419() -> Result<(), TestError> {
    let mut empty: PcreMatcher = (compile_pcre(""))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(empty), ("").as_bytes()),
        0,
        0
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(empty), ("abc").as_bytes()),
        0,
        0
    ));
    let mut zla: PcreMatcher = (compile_pcre("(?=foo)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(zla), ("xxfoo").as_bytes()),
        2,
        2
    ));
    let mut zlb: PcreMatcher = (compile_pcre("(?<=foo)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(zlb), ("foo").as_bytes()),
        3,
        3
    ));
    let mut r1: PcreMatcher = (compile_pcre("(a*)*b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(r1), ("aab").as_bytes()),
        0,
        3
    ));
    assert!(!(PcreMatcher_is_match(&(r1), ("aaaa").as_bytes())));
    let mut r2: PcreMatcher = (compile_pcre("(a*)+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(r2), ("b").as_bytes()),
        0,
        0
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(r2), ("aa").as_bytes()),
        0,
        2
    ));
    let mut r3: PcreMatcher = (compile_pcre("(|a)*"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(r3), ("ab").as_bytes()),
        0,
        0
    ));
    let mut r4: PcreMatcher = (compile_pcre("(?=a)*b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(r4), ("b").as_bytes()),
        0,
        1
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:449
/// pcre captures_at restores failed branches and supports stepping
#[test]
fn test_regex_pcre_tests_449() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("((a)c)?(a)(b)"))?;
    match PcreMatcher_captures_at(&(m), ("zzab").as_bytes(), 0) {
        Some(groups) => {
            assert!(((groups).len() == 5));
            assert!(pcre_span_eq((groups)[0], 2, 4));
            assert!(matches!((groups)[1], None));
            assert!(matches!((groups)[2], None));
            assert!(pcre_span_eq((groups)[3], 2, 3));
            assert!(pcre_span_eq((groups)[4], 3, 4));
        }
        None => {
            assert!(false)
        }
    };
    let mut m2: PcreMatcher = (compile_pcre("(\\w+)=(\\d+)"))?;
    let mut hay: String = "a=1 b=22".to_owned();
    match PcreMatcher_captures_at(&(m2), (hay).as_bytes(), 0) {
        Some(g1) => {
            assert!(pcre_span_eq((g1)[0], 0, 3));
            assert!(pcre_span_eq((g1)[1], 0, 1));
            assert!(pcre_span_eq((g1)[2], 2, 3));
        }
        None => {
            assert!(false)
        }
    };
    match PcreMatcher_captures_at(&(m2), (hay).as_bytes(), 3) {
        Some(g2) => {
            assert!(pcre_span_eq((g2)[0], 4, 8));
            assert!(pcre_span_eq((g2)[1], 4, 5));
            assert!(pcre_span_eq((g2)[2], 6, 8));
        }
        None => {
            assert!(false)
        }
    };
    assert!(matches!(
        PcreMatcher_captures_at(&(m2), (hay).as_bytes(), (hay.len() + 1)),
        None
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:484
/// pcre inline flags scoping free-spacing and comments
#[test]
fn test_regex_pcre_tests_484() -> Result<(), TestError> {
    let mut scoped: PcreMatcher = (compile_pcre("(?i:foo)bar"))?;
    assert!(PcreMatcher_is_match(&(scoped), ("FOObar").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(scoped), ("FOOBAR").as_bytes())));
    let mut ext: PcreMatcher = (compile_pcre("(?x) (?<= fn \\s ) # prefix\n \\w+ (?= \\( )"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(ext), ("fn hello(x)").as_bytes()),
        3,
        8
    ));
    let mut comment: PcreMatcher = (compile_pcre("foo(?#ignore this)bar"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(comment), ("foobar").as_bytes()),
        0,
        6
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:496
/// pcre real-world rg -P patterns
#[test]
fn test_regex_pcre_tests_496() -> Result<(), TestError> {
    let mut method: PcreMatcher = (compile_pcre("(?<=\\.)[a-z_]+(?=\\()"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(method), ("vec.push_back(x)").as_bytes()),
        4,
        13
    ));
    let mut self_assign: PcreMatcher = (compile_pcre("\\b([a-zA-Z_]\\w*)\\s*=\\s*\\1\\b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(self_assign), ("let a = b; count = count;").as_bytes()),
        11,
        24
    ));
    assert!(!(PcreMatcher_is_match(&(self_assign), ("let a = b;").as_bytes())));
    let mut non_test: PcreMatcher = (compile_pcre("(?<=fn )(?!test_)[a-z_]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(non_test), ("fn test_foo() fn real_bar()").as_bytes()),
        17,
        25
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:511
/// pcre maximum AST nesting depth of 250 is enforced
#[test]
fn test_regex_pcre_tests_511() -> Result<(), TestError> {
    let mut deep250: String = "".to_owned();
    for _i in 0..250 {
        (deep250).push_str("(");
    }
    (deep250).push_str("a");
    for _i in 0..250 {
        (deep250).push_str(")");
    }
    assert!(pcre_refused(&(deep250)));
    let mut ok249: String = "".to_owned();
    for _i in 0..249 {
        (ok249).push_str("(?:");
    }
    (ok249).push_str("a");
    for _i in 0..249 {
        (ok249).push_str(")");
    }
    let mut m: PcreMatcher = (compile_pcre(&(ok249)))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("xa").as_bytes()),
        1,
        2
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:527
/// pcre malformed syntax is refused cleanly
#[test]
fn test_regex_pcre_tests_527() -> Result<(), TestError> {
    assert!(pcre_refused("(abc"));
    assert!(pcre_refused("abc)"));
    assert!(pcre_refused("[abc"));
    assert!(pcre_refused("*abc"));
    assert!(pcre_refused("+abc"));
    assert!(pcre_refused("?abc"));
    assert!(pcre_refused("a**"));
    assert!(pcre_refused("a{3,1}"));
    assert!(pcre_refused("(?q)abc"));
    assert!(pcre_refused("(?#unclosed"));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:540
/// pcre ReDoS catastrophic backtracking hits step budget cleanly without hanging
#[test]
fn test_regex_pcre_tests_540() -> Result<(), TestError> {
    let mut evil: String = pcre_repeat_str("a", 35);
    let mut evil_c: String = (evil).to_owned();
    (evil_c).push_str("!");
    let mut m1: PcreMatcher = (compile_pcre("(a+)+b"))?;
    assert!(!(PcreMatcher_is_match(&(m1), (evil_c).as_bytes())));
    let mut m2: PcreMatcher = (compile_pcre("(a|aa)+b"))?;
    assert!(!(PcreMatcher_is_match(&(m2), (evil_c).as_bytes())));
    let mut m3: PcreMatcher = (compile_pcre("(?=(a+)+b)a"))?;
    assert!(!(PcreMatcher_is_match(&(m3), (evil_c).as_bytes())));
    let mut m4: PcreMatcher = (compile_pcre("(?!(a+)+b)a"))?;
    assert!(!(PcreMatcher_is_match(&(m4), (evil_c).as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:559
/// pcre lead-byte skip preserves semantics with lookarounds and backrefs
#[test]
fn test_regex_pcre_tests_559() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("foo(?=bar)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("zzzzzz foobaz zzz foobar").as_bytes()),
        18,
        21
    ));
    let mut m2: PcreMatcher = (compile_pcre("tag=(\\w+):\\1"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("xx tag=a:b yy tag=ok:ok").as_bytes()),
        14,
        23
    ));
    let mut m3: PcreMatcher = (compile_pcre("^foo(?=bar)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("foobar").as_bytes()),
        0,
        3
    ));
    assert!(!(PcreMatcher_is_match(&(m3), ("xfoobar").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:571
/// pcre pass2: capture_names/capture_index, (?P=name), \\k'name', (?>...), \\K, and CRLF mode
#[test]
fn test_regex_pcre_tests_571() -> Result<(), TestError> {
    let mut mn: PcreMatcher = (compile_pcre("<(?<tag>[a-z]+)>(.*)</\\k<tag>>"))?;
    let mut names: &[String] = PcreMatcher_capture_names(&(mn));
    assert!((((names.len() == 2) && ((names)[0] == "tag")) && ((names)[1] == "")));
    assert!(matches!(
        PcreMatcher_capture_index(&(mn), "tag"),
        Some(1u32)
    ));
    assert!(matches!(PcreMatcher_capture_index(&(mn), "missing"), None));
    assert!(matches!(PcreMatcher_capture_index(&(mn), ""), None));
    let mut py: PcreMatcher = (compile_pcre("(?P<w>\\w+) (?P=w)+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(py), ("foo foofoo").as_bytes()),
        0,
        10
    ));
    assert!(!(PcreMatcher_is_match(&(py), ("foo bar").as_bytes())));
    let mut sq: PcreMatcher = (compile_pcre("(?<w>\\w+) \\k'w'"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(sq), ("bar bar").as_bytes()),
        0,
        7
    ));
    assert!(!(PcreMatcher_is_match(&(sq), ("bar baz").as_bytes())));
    let mut br: PcreMatcher = (compile_pcre("(?<w>\\w+) \\k{w}"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(br), ("ok ok").as_bytes()),
        0,
        5
    ));
    let mut at_fail: PcreMatcher = (compile_pcre("(?>a+)ab"))?;
    assert!(!(PcreMatcher_is_match(&(at_fail), ("aaab").as_bytes())));
    let mut at_ok: PcreMatcher = (compile_pcre("(?>a+)b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(at_ok), ("aaab").as_bytes()),
        0,
        4
    ));
    let mut at_alt: PcreMatcher = (compile_pcre("(?>a|ab)c"))?;
    assert!(!(PcreMatcher_is_match(&(at_alt), ("abc").as_bytes())));
    let mut at_outer: PcreMatcher = (compile_pcre("(?>a|b)x|(?>a)y"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(at_outer), ("ay").as_bytes()),
        0,
        2
    ));
    let mut k1: PcreMatcher = (compile_pcre("abc\\Kdef"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(k1), ("abcdef").as_bytes()),
        3,
        6
    ));
    let mut k_bt: PcreMatcher = (compile_pcre("a\\Kb|ac"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(k_bt), ("ac").as_bytes()),
        0,
        2
    ));
    let mut k_zero: PcreMatcher = (compile_pcre("abc\\K"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(k_zero), ("abcdef").as_bytes()),
        3,
        3
    ));
    let mut crlf_m: PcreMatcher = (compile_pcre_with(
        "^foo$",
        PcreOptions {
            multi_line: true,
            crlf: true,
            case_insensitive: false,
            dot_all: false,
            need_captures: true,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(crlf_m), ("foo\r\nbar\r\n").as_bytes()),
        0,
        3
    ));
    let mut crlf_two: PcreMatcher = (compile_pcre_with(
        "^foo$\\r?\\n^bar$",
        PcreOptions {
            multi_line: true,
            crlf: true,
            case_insensitive: false,
            dot_all: false,
            need_captures: true,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(crlf_two), ("foo\r\nbar\r\n").as_bytes()),
        0,
        8
    ));
    let mut crlf_dot: PcreMatcher = (compile_pcre_with(
        "foo.",
        PcreOptions {
            multi_line: true,
            crlf: true,
            case_insensitive: false,
            dot_all: false,
            need_captures: true,
        },
    ))?;
    assert!(!(PcreMatcher_is_match(&(crlf_dot), ("foo\r\nbar\r\n").as_bytes())));
    let mut crlf_dotall: PcreMatcher = (compile_pcre_with(
        "foo..bar",
        PcreOptions {
            multi_line: true,
            dot_all: true,
            crlf: true,
            case_insensitive: false,
            need_captures: true,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(crlf_dotall), ("foo\r\nbar\r\n").as_bytes()),
        0,
        8
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:621
/// pcre audit #12: atomic capture commit on loop re-entry, empty-repeat DoS, allows_whole_buf, and needs_pcre
#[test]
fn test_regex_pcre_tests_621() -> Result<(), TestError> {
    let mut m_loop1: PcreMatcher = (compile_pcre("(?:(a\\1?)|b)+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_loop1), ("aba").as_bytes()),
        0,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_loop1), ("abaa").as_bytes()),
        0,
        4
    ));
    let mut m_loop2: PcreMatcher = (compile_pcre("^(a(?:\\1|b))+$"))?;
    assert!(!(PcreMatcher_is_match(&(m_loop2), ("aba").as_bytes())));
    assert!(PcreMatcher_is_match(&(m_loop2), ("abab").as_bytes()));
    assert!(PcreMatcher_is_match(&(m_loop2), ("abaab").as_bytes()));
    assert!(pcre_refused("((((?:){1024}){1024}){1024}){1024}"));
    assert!(pcre_refused("((?:){500}){500}"));
    assert!(!(Parsed_allows_whole_buf(&((parse_unicode("[0-9](?!\\s)"))?))));
    assert!(!(Parsed_allows_whole_buf(&((parse_unicode("foo$"))?))));
    assert!(!(Parsed_allows_whole_buf(&((parse_unicode("^foo"))?))));
    assert!(!(Parsed_allows_whole_buf(&((parse_unicode("\\bfoo\\b"))?))));
    assert!(Parsed_allows_whole_buf(&((parse_unicode("[0-9]+"))?)));
    assert!(Parsed_allows_whole_buf(&((parse_unicode("[$][0-9]+"))?)));
    assert!(!(needs_pcre("[[a-z]--[\\1]]")));
    assert!(!(needs_pcre("(?x) foo # \\1 (?=bar)\n bar")));
    assert!(!(needs_pcre("a++")));
    assert!(needs_pcre("foo\\Z"));
    assert!(needs_pcre("(?:ab)++"));
    assert!(needs_pcre("(a){1,3}+"));
    assert!(needs_pcre("(?>a+)b"));
    assert!(needs_pcre("(?P<w>\\w+) (?P=w)"));
    assert!(needs_pcre("(?<w>\\w+) \\k'w'"));
    assert!(needs_pcre("abc\\Kdef"));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:657
/// pcre prefilter soundness 01: -i Unicode long-s and Kelvin sign in lookbehind and literals
#[test]
fn test_regex_pcre_tests_657() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre_with(
        "(?<=struct )pcre[a-z]+",
        PcreOptions {
            case_insensitive: true,
            multi_line: false,
            dot_all: false,
            crlf: false,
            need_captures: true,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("ſtruct PcrePlan").as_bytes()),
        8,
        16
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("STRUCT pcreFoo").as_bytes()),
        7,
        14
    ));
    assert!(!(PcreMatcher_is_match(&(m1), ("truct pcreFoo").as_bytes())));
    let mut m2: PcreMatcher = (compile_pcre_with(
        "(?<=s)k",
        PcreOptions {
            case_insensitive: true,
            multi_line: false,
            dot_all: false,
            crlf: false,
            need_captures: true,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("ſK").as_bytes()),
        2,
        5
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("sK").as_bytes()),
        1,
        4
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("ſk").as_bytes()),
        2,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("SK").as_bytes()),
        1,
        2
    ));
    let mut m3: PcreMatcher = (compile_pcre_with(
        "(?<=k)s",
        PcreOptions {
            case_insensitive: true,
            multi_line: false,
            dot_all: false,
            crlf: false,
            need_captures: true,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("Kſ").as_bytes()),
        3,
        5
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("KS").as_bytes()),
        3,
        4
    ));
    let mut m4: PcreMatcher = (compile_pcre("(?i)sk"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m4), ("xxſKyy").as_bytes()),
        2,
        7
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m4), ("xxSKyy").as_bytes()),
        2,
        4
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:681
/// pcre prefilter soundness 02: negative lookarounds never poison required literals
#[test]
fn test_regex_pcre_tests_681() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("(?<!mut )\\bfn [a-z_]+_new\\b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("fn foo_new()").as_bytes()),
        0,
        10
    ));
    assert!(!(PcreMatcher_is_match(&(m1), ("mut fn foo_new()").as_bytes())));
    let mut m2: PcreMatcher = (compile_pcre("^(?!forb)[a-z]{4}"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("test").as_bytes()),
        0,
        4
    ));
    assert!(!(PcreMatcher_is_match(&(m2), ("forb").as_bytes())));
    let mut m3: PcreMatcher = (compile_pcre("(?!x(?=NEEDLE))[a-z]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("hello").as_bytes()),
        0,
        5
    ));
    let mut m4: PcreMatcher = (compile_pcre("(?<!PREFIX_)[0-9]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m4), ("42").as_bytes()),
        0,
        2
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:700
/// pcre prefilter soundness 03: \\K match-start reset across find_at and multiple matches
#[test]
fn test_regex_pcre_tests_700() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("pub fn \\K[a-z_]+_at\\b"))?;
    let mut line: String = "pub fn find_at() pub fn match_at()".to_owned();
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(m1), (line).as_bytes(), 0),
        7,
        14
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(m1), (line).as_bytes(), 14),
        24,
        32
    ));
    assert!(matches!(
        PcreMatcher_find_at(&(m1), (line).as_bytes(), 32),
        None
    ));
    let mut m2: PcreMatcher = (compile_pcre("(?<=pub )fn \\K[a-z]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("pub fn alpha").as_bytes()),
        7,
        12
    ));
    assert!(!(PcreMatcher_is_match(&(m2), ("fn alpha").as_bytes())));
    let mut m3: PcreMatcher = (compile_pcre("foo\\K$"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("foo").as_bytes()),
        3,
        3
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:717
/// pcre prefilter soundness 04: alternations with and without empty branches
#[test]
fn test_regex_pcre_tests_717() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("(?:priv fn |pub fn )(?=[a-z_]+_init\\b)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("  priv fn table_init()").as_bytes()),
        2,
        10
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("  pub fn cache_init()").as_bytes()),
        2,
        9
    ));
    assert!(!(PcreMatcher_is_match(&(m1), ("  fn cache_init()").as_bytes())));
    let mut m2: PcreMatcher = (compile_pcre("(?:REQUIRED_LIT|)(?=a)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("a").as_bytes()),
        0,
        0
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("REQUIRED_LITa").as_bytes()),
        0,
        12
    ));
    let mut m3: PcreMatcher = (compile_pcre("alpha(?=1)|[0-9]+(?=x)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("99x").as_bytes()),
        0,
        2
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("alpha1").as_bytes()),
        0,
        5
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:735
/// pcre prefilter soundness 05: optional quantifiers never contribute required literals
#[test]
fn test_regex_pcre_tests_735() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("(?:prefix_)?(?=[0-9])[0-9]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("123").as_bytes()),
        0,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("prefix_123").as_bytes()),
        0,
        10
    ));
    let mut m2: PcreMatcher = (compile_pcre("(?:xyz)*[a-z]+(?=!)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("ok!").as_bytes()),
        0,
        2
    ));
    let mut m3: PcreMatcher = (compile_pcre("(?:abc){0,3}(?<=^)[0-9]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("7").as_bytes()),
        0,
        1
    ));
    let mut m4: PcreMatcher = (compile_pcre("a{3}(?=b)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m4), ("xxaaab").as_bytes()),
        2,
        5
    ));
    assert!(!(PcreMatcher_is_match(&(m4), ("xxaab").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:752
/// pcre prefilter soundness 06: positive lookbehind find_at with lookbehind bytes before at
#[test]
fn test_regex_pcre_tests_752() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("(?<=fn )[a-z_]+(?=\\()"))?;
    let mut line: String = "fn alpha() fn beta()".to_owned();
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(m1), (line).as_bytes(), 3),
        3,
        8
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(m1), (line).as_bytes(), 8),
        14,
        18
    ));
    assert!(matches!(
        PcreMatcher_find_at(&(m1), (line).as_bytes(), 18),
        None
    ));
    let mut m2: PcreMatcher = (compile_pcre("(?<=fn )$"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("fn ").as_bytes()),
        3,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(m2), ("fn ").as_bytes(), 3),
        3,
        3
    ));
    let mut m3: PcreMatcher = (compile_pcre("(?<=a?fn )[a-z]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("fn x").as_bytes()),
        3,
        4
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("afn y").as_bytes()),
        4,
        5
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(m3), ("fn x").as_bytes(), 3),
        3,
        4
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:772
/// pcre prefilter soundness 07: positive lookahead intersection and pos_masks
#[test]
fn test_regex_pcre_tests_772() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("(?=[A-Z][a-z]+[A-Z])[A-Za-z]{20,}"))?;
    assert!(!(PcreMatcher_is_match(&(m1), ("ShortCamelCase").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(m1), ("ALLUPPERCASEIDENTIFIERS").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(m1), ("alllowercaseidentifiers").as_bytes())));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("x = VeryLongCamelCaseName;").as_bytes()),
        4,
        25
    ));
    let mut line: String = "let Vec = Option(SuperLongCamelCaseIdent);".to_owned();
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), (line).as_bytes()),
        17,
        40
    ));
    let mut m2: PcreMatcher = (compile_pcre("(?=NEEDLE)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("abcNEEDLEdef").as_bytes()),
        3,
        3
    ));
    assert!(!(PcreMatcher_is_match(&(m2), ("abcneed").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:789
/// pcre prefilter soundness 08: backrefs with Unicode word-start and cross-width -i fold
#[test]
fn test_regex_pcre_tests_789() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("\\b(\\w+)\\s+\\1\\b"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("the the").as_bytes()),
        0,
        7
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("a b c foo   foo d").as_bytes()),
        6,
        15
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("αβ αβ").as_bytes()),
        0,
        9
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("café café").as_bytes()),
        0,
        11
    ));
    assert!(!(PcreMatcher_is_match(&(m1), ("foobar foo").as_bytes())));
    let mut m2: PcreMatcher = (compile_pcre_with(
        "([ſ])\\1",
        PcreOptions {
            case_insensitive: true,
            multi_line: false,
            dot_all: false,
            crlf: false,
            need_captures: true,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("ſs").as_bytes()),
        0,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("sſ").as_bytes()),
        0,
        3
    ));
    let mut m3: PcreMatcher = (compile_pcre_with(
        "([K])\\1",
        PcreOptions {
            case_insensitive: true,
            multi_line: false,
            dot_all: false,
            crlf: false,
            need_captures: true,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("kk").as_bytes()),
        0,
        2
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("Kk").as_bytes()),
        0,
        4
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:810
/// pcre prefilter soundness 09: auto-possessification never breaks backtracking
#[test]
fn test_regex_pcre_tests_810() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("a+a"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("aaa").as_bytes()),
        0,
        3
    ));
    let mut m2: PcreMatcher = (compile_pcre("(?<=a{1,5})a"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("aaaa").as_bytes()),
        1,
        2
    ));
    let mut m3: PcreMatcher = (compile_pcre("a+(?!ab)a"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("aaab").as_bytes()),
        0,
        2
    ));
    let mut m3b: PcreMatcher = (compile_pcre("a+(?!ab)aab"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3b), ("aaab").as_bytes()),
        0,
        4
    ));
    let mut m4: PcreMatcher = (compile_pcre("(\\w+)\\w+\\1"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m4), ("abXab").as_bytes()),
        0,
        5
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m4), ("aaaaa").as_bytes()),
        0,
        5
    ));
    let mut m5: PcreMatcher = (compile_pcre("(a)A+(?i:\\1)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m5), ("aAA").as_bytes()),
        0,
        3
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:836
/// pcre prefilter soundness 10: mixed inline flags (?i:...) and (?-i:...)
#[test]
fn test_regex_pcre_tests_836() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("foo(?i:bar)(?-i:Baz)(?=!)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("xxfooBARBaz!yy").as_bytes()),
        2,
        11
    ));
    assert!(!(PcreMatcher_is_match(&(m1), ("xxFOObarBaz!yy").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(m1), ("xxfoobarbaz!yy").as_bytes())));
    let mut m2: PcreMatcher = (compile_pcre("(?-u)(?i)(?<=struct )s+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("STRUCT Sss").as_bytes()),
        7,
        10
    ));
    assert!(!(PcreMatcher_is_match(&(m2), ("ſtruct sss").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:848
/// pcre prefilter soundness 11: exact multi-byte UTF-8 literals in lookbehind and body
#[test]
fn test_regex_pcre_tests_848() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("(?<=→ )[a-z]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("x → ok").as_bytes()),
        6,
        8
    ));
    assert!(!(PcreMatcher_is_match(&(m1), ("x -> ok").as_bytes())));
    let mut m2: PcreMatcher = (compile_pcre("αβγ(?=[0-9])"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("zzαβγ7").as_bytes()),
        2,
        8
    ));
    assert!(!(PcreMatcher_is_match(&(m2), ("zzαβγx").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:858
/// pcre prefilter soundness 12: anchored patterns and StartSkip line-start filtering
#[test]
fn test_regex_pcre_tests_858() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("^fn (?=[a-z_]+\\()"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("fn ok()").as_bytes()),
        0,
        3
    ));
    assert!(!(PcreMatcher_is_match(&(m1), ("  fn ok()").as_bytes())));
    assert!(matches!(
        PcreMatcher_find_at(&(m1), ("fn ok()").as_bytes(), 1),
        None
    ));
    let mut m2: PcreMatcher = (compile_pcre("^[A-Z][a-z]+(?=\\()"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("Foo()").as_bytes()),
        0,
        3
    ));
    assert!(!(PcreMatcher_is_match(&(m2), ("  Foo()").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:869
/// pcre prefilter soundness 13: PcreScratch reuse across match, no-match, and budget exceeded
#[test]
fn test_regex_pcre_tests_869() -> Result<(), TestError> {
    let mut m_cap: PcreMatcher = (compile_pcre("\\b(\\w+)\\s+\\1\\b"))?;
    let mut sc: PcreScratch = PcreMatcher_scratch(&(m_cap));
    assert!(matches!(
        PcreMatcher_find_at_scratch(&(m_cap), ("alpha beta gamma").as_bytes(), 0, &mut (sc)),
        None
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find_at_scratch(&(m_cap), ("x dup dup y").as_bytes(), 0, &mut (sc)),
        2,
        9
    ));
    assert!(matches!(
        PcreMatcher_find_at_scratch(&(m_cap), ("no repeat here").as_bytes(), 0, &mut (sc)),
        None
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find_at_scratch(&(m_cap), ("one two two").as_bytes(), 0, &mut (sc)),
        4,
        11
    ));
    let mut evil: PcreMatcher = (compile_pcre("(a+)+b"))?;
    let mut sc2: PcreScratch = PcreMatcher_scratch(&(evil));
    assert!(matches!(
        PcreMatcher_find_at_scratch(
            &(evil),
            ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaX").as_bytes(),
            0,
            &mut (sc2)
        ),
        None
    ));
    let mut literal = (compile_pcre("b"))?;
    assert!(pcre_span_eq(
        (PcreMatcher_try_find_at_scratch(&(literal), ("ab").as_bytes(), 0, &mut (sc2)))?,
        1,
        2
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find_at_scratch(&(evil), ("aaab").as_bytes(), 0, &mut (sc2)),
        0,
        4
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:886
/// pcre prefilter soundness 14: whole-buffer candidate scanner API parity across modes
#[test]
fn test_regex_pcre_tests_886() -> Result<(), TestError> {
    let mut data: String =
        "first line\nfn alpha()\n  pub fn beta_new()\nstruct PcrePlan\n  ſtruct PcreWide\n"
            .to_owned();
    let mut m_lb: PcreMatcher = (compile_pcre("(?<=fn )[a-z_]+(?=\\()"))?;
    assert!(PcreMatcher_has_buf_prefilter(&(m_lb), false));
    let mut sc1: PcreScratch = PcreMatcher_scratch(&(m_lb));
    let mut p1: usize =
        PcreMatcher_find_buf_candidate(&(m_lb), (data).as_bytes(), 0, false, &mut (sc1));
    assert!((p1 == 11));
    let mut m_ic: PcreMatcher = (compile_pcre_with(
        "(?<=struct )pcre[a-z]+",
        PcreOptions {
            case_insensitive: true,
            multi_line: false,
            dot_all: false,
            crlf: false,
            need_captures: true,
        },
    ))?;
    assert!(PcreMatcher_has_buf_prefilter(&(m_ic), false));
    let mut sc2: PcreScratch = PcreMatcher_scratch(&(m_ic));
    let mut p2: usize =
        PcreMatcher_find_buf_candidate(&(m_ic), (data).as_bytes(), 0, false, &mut (sc2));
    assert!((p2 < data.len()));
    let mut p3: usize =
        PcreMatcher_find_buf_candidate(&(m_ic), (data).as_bytes(), 58, false, &mut (sc2));
    assert!((p3 < data.len()));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:904
/// pcre prefilter soundness 15: CRLF mode with lookbehind, literal, and $ anchor
#[test]
fn test_regex_pcre_tests_904() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("(?<=fn )[a-z]+$"))?;
    assert!(PcreMatcher_has_buf_prefilter(&(m1), true));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("fn ok").as_bytes()),
        3,
        5
    ));
    let mut m2: PcreMatcher = (compile_pcre_with(
        "(?<=fn )[a-z]+$",
        PcreOptions {
            multi_line: true,
            crlf: true,
            case_insensitive: false,
            dot_all: false,
            need_captures: true,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("fn alpha\r\nfn beta\r\n").as_bytes()),
        3,
        8
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(m2), ("fn alpha\r\nfn beta\r\n").as_bytes(), 8),
        13,
        17
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:914
/// pcre pass3 P3-P0-1: \\K rejected inside all lookarounds and nested lookaround groups
#[test]
fn test_regex_pcre_tests_914() -> Result<(), TestError> {
    assert!(
        (match (|| -> Result<_, Refused> {
            Ok({
                let _ = (compile_pcre("ab(?=cd\\K)c"))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(Refused { .. }) => {
                true
            }
        })
    );
    assert!(
        (match (|| -> Result<_, Refused> {
            Ok({
                let _ = (compile_pcre("(?=a\\K)"))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(Refused { .. }) => {
                true
            }
        })
    );
    assert!(
        (match (|| -> Result<_, Refused> {
            Ok({
                let _ = (compile_pcre("(?!a\\K)b"))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(Refused { .. }) => {
                true
            }
        })
    );
    assert!(
        (match (|| -> Result<_, Refused> {
            Ok({
                let _ = (compile_pcre("(?<=a\\K)b"))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(Refused { .. }) => {
                true
            }
        })
    );
    assert!(
        (match (|| -> Result<_, Refused> {
            Ok({
                let _ = (compile_pcre("(?<!a\\K)b"))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(Refused { .. }) => {
                true
            }
        })
    );
    assert!(
        (match (|| -> Result<_, Refused> {
            Ok({
                let _ = (compile_pcre("ab(?=(?:cd|(ef\\K)))c"))?;
                false
            })
        })() {
            Ok(value) => value,
            Err(Refused { .. }) => {
                true
            }
        })
    );
    let mut m_ok: PcreMatcher = (compile_pcre("(ab\\K)c(?=d)"))?;
    assert!(PcreMatcher_has_reset_start(&(m_ok)));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_ok), ("abcd").as_bytes()),
        2,
        3
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:928
/// pcre pass3 P3-P0-2: pcre_collect_reqs flushes clamped exact repeats {17..1024}
#[test]
fn test_regex_pcre_tests_928() -> Result<(), TestError> {
    let mut m17: PcreMatcher = (compile_pcre("x_{17}y(?=z)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m17), ("x_________________yz").as_bytes()),
        0,
        19
    ));
    assert!(!(PcreMatcher_is_match(&(m17), ("x________________yz").as_bytes())));
    let mut m20: PcreMatcher = (compile_pcre("x_{20}y(?=z)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m20), ("x____________________yz").as_bytes()),
        0,
        22
    ));
    assert!(!(PcreMatcher_is_match(&(m20), ("x___________________yz").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:938
/// pcre pass3 P3-P0-3: auto-possessification ignores zero-width PosAhead inside Backref group
#[test]
fn test_regex_pcre_tests_938() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("((?=[0-9]))0[a-z]+\\1[a-z]"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("0abc").as_bytes()),
        0,
        4
    ));
    let mut m2: PcreMatcher = (compile_pcre("((?=[0-9])[a-z]*)0[a-z]+\\1[a-z]"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("0abc").as_bytes()),
        0,
        4
    ));
    let mut m3: PcreMatcher = (compile_pcre("(((?=[0-9])))0[a-z]+\\1[a-z]"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("0abc").as_bytes()),
        0,
        4
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:949
/// pcre pass3 P3-P0-4: pcre_min_span separates consumed vs needed bytes for wrapped PosAhead and Backref
#[test]
fn test_regex_pcre_tests_949() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("((?=foobar))foobar"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("foobar").as_bytes()),
        0,
        6
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("xxxxxxxxxxfoobar").as_bytes()),
        10,
        16
    ));
    let mut m2: PcreMatcher = (compile_pcre("(?>(?=foobar))foobar"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("foobar").as_bytes()),
        0,
        6
    ));
    let mut m3: PcreMatcher = (compile_pcre("(?:(?=foobar)^)foobar"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("foobar").as_bytes()),
        0,
        6
    ));
    let mut m4: PcreMatcher = (compile_pcre("(?:(?=foobar)|(?=barbaz))foobar"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m4), ("foobar").as_bytes()),
        0,
        6
    ));
    let mut m5: PcreMatcher = (compile_pcre("(?=foobar){3}foobar"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m5), ("foobar").as_bytes()),
        0,
        6
    ));
    let mut m6: PcreMatcher = (compile_pcre("((?=foobar))foobar\\1"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m6), ("foobar").as_bytes()),
        0,
        6
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:970
/// pcre pass3 P3-P0-5: pcre_extract_pos_masks_walk stops after unconsumed wrapped PosAhead masks
#[test]
fn test_regex_pcre_tests_970() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("((?=ab))ab_+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("ab________").as_bytes()),
        0,
        10
    ));
    let mut m2: PcreMatcher = (compile_pcre("(?>(?=ab))ab_+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m2), ("ab________").as_bytes()),
        0,
        10
    ));
    let mut m3: PcreMatcher = (compile_pcre("(?:(?=ab)^)ab_+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m3), ("ab________").as_bytes()),
        0,
        10
    ));
    let mut m4: PcreMatcher = (compile_pcre("((?=ab)a)b_+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m4), ("ab________").as_bytes()),
        0,
        10
    ));
    let mut m5: PcreMatcher = (compile_pcre("(?:(?=abc)ab)c_+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m5), ("abc_______").as_bytes()),
        0,
        10
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:987
/// PCRE finds the first candidate on repeated scans and new buffers
#[test]
fn test_regex_pcre_tests_987() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(?:alpha|beta)[0-9]+"))?;
    assert!(PcreMatcher_has_buf_prefilter(&(m), false));
    let mut sc: PcreScratch = PcreMatcher_scratch(&(m));
    let mut buf1: String = "                    beta1()\n".to_owned();
    let mut h1: usize =
        PcreMatcher_find_buf_candidate(&(m), (buf1).as_bytes(), 0, false, &mut (sc));
    assert!((h1 == 20));
    let mut h1_eof: usize =
        PcreMatcher_find_buf_candidate(&(m), (buf1).as_bytes(), 24, false, &mut (sc));
    assert!((h1_eof == buf1.len()));
    let mut h1_again: usize =
        PcreMatcher_find_buf_candidate(&(m), (buf1).as_bytes(), 0, false, &mut (sc));
    assert!((h1_again == 20));
    let mut buf2: String = "  alpha2()                 \n".to_owned();
    let mut h2: usize =
        PcreMatcher_find_buf_candidate(&(m), (buf2).as_bytes(), 0, false, &mut (sc));
    assert!((h2 == 2));
    let mut buf3: String = "zzzzzbeta3()               \n".to_owned();
    let mut h3: usize =
        PcreMatcher_find_buf_candidate(&(m), (buf3).as_bytes(), 4, false, &mut (sc));
    assert!((h3 == 5));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1012
/// pcre pass4 P4-P0-2: variable-width lookbehind evaluates top-level branches left-to-right
#[test]
fn test_regex_pcre_tests_1012() -> Result<(), TestError> {
    let mut m1: PcreMatcher = (compile_pcre("(?<=(bc)|(abc))d\\1"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m1), ("abcdbc").as_bytes()),
        3,
        6
    ));
    assert!(!(PcreMatcher_is_match(&(m1), ("abcdabc").as_bytes())));
    let mut m2: PcreMatcher = (compile_pcre("(?<=(bc)|(abc))d"))?;
    match PcreMatcher_captures_at(&(m2), ("abcd").as_bytes(), 0) {
        Some(caps) => {
            assert!(((caps).len() == 3));
            assert!(pcre_span_eq((caps)[0], 3, 4));
            assert!(pcre_span_eq((caps)[1], 1, 3));
            assert!(matches!((caps)[2], None));
        }
        None => {
            assert!(false)
        }
    };
    let mut m3: PcreMatcher = (compile_pcre("(?<=(?i)(bc)|(abc))D"))?;
    match PcreMatcher_captures_at(&(m3), ("ABCD").as_bytes(), 0) {
        Some(caps) => {
            assert!(pcre_span_eq((caps)[0], 3, 4));
            assert!(pcre_span_eq((caps)[1], 1, 3));
            assert!(matches!((caps)[2], None));
        }
        None => {
            assert!(false)
        }
    };
    let mut m4: PcreMatcher = (compile_pcre("(?<=(b{1,2})|(ab))d"))?;
    match PcreMatcher_captures_at(&(m4), ("abd").as_bytes(), 0) {
        Some(caps) => {
            assert!(pcre_span_eq((caps)[1], 1, 2));
            assert!(matches!((caps)[2], None));
        }
        None => {
            assert!(false)
        }
    };
    match PcreMatcher_captures_at(&(m4), ("abbd").as_bytes(), 0) {
        Some(caps) => {
            assert!(pcre_span_eq((caps)[1], 1, 3));
            assert!(matches!((caps)[2], None));
        }
        None => {
            assert!(false)
        }
    };
    let mut m5: PcreMatcher = (compile_pcre("(?<=(?:(bc)|(abc)))d"))?;
    match PcreMatcher_captures_at(&(m5), ("abcd").as_bytes(), 0) {
        Some(caps) => {
            assert!(matches!((caps)[1], None));
            assert!(pcre_span_eq((caps)[2], 0, 3));
        }
        None => {
            assert!(false)
        }
    };
    let mut m6: PcreMatcher = (compile_pcre("(?<=(é)|(aé))d\\1"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m6), ("aédé").as_bytes()),
        3,
        6
    ));
    let mut m7: PcreMatcher = (compile_pcre("(?<!(bc)|(abc))d"))?;
    assert!(!(PcreMatcher_is_match(&(m7), ("abcd").as_bytes())));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m7), ("axcd").as_bytes()),
        3,
        4
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1073
/// pcre pass4 P4-P1-2: Parsed.allows_line_mode and PcreMatcher.allows_line_mode
#[test]
fn test_regex_pcre_tests_1073() -> Result<(), TestError> {
    assert!(Parsed_allows_line_mode(
        &((parse_unicode("(?m)hit"))?),
        false
    ));
    assert!(Parsed_allows_line_mode(
        &((parse_unicode("(?m)hit"))?),
        true
    ));
    assert!(Parsed_allows_line_mode(
        &((parse_unicode("(?mi)\\bfoo|bar\\b"))?),
        false
    ));
    assert!(!(Parsed_allows_line_mode(&((parse_unicode("(?m)^hit"))?), false)));
    assert!(!(Parsed_allows_line_mode(&((parse_unicode("(?m)hit$"))?), false)));
    assert!(!(Parsed_allows_line_mode(&((parse_unicode("\\Ahit"))?), false)));
    assert!(!(Parsed_allows_line_mode(&((parse_unicode("hit\\z"))?), false)));
    assert!(!(Parsed_allows_line_mode(&((parse_unicode("(?m)foo\\nbar"))?), false)));
    assert!(!(Parsed_allows_line_mode(&((parse_unicode("(?ms)a.b"))?), false)));
    assert!(!(Parsed_allows_line_mode(&((parse_unicode("(?m)[^a]+"))?), false)));
    assert!(Parsed_allows_line_mode(
        &((parse_unicode("(?m)foo\\rbar"))?),
        false
    ));
    assert!(!(Parsed_allows_line_mode(&((parse_unicode("(?m)foo\\rbar"))?), true)));
    let mut pm_dot_crlf: PcreMatcher = (compile_pcre_with(
        ".+",
        PcreOptions {
            multi_line: true,
            crlf: true,
            case_insensitive: false,
            dot_all: false,
            need_captures: true,
        },
    ))?;
    assert!(PcreMatcher_allows_line_mode(&(pm_dot_crlf), true));
    let mut pm_dot_s: PcreMatcher = (compile_pcre_with(
        ".+",
        PcreOptions {
            multi_line: true,
            dot_all: true,
            crlf: true,
            case_insensitive: false,
            need_captures: true,
        },
    ))?;
    assert!(!(PcreMatcher_allows_line_mode(&(pm_dot_s), true)));
    let mut pm_cr: PcreMatcher = (compile_pcre_with(
        "[^\\n]+",
        PcreOptions {
            multi_line: true,
            crlf: true,
            case_insensitive: false,
            dot_all: false,
            need_captures: true,
        },
    ))?;
    assert!(!(PcreMatcher_allows_line_mode(&(pm_cr), true)));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1096
/// pcre prefilter joins contiguous PosAhead literal and scans across 256B SIMD blocks
#[test]
fn test_regex_pcre_tests_1096() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("RARE_ALPHA(?= RARE_BETA)"))?;
    let mut hay: Bytes = Vec::<u8>::with_capacity(1200);
    for _i in 0..15 {
        (hay).extend_from_slice(("padding_0123456789_RARE_ALPHA_NOT_BETA_0123456789\n").as_bytes());
    }
    let mut hit_lo: usize = ((hay).len() + 6);
    (hay).extend_from_slice(("alert RARE_ALPHA RARE_BETA done\n").as_bytes());
    let mut view: &[u8] = (hay).as_slice();
    let mut cpos: usize = PcreMatcher_find_buf_candidate_fast(&(m), view, 0, false);
    assert!(((cpos < view.len()) && (cpos <= hit_lo)));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), view),
        hit_lo,
        (hit_lo + 10)
    ));
    let mut miss: Bytes = Vec::<u8>::with_capacity(900);
    for _j in 0..18 {
        (miss)
            .extend_from_slice(("padding_0123456789_RARE_ALPHA_OTHER_0123456789abc\n").as_bytes());
    }
    let mut mv: &[u8] = (miss).as_slice();
    assert!((PcreMatcher_find_buf_candidate_fast(&(m), mv, 0, false) == mv.len()));
    assert!(!(PcreMatcher_is_match(&(m), &((miss).as_slice()))));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1119
/// pcre w1b: UCP POSIX classes, \\Q..\\E, \\h/\\v/\\R/\\X/\\G, (?|...), Emoji vs \\p{Letter}, and {a} fallback
#[test]
fn test_regex_pcre_tests_1119() -> Result<(), TestError> {
    let mut u_alpha: PcreMatcher = (compile_pcre("[[:alpha:]]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(u_alpha), ("123 café_7").as_bytes()),
        4,
        9
    ));
    let mut u_upper: PcreMatcher = (compile_pcre("[[:upper:]]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(u_upper), ("é ÉΩ a").as_bytes()),
        3,
        7
    ));
    let mut u_digit: PcreMatcher = (compile_pcre("[[:digit:]]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(u_digit), ("ab ٠١٢ cd").as_bytes()),
        3,
        9
    ));
    let mut a_alpha: PcreMatcher = (compile_pcre("(?-u)[[:alpha:]]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(a_alpha), ("é abc").as_bytes()),
        3,
        6
    ));
    let mut q1: PcreMatcher = (compile_pcre("\\Qa+b*(c)?\\E"))?;
    assert!(PcreMatcher_is_match(&(q1), ("xx a+b*(c)? yy").as_bytes()));
    let mut q2: PcreMatcher = (compile_pcre("\\Qab\\E+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(q2), ("abbb").as_bytes()),
        0,
        4
    ));
    assert!(!(PcreMatcher_is_match(&(q2), ("a").as_bytes())));
    let mut q3: PcreMatcher = (compile_pcre("[\\Qa-c]\\E]+"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(q3), ("x-]ca y").as_bytes()),
        1,
        5
    ));
    assert!(!(PcreMatcher_is_match(&(q3), ("b").as_bytes())));
    let mut mh: PcreMatcher = (compile_pcre("\\h+"))?;
    assert!(PcreMatcher_is_match(
        &(mh),
        ("\t \u{00a0}\u{3000}").as_bytes()
    ));
    assert!(!(PcreMatcher_is_match(&(mh), ("\n").as_bytes())));
    let mut mv2: PcreMatcher = (compile_pcre("\\v+"))?;
    assert!(PcreMatcher_is_match(
        &(mv2),
        ("\n\x0b\x0c\r\u{0085}\u{2028}").as_bytes()
    ));
    assert!(!(PcreMatcher_is_match(&(mv2), (" \t").as_bytes())));
    let mut mr: PcreMatcher = (compile_pcre("\\R"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(mr), ("\r\n").as_bytes()),
        0,
        2
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(mr), ("\n").as_bytes()),
        0,
        1
    ));
    let mut mx: PcreMatcher = (compile_pcre("^\\X$"))?;
    assert!(PcreMatcher_is_match(&(mx), ("e\u{0301}").as_bytes()));
    assert!(PcreMatcher_is_match(&(mx), ("\r\n").as_bytes()));
    assert!(PcreMatcher_is_match(&(mx), ("👨‍👩‍👧").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(mx), ("ab").as_bytes())));
    let mut mg: PcreMatcher = (compile_pcre("\\G\\w"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(mg), ("ab cd").as_bytes(), 0),
        0,
        1
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(mg), ("ab cd").as_bytes(), 1),
        1,
        2
    ));
    assert!(matches!(
        PcreMatcher_find_at(&(mg), ("ab cd").as_bytes(), 2),
        None
    ));
    let mut mbr: PcreMatcher = (compile_pcre("(?|(a)|(b)(c))-\\1"))?;
    assert!(PcreMatcher_is_match(&(mbr), ("a-a").as_bytes()));
    assert!(PcreMatcher_is_match(&(mbr), ("bc-b").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(mbr), ("bc-c").as_bytes())));
    assert!(PcreMatcher_is_match(
        &((compile_pcre("\\p{Emoji}"))?),
        ("😀").as_bytes()
    ));
    let mut letter_refused: bool = (compile_pcre("\\p{Letter}")).is_err();
    assert!(letter_refused);
    let mut m_ltgt: PcreMatcher = (compile_pcre("\\<foo\\>"))?;
    assert!(PcreMatcher_is_match(&(m_ltgt), ("<foo>").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(m_ltgt), (" foo ").as_bytes())));
    assert!(PcreMatcher_is_match(
        &((compile_pcre("{a}"))?),
        ("{a}").as_bytes()
    ));
    assert!(PcreMatcher_is_match(
        &((compile_pcre("a{,2}"))?),
        ("aa").as_bytes()
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1177
/// pcre linear VM, need_captures elision, RepBytes backtracking, inline lookarounds, and count_all
#[test]
fn test_regex_pcre_tests_1177() -> Result<(), TestError> {
    let mut m_lin: PcreMatcher = (compile_pcre_with(
        "(alpha)\\n  (detail)+: (?=beta)",
        PcreOptions {
            need_captures: false,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!(!(PcreMatcher_allows_line_mode(&(m_lin), false)));
    let mut hay_ml: &[u8] =
        ("alpha\n  detaildetail: beta\nalpha\n  detail: gamma\nalpha\n  detail: beta\n").as_bytes();
    assert!(PcreMatcher_is_match(&(m_lin), hay_ml));
    assert!(PcreMatcher_has_multiline_match(&(m_lin), hay_ml, true));
    assert!(pcre_span_eq(PcreMatcher_find(&(m_lin), hay_ml), 0, 22));
    assert!((PcreMatcher_count_all(&(m_lin), hay_ml, true) == 2));
    match PcreMatcher_captures_at(&(m_lin), hay_ml, 0) {
        Some(caps) => {
            assert!(((caps).len() == 3));
            assert!(pcre_span_eq((caps)[0], 0, 22));
            assert!(matches!((caps)[1], None));
            assert!(matches!((caps)[2], None));
        }
        None => {
            assert!(false);
        }
    };
    let mut m_bref: PcreMatcher = (compile_pcre_with(
        "(?<k>[a-z]+)=(unused|[0-9]+):\\k<k>",
        PcreOptions {
            need_captures: false,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_bref), ("xx foo=42:foo yy").as_bytes()),
        3,
        13
    ));
    assert!(!(PcreMatcher_is_match(&(m_bref), ("xx foo=42:bar yy").as_bytes())));
    let mut m_br_nc: PcreMatcher = (compile_pcre_with(
        "(?|(ab)|(cd)(ef))-\\1",
        PcreOptions {
            need_captures: false,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!(PcreMatcher_is_match(&(m_br_nc), ("ab-ab").as_bytes()));
    assert!(PcreMatcher_is_match(&(m_br_nc), ("cdef-cd").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(m_br_nc), ("cdef-ef").as_bytes())));
    assert!(
        (compile_pcre_with(
            "(?<dup>a)(?<dup>b)",
            PcreOptions {
                need_captures: false,
                case_insensitive: false,
                multi_line: false,
                dot_all: false,
                crlf: false
            }
        ))
        .is_err()
    );
    assert!(
        (compile_pcre_with(
            "(a)\\2",
            PcreOptions {
                need_captures: false,
                case_insensitive: false,
                multi_line: false,
                dot_all: false,
                crlf: false
            }
        ))
        .is_err()
    );
    let mut m_rb1: PcreMatcher = (compile_pcre("(?:ab)+ab"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_rb1), ("ababab!").as_bytes()),
        0,
        6
    ));
    assert!(!(PcreMatcher_is_match(&(m_rb1), ("ab!").as_bytes())));
    let mut m_rb2: PcreMatcher = (compile_pcre("(?:aba)+ba"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_rb2), ("abaababa").as_bytes()),
        0,
        8
    ));
    let mut m_rb3: PcreMatcher = (compile_pcre("(?:é)+é"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_rb3), ("ééé").as_bytes()),
        0,
        6
    ));
    assert!(!(PcreMatcher_is_match(&(m_rb3), ("é").as_bytes())));
    let mut m_fixed_rep: PcreMatcher = (compile_pcre("(?:xyz){3}"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_fixed_rep), ("--xyzxyzxyz--").as_bytes()),
        2,
        11
    ));
    let mut m_la: PcreMatcher = (compile_pcre_with(
        "foo(?=bar)",
        PcreOptions {
            need_captures: false,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_la), ("foobaz foobar").as_bytes()),
        7,
        10
    ));
    let mut m_nla: PcreMatcher = (compile_pcre_with(
        "foo(?!bar)",
        PcreOptions {
            need_captures: false,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_nla), ("foobar foobaz").as_bytes()),
        7,
        10
    ));
    let mut m_lb: PcreMatcher = (compile_pcre_with(
        "(?<=pre_)hit",
        PcreOptions {
            need_captures: false,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_lb), (" bad_hit pre_hit").as_bytes()),
        13,
        16
    ));
    let mut m_nlb: PcreMatcher = (compile_pcre_with(
        "(?<!bad_)hit",
        PcreOptions {
            need_captures: false,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_nlb), ("bad_hit ok_hit").as_bytes()),
        11,
        14
    ));
    let mut m_las: PcreMatcher = (compile_pcre_with(
        "fn (?=\\w+)",
        PcreOptions {
            need_captures: false,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_las), ("fn () fn main").as_bytes()),
        6,
        9
    ));
    let mut m_nlas: PcreMatcher = (compile_pcre_with(
        "id(?!\\d+)",
        PcreOptions {
            need_captures: false,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_nlas), ("id42 id_ok").as_bytes()),
        5,
        7
    ));
    assert!(PcreMatcher_is_match(
        &((compile_pcre("ok(?=)"))?),
        ("ok").as_bytes()
    ));
    assert!(!(PcreMatcher_is_match(&((compile_pcre("ok(?!)"))?), ("ok").as_bytes())));
    let mut m_bol: PcreMatcher = (compile_pcre_with(
        "^",
        PcreOptions {
            multi_line: true,
            need_captures: false,
            case_insensitive: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!((PcreMatcher_count_all(&(m_bol), ("a\nb\n").as_bytes(), true) == 2));
    assert!((PcreMatcher_count_all(&(m_bol), ("a\nb\n").as_bytes(), false) == 3));
    assert!((!(PcreMatcher_has_multiline_match(&(m_bol), ("\n").as_bytes(), false)) == false));
    let mut m_k: PcreMatcher = (compile_pcre_with(
        "ab\\Kcd",
        PcreOptions {
            need_captures: false,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!((PcreMatcher_count_all(&(m_k), ("abcd xx abcd").as_bytes(), true) == 2));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1254
/// v0.1.1 Fix 2, 5, 8, 9: PCRE2 UCP word and bound, <=65535 bounds, branch-reset named aliases, and P0 step budget
#[test]
fn test_regex_pcre_tests_1254() -> Result<(), TestError> {
    assert!(pcre_only_semantics("\\w+"));
    assert!(pcre_only_semantics("\\bfoo\\b"));
    assert!(pcre_only_semantics("a++a"));
    assert!(pcre_only_semantics("x{2}"));
    let mut mw: PcreMatcher = (compile_pcre("\\w+"))?;
    let mut beng: &[u8] = ("কোন").as_bytes();
    assert!(pcre_span_eq(PcreMatcher_find_at(&(mw), beng, 0), 0, 3));
    assert!(pcre_span_eq(PcreMatcher_find_at(&(mw), beng, 3), 6, 9));
    assert!((PcreMatcher_count_all(&(mw), beng, false) == 2));
    let mut m_posw: PcreMatcher = (compile_pcre("[[:word:]]+"))?;
    assert!((PcreMatcher_count_all(&(m_posw), beng, false) == 2));
    let mut m_bw: PcreMatcher = (compile_pcre("(?<!\\w)\\w+(?!\\w)"))?;
    assert!(pcre_span_eq(PcreMatcher_find_at(&(m_bw), beng, 0), 0, 3));
    assert!(pcre_span_eq(PcreMatcher_find_at(&(m_bw), beng, 3), 6, 9));
    let mut m_10k: PcreMatcher = (compile_pcre("x{10000}"))?;
    let mut xs10k: Vec<u8> = vec![b'x'; 10000];
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_10k), &((xs10k).as_slice())),
        0,
        10000
    ));
    assert!(!(PcreMatcher_is_match(&(m_10k), &(&((xs10k).as_slice())[0..9999]))));
    let mut m_10k_lazy: PcreMatcher = (compile_pcre("x{1500,10000}?"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_10k_lazy), &((xs10k).as_slice())),
        0,
        1500
    ));
    let mut m_10k_lazy_end: PcreMatcher = (compile_pcre("^x{1500,10000}?$"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_10k_lazy_end), &((xs10k).as_slice())),
        0,
        10000
    ));
    let _ = (compile_pcre("x{65535}"))?;
    assert!(pcre_refused("x{65536}"));
    assert!(pcre_refused("x{2}{3}"));
    assert!(pcre_refused("x{1000}{1000}"));
    assert!(pcre_refused("x+{2}"));
    let mut m_grp_1m: PcreMatcher = (compile_pcre_with(
        "(x{1000}){1000}",
        PcreOptions {
            need_captures: false,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!(!(PcreMatcher_is_match(&(m_grp_1m), ("x").as_bytes())));
    let mut mbr_names: PcreMatcher = (compile_pcre("(?|(?<a>x)|(?<b>y))"))?;
    assert!((PcreMatcher_capture_index(&(mbr_names), "a") == Some(1u32)));
    assert!((PcreMatcher_capture_index(&(mbr_names), "b") == Some(1u32)));
    let mut mbr_k: PcreMatcher = (compile_pcre("(?|(?<a>x)|(?<b>y))-\\k<b>-(?P=a)"))?;
    assert!(PcreMatcher_is_match(&(mbr_k), ("x-x-x").as_bytes()));
    assert!(PcreMatcher_is_match(&(mbr_k), ("y-y-y").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(mbr_k), ("x-y-x").as_bytes())));
    let _ = (compile_pcre("(?|(?<a>x)|(?<a>y))"))?;
    assert!(pcre_refused("(?|(?<a>x)|(?<b>y))(?<b>z)"));
    assert!(pcre_refused("(?|(?<a>x)|(?<b>y))(?<a>z)"));
    let mut hay_abc: Vec<u8> = Vec::<u8>::with_capacity(2_200_001);
    for _i in 0..1_100_000 {
        (hay_abc).push(b'a');
        (hay_abc).push(b'b');
    }
    (hay_abc).push(b'c');
    let mut m_atom_lin: PcreMatcher = (compile_pcre_with(
        "(?>ab)+c",
        PcreOptions {
            need_captures: false,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!((PcreMatcher_try_is_match(&(m_atom_lin), &((hay_abc).as_slice())))?);
    assert!(pcre_span_eq(
        (PcreMatcher_try_find(&(m_atom_lin), &((hay_abc).as_slice())))?,
        0,
        2_200_001
    ));
    let mut m_atom_bt: PcreMatcher = (compile_pcre("(?>ab|cd)+c"))?;
    assert!((PcreMatcher_try_is_match(&(m_atom_bt), &((hay_abc).as_slice())))?);
    assert!(pcre_span_eq(
        (PcreMatcher_try_find(&(m_atom_bt), &((hay_abc).as_slice())))?,
        0,
        2_200_001
    ));
    let mut hay_ax: Vec<u8> = vec![b'A'; 1_000_001];
    (hay_ax)[1_000_000] = b'x';
    let mut m_la_1m: PcreMatcher = (compile_pcre("[AB](?=x)"))?;
    assert!((PcreMatcher_try_is_match(&(m_la_1m), &((hay_ax).as_slice())))?);
    assert!(pcre_span_eq(
        (PcreMatcher_try_find(&(m_la_1m), &((hay_ax).as_slice())))?,
        999_999,
        1_000_000
    ));
    let mut hay_bref: Vec<u8> = Vec::<u8>::with_capacity(1_200_002);
    for _i in 0..300_000 {
        (hay_bref).push(b'A');
        (hay_bref).push(b'B');
        (hay_bref).push(b'C');
        (hay_bref).push(b'D');
    }
    (hay_bref).push(b'A');
    (hay_bref).push(b'A');
    let mut m_bref_1m: PcreMatcher = (compile_pcre("([AB])\\1"))?;
    assert!(pcre_span_eq(
        (PcreMatcher_try_find(&(m_bref_1m), &((hay_bref).as_slice())))?,
        1_200_000,
        1_200_002
    ));
    let mut redos: Vec<u8> = vec![b'a'; 42];
    (redos)[40] = b'!';
    (redos)[41] = b'b';
    let mut m_evil: PcreMatcher = (compile_pcre("(a+)+b"))?;
    let mut hit_limit: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_is_match(&(m_evil), &((redos).as_slice())))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit_limit = true;
        }
    };
    assert!(hit_limit);
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1347
/// pcre bare \\p{Greek} uses Script_Extensions while \\p{Script=Greek} keeps Script
#[test]
fn test_regex_pcre_tests_1347() -> Result<(), TestError> {
    let mut bare: PcreMatcher = (compile_pcre("\\p{Greek}+"))?;
    let mut explicit: PcreMatcher = (compile_pcre("\\p{Script=Greek}+"))?;
    let mut scx: PcreMatcher = (compile_pcre("\\p{scx=Greek}+"))?;
    assert!(PcreMatcher_is_match(&(bare), ("\u{0342}").as_bytes()));
    assert!(PcreMatcher_is_match(&(scx), ("\u{0342}").as_bytes()));
    assert!(!(PcreMatcher_is_match(&(explicit), ("\u{0342}").as_bytes())));
    assert!(
        ((PcreMatcher_is_match(&(bare), ("\u{03B1}").as_bytes())
            && PcreMatcher_is_match(&(explicit), ("\u{03B1}").as_bytes()))
            && PcreMatcher_is_match(&(scx), ("\u{03B1}").as_bytes()))
    );
    let mut han_bare: PcreMatcher = (compile_pcre("\\p{Han}+"))?;
    let mut han_explicit: PcreMatcher = (compile_pcre("\\p{Script=Han}+"))?;
    assert!(
        (PcreMatcher_is_match(&(han_bare), ("\u{3001}").as_bytes())
            && !(PcreMatcher_is_match(&(han_explicit), ("\u{3001}").as_bytes())))
    );
    let mut inherited: PcreMatcher = (compile_pcre("\\p{Inherited}+"))?;
    assert!(!(PcreMatcher_is_match(&(inherited), ("\u{0342}").as_bytes())));
    assert!(PcreMatcher_is_match(&(inherited), ("\u{030F}").as_bytes()));
    let mut mixed: PcreMatcher = (compile_pcre("\\p{Greek}+"))?;
    assert!(PcreMatcher_is_match(
        &(mixed),
        ("漢 \u{1F600} \u{0342} α").as_bytes()
    ));
    assert!(!(PcreMatcher_is_match(&(explicit), ("漢 \u{1F600} \u{0342}").as_bytes())));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1371
/// shared literal probes keep scoped folds and stop at a variable class
#[test]
fn test_regex_pcre_tests_1371() -> Result<(), TestError> {
    let mut pat = "(?i:ab){2}Z[0-9]".to_owned();
    let mut lead = extract_lead(&((parse_unicode(&(pat)))?), false);
    assert!((lead.lit == "ababZ"));
    assert!(matches!(
        lead.lead,
        LeadSkip::Fold {
            full: false,
            fmask: 15,
            ..
        }
    ));
    let mut pc = (compile_pcre(&(pat)))?;
    match pc.plan.start_scan.clone() {
        PcreStartScan::Lit {
            lit: lit,
            behind_shift: behind_shift,
        } => {
            assert!((behind_shift == 0));
            assert!((lit.fmask == 15));
            assert!((String::from_utf8_lossy(&((lit.bytes).as_slice())).into_owned() == lead.lit));
        }
        _ => {
            assert!(false)
        }
    };
    let mut regular = (Matcher_compile(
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
    let mut hay = "..AbAbz1..aBAbZ2".to_owned();
    assert!(pcre_span_eq(find(&(regular), &(hay)), 10, 16));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(pc), (hay).as_bytes()),
        10,
        16
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1391
/// shared class edges preserve a fixed gap after a variable prefix
#[test]
fn test_regex_pcre_tests_1391() -> Result<(), TestError> {
    let mut pat = "[a-z]+[0-9]{2}-[0-9]{2}-[0-9]{2}".to_owned();
    let mut regular = (Matcher_compile(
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
    assert!(matches!(regular.prefilter, Prefilter::Pair { gap: 3, .. }));
    let mut pc = (compile_pcre(&(pat)))?;
    let mut hay = "..log12-34-56".to_owned();
    assert!(PcreMatcher_has_buf_prefilter(&(pc), false));
    assert!((PcreMatcher_find_buf_candidate_fast(&(pc), (hay).as_bytes(), 0, false) < hay.len()));
    assert!(PcreMatcher_line_passes_prefilter(&(pc), (hay).as_bytes()));
    assert!(pcre_span_eq(find(&(regular), &(hay)), 2, 13));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(pc), (hay).as_bytes()),
        2,
        13
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1404
/// Teddy and PCRE admit every folded alternative and no optional arm becomes mandatory
#[test]
fn test_regex_pcre_tests_1404() -> Result<(), TestError> {
    let mut pat = "(?i)error|warning|fatal|panic|timeout".to_owned();
    let mut regular = (Matcher_compile(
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
    let mut pc = (compile_pcre(&(pat)))?;
    assert!((Matcher_has_teddy(&(regular)) && Matcher_teddy_is_full(&(regular))));
    assert!(PcreMatcher_buf_prefilter_needs_scratch(&(pc)));
    let mut sc = PcreMatcher_scratch(&(pc));
    let mut cases: &[String] = &([
        "..ERROR".to_owned(),
        "..wArNiNg".to_owned(),
        "..Fatal".to_owned(),
        "..PANIC".to_owned(),
        "..timeOut".to_owned(),
    ]);
    for i in 0..cases.len() {
        let mut hay: String = (cases)[i].clone();
        assert!(
            (PcreMatcher_find_buf_candidate(&(pc), (hay).as_bytes(), 0, false, &mut (sc)) == 2)
        );
        assert!(pcre_span_eq(find(&(regular), &(hay)), 2, hay.len()));
        assert!(pcre_span_eq(
            PcreMatcher_find(&(pc), (hay).as_bytes()),
            2,
            hay.len()
        ));
    }
    let mut shared = "(?:abc|ab)d".to_owned();
    let mut both = (compile_pcre(&(shared)))?;
    assert!(pcre_span_eq(
        find(
            &((Matcher_compile(
                &(shared),
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "--abcd"
        ),
        2,
        6
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(both), ("--abcd").as_bytes()),
        2,
        6
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(both), ("--abd").as_bytes()),
        2,
        5
    ));
    let mut optional = "(?:alert|)end".to_owned();
    assert!(pcre_span_eq(
        find(
            &((Matcher_compile(
                &(optional),
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "..end"
        ),
        2,
        5
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre(&(optional)))?), ("..end").as_bytes()),
        2,
        5
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1428
/// lookaround probes and backreferences never concatenate across consumed text
#[test]
fn test_regex_pcre_tests_1428() -> Result<(), TestError> {
    let mut pc = (compile_pcre("(?<=ID:)(?!bad)([a-z]+)-\\1(?=!)"))?;
    let mut hay = "xxID:echo-echo!".to_owned();
    assert!(PcreMatcher_has_buf_prefilter(&(pc), false));
    assert!((PcreMatcher_find_buf_candidate_fast(&(pc), (hay).as_bytes(), 0, false) < hay.len()));
    assert!(PcreMatcher_line_passes_prefilter(&(pc), (hay).as_bytes()));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(pc), (hay).as_bytes()),
        5,
        14
    ));
    assert!(matches!(
        PcreMatcher_find(&(pc), ("xxID:bad-bad!").as_bytes()),
        None
    ));
    assert!(matches!(
        PcreMatcher_find(&(pc), ("xxID:echo-other!").as_bytes()),
        None
    ));
    let mut ahead = (compile_pcre("(?>(?=abc)a)b++c"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(ahead), ("--abc").as_bytes()),
        2,
        5
    ));
    let mut folded = "(?i)sketch".to_owned();
    assert!(pcre_span_eq(
        find(
            &((Matcher_compile(
                &(folded),
                CompileOptions {
                    unicode: true,
                    ucp: false,
                    word: false,
                    budget: BudgetMode::ConstBounded,
                    longest: false,
                    dialect: Dialect::Default
                }
            ))?),
            "..ſKetch"
        ),
        2,
        11
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre(&(folded)))?), ("..ſKetch").as_bytes()),
        2,
        11
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1446
/// PCRE discounts a lookbehind only by bytes the prefix can consume
#[test]
fn test_regex_pcre_tests_1446() -> Result<(), TestError> {
    let mut one = (compile_pcre("a(?<=a)"))?;
    assert!((one.plan.min_behind_bytes == 0));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(one), ("a").as_bytes()),
        0,
        1
    ));
    let mut two = (compile_pcre("b(?<=ab)"))?;
    assert!((two.plan.min_behind_bytes == 1));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(two), ("ab").as_bytes()),
        1,
        2
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?:a|bb)(?<=a)"))?), ("a").as_bytes()),
        0,
        1
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?:a|bb)(?<=bb)"))?), ("bb").as_bytes()),
        0,
        2
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("a?(?<=a)"))?), ("a").as_bytes()),
        0,
        1
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?<=xx)y|a"))?), ("a").as_bytes()),
        0,
        1
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1459
/// PCRE aligns candidates without moving the search start for \\G
#[test]
fn test_regex_pcre_tests_1459() -> Result<(), TestError> {
    for pat in ([
        "\\Ga".to_owned(),
        "(\\Ga)".to_owned(),
        "b|\\Ga".to_owned(),
        "(?<=é\\G)a".to_owned(),
    ])
    .iter()
    .cloned()
    {
        let mut m = (compile_pcre(&(pat)))?;
        assert!(matches!(
            PcreMatcher_find_at(&(m), ("éa").as_bytes(), 1),
            None
        ));
        assert!(pcre_span_eq(
            PcreMatcher_find_at(&(m), ("éa").as_bytes(), 2),
            2,
            3
        ));
    }
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&((compile_pcre("a|\\Gb"))?), ("éa").as_bytes(), 1),
        2,
        3
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1469
/// PCRE find_at and count_all step empty matches by byte for rg -P parity
#[test]
fn test_regex_pcre_tests_1469() -> Result<(), TestError> {
    for pat in (["".to_owned(), "()".to_owned(), "a|".to_owned()])
        .iter()
        .cloned()
    {
        let mut m = (compile_pcre(&(pat)))?;
        let mut sc = PcreMatcher_scratch(&(m));
        for at in 0..5 {
            assert!(pcre_span_eq(
                PcreMatcher_find_at(&(m), ("xßy").as_bytes(), at),
                at,
                at
            ));
            assert!(pcre_span_eq(
                (PcreMatcher_try_find_at_scratch(&(m), ("xßy").as_bytes(), at, &mut (sc)))?,
                at,
                at
            ));
        }
        assert!((PcreMatcher_count_all(&(m), ("xßy").as_bytes(), false) == 5));
        assert!(((PcreMatcher_try_count_all(&(m), ("é中😀").as_bytes(), false))? == 10));
    }
    assert!((PcreMatcher_count_all(&((compile_pcre("(?=.)"))?), ("éa").as_bytes(), false) == 2));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&((compile_pcre("(.)"))?), ("éa").as_bytes(), 1),
        2,
        3
    ));
    let mut raw = (compile_pcre("(?-u)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(raw), ("é").as_bytes(), 1),
        1,
        1
    ));
    assert!((PcreMatcher_count_all(&(raw), ("é").as_bytes(), false) == 3));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1488
/// PCRE whole-buffer candidates skip to CR and CRLF line starts
#[test]
fn test_regex_pcre_tests_1488() -> Result<(), TestError> {
    let mut literal = (compile_pcre("^hit"))?;
    assert!(
        (PcreMatcher_find_buf_candidate_fast(&(literal), ("xhit\rhit").as_bytes(), 0, true) == 5)
    );
    assert!(
        (PcreMatcher_find_buf_candidate_fast(&(literal), ("xhit\r\nhit").as_bytes(), 0, true) == 6)
    );
    assert!(
        (PcreMatcher_find_buf_candidate_fast(&(literal), ("xhit\rhit").as_bytes(), 0, false) == 8)
    );
    let mut pair = (compile_pcre("^QZX[0-9]a"))?;
    assert!(matches!(
        pair.plan.buf_pf,
        PcreBufPf::Lit2 {
            at_line_start: true,
            ..
        }
    ));
    assert!(
        (PcreMatcher_find_buf_candidate_fast(&(pair), ("xQZX1a\rQZX2a").as_bytes(), 0, true) == 7)
    );
    let mut skip = (compile_pcre("^[A-Z]"))?;
    assert!(matches!(skip.plan.buf_pf, PcreBufPf::StartSkip { .. }));
    assert!((PcreMatcher_find_buf_candidate_fast(&(skip), ("xA\rB").as_bytes(), 0, true) == 3));
    let mut nl = (compile_pcre("QZX[0-9]\\n"))?;
    match nl.plan.buf_pf.clone() {
        PcreBufPf::Lit2 { req2: req2, .. } => {
            assert!(req2.has_nl)
        }
        _ => {
            assert!(false)
        }
    };
    assert!(!(PcreMatcher_has_buf_prefilter(&(nl), false)));
    assert!(!(PcreMatcher_line_passes_prefilter(&(nl), ("QZX1a").as_bytes())));
    let mut cr = (compile_pcre("QZX[0-9]\\r"))?;
    assert!(PcreMatcher_has_buf_prefilter(&(cr), false));
    assert!(!(PcreMatcher_has_buf_prefilter(&(cr), true)));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1511
/// PCRE alternation never trusts a previous buffer or matcher to exclude earlier hits
#[test]
fn test_regex_pcre_tests_1511() -> Result<(), TestError> {
    let mut m = (compile_pcre("alpha|beta"))?;
    let mut sc = PcreMatcher_scratch(&(m));
    let mut a = "................................................alpha...........".to_owned();
    let mut b = "..........alpha.................................alpha...........".to_owned();
    assert!(PcreMatcher_buf_prefilter_needs_scratch(&(m)));
    assert!((PcreMatcher_find_buf_candidate(&(m), (a).as_bytes(), 1, false, &mut (sc)) == 48));
    assert!((PcreMatcher_find_buf_candidate(&(m), (b).as_bytes(), 2, false, &mut (sc)) == 10));
    assert!(
        (PcreMatcher_find_buf_candidate(&(m), ("....gamma....").as_bytes(), 1, false, &mut (sc))
            == 13)
    );
    let mut wider = (compile_pcre("alpha|beta|gamma"))?;
    assert!(
        (PcreMatcher_find_buf_candidate(
            &(wider),
            ("....gamma....").as_bytes(),
            0,
            false,
            &mut (sc)
        ) == 4)
    );
    assert!(
        (PcreMatcher_find_buf_candidate(&(m), ("....beta....").as_bytes(), 0, false, &mut (sc))
            == 4)
    );
    let mut other = (compile_pcre("delta|gamma"))?;
    assert!(
        (PcreMatcher_find_buf_candidate(
            &(other),
            ("....gamma....").as_bytes(),
            2,
            false,
            &mut (sc)
        ) == 4)
    );
    let mut crossing = pcre_repeat_str(".", 4094);
    (crossing).push_str("beta");
    assert!(
        (PcreMatcher_find_buf_candidate(&(m), (crossing).as_bytes(), 0, false, &mut (sc)) == 4094)
    );
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1531
/// PCRE scratch grows from a linear literal to captures, loops and atomic alternatives
#[test]
fn test_regex_pcre_tests_1531() -> Result<(), TestError> {
    let mut tiny = (compile_pcre("a"))?;
    let mut sc = PcreMatcher_scratch(&(tiny));
    let mut big = (compile_pcre("((?>a|b)+)(c)\\2"))?;
    assert!(((big.loop_slots > 0) && (big.atom_slots > 0)));
    assert!(pcre_span_eq(
        PcreMatcher_find_at_scratch(&(big), ("..abcc").as_bytes(), 0, &mut (sc)),
        2,
        6
    ));
    assert!(pcre_span_eq(
        (PcreMatcher_try_find_at_scratch(&(tiny), ("ba").as_bytes(), 0, &mut (sc)))?,
        1,
        2
    ));
    assert!(pcre_span_eq(
        (PcreMatcher_try_find_at_scratch(&(big), ("bcc").as_bytes(), 0, &mut (sc)))?,
        0,
        3
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1541
/// PCRE literal break detection follows octal escapes and class ranges
#[test]
fn test_regex_pcre_tests_1541() -> Result<(), TestError> {
    assert!((pcre_literal_nl_at("\\012") == Some(0)));
    assert!((pcre_literal_cr_at("\\015") == Some(0)));
    assert!((pcre_literal_cr_at("[\\012-\\015]") == Some(5)));
    assert!((pcre_literal_cr_at("[\\012-\\017]") == Some(5)));
    assert!(matches!(pcre_literal_nl_at("[^\\012]"), None));
    assert!(matches!(pcre_literal_nl_at("\\0012"), None));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1550
/// PCRE (?-u) is raw-byte mode: \\xNN, octal, dot, ranges and negated classes step one byte
#[test]
fn test_regex_pcre_tests_1550() -> Result<(), TestError> {
    let mut ff: &[u8] = b"\xff";
    let mut y_diaeresis: &[u8] = b"\xc3\xbf";
    let mut e_acute: &[u8] = b"\xc3\xa9";
    let mut m_ff: PcreMatcher = (compile_pcre("(?-u)\\xff"))?;
    assert!(pcre_span_eq(PcreMatcher_find(&(m_ff), ff), 0, 1));
    assert!(matches!(PcreMatcher_find(&(m_ff), y_diaeresis), None));
    let mut m_dot: PcreMatcher = (compile_pcre("(?-u)."))?;
    assert!(pcre_span_eq(PcreMatcher_find(&(m_dot), e_acute), 0, 1));
    assert!(pcre_span_eq(PcreMatcher_find(&(m_dot), ff), 0, 1));
    assert!((PcreMatcher_count_all(&(m_dot), e_acute, false) == 2));
    let mut m_neg: PcreMatcher = (compile_pcre("(?-u)[^a]"))?;
    assert!(pcre_span_eq(PcreMatcher_find(&(m_neg), e_acute), 0, 1));
    assert!(pcre_span_eq(PcreMatcher_find(&(m_neg), ff), 0, 1));
    let mut m_range: PcreMatcher = (compile_pcre("(?-u)[\\x80-\\xff]+"))?;
    assert!(pcre_span_eq(PcreMatcher_find(&(m_range), e_acute), 0, 2));
    let mut m_mid: PcreMatcher = (compile_pcre("(?-u)a.b"))?;
    let mut dot_mid: &[u8] = b"a\xffb";
    assert!(pcre_span_eq(PcreMatcher_find(&(m_mid), dot_mid), 0, 3));
    let mut m_bt: PcreMatcher = (compile_pcre("(?-u)[^a]*\\xff"))?;
    let mut bt_hay: &[u8] = b"\xff\xffb";
    assert!(pcre_span_eq(PcreMatcher_find(&(m_bt), bt_hay), 0, 2));
    let mut m_behind: PcreMatcher = (compile_pcre("(?-u)(?<=\\xff)a"))?;
    let mut behind_hay: &[u8] = b"\xffa";
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m_behind), behind_hay),
        1,
        2
    ));
    let mut mixed: &[u8] = b"\xff\xc3\xa9";
    let mut m_scope: PcreMatcher = (compile_pcre("(?-u:\\xff)\u{e9}"))?;
    assert!(pcre_span_eq(PcreMatcher_find(&(m_scope), mixed), 0, 3));
    assert!(matches!(PcreMatcher_find(&(m_scope), y_diaeresis), None));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1593
/// PCRE octal escapes are bytes under (?-u) and refuse a value past 0xFF
#[test]
fn test_regex_pcre_tests_1593() -> Result<(), TestError> {
    let mut m_377: PcreMatcher = (compile_pcre("(?-u)\\377"))?;
    let mut ff: &[u8] = b"\xff";
    let mut y: &[u8] = b"\xc3\xbf";
    assert!(pcre_span_eq(PcreMatcher_find(&(m_377), ff), 0, 1));
    assert!(matches!(PcreMatcher_find(&(m_377), y), None));
    let mut refused: bool = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (compile_pcre("(?-u)\\400"))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { why: why, .. }) => (why == "octal escape value is greater than 0xFF"),
    };
    assert!(refused);
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("\\400"))?), ("\u{0100}").as_bytes()),
        0,
        2
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u)\\0777"))?), ("?7").as_bytes()),
        0,
        2
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1611
/// PCRE scoped (?-u) groups step, align and search by byte
#[test]
fn test_regex_pcre_tests_1611() -> Result<(), TestError> {
    let mut e_acute: &[u8] = b"\xc3\xa9";
    assert!((PcreMatcher_count_all(&((compile_pcre("(?-u:.)"))?), e_acute, false) == 2));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&((compile_pcre("(?-u:\\xa9)"))?), e_acute, 1),
        1,
        2
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u:[^\\xc3])"))?), e_acute),
        1,
        2
    ));
    let mut euro: &[u8] = b"\xe2\x82\xac==\x82\xac";
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u:([\\x80-\\xff]+)==\\1)"))?), euro),
        1,
        7
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1622
/// PCRE auto-possessification never calls raw bytes and UTF-8 scalars disjoint
#[test]
fn test_regex_pcre_tests_1622() -> Result<(), TestError> {
    let mut pairs: &[u8] = b"\xc3\xa9\xc3\xa9";
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u)(?:\\xc3\\xa9)+."))?), pairs),
        0,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u)(?:\\xc3\\xa9)+\\xc3\\xa9"))?), pairs),
        0,
        4
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u:.+)é"))?), pairs),
        0,
        4
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre(".+(?-u:\\xc3\\xa9)"))?), ("aé").as_bytes()),
        0,
        3
    ));
    let mut mixed: &[u8] = b"\xc3\xa9\xff==";
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("[é]+(?-u:[\\xc3\\xa9\\xff])*=="))?), mixed),
        0,
        5
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1636
/// PCRE lookbehind over raw bytes steps back by bytes, not scalars
#[test]
fn test_regex_pcre_tests_1636() -> Result<(), TestError> {
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u)(?<=\\xff|\\xfe)a"))?), b"\xffa"),
        1,
        2
    ));
    assert!(matches!(
        PcreMatcher_find(&((compile_pcre("(?-u)(?<!\\xff|\\xfe)a"))?), b"\xffa"),
        None
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u)(?<=..)a"))?), ("éa").as_bytes()),
        2,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u)(?<=a?\\xa9)b"))?), ("éb").as_bytes()),
        2,
        3
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1646
/// PCRE Unicode (?i) backreference over a raw-byte group folds to another width
#[test]
fn test_regex_pcre_tests_1646() -> Result<(), TestError> {
    assert!(pcre_span_eq(
        PcreMatcher_find(
            &((compile_pcre("(k)(?-u:.*)(?i)(?<=\\1(?-u:\\xff))a"))?),
            b"k\xe2\x84\xaa\xffa"
        ),
        0,
        6
    ));
    let mut hay: &[u8] = b"\xe2\x84\xaak\xffa";
    let mut wide: String = "(\u{212A})(?-u:.*)(?i)(?<=\\1(?-u:\\xff))a".to_owned();
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre(&(wide)))?), hay),
        0,
        6
    ));
    let mut negated: String = "(\u{212A})(?-u:.*)(?i)(?<!\\1(?-u:\\xff))a".to_owned();
    assert!(matches!(
        PcreMatcher_find(&((compile_pcre(&(negated)))?), hay),
        None
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?i)(?<=(?-u:(..))\\1)a"))?), b"\xc5\xbfsa"),
        3,
        4
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u:(...))(?i:\\1)"))?), b"\xe2\x84\xaak"),
        0,
        4
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1662
/// PCRE \\H and \\V are every byte but their class under (?-u)
#[test]
fn test_regex_pcre_tests_1662() -> Result<(), TestError> {
    let mut ff: &[u8] = b"\xff";
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u)\\H"))?), ff),
        0,
        1
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u)\\V"))?), ff),
        0,
        1
    ));
    assert!((PcreMatcher_count_all(&((compile_pcre("(?-u)\\H"))?), ("é").as_bytes(), false) == 2));
    assert!(pcre_span_eq(
        PcreMatcher_find(
            &((compile_pcre("(?-u)[\\H\\xff]+\\xff\\xff"))?),
            b"\xff\xff\xff"
        ),
        0,
        3
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1670
/// PCRE in-class octal and braced hex are raw bytes under (?-u)
#[test]
fn test_regex_pcre_tests_1670() -> Result<(), TestError> {
    let mut ff: &[u8] = b"\xff";
    let mut y_diaeresis: &[u8] = b"\xc3\xbf";
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u)[\\377]"))?), ff),
        0,
        1
    ));
    assert!(matches!(
        PcreMatcher_find(&((compile_pcre("(?-u)[\\377]"))?), y_diaeresis),
        None
    ));
    assert!(pcre_refused("(?-u)[\\400]"));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?-u)\\x{ff}"))?), ff),
        0,
        1
    ));
    assert!(matches!(
        PcreMatcher_find(&((compile_pcre("(?-u)\\x{ff}"))?), y_diaeresis),
        None
    ));
    assert!(pcre_refused("(?-u)\\x{100}"));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1681
/// PCRE instruction budget bounds a run that takes almost no backtracking steps
#[test]
fn test_regex_pcre_tests_1681() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("^(?:(?=a){2000}a)+$"))?;
    let mut hay: String = pcre_repeat_str("a", 20_000);
    let mut sc: PcreScratch = PcreMatcher_scratch(&(m));
    assert!(matches!(
        PcreMatcher_find_at_scratch(&(m), (hay).as_bytes(), 0, &mut (sc)),
        None
    ));
    assert!(PcreScratch_budget_exceeded(&(sc)));
    assert!((sc.insns >= PCRE_INSN_BUDGET));
    assert!((sc.steps < PCRE_STEP_BUDGET));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1694
/// PCRE refuses a trail of repeated zero-width captures on the trail cap, not on memory
#[test]
fn test_regex_pcre_tests_1694() -> Result<(), TestError> {
    let mut groups: String = "".to_owned();
    for _i in 0..500 {
        (groups).push_str("()");
    }
    let mut pattern: String = format!("^(?:{}a)*$", groups);
    let mut m: PcreMatcher = (compile_pcre(&(pattern)))?;
    let mut hay: String = pcre_repeat_str("a", 4096);
    let mut sc: PcreScratch = PcreMatcher_scratch(&(m));
    assert!(matches!(
        PcreMatcher_find_at_scratch(&(m), (hay).as_bytes(), 0, &mut (sc)),
        None
    ));
    assert!(PcreScratch_budget_exceeded(&(sc)));
    assert!((sc.insns < PCRE_INSN_BUDGET));
    assert!((sc.steps < PCRE_STEP_BUDGET));
    let mut refused: bool = match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_find(&(m), (hay).as_bytes()))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => true,
    };
    assert!(refused);
    assert!(pcre_span_eq(
        PcreMatcher_find_at_scratch(&(m), ("aa").as_bytes(), 0, &mut (sc)),
        0,
        2
    ));
    assert!(!(PcreScratch_budget_exceeded(&(sc))));
    assert!(((sc.insns > 0) && (sc.steps > 0)));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1719
/// PCRE \\X joins a Unicode 16 Indic conjunct (UAX #29 GB9c)
#[test]
fn test_regex_pcre_tests_1719() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("^\\X$"))?;
    assert!(PcreMatcher_is_match(
        &(m),
        ("\u{0915}\u{094D}\u{0937}").as_bytes()
    ));
    assert!(!(PcreMatcher_is_match(&(m), ("\u{0915}\u{0937}").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(m), ("\u{0915}\u{094D}\u{0937}\u{0937}").as_bytes())));
    assert!(!(PcreMatcher_is_match(&(m), ("\u{094D}\u{0937}").as_bytes())));
    assert!(PcreMatcher_is_match(
        &(m),
        ("\u{0915}\u{0301}\u{094D}\u{0301}\u{0937}").as_bytes()
    ));
    assert!(PcreMatcher_is_match(&(m), ("e\u{0301}").as_bytes()));
    assert!(PcreMatcher_is_match(
        &(m),
        ("\u{1F468}\u{200D}\u{1F469}").as_bytes()
    ));
    assert!(PcreMatcher_is_match(&(m), ("\r\n").as_bytes()));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1737
/// PCRE refuses escaped assertions at the AST node limit
#[test]
fn test_regex_pcre_tests_1737() -> Result<(), TestError> {
    let mut pat = pcre_repeat_str("\\A", PCRE_MAX_NODES);
    (pat).push_str("\\b");
    let mut refused = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (compile_pcre(&(pat)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused {
            from: from,
            why: why,
            ..
        }) => {
            ((from == (PCRE_MAX_NODES * 2)) && (why == "pattern exceeds the 16384 AST node budget"))
        }
    };
    assert!(refused);
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1746
/// PCRE (?i) backref byte-width saturation does not overflow on a saturated linear chain
#[test]
fn test_regex_pcre_tests_1746() -> Result<(), TestError> {
    let mut pre = "((?-u:.{10}))".to_owned();
    for g in 1usize..21usize {
        (pre).push_str(&(format!("(\\{}{{10}})", g)));
    }
    let mut p1 = (pre).to_owned();
    (p1).push_str("(?i:\\21)");
    let mut m1: PcreMatcher = (compile_pcre(&(p1)))?;
    assert!(!(PcreMatcher_is_match(&(m1), ("x").as_bytes())));
    let mut p2 = pre.to_owned();
    (p2).push_str("(?<=(?-u:\\xff)(?i:\\21){0})a");
    let mut refused = match (|| -> Result<_, Refused> {
        Ok({
            let _ = (compile_pcre(&(p2)))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Refused { .. }) => true,
    };
    assert!(refused);
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1764
/// PCRE \\X keeps UAX #29 GB11 exact across ZWJ repeats and post-ZWJ Extend
#[test]
fn test_regex_pcre_tests_1764() -> Result<(), TestError> {
    let mut clusters: PcreMatcher = (compile_pcre("\\X"))?;
    assert!(
        (PcreMatcher_count_all(
            &(clusters),
            ("\u{1F468}\u{200D}\u{200D}\u{1F469}").as_bytes(),
            false
        ) == 2)
    );
    assert!(
        (PcreMatcher_count_all(
            &(clusters),
            ("\u{1F468}\u{200D}\u{0300}\u{200D}\u{1F469}").as_bytes(),
            false
        ) == 2)
    );
    assert!(
        (PcreMatcher_count_all(
            &(clusters),
            ("\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}").as_bytes(),
            false
        ) == 1)
    );
    assert!((PcreMatcher_count_all(&(clusters), ("\u{1F468}\u{1F469}").as_bytes(), false) == 2));
    assert!((PcreMatcher_count_all(&(clusters), ("\r\n").as_bytes(), false) == 1));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(clusters), ("\u{1F468}\u{200D}\u{1F469}").as_bytes()),
        0,
        11
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(clusters), ("\u{e9}").as_bytes()),
        0,
        2
    ));
    let mut raw: PcreMatcher = (compile_pcre("(?-u)\\X"))?;
    assert!(pcre_span_eq(PcreMatcher_find(&(raw), b"\x80"), 0, 1));
    assert!(pcre_span_eq(PcreMatcher_find(&(raw), b"\xc3\xa9"), 0, 1));
    assert!(pcre_span_eq(PcreMatcher_find(&(raw), b"\r\n"), 0, 2));
    assert!((PcreMatcher_count_all(&(raw), b"\r\n\x80", false) == 2));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1785
/// PCRE run anchor drops a gap set that holds the literal's first byte
#[test]
fn test_regex_pcre_tests_1785() -> Result<(), TestError> {
    let mut hay: String = pcre_repeat_str("a", 2000);
    (hay).push_str(&(pcre_repeat_str("=", 2000)));
    (hay).push_str("!");
    let mut m: PcreMatcher = (compile_pcre("(a+)[^a]*=\\1z"))?;
    assert!(!(m.plan.anchor.use_lit));
    assert!(!((PcreMatcher_try_is_match(&(m), (hay).as_bytes()))?));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1796
/// PCRE grapheme loop with no run anchor is bounded by the search-wide ceiling
#[test]
fn test_regex_pcre_tests_1796() -> Result<(), TestError> {
    let mut hay: String = pcre_repeat_str("a", 20_000);
    let mut m: PcreMatcher = (compile_pcre("\\X+!"))?;
    assert!((!(m.is_linear) && !(m.plan.anchor.ok)));
    let mut hit: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_is_match(&(m), (hay).as_bytes()))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit = true;
        }
    };
    assert!(hit);
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1811
/// PCRE search-wide budget refuses backtracking that repeats at every start
#[test]
fn test_regex_pcre_tests_1811() -> Result<(), TestError> {
    let mut block: String = pcre_repeat_str("a", 22);
    (block).push_str("!");
    let mut hay: String = "".to_owned();
    for _i in 0..1000 {
        (hay).push_str(&(block));
    }
    let mut m: PcreMatcher = (compile_pcre("(?:a|aa)+$"))?;
    let mut hit: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_is_match(&(m), (hay).as_bytes()))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit = true;
        }
    };
    assert!(hit);
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1828
/// PCRE \\X charges the work budget inside one huge cluster
#[test]
fn test_regex_pcre_tests_1828() -> Result<(), TestError> {
    let mut hay: String = "a".to_owned();
    (hay).push_str(&(pcre_repeat_str("\u{0300}", 50_000)));
    let mut m: PcreMatcher = (compile_pcre("^(?:.(?=\\X))+z"))?;
    let mut hit: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_is_match(&(m), (hay).as_bytes()))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit = true;
        }
    };
    assert!(hit);
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1843
/// PCRE backreference compares charge the work budget
#[test]
fn test_regex_pcre_tests_1843() -> Result<(), TestError> {
    let mut hay: String = pcre_repeat_str("a", 4000);
    let mut m: PcreMatcher = (compile_pcre("^(a+)(?:(?=\\1)a)+z"))?;
    let mut hit: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_is_match(&(m), (hay).as_bytes()))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit = true;
        }
    };
    assert!(hit);
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1857
/// PCRE lazy repetition charges the work budget for its lower bound
#[test]
fn test_regex_pcre_tests_1857() -> Result<(), TestError> {
    let mut hay: String = pcre_repeat_str("a", 80_000);
    let mut m: PcreMatcher = (compile_pcre("^(?:(?=a{65535,}?)a)+z"))?;
    let mut hit: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_is_match(&(m), (hay).as_bytes()))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit = true;
        }
    };
    assert!(hit);
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1870
/// PCRE linear search reads only a literal anchor's windows
#[test]
fn test_regex_pcre_tests_1870() -> Result<(), TestError> {
    let mut words: String = pcre_repeat_str("a", 200_000);
    let mut word_m: PcreMatcher = (compile_pcre("\\w+!"))?;
    assert!((word_m.is_linear && word_m.plan.anchor.use_lit));
    assert!(!((PcreMatcher_try_is_match(&(word_m), (words).as_bytes()))?));
    let mut vowels: String = pcre_repeat_str("AEIOU", 200_000);
    let mut vowel_m: PcreMatcher = (compile_pcre("[AEIOU]+!"))?;
    assert!((vowel_m.is_linear && vowel_m.plan.anchor.use_lit));
    assert!((vowels.len() == 1_000_000));
    assert!(!((PcreMatcher_try_is_match(&(vowel_m), (vowels).as_bytes()))?));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1887
/// PCRE \\X keeps the (?-u) scope it was parsed in, not the flags left at the end
#[test]
fn test_regex_pcre_tests_1887() -> Result<(), TestError> {
    let mut mixed: PcreMatcher = (compile_pcre("\\X(?-u)a"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(mixed), ("e\u{0301}a").as_bytes()),
        0,
        4
    ));
    assert!(matches!(PcreMatcher_find(&(mixed), b"\x80a"), None));
    let mut raw_then_atom: PcreMatcher = (compile_pcre("(?-u)\\X(?u)a"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(raw_then_atom), b"\x80a"),
        0,
        2
    ));
    let mut raw_then_cluster: PcreMatcher = (compile_pcre("(?-u)\\X(?u)\\X"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(raw_then_cluster), b"\x80\xc3\xa9"),
        0,
        3
    ));
    let mut raw: PcreMatcher = (compile_pcre("(?-u:\\X)"))?;
    assert!(!(raw.unicode));
    assert!(pcre_span_eq(PcreMatcher_find(&(raw), b"\x80"), 0, 1));
    assert!((PcreMatcher_count_all(&(raw), b"\xc3\xa9", false) == 2));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(raw), b"\xc3\xa9", 1),
        1,
        2
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1909
/// PCRE linear anchor windows cover direct hits, gap hits and a requested floor
#[test]
fn test_regex_pcre_tests_1909() -> Result<(), TestError> {
    let mut direct: PcreMatcher = (compile_pcre("\\w+!"))?;
    assert!(((direct.is_linear && direct.plan.anchor.use_lit) && !(direct.plan.anchor.has_gap)));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(direct), ("abc!").as_bytes()),
        0,
        4
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find_at(&(direct), ("abc!").as_bytes(), 2),
        2,
        4
    ));
    let mut second: PcreMatcher = (compile_pcre("\\w+!(?=z)"))?;
    assert!((second.is_linear && second.plan.anchor.use_lit));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(second), ("abc!x def!z").as_bytes()),
        6,
        10
    ));
    let mut gap: PcreMatcher = (compile_pcre("a++[^a=]*+=z"))?;
    assert!(((gap.is_linear && gap.plan.anchor.use_lit) && gap.plan.anchor.has_gap));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(gap), ("aaabbb=z").as_bytes()),
        0,
        8
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1926
/// PCRE linear run skip leaves a failed X run and matches in the next one
#[test]
fn test_regex_pcre_tests_1926() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("a+[bc]"))?;
    assert!(
        (((m.is_linear && m.plan.anchor.ok) && m.plan.anchor.run_skip_ok)
            && !(m.plan.anchor.use_lit))
    );
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), ("aaaaXaaaab").as_bytes()),
        5,
        10
    ));
    assert!(matches!(
        PcreMatcher_find(&(m), ("aaaaXaaaa").as_bytes()),
        None
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1936
/// PCRE charges repeat scans outside backtracking so multi-start repeats cannot rescan free
#[test]
fn test_regex_pcre_tests_1936() -> Result<(), TestError> {
    let mut lazy_reps: PcreMatcher = (compile_pcre("\\w{65534,65535}?x"))?;
    let mut hay: String = pcre_repeat_str("a", 200_000);
    let mut hit_lazy: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_is_match(&(lazy_reps), (hay).as_bytes()))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit_lazy = true;
        }
    };
    assert!(hit_lazy);
    let mut poss: PcreMatcher = (compile_pcre("a++(?:b|c)"))?;
    let mut hit_poss: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_is_match(&(poss), (hay).as_bytes()))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit_poss = true;
        }
    };
    assert!(hit_poss);
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1961
/// PCRE linear work budget stops quadratic multi-start run scans
#[test]
fn test_regex_pcre_tests_1961() -> Result<(), TestError> {
    let mut end_anchor: PcreMatcher = (compile_pcre("\\w+!$"))?;
    assert!(end_anchor.is_linear);
    let mut hay_end: String = pcre_repeat_str("a", 200_000);
    (hay_end).push_str("!x");
    let mut hit_end: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_is_match(&(end_anchor), (hay_end).as_bytes()))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit_end = true;
        }
    };
    assert!(hit_end);
    let mut three: PcreMatcher = (compile_pcre("a++b++c"))?;
    assert!(three.is_linear);
    let mut hay_three: String = pcre_repeat_str("a", 100_000);
    (hay_three).push_str(&(pcre_repeat_str("b", 100_000)));
    let mut hit_three: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_is_match(&(three), (hay_three).as_bytes()))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit_three = true;
        }
    };
    assert!(hit_three);
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:1990
/// PCRE wide alternation over megabytes never false-refuses on the search ceiling
#[test]
fn test_regex_pcre_tests_1990() -> Result<(), TestError> {
    let mut anchored: PcreMatcher = (compile_pcre("(?:aa|bb|cc|dd|ee|ff|gg|hh|ii|jj|kk|ll)z"))?;
    let mut hay: String = pcre_repeat_str("xy", 600_000);
    assert!(!((PcreMatcher_try_is_match(&(anchored), (hay).as_bytes()))?));
    let mut wide: PcreMatcher = (compile_pcre("(?:aa|bb|cc|dd|ee|ff|gg|hh|ii|jj|kk|ll)"))?;
    assert!(!((PcreMatcher_try_is_match(&(wide), (hay).as_bytes()))?));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2002
/// PCRE lazy repetition with a zero minimum runs inside a live backtracking attempt
#[test]
fn test_regex_pcre_tests_2002() -> Result<(), TestError> {
    let mut backref: PcreMatcher = (compile_pcre("(\\w+).*?\\1"))?;
    assert!(pcre_span_eq(
        (PcreMatcher_try_find(&(backref), ("abxxab").as_bytes()))?,
        0,
        6
    ));
    let mut look: PcreMatcher = (compile_pcre("(?=.*?a)b"))?;
    assert!(pcre_span_eq(
        (PcreMatcher_try_find(&(look), ("ba").as_bytes()))?,
        0,
        1
    ));
    let mut alt: PcreMatcher = (compile_pcre("(?:x|a*?b|y)"))?;
    assert!(pcre_span_eq(
        (PcreMatcher_try_find(&(alt), ("ab").as_bytes()))?,
        0,
        2
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2014
/// PCRE run-end skip stays linear when the byte after a run admits the next atom
#[test]
fn test_regex_pcre_tests_2014() -> Result<(), TestError> {
    let mut hay: String = pcre_repeat_str("a", 200_000);
    (hay).push_str("c");
    let mut fixed: PcreMatcher = (compile_pcre("[aA]{2}[cd][yz]"))?;
    assert!((fixed.plan.anchor.ok && fixed.plan.anchor.run_skip_ok));
    assert!(!((PcreMatcher_try_is_match(&(fixed), (hay).as_bytes()))?));
    let mut bounded: PcreMatcher = (compile_pcre("[aA]{2,10}[cd][yz]"))?;
    assert!(!((PcreMatcher_try_is_match(&(bounded), (hay).as_bytes()))?));
    let mut alternated: PcreMatcher = (compile_pcre("[aA]{2}[cd](?:y|z)"))?;
    assert!(!((PcreMatcher_try_is_match(&(alternated), (hay).as_bytes()))?));
    let mut run_only: String = pcre_repeat_str("a", 200_000);
    let mut plain: PcreMatcher = (compile_pcre("a+[bc]"))?;
    assert!(!((PcreMatcher_try_is_match(&(plain), (run_only).as_bytes()))?));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2033
/// PCRE Unicode case-folded backref to a raw (?-u:\\X) group counts its bytes
#[test]
fn test_regex_pcre_tests_2033() -> Result<(), TestError> {
    let mut kelvin: PcreMatcher = (compile_pcre("(?-u:(\\X\\X\\X))(?i:\\1)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(kelvin), b"\xe2\x84\xaak"),
        0,
        4
    ));
    let mut long_s: PcreMatcher = (compile_pcre("((?-u:\\X\\X))(?i)\\1"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(long_s), ("\u{017f}s").as_bytes()),
        0,
        3
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2044
/// PCRE 64-arm alternation entering the VM at every byte never false-refuses
#[test]
fn test_regex_pcre_tests_2044() -> Result<(), TestError> {
    let mut alphabet: String =
        "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_=".to_owned();
    let mut arms: String = "(?:".to_owned();
    for i in 0..64 {
        if (i > 0) {
            (arms).push_str("|");
        };
        (arms).push_str("a");
        (arms).push_str(&(&(alphabet)[i..(i + 1)]));
    }
    (arms).push_str(")z");
    let mut wide: PcreMatcher = (compile_pcre(&(arms)))?;
    assert!(!(wide.is_linear));
    let mut hay: String = pcre_repeat_str("a", 1_200_000);
    assert!(!((PcreMatcher_try_is_match(&(wide), (hay).as_bytes()))?));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2062
/// PCRE Option absence sentinels distinguish Some(0) from None
#[test]
fn test_regex_pcre_tests_2062() -> Result<(), TestError> {
    let mut cap_zero: PcreMatcher = (compile_pcre("(?:()|(z))a\\1"))?;
    let Some(caps) = (PcreMatcher_captures_at(&(cap_zero), b"a", 0)) else {
        assert!(false);
        return Ok(());
    };
    assert!(pcre_span_eq((caps)[0], 0, 1));
    assert!(pcre_span_eq((caps)[1], 0, 0));
    assert!(matches!((caps)[2], None));
    let mut cap_unset: PcreMatcher = (compile_pcre("(z)?a\\1"))?;
    assert!(matches!(PcreMatcher_find(&(cap_unset), b"a"), None));
    assert!(pcre_span_eq(PcreMatcher_find(&(cap_unset), b"zaz"), 0, 3));
    let mut cap_reuse: PcreMatcher = (compile_pcre("^(?:()|(z))a(?:\\1|z)"))?;
    let mut sc: PcreScratch = PcreMatcher_scratch(&(cap_reuse));
    assert!(pcre_span_eq(
        PcreMatcher_find_at_scratch(&(cap_reuse), b"a", 0, &mut (sc)),
        0,
        1
    ));
    assert!(pcre_span_eq(pcre_cap_span(&(sc), 1), 0, 0));
    assert!(matches!(pcre_cap_span(&(sc), 2), None));
    assert!(matches!(
        PcreMatcher_find_at_scratch(&(cap_reuse), b"za", 0, &mut (sc)),
        None
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find_at_scratch(&(cap_reuse), b"zaz", 0, &mut (sc)),
        0,
        3
    ));
    assert!(matches!(pcre_cap_span(&(sc), 1), None));
    assert!(pcre_span_eq(pcre_cap_span(&(sc), 2), 0, 1));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?=a)"))?), b"a"),
        0,
        0
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("\\K(?=a)"))?), b"a"),
        0,
        0
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(|a)*"))?), b"a"),
        0,
        0
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?:a*)*b"))?), b"b"),
        0,
        1
    ));
    let Some(zw_caps) = (PcreMatcher_captures_at(&((compile_pcre("((?:))*"))?), b"a", 0)) else {
        assert!(false);
        return Ok(());
    };
    assert!(pcre_span_eq((zw_caps)[0], 0, 0));
    assert!(pcre_span_eq((zw_caps)[1], 0, 0));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?<=)a"))?), b"a"),
        0,
        1
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?<=^)a"))?), b"a"),
        0,
        1
    ));
    assert!(matches!(
        PcreMatcher_find(&((compile_pcre("(?<!^)a"))?), b"a"),
        None
    ));
    let Some(lb_caps) = (PcreMatcher_captures_at(&((compile_pcre("(?<=(a?))a"))?), b"a", 0)) else {
        assert!(false);
        return Ok(());
    };
    assert!(pcre_span_eq((lb_caps)[0], 0, 1));
    assert!(pcre_span_eq((lb_caps)[1], 0, 0));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("a*?b"))?), b"aaab"),
        0,
        4
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("a{1,1}?b"))?), b"ab"),
        0,
        2
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("a{1,1}?b"))?), b"aab"),
        1,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("a{0,0}?b"))?), b"b"),
        0,
        1
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("a{0,0}?b"))?), b"ab"),
        1,
        2
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("a{1,2}?b"))?), b"aab"),
        0,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("a{1,2}?b"))?), b"aaab"),
        1,
        4
    ));
    assert!(matches!(
        PcreMatcher_find(&((compile_pcre("^a{1,2}?b"))?), b"aaab"),
        None
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?<=(?|(a)|(bb)))x"))?), b"ax"),
        1,
        2
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("(?<=(?|(a)|(bb)))x"))?), b"bbx"),
        2,
        3
    ));
    assert!(pcre_refused("(?<=(a\\1))x"));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2121
/// PCRE exact literal matcher agrees with shared lead_exact_eq across lengths
#[test]
fn test_regex_pcre_tests_2121() -> Result<(), TestError> {
    assert!(pcre_exact_holds(b"", 0, b""));
    assert!(!(pcre_exact_holds(b"", 1, b"")));
    let mut hay: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut lens: [usize; 12] = [0, 1, 2, 3, 4, 7, 8, 15, 16, 17, 24, 32];
    for i in 0..12 {
        let mut n: usize = (lens)[i];
        let mut needle: &[u8] = (&(hay)[0..n]);
        assert!(pcre_exact_holds(hay, 0, needle));
        assert!(!(pcre_exact_holds(hay, (hay.len() + 1), needle)));
        if (n > 0) {
            assert!(!(pcre_exact_holds(hay, 1, needle)));
            assert!(pcre_exact_holds(
                hay,
                (hay.len() - n),
                &(&(hay)[(hay.len() - n)..hay.len()])
            ));
            assert!(!(pcre_exact_holds(hay, ((hay.len() - n) + 1), needle)));
            assert!(!(pcre_exact_holds(&(&(hay)[0..(n - 1)]), 0, needle)));
            let mut bad_last: Vec<u8> = Vec::<u8>::with_capacity(n);
            for k in 0..n {
                (bad_last).push((needle)[k]);
            }
            (bad_last)[(n - 1)] = ((needle)[(n - 1)] ^ 1u8);
            assert!(!(pcre_exact_holds(hay, 0, &((bad_last).as_slice()))));
            if (n >= 3) {
                let mut bad_mid: Vec<u8> = Vec::<u8>::with_capacity(n);
                for k in 0..n {
                    (bad_mid).push((needle)[k]);
                }
                let mut mid: usize = (n / 2);
                (bad_mid)[mid] = ((needle)[mid] ^ 1u8);
                assert!(!(pcre_exact_holds(hay, 0, &((bad_mid).as_slice()))));
            };
        } else {
            assert!(pcre_exact_holds(hay, hay.len(), needle));
        };
    }
    let mut m: PcreMatcher = (compile_pcre("(?<=struct )(?i)alpha(?=\\s)"))?;
    assert!(pcre_span_eq(
        PcreMatcher_find(&(m), b"xx struct AlPhA "),
        10,
        15
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2159
/// pcre_count accumulates backtracking budget across matches without resetting
#[test]
fn test_regex_pcre_tests_2159() -> Result<(), TestError> {
    let mut m: PcreMatcher = (compile_pcre("(?:a+)+b|x"))?;
    let mut one: &[u8] = b"aaaaaaaaaaax";
    let mut two: &[u8] = b"aaaaaaaaaaaxaaaaaaaaaaax";
    let mut sc1 = PcreMatcher_scratch(&(m));
    let mut sc2 = PcreMatcher_scratch(&(m));
    assert!((pcre_count(&(m), one, false, &mut (sc1)) == 1));
    assert!((pcre_count(&(m), two, false, &mut (sc2)) == 2));
    assert!((sc2.total_steps > sc1.total_steps));
    assert!((sc2.total_steps > (sc1.total_steps + (sc1.total_steps / 2))));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2171
/// pinned-Unicode pat_word includes Mn and Pc when pcre_mode is enabled
#[test]
fn test_regex_pcre_tests_2171() -> Result<(), TestError> {
    let mut raw: String = "0301 ; Mn\n203F ; Pc\n0041 ; Lu\n".to_owned();
    let mut gb: Vec<u8> = Vec::<u8>::new();
    for i in 0..raw.len() {
        (gb).push((raw).as_bytes()[i]);
    }
    let mut u: Unicode = Unicode {
        general: gb.clone(),
        properties: Vec::<u8>::new(),
        folding: Vec::<u8>::new(),
    };
    let mut p_pcre: Parser = pat_parser("\\w", false);
    p_pcre.pcre_mode = true;
    let mut s_pcre: Set = (pat_word(&mut (p_pcre), &(u)))?;
    let mut has_a: bool = false;
    let mut has_mn: bool = false;
    let mut has_pc: bool = false;
    for i in 0..(s_pcre.ranges).len() {
        let mut r = (s_pcre.ranges)[i];
        if (r.lo <= 0x0041) && (0x0041 < r.hi) {
            has_a = true;
        };
        if (r.lo <= 0x0301) && (0x0301 < r.hi) {
            has_mn = true;
        };
        if (r.lo <= 0x203F) && (0x203F < r.hi) {
            has_pc = true;
        };
    }
    assert!(((has_a && has_mn) && has_pc));
    let mut p_def: Parser = pat_parser("\\w", false);
    let mut s_def: Set = (pat_word(&mut (p_def), &(u)))?;
    let mut def_has_mn: bool = false;
    let mut def_has_pc: bool = false;
    for i in 0..(s_def.ranges).len() {
        let mut r = (s_def.ranges)[i];
        if (r.lo <= 0x0301) && (0x0301 < r.hi) {
            def_has_mn = true;
        };
        if (r.lo <= 0x203F) && (0x203F < r.hi) {
            def_has_pc = true;
        };
    }
    assert!((!(def_has_mn) && !(def_has_pc)));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2203
pub fn pcre_parsed_nul_at(mut pattern: &str) -> Result<Option<usize>, Refused> {
    Ok({
        let mut p: Parser = pat_parser(&(pattern), true);
        p.budget = BudgetMode::Runtime;
        p.pcre_mode = true;
        let mut ast = pcre_ast_new();
        let _ = (pat_tree(&mut (p), &(empty_unicode()), &mut (ast)))?;
        p.literal_nul_at
    })
}

// pkg/regex/regex_pcre_tests.blood:2212
/// PCRE in-class octal NUL records literal_nul_at
#[test]
fn test_regex_pcre_tests_2212() -> Result<(), TestError> {
    assert!(((pcre_parsed_nul_at("[\\0]"))? == Some(1)));
    assert!(((pcre_parsed_nul_at("[\\000]"))? == Some(1)));
    assert!(((pcre_parsed_nul_at("a[\\0]"))? == Some(2)));
    assert!(matches!((pcre_parsed_nul_at("[a\\0]"))?, None));
    assert!(matches!((pcre_parsed_nul_at("[^\\0]"))?, None));
    assert!(matches!((pcre_parsed_nul_at("[\\0-\\1]"))?, None));
    assert!(matches!((pcre_parsed_nul_at("[\\012]"))?, None));
    assert!(matches!((pcre_parsed_nul_at("[\\0001]"))?, None));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2223
/// PCRE linear anchor charges literal-scan work against the instruction ceiling
#[test]
fn test_regex_pcre_tests_2223() -> Result<(), TestError> {
    let mut long_lit: String = pcre_repeat_str("a", 4096);
    let mut pat: String = "b++".to_owned();
    (pat).push_str(&(long_lit));
    let mut m: PcreMatcher = (compile_pcre(&(pat)))?;
    assert!(((m.is_linear && m.plan.anchor.use_lit) && ((m.plan.anchor.lit.bytes).len() == 4096)));
    let mut ok_hay: String = pcre_repeat_str("x", 10_000);
    (ok_hay).push_str("b");
    (ok_hay).push_str(&(long_lit));
    assert!(pcre_span_eq(
        (PcreMatcher_try_find(&(m), (ok_hay).as_bytes()))?,
        10_000,
        14_097
    ));
    let mut rep_hay: String = pcre_repeat_str("a", 50_000);
    let mut hit_limit: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_is_match(&(m), (rep_hay).as_bytes()))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit_limit = true;
        }
    };
    assert!(hit_limit);
    let mut work: usize = 0;
    assert!(matches!(
        pcre_lit_find_budgeted(
            &(m.plan.anchor.lit),
            (rep_hay).as_bytes(),
            0,
            &mut (work),
            1000
        ),
        ScanStep::OverBudget
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2248
pub fn pcre_scan_eq(mut got: ScanStep, mut want: usize) -> bool {
    match got {
        ScanStep::Hit { end: end } => (end == want),
        ScanStep::Miss => false,
        ScanStep::OverBudget => false,
    }
}

// pkg/regex/regex_pcre_tests.blood:2256
pub fn pcre_hits_match_limit(mut m: &PcreMatcher, mut hay: &[u8]) -> bool {
    let mut hit_is: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_is_match(&(*m), hay))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit_is = true;
        }
    };
    let mut hit_find: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_find(&(*m), hay))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit_find = true;
        }
    };
    let mut hit_count: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_count_all(&(*m), hay, false))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            hit_count = true;
        }
    };
    ((hit_is && hit_find) && hit_count)
}

// pkg/regex/regex_pcre_tests.blood:2278
/// PCRE backtracking anchor charges literal-scan work against the instruction ceiling
#[test]
fn test_regex_pcre_tests_2278() -> Result<(), TestError> {
    let mut long_lit: String = pcre_repeat_str("a", 4096);
    let mut rep_hay: String = pcre_repeat_str("a", 50_000);
    let mut alt_pat: String = "b++".to_owned();
    (alt_pat).push_str(&(long_lit));
    (alt_pat).push_str("(?:c|d)");
    let mut m_alt: PcreMatcher = (compile_pcre(&(alt_pat)))?;
    assert!(
        ((!(m_alt.is_linear) && m_alt.plan.anchor.use_lit)
            && ((m_alt.plan.anchor.lit.bytes).len() == 4096))
    );
    let mut alt_ok: String = pcre_repeat_str("x", 10_000);
    (alt_ok).push_str("b");
    (alt_ok).push_str(&(long_lit));
    (alt_ok).push_str("d");
    assert!((PcreMatcher_try_is_match(&(m_alt), (alt_ok).as_bytes()))?);
    assert!(pcre_span_eq(
        (PcreMatcher_try_find(&(m_alt), (alt_ok).as_bytes()))?,
        10_000,
        14_098
    ));
    assert!(((PcreMatcher_try_count_all(&(m_alt), (alt_ok).as_bytes(), false))? == 1));
    assert!(pcre_hits_match_limit(&(m_alt), (rep_hay).as_bytes()));
    let mut bref_pat: String = "(b+)".to_owned();
    (bref_pat).push_str(&(long_lit));
    (bref_pat).push_str("\\1");
    let mut m_bref: PcreMatcher = (compile_pcre(&(bref_pat)))?;
    assert!(
        ((!(m_bref.is_linear) && m_bref.plan.anchor.use_lit)
            && ((m_bref.plan.anchor.lit.bytes).len() == 4096))
    );
    let mut bref_ok: String = pcre_repeat_str("x", 10_000);
    (bref_ok).push_str("bb");
    (bref_ok).push_str(&(long_lit));
    (bref_ok).push_str("bb");
    assert!((PcreMatcher_try_is_match(&(m_bref), (bref_ok).as_bytes()))?);
    assert!(pcre_span_eq(
        (PcreMatcher_try_find(&(m_bref), (bref_ok).as_bytes()))?,
        10_000,
        14_100
    ));
    assert!(((PcreMatcher_try_count_all(&(m_bref), (bref_ok).as_bytes(), false))? == 1));
    assert!(pcre_hits_match_limit(&(m_bref), (rep_hay).as_bytes()));
    let mut sc: PcreScratch = PcreMatcher_scratch(&(m_bref));
    assert!(pcre_span_eq(
        (PcreMatcher_try_find_at_scratch(&(m_bref), (bref_ok).as_bytes(), 0, &mut (sc)))?,
        10_000,
        14_100
    ));
    sc.total_insns = sc.insn_ceiling;
    sc.budget_hit = false;
    assert!(!(pcre_search_anchor(&(m_bref), (rep_hay).as_bytes(), 0, &mut (sc))));
    assert!(PcreScratch_budget_exceeded(&(sc)));
    assert!(((sc.trail).len() == 0));
    for i in 0..(sc.caps).len() {
        assert!(matches!((sc.caps)[i], None));
    }
    assert!(matches!(
        PcreMatcher_captures_at_scratch(&(m_bref), (rep_hay).as_bytes(), 0, &mut (sc)),
        None
    ));
    assert!(PcreScratch_budget_exceeded(&(sc)));
    assert!(((sc.trail).len() == 0));
    for i in 0..(sc.caps).len() {
        assert!(matches!((sc.caps)[i], None));
    }
    assert!(matches!(
        PcreMatcher_captures_at_scratch(&(m_bref), ("none").as_bytes(), 0, &mut (sc)),
        None
    ));
    assert!(!(PcreScratch_budget_exceeded(&(sc))));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2329
/// PCRE folded pcre_lit_find_budgeted and literal start-scan charge candidate work
#[test]
fn test_regex_pcre_tests_2329() -> Result<(), TestError> {
    let mut raw: Vec<u8> = vec![b'a'; 64];
    let mut lit: PcreLitSpec = pcre_lit_finish(raw.clone(), usize::MAX);
    assert!((lit.any_fold && ((lit.bytes).len() == 64)));
    let mut hit_hay: String = pcre_repeat_str("x", 20);
    (hit_hay).push_str(&(pcre_repeat_str("aA", 32)));
    let mut w_hit: usize = 0;
    assert!(pcre_scan_eq(
        pcre_lit_find_budgeted(&(lit), (hit_hay).as_bytes(), 0, &mut (w_hit), 1000),
        20
    ));
    assert!((w_hit == 84));
    let mut miss_hay: String = pcre_repeat_str("x", 200);
    let mut w_miss: usize = 0;
    assert!(matches!(
        pcre_lit_find_budgeted(&(lit), (miss_hay).as_bytes(), 0, &mut (w_miss), 1000),
        ScanStep::Miss
    ));
    assert!((w_miss == 137));
    let mut w_miss_ob: usize = 0;
    assert!(matches!(
        pcre_lit_find_budgeted(&(lit), (miss_hay).as_bytes(), 0, &mut (w_miss_ob), 100),
        ScanStep::OverBudget
    ));
    assert!((w_miss_ob == 100));
    let mut chunk: String = pcre_repeat_str("aA", 31);
    (chunk).push_str("ax");
    let mut near_hay: String = pcre_repeat_str(&(chunk), 10);
    assert!((near_hay.len() == 640));
    let mut w_near: usize = 0;
    assert!(matches!(
        pcre_lit_find_budgeted(&(lit), (near_hay).as_bytes(), 0, &mut (w_near), 1000),
        ScanStep::OverBudget
    ));
    assert!((w_near == 1000));
    let mut w_near_full: usize = 0;
    assert!(matches!(
        pcre_lit_find_budgeted(
            &(lit),
            (near_hay).as_bytes(),
            0,
            &mut (w_near_full),
            100_000
        ),
        ScanStep::Miss
    ));
    assert!((w_near_full > 640));
    let mut one_raw: Vec<u8> = vec![b'z'; 1];
    let mut one_lit: PcreLitSpec = pcre_lit_finish(one_raw.clone(), 1usize);
    let mut w_one: usize = 0;
    assert!(pcre_scan_eq(
        pcre_lit_find_budgeted(&(one_lit), ("xxZyy").as_bytes(), 0, &mut (w_one), 100),
        2
    ));
    assert!((w_one == 3));
    let mut mid_raw: Vec<u8> = Vec::<u8>::new();
    (mid_raw).push(b'e');
    (mid_raw).push(b'e');
    (mid_raw).push(b'q');
    (mid_raw).push(b'e');
    let mut mid_lit: PcreLitSpec = pcre_lit_finish(mid_raw.clone(), 15usize);
    assert!((mid_lit.any_fold && (mid_lit.o1 > 0)));
    let mut w_mid: usize = 0;
    assert!(pcre_scan_eq(
        pcre_lit_find_budgeted(&(mid_lit), ("xxxEeQe").as_bytes(), 0, &mut (w_mid), 100),
        3
    ));
    assert!(pcre_scan_eq(
        pcre_lit_find_budgeted(&(mid_lit), ("EeQexEeQe").as_bytes(), 1, &mut (w_mid), 100),
        5
    ));
    assert!(matches!(
        pcre_lit_find_budgeted(&(mid_lit), ("xxxeeQ").as_bytes(), 0, &mut (w_mid), 100),
        ScanStep::Miss
    ));
    assert!(matches!(
        pcre_lit_find_budgeted(&(mid_lit), ("xxxeeQx").as_bytes(), 0, &mut (w_mid), 100),
        ScanStep::Miss
    ));
    let mut m_start: PcreMatcher = (compile_pcre("aaaa(?:c|d)"))?;
    assert!((!(m_start.is_linear) && !(m_start.plan.anchor.ok)));
    assert!(matches!(m_start.plan.start_scan, PcreStartScan::Lit { .. }));
    let mut scan_miss: String = pcre_repeat_str("x", 10_000);
    let mut sc: PcreScratch = PcreMatcher_scratch(&(m_start));
    assert!(matches!(
        PcreMatcher_find_at_scratch(&(m_start), (scan_miss).as_bytes(), 0, &mut (sc)),
        None
    ));
    assert!((!(PcreScratch_budget_exceeded(&(sc))) && (sc.total_insns == 9_997)));
    sc.insn_ceiling = 100;
    sc.total_insns = 0;
    sc.budget_hit = false;
    assert!(!(pcre_search_with_budget(&(m_start), (scan_miss).as_bytes(), 0, &mut (sc))));
    assert!(PcreScratch_budget_exceeded(&(sc)));
    assert!(pcre_span_eq(
        PcreMatcher_find_at_scratch(&(m_start), ("xxaaaac").as_bytes(), 0, &mut (sc)),
        2,
        7
    ));
    assert!(!(PcreScratch_budget_exceeded(&(sc))));
    let mut m_lin: PcreMatcher = (compile_pcre_with(
        "aaaa",
        PcreOptions {
            case_insensitive: true,
            need_captures: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!(m_lin.is_linear);
    assert!(matches!(m_lin.plan.start_scan, PcreStartScan::Lit { .. }));
    assert!(pcre_span_eq(
        (PcreMatcher_try_find(&(m_lin), ("xxAaAay").as_bytes()))?,
        2,
        6
    ));
    assert!(matches!(
        (PcreMatcher_try_find(&(m_lin), ("xxaaax").as_bytes()))?,
        None
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2402
/// PCRE literal break scan follows octal-vs-backref rule for nonzero digits
#[test]
fn test_regex_pcre_tests_2402() -> Result<(), TestError> {
    assert!((pcre_literal_nl_at("\\12") == Some(0)));
    assert!((pcre_literal_cr_at("\\15") == Some(0)));
    assert!(matches!(pcre_literal_nl_at("\\123"), None));
    assert!((pcre_literal_nl_at("\\128") == Some(0)));
    assert!(matches!(pcre_literal_nl_at("\\1"), None));
    assert!(matches!(pcre_literal_nl_at("\\80"), None));
    let mut g11: String = pcre_repeat_str("(a)", 11);
    let mut g11_nl: String = (g11).to_owned();
    (g11_nl).push_str("\\12");
    assert!((pcre_literal_nl_at(&(g11_nl)) == Some(33)));
    let mut g12: String = pcre_repeat_str("(a)", 12);
    let mut g12_nl: String = (g12).to_owned();
    (g12_nl).push_str("\\12");
    assert!(matches!(pcre_literal_nl_at(&(g12_nl)), None));
    let mut g14: String = pcre_repeat_str("(a)", 14);
    let mut g14_cr: String = (g14).to_owned();
    (g14_cr).push_str("\\15");
    assert!((pcre_literal_cr_at(&(g14_cr)) == Some(42)));
    let mut g15: String = pcre_repeat_str("(a)", 15);
    let mut g15_cr: String = (g15).to_owned();
    (g15_cr).push_str("\\15");
    assert!(matches!(pcre_literal_cr_at(&(g15_cr)), None));
    assert!(matches!(
        pcre_literal_nl_at("((((((((((((\\12))))))))))))"),
        None
    ));
    let mut nc12: String = pcre_repeat_str("(?:a)", 12);
    (nc12).push_str("\\12");
    assert!((pcre_literal_nl_at(&(nc12)) == Some(60)));
    let mut named12: String = pcre_repeat_str("(a)", 10);
    (named12).push_str("(?<x>a)(?P<y>b)\\12");
    assert!(matches!(pcre_literal_nl_at(&(named12)), None));
    let mut noncap_extra: String = pcre_repeat_str("(a)", 10);
    (noncap_extra).push_str("(?P<y>b)(?P=y)(?<=a)(?<!b)(?=c)(?!d)(?>e)(?#f)\\12");
    assert!(matches!(pcre_literal_nl_at(&(noncap_extra)), Some(_)));
    assert!((pcre_literal_nl_at("(?|(a)(b)(c)(d)(e)(f)|(g)(h)(i)(j)(k)(l))\\12") == Some(41)));
    let mut g12_cls: String = (g12).to_owned();
    (g12_cls).push_str("[\\12]");
    assert!((pcre_literal_nl_at(&(g12_cls)) == Some(37)));
    assert!((pcre_literal_nl_at("[\\Q\\E]((((((((((((]\\12") == Some(19)));
    assert!(PcreMatcher_is_match(
        &((compile_pcre("[\\Q\\E]((((((((((((]\\12"))?),
        ("]\n").as_bytes()
    ));
    assert!((pcre_literal_nl_at("[\\E]((((((((((((]\\12") == Some(17)));
    assert!((pcre_literal_nl_at("[^\\Q\\E]((((((((((((]\\12") == Some(20)));
    assert!(matches!(pcre_literal_nl_at("[^\\Q\\E]\\n]"), None));
    assert!(matches!(pcre_literal_nl_at("[\\Q\\E-a]"), None));
    assert!((pcre_literal_nl_at("[\\Q\\E-a]\\n") == Some(8)));
    assert!(matches!(pcre_literal_nl_at("[\\Q\\E]"), None));
    assert!(matches!(
        pcre_literal_nl_at("[\\Q]\\E]((((((((((((]\\12"),
        None
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2458
/// PCRE UCP punct excludes Latin-1 and higher S symbols to match PCRE2
#[test]
fn test_regex_pcre_tests_2458() -> Result<(), TestError> {
    let mut pm: PcreMatcher = (compile_pcre("^[[:punct:]]$"))?;
    let mut npm: PcreMatcher = (compile_pcre("^[[:^punct:]]$"))?;
    let mut latin1_s: [String; 16] = [
        "¢".to_owned(),
        "£".to_owned(),
        "¤".to_owned(),
        "¥".to_owned(),
        "¦".to_owned(),
        "¨".to_owned(),
        "©".to_owned(),
        "¬".to_owned(),
        "®".to_owned(),
        "¯".to_owned(),
        "°".to_owned(),
        "±".to_owned(),
        "´".to_owned(),
        "¸".to_owned(),
        "×".to_owned(),
        "÷".to_owned(),
    ];
    for ch in (latin1_s).iter().cloned() {
        assert!(!(PcreMatcher_is_match(&(pm), (ch).as_bytes())));
        assert!(PcreMatcher_is_match(&(npm), (ch).as_bytes()));
    }
    let mut asc: [String; 12] = [
        "$".to_owned(),
        "+".to_owned(),
        "<".to_owned(),
        "=".to_owned(),
        ">".to_owned(),
        "^".to_owned(),
        "`".to_owned(),
        "|".to_owned(),
        "~".to_owned(),
        "!".to_owned(),
        ".".to_owned(),
        "_".to_owned(),
    ];
    for ch in (asc).iter().cloned() {
        assert!(PcreMatcher_is_match(&(pm), (ch).as_bytes()));
    }
    let mut uni_p: [String; 6] = [
        "—".to_owned(),
        "¡".to_owned(),
        "§".to_owned(),
        "«".to_owned(),
        "»".to_owned(),
        "¿".to_owned(),
    ];
    for ch in (uni_p).iter().cloned() {
        assert!(PcreMatcher_is_match(&(pm), (ch).as_bytes()));
    }
    let mut excluded: [String; 11] = [
        "€".to_owned(),
        "∞".to_owned(),
        "™".to_owned(),
        "²".to_owned(),
        "¼".to_owned(),
        "ª".to_owned(),
        "é".to_owned(),
        "a".to_owned(),
        "0".to_owned(),
        "\u{00a0}".to_owned(),
        "\u{00ad}".to_owned(),
    ];
    for ch in (excluded).iter().cloned() {
        assert!(!(PcreMatcher_is_match(&(pm), (ch).as_bytes())));
        assert!(PcreMatcher_is_match(&(npm), (ch).as_bytes()));
    }
    let mut raw_p: PcreMatcher = (compile_pcre("^(?-u)[[:punct:]]$"))?;
    assert!(
        (PcreMatcher_is_match(&(raw_p), ("$").as_bytes())
            && PcreMatcher_is_match(&(raw_p), ("!").as_bytes()))
    );
    assert!(
        (!(PcreMatcher_is_match(&(raw_p), b"\xa2"))
            && !(PcreMatcher_is_match(&(raw_p), ("¢").as_bytes())))
    );
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2484
/// PcreMatcher captures_at scratch and try variants report budget exhaustion
#[test]
fn test_regex_pcre_tests_2484() -> Result<(), TestError> {
    let mut bt: PcreMatcher = (compile_pcre("^(a+)(?:(?=\\1)a)+z"))?;
    let mut bt_hay: String = pcre_repeat_str("a", 4000);
    assert!(matches!(
        PcreMatcher_captures_at(&(bt), (bt_hay).as_bytes(), 0),
        None
    ));
    let mut bt_hit: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_captures_at(&(bt), (bt_hay).as_bytes(), 0))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            bt_hit = true;
        }
    };
    assert!(bt_hit);
    let mut sc: PcreScratch = PcreMatcher_scratch(&(bt));
    assert!(
        (if let None = (PcreMatcher_captures_at_scratch(&(bt), (bt_hay).as_bytes(), 0, &mut (sc)))
            && PcreScratch_budget_exceeded(&(sc))
        {
            true
        } else {
            false
        })
    );
    let mut bt_sc_hit: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ =
                (PcreMatcher_try_captures_at_scratch(&(bt), (bt_hay).as_bytes(), 0, &mut (sc)))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            bt_sc_hit = true;
        }
    };
    assert!(bt_sc_hit);
    assert!(
        (if let None = (PcreMatcher_captures_at_scratch(&(bt), ("a").as_bytes(), 9, &mut (sc)))
            && !(PcreScratch_budget_exceeded(&(sc)))
        {
            true
        } else {
            false
        })
    );
    let mut lin_ob: PcreMatcher = (compile_pcre("\\w+!$"))?;
    assert!(lin_ob.is_linear);
    let mut lin_hay: String = pcre_repeat_str("a", 200_000);
    (lin_hay).push_str("!x");
    let mut lin_hit: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_captures_at(&(lin_ob), (lin_hay).as_bytes(), 0))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            lin_hit = true;
        }
    };
    assert!(lin_hit);
    assert!(
        (if let None =
            (PcreMatcher_captures_at_scratch(&(lin_ob), (lin_hay).as_bytes(), 0, &mut (sc)))
            && PcreScratch_budget_exceeded(&(sc))
        {
            true
        } else {
            false
        })
    );
    let mut lin_sc_hit: bool = false;
    match (|| -> Result<_, MatchLimitExceeded> {
        Ok({
            let _ = (PcreMatcher_try_captures_at_scratch(
                &(lin_ob),
                (lin_hay).as_bytes(),
                0,
                &mut (sc),
            ))?;
        })
    })() {
        Ok(value) => value,
        Err(MatchLimitExceeded {}) => {
            lin_sc_hit = true;
        }
    };
    assert!(lin_sc_hit);
    let mut lin_nc: PcreMatcher = (compile_pcre_with(
        "(foo)",
        PcreOptions {
            need_captures: false,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            crlf: false,
        },
    ))?;
    assert!(lin_nc.is_linear);
    let mut sc2: PcreScratch = PcreMatcher_scratch(&(lin_nc));
    let Some(c0) =
        ((PcreMatcher_try_captures_at_scratch(&(lin_nc), ("xxfooyy").as_bytes(), 0, &mut (sc2)))?)
    else {
        assert!(false);
        return Ok(());
    };
    assert!(((((c0).len() == 2) && pcre_span_eq((c0)[0], 2, 5)) && (matches!((c0)[1], None))));
    let mut cap_m: PcreMatcher = (compile_pcre("([a-z]+)=([0-9]+)"))?;
    let Some(c1) =
        ((PcreMatcher_try_captures_at_scratch(&(cap_m), ("k=12 m=34").as_bytes(), 0, &mut (sc2)))?)
    else {
        assert!(false);
        return Ok(());
    };
    assert!(
        (((((c1).len() == 3) && pcre_span_eq((c1)[0], 0, 4)) && pcre_span_eq((c1)[1], 0, 1))
            && pcre_span_eq((c1)[2], 2, 4))
    );
    let Some(c2) =
        (PcreMatcher_captures_at_scratch(&(cap_m), ("k=12 m=34").as_bytes(), 4, &mut (sc2)))
    else {
        assert!(false);
        return Ok(());
    };
    assert!(
        ((((((c2).len() == 3) && pcre_span_eq((c2)[0], 5, 9)) && pcre_span_eq((c2)[1], 5, 6))
            && pcre_span_eq((c2)[2], 7, 9))
            && !(PcreScratch_budget_exceeded(&(sc2))))
    );
    assert!(matches!(
        (PcreMatcher_try_captures_at_scratch(&(cap_m), ("none").as_bytes(), 0, &mut (sc2)))?,
        None
    ));
    Ok(())
}

// pkg/regex/regex_pcre_tests.blood:2525
/// PCRE CRLF end-of-text anchors do not split a trailing CRLF pair
#[test]
fn test_regex_pcre_tests_2525() -> Result<(), TestError> {
    let mut d_crlf: PcreMatcher = (compile_pcre_with(
        "\\r$",
        PcreOptions {
            crlf: true,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            need_captures: true,
        },
    ))?;
    let mut z_crlf: PcreMatcher = (compile_pcre_with(
        "\\r\\Z",
        PcreOptions {
            crlf: true,
            case_insensitive: false,
            multi_line: false,
            dot_all: false,
            need_captures: true,
        },
    ))?;
    assert!(
        (!(PcreMatcher_is_match(&(d_crlf), ("foo\r\n").as_bytes()))
            && !(PcreMatcher_is_match(&(z_crlf), ("foo\r\n").as_bytes())))
    );
    assert!(
        (!(PcreMatcher_is_match(&(d_crlf), ("\r\n").as_bytes()))
            && !(PcreMatcher_is_match(&(z_crlf), ("\r\n").as_bytes())))
    );
    assert!(pcre_span_eq(
        PcreMatcher_find(&(d_crlf), ("foo\r\r\n").as_bytes()),
        3,
        4
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&(z_crlf), ("foo\r\r\n").as_bytes()),
        3,
        4
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(
            &((compile_pcre_with(
                "foo$",
                PcreOptions {
                    crlf: true,
                    case_insensitive: false,
                    multi_line: false,
                    dot_all: false,
                    need_captures: true
                }
            ))?),
            ("foo\r\n").as_bytes()
        ),
        0,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(
            &((compile_pcre_with(
                "foo$",
                PcreOptions {
                    crlf: true,
                    case_insensitive: false,
                    multi_line: false,
                    dot_all: false,
                    need_captures: true
                }
            ))?),
            ("foo\r").as_bytes()
        ),
        0,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(
            &((compile_pcre_with(
                "foo$",
                PcreOptions {
                    crlf: true,
                    case_insensitive: false,
                    multi_line: false,
                    dot_all: false,
                    need_captures: true
                }
            ))?),
            ("foo\n").as_bytes()
        ),
        0,
        3
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(
            &((compile_pcre_with(
                "^$",
                PcreOptions {
                    crlf: true,
                    case_insensitive: false,
                    multi_line: false,
                    dot_all: false,
                    need_captures: true
                }
            ))?),
            ("\n").as_bytes()
        ),
        0,
        0
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(
            &((compile_pcre_with(
                "\\r\\n$",
                PcreOptions {
                    crlf: true,
                    case_insensitive: false,
                    multi_line: false,
                    dot_all: false,
                    need_captures: true
                }
            ))?),
            ("foo\r\n").as_bytes()
        ),
        3,
        5
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("\\r$"))?), ("foo\r\n").as_bytes()),
        3,
        4
    ));
    assert!(pcre_span_eq(
        PcreMatcher_find(&((compile_pcre("\\r\\Z"))?), ("foo\r\n").as_bytes()),
        3,
        4
    ));
    Ok(())
}
