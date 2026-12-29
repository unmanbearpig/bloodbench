// Ported from pkg/regex/regex_offset_sink_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/regex_offset_sink_tests.blood:5
pub fn os_span_eq(mut got: Option<Span>, mut lo: usize, mut hi: usize) -> bool {
    (if let Some(Span { lo: a, hi: b }) = (got)
        && (a == lo)
        && (b == hi)
    {
        true
    } else {
        false
    })
}

// pkg/regex/regex_offset_sink_tests.blood:9
pub fn os_spans_eq(mut a: &Vec<Span>, mut b: &Vec<Span>) -> bool {
    if ((*a).len() != (*b).len()) {
        return false;
    };
    for i in 0..(*a).len() {
        let mut x: Span = (*a)[i];
        let mut y: Span = (*b)[i];
        if ((x.lo != y.lo) || (x.hi != y.hi)) {
            return false;
        };
    }
    true
}

// pkg/regex/regex_offset_sink_tests.blood:19
pub fn os_assert_is_match_parity(mut m: &Matcher, mut hay: &[u8]) -> () {
    let mut from: usize = 0usize;
    while (from <= (hay.len() + 2usize)) {
        let mut found: Option<Span> = Matcher_find_bytes_at(&(*m), hay, from);
        assert!((Matcher_is_match_bytes_at(&(*m), hay, from) == (matches!(found, Some(_)))));
        from = (from + 1usize);
    }
}

// pkg/regex/regex_offset_sink_tests.blood:28
/// find_bytes_at and is_match_bytes_at preserve start/end anchors across offsets
#[test]
fn test_regex_offset_sink_tests_28() -> Result<(), TestError> {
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
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_hat), ("foofoo").as_bytes(), 0),
        0,
        3
    ));
    assert!(Matcher_is_match_bytes_at(
        &(m_hat),
        ("foofoo").as_bytes(),
        0
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_hat), ("foofoo").as_bytes(), 1),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_hat), ("foofoo").as_bytes(), 3),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_hat), ("foofoo").as_bytes(), 6),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_hat), ("foofoo").as_bytes(), 7),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_hat), ("xfoo").as_bytes(), 1),
        None
    ));
    os_assert_is_match_parity(&(m_hat), ("foofoo").as_bytes());
    let mut m_bare_hat: Matcher = (Matcher_compile(
        "^",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_bare_hat), ("").as_bytes(), 0),
        0,
        0
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_bare_hat), ("").as_bytes(), 1),
        None
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_bare_hat), ("abc").as_bytes(), 0),
        0,
        0
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_bare_hat), ("abc").as_bytes(), 1),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_bare_hat), ("abc").as_bytes(), 3),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_bare_hat), ("abc").as_bytes(), 4),
        None
    ));
    os_assert_is_match_parity(&(m_bare_hat), ("abc").as_bytes());
    let mut m_dollar: Matcher = (Matcher_compile(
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
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_dollar), ("foo foo").as_bytes(), 0),
        4,
        7
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_dollar), ("foo foo").as_bytes(), 1),
        4,
        7
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_dollar), ("foo foo").as_bytes(), 4),
        4,
        7
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_dollar), ("foo foo").as_bytes(), 5),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_dollar), ("foo foo").as_bytes(), 7),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_dollar), ("foo foo").as_bytes(), 8),
        None
    ));
    os_assert_is_match_parity(&(m_dollar), ("foo foo").as_bytes());
    let mut m_bare_dollar: Matcher = (Matcher_compile(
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
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_bare_dollar), ("").as_bytes(), 0),
        0,
        0
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_bare_dollar), ("").as_bytes(), 1),
        None
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_bare_dollar), ("abc").as_bytes(), 0),
        3,
        3
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_bare_dollar), ("abc").as_bytes(), 2),
        3,
        3
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_bare_dollar), ("abc").as_bytes(), 3),
        3,
        3
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_bare_dollar), ("abc").as_bytes(), 4),
        None
    ));
    os_assert_is_match_parity(&(m_bare_dollar), ("abc").as_bytes());
    let mut m_mix: Matcher = (Matcher_compile(
        "^foo|bar",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_mix), ("foo foo bar").as_bytes(), 0),
        0,
        3
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_mix), ("foo foo bar").as_bytes(), 1),
        8,
        11
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_mix), ("foo foo bar").as_bytes(), 4),
        8,
        11
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_mix), ("foo foo bar").as_bytes(), 9),
        None
    ));
    os_assert_is_match_parity(&(m_mix), ("foo foo bar").as_bytes());
    let mut m_ml: Matcher = (Matcher_compile(
        "(?m)^foo",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_ml), ("foo\nfoo").as_bytes(), 0),
        0,
        3
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_ml), ("foo\nfoo").as_bytes(), 1),
        4,
        7
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_ml), ("foo\nfoo").as_bytes(), 4),
        4,
        7
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_ml), ("foo\nfoo").as_bytes(), 5),
        None
    ));
    os_assert_is_match_parity(&(m_ml), ("foo\nfoo").as_bytes());
    Ok(())
}

// pkg/regex/regex_offset_sink_tests.blood:81
/// find_bytes_at preserves word-boundary context before nonzero offsets
#[test]
fn test_regex_offset_sink_tests_81() -> Result<(), TestError> {
    let mut m_wb_foo: Matcher = (Matcher_compile(
        "\\bfoo",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_wb_foo), ("xfoo foo").as_bytes(), 0),
        5,
        8
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_wb_foo), ("xfoo foo").as_bytes(), 1),
        5,
        8
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_wb_foo), ("xfoo foo").as_bytes(), 5),
        5,
        8
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_wb_foo), ("xfoo foo").as_bytes(), 6),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_wb_foo), ("xfoo").as_bytes(), 1),
        None
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_wb_foo), ("foobar foo").as_bytes(), 0),
        0,
        3
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_wb_foo), ("foobar foo").as_bytes(), 3),
        7,
        10
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_wb_foo), ("foobar foo").as_bytes(), 7),
        7,
        10
    ));
    os_assert_is_match_parity(&(m_wb_foo), ("xfoo foo").as_bytes());
    let mut m_wb_end: Matcher = (Matcher_compile(
        "foo\\b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_wb_end), ("foobar foo").as_bytes(), 0),
        7,
        10
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_wb_end), ("foobar foo").as_bytes(), 3),
        7,
        10
    ));
    os_assert_is_match_parity(&(m_wb_end), ("foobar foo").as_bytes());
    let mut m_wb: Matcher = (Matcher_compile(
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
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_wb), ("foo").as_bytes(), 0),
        0,
        0
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_wb), ("foo").as_bytes(), 1),
        3,
        3
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_wb), ("foo").as_bytes(), 3),
        3,
        3
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_wb), ("foo").as_bytes(), 4),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_wb), ("foo ").as_bytes(), 4),
        None
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_wb), ("").as_bytes(), 0),
        None
    ));
    os_assert_is_match_parity(&(m_wb), ("foo").as_bytes());
    let mut m_nwb_foo: Matcher = (Matcher_compile(
        "\\Bfoo",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_nwb_foo), ("afoo foo bfoo").as_bytes(), 0),
        1,
        4
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_nwb_foo), ("afoo foo bfoo").as_bytes(), 1),
        1,
        4
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_nwb_foo), ("afoo foo bfoo").as_bytes(), 2),
        10,
        13
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_nwb_foo), ("afoo foo bfoo").as_bytes(), 5),
        10,
        13
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_nwb_foo), ("afoo foo bfoo").as_bytes(), 10),
        10,
        13
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_nwb_foo), ("afoo foo bfoo").as_bytes(), 11),
        None
    ));
    os_assert_is_match_parity(&(m_nwb_foo), ("afoo foo bfoo").as_bytes());
    let mut m_nwb: Matcher = (Matcher_compile(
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
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_nwb), ("foo").as_bytes(), 0),
        1,
        1
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_nwb), ("foo").as_bytes(), 1),
        1,
        1
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_nwb), ("foo").as_bytes(), 2),
        2,
        2
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_nwb), ("foo").as_bytes(), 3),
        None
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_nwb), ("café").as_bytes(), 1),
        1,
        1
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_nwb), ("café").as_bytes(), 3),
        3,
        3
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_nwb), ("café").as_bytes(), 5),
        None
    ));
    os_assert_is_match_parity(&(m_nwb), ("café").as_bytes());
    let mut m_raw: Matcher = (Matcher_from_parsed(
        &((parse_runtime("(?s-u)\\bfoo"))?),
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_raw), b"\xfffoo xfoo foo", 0),
        1,
        4
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_raw), b"\xfffoo xfoo foo", 1),
        1,
        4
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_raw), b"\xfffoo xfoo foo", 4),
        10,
        13
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_raw), b"\xfffoo xfoo foo", 6),
        10,
        13
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_raw), b"\xfffoo xfoo foo", 14),
        None
    ));
    os_assert_is_match_parity(&(m_raw), b"\xfffoo xfoo foo");
    Ok(())
}

// pkg/regex/regex_offset_sink_tests.blood:136
/// find_bytes_at handles empty matches, multi-byte UTF-8, and all fast-path dispatchers
#[test]
fn test_regex_offset_sink_tests_136() -> Result<(), TestError> {
    let mut m_empty: Matcher = (Matcher_compile(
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
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_empty), ("ab").as_bytes(), 0),
        0,
        0
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_empty), ("ab").as_bytes(), 1),
        1,
        1
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_empty), ("ab").as_bytes(), 2),
        2,
        2
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_empty), ("ab").as_bytes(), 3),
        None
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_empty), ("é漢😀").as_bytes(), 1),
        2,
        2
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_empty), ("é漢😀").as_bytes(), 3),
        5,
        5
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_empty), ("é漢😀").as_bytes(), 6),
        9,
        9
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_empty), ("é漢😀").as_bytes(), 9),
        9,
        9
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_empty), ("é漢😀").as_bytes(), 10),
        None
    ));
    let mut m_astar: Matcher = (Matcher_compile(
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
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_astar), ("baa").as_bytes(), 1),
        1,
        3
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_astar), ("baa").as_bytes(), 3),
        3,
        3
    ));
    assert!(matches!(
        Matcher_find_bytes_at(&(m_astar), ("baa").as_bytes(), 4),
        None
    ));
    let mut m_word: Matcher = (Matcher_compile(
        "\\b\\w+\\b",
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
        Matcher_find_bytes_at(&(m_word), ("ſervice").as_bytes(), 1),
        None
    ));
    assert!(!(Matcher_is_match_bytes_at(&(m_word), ("ſervice").as_bytes(), 1)));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_word), ("ſervice ok").as_bytes(), 1),
        9,
        11
    ));
    assert!(os_span_eq(
        Matcher_find_bytes_at(&(m_word), ("😀abc").as_bytes(), 2),
        4,
        7
    ));
    os_assert_is_match_parity(
        &((Matcher_compile(
            "needle",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?),
        ("xxneedleyy").as_bytes(),
    );
    os_assert_is_match_parity(
        &((Matcher_compile(
            "(?i)needle",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?),
        ("xxNeEdLeyy").as_bytes(),
    );
    os_assert_is_match_parity(
        &((Matcher_compile(
            "a[0-9]+b",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?),
        ("zz a12b qq a3b").as_bytes(),
    );
    os_assert_is_match_parity(
        &((Matcher_compile(
            "alpha|beta|gamma",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?),
        ("xx beta yy gamma").as_bytes(),
    );
    os_assert_is_match_parity(
        &((Matcher_compile(
            "a{20}",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?),
        ("xxaaaaaaaaaaaaaaaaaaaayy").as_bytes(),
    );
    os_assert_is_match_parity(
        &((Matcher_compile(
            "a+?",
            CompileOptions {
                unicode: true,
                ucp: false,
                word: false,
                budget: BudgetMode::ConstBounded,
                longest: false,
                dialect: Dialect::Default,
            },
        ))?),
        ("bbaabb").as_bytes(),
    );
    Ok(())
}

// pkg/regex/regex_offset_sink_tests.blood:170
pub fn os_warm_find_all_into(mut m: &Matcher, mut hay: &[u8], mut out: &mut Vec<Span>) -> usize {
    (*out).clear();
    Matcher_find_all_bytes_into(&(*m), hay, &mut (*out));
    (*out).len()
}

// pkg/regex/regex_offset_sink_tests.blood:177
pub fn os_warm_find_all_into_scratch(
    mut m: &Matcher,
    mut hay: &[u8],
    mut sc: &mut Scratch,
    mut out: &mut Vec<Span>,
) -> usize {
    (*out).clear();
    Matcher_find_all_bytes_into_scratch(&(*m), hay, &mut (*sc), &mut (*out));
    (*out).len()
}

// pkg/regex/regex_offset_sink_tests.blood:184
pub fn os_warm_find_at_scratch(
    mut m: &Matcher,
    mut hay: &[u8],
    mut from: usize,
    mut sc: &mut Scratch,
) -> bool {
    matches!(
        Matcher_find_bytes_at_scratch(&(*m), hay, from, &mut (*sc)),
        Some(_)
    )
}

// pkg/regex/regex_offset_sink_tests.blood:188
/// find_all_bytes_into matches find_all_bytes, appends, and allocates zero on warm reuse
#[test]
fn test_regex_offset_sink_tests_188() -> Result<(), TestError> {
    let mut pats: [String; 8] = [
        "foo".to_owned(),
        "(?i)foo".to_owned(),
        "[a-z]+[0-9]+".to_owned(),
        "\\bfoo\\b".to_owned(),
        "alpha|beta|gamma".to_owned(),
        "(?m)^foo".to_owned(),
        "a*?".to_owned(),
        "".to_owned(),
    ];
    let mut hays: [String; 4] = [
        "".to_owned(),
        "foo xfoo foo bar1 baz22".to_owned(),
        "foo\nbar\nfoo".to_owned(),
        "alpha é beta".to_owned(),
    ];
    let mut sink: Vec<Span> = Vec::<Span>::new();
    let mut sc: Scratch = Scratch_new();
    for pi in 0..8usize {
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
        for hi in 0..4usize {
            let mut want: Vec<Span> = find_all_bytes(&(m), ((hays)[hi]).as_bytes());
            (sink).clear();
            Matcher_find_all_bytes_into(&(m), ((hays)[hi]).as_bytes(), &mut (sink));
            assert!(os_spans_eq(&(sink), &(want)));
            (sink).clear();
            Matcher_find_all_bytes_into_scratch(
                &(m),
                ((hays)[hi]).as_bytes(),
                &mut (sc),
                &mut (sink),
            );
            assert!(os_spans_eq(&(sink), &(want)));
        }
    }
    let mut m_lit: Matcher = (Matcher_compile(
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
    let mut acc: Vec<Span> = Vec::<Span>::new();
    Matcher_find_all_bytes_into(&(m_lit), ("abab").as_bytes(), &mut (acc));
    Matcher_find_all_bytes_into(&(m_lit), ("xab").as_bytes(), &mut (acc));
    assert!(((((acc).len() == 3usize) && (((acc)[2]).lo == 1usize)) && (((acc)[2]).hi == 3usize)));
    let mut m_dfa: Matcher = (Matcher_compile(
        "[a-z]+[0-9]+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut m_wb: Matcher = (Matcher_compile(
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
    let mut warm: Vec<Span> = Vec::<Span>::new();
    let mut line: String = "a1 b22 c333 d4444 e55555".to_owned();
    Matcher_find_all_bytes_into(&(m_dfa), (line).as_bytes(), &mut (warm));
    assert!(((warm).len() == 5usize));
    assert!((os_warm_find_all_into(&(m_dfa), ("x9 y88 z777").as_bytes(), &mut (warm)) == 3usize));
    assert!(
        (os_warm_find_all_into(&(m_dfa), ("no matches here").as_bytes(), &mut (warm)) == 0usize)
    );
    assert!((os_warm_find_all_into(&(m_wb), ("foo xfoo foo").as_bytes(), &mut (warm)) == 2usize));
    assert!((os_warm_find_all_into(&(m_lit), ("ab ab ab").as_bytes(), &mut (warm)) == 3usize));
    let mut m_ml: Matcher = (Matcher_compile(
        "(?m)^foo",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut sc_ml: Scratch = Matcher_scratch(&(m_ml));
    Matcher_find_all_bytes_into_scratch(
        &(m_ml),
        ("foo\nfoo\nfoo").as_bytes(),
        &mut (sc_ml),
        &mut (warm),
    );
    assert!(
        (os_warm_find_all_into_scratch(
            &(m_ml),
            ("foo\nbar\nfoo").as_bytes(),
            &mut (sc_ml),
            &mut (warm)
        ) == 2usize)
    );
    assert!(os_warm_find_at_scratch(
        &(m_ml),
        ("foo\nbar\nfoo").as_bytes(),
        1,
        &mut (sc_ml)
    ));
    assert!(!(os_warm_find_at_scratch(&(m_ml), ("foo\nbar\nfoo").as_bytes(), 9, &mut (sc_ml))));
    let mut m_lazy: Matcher = (Matcher_compile(
        "a+?",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut sc_lazy: Scratch = Matcher_scratch(&(m_lazy));
    Matcher_find_all_bytes_into_scratch(
        &(m_lazy),
        ("aaaa").as_bytes(),
        &mut (sc_lazy),
        &mut (warm),
    );
    assert!(
        (os_warm_find_all_into_scratch(
            &(m_lazy),
            ("baab").as_bytes(),
            &mut (sc_lazy),
            &mut (warm)
        ) == 2usize)
    );
    let mut m_nwb: Matcher = (Matcher_compile(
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
    let mut sc_nwb: Scratch = Matcher_scratch(&(m_nwb));
    Matcher_find_all_bytes_into_scratch(&(m_nwb), ("café").as_bytes(), &mut (sc_nwb), &mut (warm));
    assert!(
        (os_warm_find_all_into_scratch(&(m_nwb), ("café").as_bytes(), &mut (sc_nwb), &mut (warm))
            == 3usize)
    );
    Ok(())
}
