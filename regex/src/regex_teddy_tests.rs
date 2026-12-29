// Ported from pkg/regex/regex_teddy_tests.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/regex_teddy_tests.blood:6
pub fn oracle_eq_bytes(mut hay: &[u8], mut at: usize, mut needle: &[u8], mut fold: bool) -> bool {
    if ((at > hay.len()) || ((hay.len() - at) < needle.len())) {
        return false;
    };
    for k in 0..needle.len() {
        let mut a: u8 = if fold {
            std_text_ascii_lower((hay)[(at + k)])
        } else {
            (hay)[(at + k)]
        };
        let mut b: u8 = if fold {
            std_text_ascii_lower((needle)[k])
        } else {
            (needle)[k]
        };
        if (a != b) {
            return false;
        };
    }
    true
}

// pkg/regex/regex_teddy_tests.blood:16
pub fn oracle_find_strs(
    mut needles: &[String],
    mut hay: &[u8],
    mut from: usize,
    mut fold: bool,
    mut longest: bool,
) -> Option<MultiMatch> {
    if (from >= hay.len()) {
        return None;
    };
    for at in from..hay.len() {
        if !(longest) {
            for pi in 0..needles.len() {
                let mut nb: &[u8] = ((needles)[pi]).as_bytes();
                if (nb.len() > 0) && oracle_eq_bytes(hay, at, nb, fold) {
                    return Some(MultiMatch {
                        pattern: pi,
                        lo: at,
                        hi: (at + nb.len()),
                    });
                };
            }
        } else {
            let mut found: bool = false;
            let mut best_p: usize = 0;
            let mut best_len: usize = 0;
            for pi in 0..needles.len() {
                let mut nb: &[u8] = ((needles)[pi]).as_bytes();
                if (nb.len() > 0)
                    && (!(found) || (nb.len() > best_len))
                    && oracle_eq_bytes(hay, at, nb, fold)
                {
                    found = true;
                    best_p = pi;
                    best_len = nb.len();
                };
            }
            if found {
                return Some(MultiMatch {
                    pattern: best_p,
                    lo: at,
                    hi: (at + best_len),
                });
            };
        };
    }
    None
}

// pkg/regex/regex_teddy_tests.blood:46
pub fn same_mm(mut a: Option<MultiMatch>, mut b: Option<MultiMatch>) -> bool {
    match a {
        None => {
            matches!(b, None)
        }
        Some(x) => match b {
            None => false,
            Some(y) => (((x.pattern == y.pattern) && (x.lo == y.lo)) && (x.hi == y.hi)),
        },
    }
}

// pkg/regex/regex_teddy_tests.blood:56
pub fn same_spans(mut a: &Vec<Span>, mut b: &Vec<Span>) -> bool {
    if ((*a).len() != (*b).len()) {
        return false;
    };
    for i in 0..(*a).len() {
        let mut sa: Span = (*a)[i];
        let mut sb: Span = (*b)[i];
        if ((sa.lo != sb.lo) || (sa.hi != sb.hi)) {
            return false;
        };
    }
    true
}

// pkg/regex/regex_teddy_tests.blood:66
pub fn td_fuzz_check(
    mut ms: &[Matcher],
    mut pats_len: usize,
    mut dv: &[u8],
    mut mid: usize,
    mut t: &mut std_Tape,
) -> bool {
    let mut ok: bool = true;
    for pi in 0..pats_len {
        let mut ma: Vec<Span> = find_all_bytes(&((ms)[pi]), dv);
        let mut pa: Vec<Span> = pike_find_all_bytes(&((ms)[pi]), dv);
        let mut matched: bool = is_match_bytes(&((ms)[pi]), dv);
        if ((matched != ((ma).len() > 0)) || (matched != ((pa).len() > 0))) {
            (*t).show("pi".to_owned(), pi);
            ok = false;
        };
        if ((ma).len() > 0) && ((pa).len() > 0) && (((ma)[0]).lo != ((pa)[0]).lo) {
            (*t).show("pi".to_owned(), pi);
            (*t).show("ma_lo".to_owned(), ((ma)[0]).lo);
            (*t).show("pa_lo".to_owned(), ((pa)[0]).lo);
            ok = false;
        };
        if (pi != 2) && !(same_spans(&(ma), &(pa))) {
            (*t).show("pi".to_owned(), pi);
            (*t).show("ma_len".to_owned(), (ma).len());
            (*t).show("pa_len".to_owned(), (pa).len());
            ok = false;
        };
        let mut f_at: Option<Span> = search(&((ms)[pi]), dv, mid);
        let mut p_at: Option<Span> = {
            let mut w: PikeWork = pike_work_for(&(((ms)[pi]).prog));
            pike_find_first_bytes(
                &(((ms)[pi]).prog),
                &(((ms)[pi]).alphabet),
                &mut (w),
                dv,
                mid,
            )
        };
        match f_at {
            None => {
                if let Some(sp) = (p_at) {
                    (*t).show("pi".to_owned(), pi);
                    (*t).show("p_at_lo".to_owned(), sp.lo);
                    ok = false;
                };
            }
            Some(sf) => match p_at {
                None => {
                    (*t).show("pi".to_owned(), pi);
                    (*t).show("f_at_lo".to_owned(), sf.lo);
                    ok = false;
                }
                Some(sp) => {
                    if ((sf.lo != sp.lo) || ((pi != 2) && (sf.hi != sp.hi))) {
                        (*t).show("pi".to_owned(), pi);
                        (*t).show("f_at_lo".to_owned(), sf.lo);
                        (*t).show("p_at_lo".to_owned(), sp.lo);
                        ok = false;
                    };
                }
            },
        };
    }
    ok
}

// pkg/regex/regex_teddy_tests.blood:121
pub fn must_teddy(mut o: Option<Teddy>) -> Teddy {
    match o.clone() {
        Some(t) => t.clone(),
        None => {
            assert!(false);
            Teddy {
                tbl: TeddyTables {
                    c0: 0,
                    c1: 0,
                    c2: 0,
                    c3: 0,
                    two_byte: false,
                    has_c2: false,
                    inline_c2: false,
                    has_c3: false,
                    lo0a: [0u8; 32],
                    hi0a: [0u8; 32],
                    lo1a: [0u8; 32],
                    hi1a: [0u8; 32],
                    lo2a: [0u8; 32],
                    hi2a: [0u8; 32],
                    lo0b: [0u8; 32],
                    hi0b: [0u8; 32],
                    lo1b: [0u8; 32],
                    hi1b: [0u8; 32],
                    lo2b: [0u8; 32],
                    hi2b: [0u8; 32],
                    lo3a: [0u8; 32],
                    hi3a: [0u8; 32],
                    lo3b: [0u8; 32],
                    hi3b: [0u8; 32],
                },
                fat: false,
                fold: false,
                count: 0,
                min_len: 1,
                blob: Vec::<u8>::new(),
                off: Vec::<u32>::new(),
                len: Vec::<u32>::new(),
                first_off: [0u32; 257],
                first_idx: Vec::<u32>::new(),
                first_mask: [0u8; 256],
            }
        }
    }
}

// pkg/regex/regex_teddy_tests.blood:143
pub fn must_mm(mut o: Option<MultiMatch>) -> MultiMatch {
    match o {
        Some(m) => m,
        None => {
            assert!(false);
            MultiMatch {
                pattern: 0,
                lo: 0,
                hi: 0,
            }
        }
    }
}

// pkg/regex/regex_teddy_tests.blood:150
pub fn must_span(mut o: Option<Span>) -> Span {
    match o {
        Some(s) => s,
        None => {
            assert!(false);
            Span { lo: 0, hi: 0 }
        }
    }
}

// pkg/regex/regex_teddy_tests.blood:157
pub fn must_cap(mut o: Option<Captures>) -> Captures {
    match o.clone() {
        Some(c) => c.clone(),
        None => {
            assert!(false);
            Captures_span(0, 0)
        }
    }
}

// pkg/regex/regex_teddy_tests.blood:164
pub fn make_n_needles(mut n: usize, mut prefix: &str, mut suffix: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::<String>::new();
    let mut hex: String = "0123456789abcdef".to_owned();
    for i in 0..n {
        let mut s: String = "".to_owned();
        (s).push_str(&(prefix));
        (s).push_str(&(std_text_from_scalar(((hex).as_bytes()[((i >> 4) & 15)] as u32))));
        (s).push_str(&(std_text_from_scalar(((hex).as_bytes()[(i & 15)] as u32))));
        (s).push_str(&(suffix));
        (out).push(s.to_owned());
    }
    out.clone()
}

// pkg/regex/regex_teddy_tests.blood:177
pub fn join_alt(mut needles: &[String]) -> String {
    let mut out: String = "".to_owned();
    for i in 0..needles.len() {
        if (i > 0) {
            (out).push_str("|");
        };
        (out).push_str(&((needles)[i]));
    }
    out.to_owned()
}

// pkg/regex/regex_teddy_tests.blood:186
/// teddy: constructor bounds (0, 1, 2..64, 65, empty) and Slim vs Fat selection
#[test]
fn test_regex_teddy_tests_186() -> Result<(), TestError> {
    let mut empty_list: &[String] = &([]);
    assert!(matches!(Teddy_from_strs(&(empty_list), false), None));
    assert!(matches!(
        Teddy_from_strs(&(["only_one".to_owned()]), false),
        None
    ));
    assert!(matches!(
        Teddy_from_strs(&(["foo".to_owned(), "".to_owned()]), false),
        None
    ));
    assert!(matches!(
        Teddy_from_strs(&(["".to_owned(), "bar".to_owned()]), false),
        None
    ));
    let mut td2: Teddy = must_teddy(Teddy_from_strs(
        &(["aa".to_owned(), "bb".to_owned()]),
        false,
    ));
    assert!(
        ((((Teddy_len(&(td2)) == 2) && (Teddy_min_len(&(td2)) == 2)) && !(Teddy_is_fat(&(td2))))
            && !(Teddy_is_folded(&(td2))))
    );
    let mut ml: Teddy = must_teddy(Teddy_from_strs(
        &(["error".to_owned(), "warning".to_owned(), "fatal".to_owned()]),
        true,
    ));
    assert!(
        ((((Teddy_len(&(ml)) == 3) && (Teddy_min_len(&(ml)) == 5)) && !(Teddy_is_fat(&(ml))))
            && Teddy_is_folded(&(ml)))
    );
    let mut n8: Vec<String> = make_n_needles(8, "k_", "_x");
    let mut td8: Teddy = must_teddy(Teddy_from_strs(&((n8).as_slice()), false));
    assert!(((Teddy_len(&(td8)) == 8) && !(Teddy_is_fat(&(td8)))));
    let mut n9: Vec<String> = make_n_needles(9, "k_", "_x");
    let mut td9: Teddy = must_teddy(Teddy_from_strs(&((n9).as_slice()), false));
    assert!(((Teddy_len(&(td9)) == 9) && Teddy_is_fat(&(td9))));
    let mut n64: Vec<String> = make_n_needles(64, "tok_", "_end");
    let mut td64: Teddy = must_teddy(Teddy_from_strs(&((n64).as_slice()), false));
    assert!(
        (((Teddy_len(&(td64)) == 64) && Teddy_is_fat(&(td64))) && (Teddy_min_len(&(td64)) == 10))
    );
    let mut n65: Vec<String> = make_n_needles(65, "tok_", "_end");
    assert!(matches!(Teddy_from_strs(&((n65).as_slice()), false), None));
    let mut m65: Matcher = (Matcher_compile(
        &(join_alt(&((n65).as_slice()))),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(!(Matcher_has_teddy(&(m65))));
    assert!(matches!(
        find(&(m65), "xxx tok_3f_end yyy"),
        Some(Span { lo: 4, hi: 14 })
    ));
    Ok(())
}

// pkg/regex/regex_teddy_tests.blood:222
/// teddy: 1-byte, 2-byte, 3-byte, and long literals across every haystack length 0..135
#[test]
fn test_regex_teddy_tests_222() -> Result<(), TestError> {
    let mut slim1: &[String] = &(["#".to_owned(), "@".to_owned()]);
    let mut t_slim1: Teddy = must_teddy(Teddy_from_strs(&(slim1), false));
    assert!((!(Teddy_is_fat(&(t_slim1))) && (Teddy_min_len(&(t_slim1)) == 1)));
    let mut slim2: &[String] = &([
        "ab".to_owned(),
        "cd".to_owned(),
        "ef".to_owned(),
        "gh".to_owned(),
    ]);
    let mut t_slim2: Teddy = must_teddy(Teddy_from_strs(&(slim2), false));
    assert!((!(Teddy_is_fat(&(t_slim2))) && (Teddy_min_len(&(t_slim2)) == 2)));
    let mut slim_long: &[String] = &([
        "err".to_owned(),
        "warn".to_owned(),
        "fatal".to_owned(),
        "panic".to_owned(),
        "timeout".to_owned(),
        "refused".to_owned(),
        "corrupted_block".to_owned(),
        "deadlock_detected".to_owned(),
    ]);
    let mut t_slim_long: Teddy = must_teddy(Teddy_from_strs(&(slim_long), false));
    assert!((!(Teddy_is_fat(&(t_slim_long))) && (Teddy_min_len(&(t_slim_long)) == 3)));
    let mut fat1: &[String] = &([
        "!".to_owned(),
        "@".to_owned(),
        "#".to_owned(),
        "$".to_owned(),
        "%".to_owned(),
        "^".to_owned(),
        "&".to_owned(),
        "*".to_owned(),
        "?".to_owned(),
        "~".to_owned(),
        "+".to_owned(),
        "=".to_owned(),
    ]);
    let mut t_fat1: Teddy = must_teddy(Teddy_from_strs(&(fat1), false));
    assert!((Teddy_is_fat(&(t_fat1)) && (Teddy_min_len(&(t_fat1)) == 1)));
    let mut fat2: &[String] = &([
        "er".to_owned(),
        "wa".to_owned(),
        "fa".to_owned(),
        "pa".to_owned(),
        "ti".to_owned(),
        "re".to_owned(),
        "co".to_owned(),
        "ov".to_owned(),
        "de".to_owned(),
        "ab".to_owned(),
        "in".to_owned(),
        "missing_key".to_owned(),
    ]);
    let mut t_fat2: Teddy = must_teddy(Teddy_from_strs(&(fat2), false));
    assert!((Teddy_is_fat(&(t_fat2)) && (Teddy_min_len(&(t_fat2)) == 2)));
    let mut v32: Vec<String> = make_n_needles(32, "key_", "_val");
    let mut fat32: &[String] = (v32).as_slice();
    let mut t_fat32: Teddy = must_teddy(Teddy_from_strs(&(fat32), false));
    assert!((Teddy_is_fat(&(t_fat32)) && (Teddy_min_len(&(t_fat32)) == 10)));
    let mut v64: Vec<String> = make_n_needles(64, "z", "");
    let mut fat64: &[String] = (v64).as_slice();
    let mut t_fat64: Teddy = must_teddy(Teddy_from_strs(&(fat64), false));
    assert!((Teddy_is_fat(&(t_fat64)) && (Teddy_min_len(&(t_fat64)) == 3)));
    let mut empty: &[u8] = ("").as_bytes();
    assert!(
        (if !(Teddy_is_match(&(t_slim1), empty))
            && let None = (Teddy_find(&(t_slim1), empty))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(Teddy_is_match(&(t_slim2), empty))
            && let None = (Teddy_find(&(t_slim2), empty))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(Teddy_is_match(&(t_slim_long), empty))
            && let None = (Teddy_find(&(t_fat1), empty))
        {
            true
        } else {
            false
        })
    );
    assert!(
        (if !(Teddy_is_match(&(t_fat2), empty))
            && let None = (Teddy_find(&(t_fat32), empty))
            && let None = (Teddy_find(&(t_fat64), empty))
        {
            true
        } else {
            false
        })
    );
    for hlen in 1..136 {
        let mut base: Bytes = Vec::<u8>::with_capacity(hlen);
        for _i in 0..hlen {
            (base).push(b'.');
        }
        let mut bview: &[u8] = (base).as_slice();
        assert!(!(Teddy_is_match(&(t_slim1), bview)));
        assert!(!(Teddy_is_match(&(t_slim2), bview)));
        assert!(!(Teddy_is_match(&(t_slim_long), bview)));
        assert!(!(Teddy_is_match(&(t_fat1), bview)));
        assert!(!(Teddy_is_match(&(t_fat2), bview)));
        assert!(!(Teddy_is_match(&(t_fat32), bview)));
        assert!(!(Teddy_is_match(&(t_fat64), bview)));
        let mut targets: &[String] = &([
            "@".to_owned(),
            "gh".to_owned(),
            "deadlock_detected".to_owned(),
            "=".to_owned(),
            "missing_key".to_owned(),
            "key_1f_val".to_owned(),
            "z3f".to_owned(),
        ]);
        for ti in 0..targets.len() {
            let mut needle: &[u8] = ((targets)[ti]).as_bytes();
            if (needle.len() > hlen) {
                continue;
            };
            let mut pos: usize = (hlen - needle.len());
            let mut buf_b: Bytes = Vec::<u8>::with_capacity(hlen);
            for _j in 0..pos {
                (buf_b).push(b'_');
            }
            for k in 0..needle.len() {
                (buf_b).push((needle)[k]);
            }
            let mut dv: &[u8] = (buf_b).as_slice();
            if (ti == 0) {
                assert!(same_mm(
                    Teddy_find(&(t_slim1), dv),
                    oracle_find_strs(&(slim1), dv, 0, false, false)
                ));
            } else if (ti == 1) {
                assert!(same_mm(
                    Teddy_find(&(t_slim2), dv),
                    oracle_find_strs(&(slim2), dv, 0, false, false)
                ));
            } else if (ti == 2) {
                assert!(same_mm(
                    Teddy_find(&(t_slim_long), dv),
                    oracle_find_strs(&(slim_long), dv, 0, false, false)
                ));
            } else if (ti == 3) {
                assert!(same_mm(
                    Teddy_find(&(t_fat1), dv),
                    oracle_find_strs(&(fat1), dv, 0, false, false)
                ));
            } else if (ti == 4) {
                assert!(same_mm(
                    Teddy_find(&(t_fat2), dv),
                    oracle_find_strs(&(fat2), dv, 0, false, false)
                ));
            } else if (ti == 5) {
                assert!(same_mm(
                    Teddy_find(&(t_fat32), dv),
                    oracle_find_strs(&(fat32), dv, 0, false, false)
                ));
            } else {
                assert!(same_mm(
                    Teddy_find(&(t_fat64), dv),
                    oracle_find_strs(&(fat64), dv, 0, false, false)
                ));
            };
        }
    }
    Ok(())
}

// pkg/regex/regex_teddy_tests.blood:309
/// teddy: overlapping needles, leftmost-first vs leftmost-longest, and find_at / find_all
#[test]
fn test_regex_teddy_tests_309() -> Result<(), TestError> {
    let mut needles1: &[String] = &([
        "a".to_owned(),
        "ab".to_owned(),
        "abc".to_owned(),
        "bc".to_owned(),
    ]);
    let mut t1: Teddy = must_teddy(Teddy_from_strs(&(needles1), false));
    let mut hay1: &[u8] = ("xxabcyy").as_bytes();
    assert!(matches!(
        Teddy_find(&(t1), hay1),
        Some(MultiMatch {
            pattern: 0,
            lo: 2,
            hi: 3
        })
    ));
    assert!(matches!(
        Teddy_find_longest_at(&(t1), hay1, 0),
        Some(MultiMatch {
            pattern: 2,
            lo: 2,
            hi: 5
        })
    ));
    assert!(matches!(
        Teddy_find_with_kind(&(t1), hay1, 0, MatchKind::LeftmostFirst),
        Some(MultiMatch {
            pattern: 0,
            lo: 2,
            hi: 3
        })
    ));
    assert!(matches!(
        Teddy_find_with_kind(&(t1), hay1, 0, MatchKind::LeftmostLongest),
        Some(MultiMatch {
            pattern: 2,
            lo: 2,
            hi: 5
        })
    ));
    let mut all_lf: Vec<MultiMatch> = Teddy_find_all(&(t1), hay1);
    assert!(((all_lf).len() == 2));
    assert!((((((all_lf)[0]).pattern == 0) && (((all_lf)[0]).lo == 2)) && (((all_lf)[0]).hi == 3)));
    assert!((((((all_lf)[1]).pattern == 3) && (((all_lf)[1]).lo == 3)) && (((all_lf)[1]).hi == 5)));
    let mut all_ll: Vec<MultiMatch> = Teddy_find_all_longest(&(t1), hay1);
    assert!(((all_ll).len() == 1));
    assert!((((((all_ll)[0]).pattern == 2) && (((all_ll)[0]).lo == 2)) && (((all_ll)[0]).hi == 5)));
    let mut needles2: &[String] = &(["abc".to_owned(), "ab".to_owned(), "a".to_owned()]);
    let mut t2: Teddy = must_teddy(Teddy_from_strs(&(needles2), false));
    assert!(matches!(
        Teddy_find(&(t2), hay1),
        Some(MultiMatch {
            pattern: 0,
            lo: 2,
            hi: 5
        })
    ));
    assert!(matches!(
        Teddy_find_longest_at(&(t2), hay1, 0),
        Some(MultiMatch {
            pattern: 0,
            lo: 2,
            hi: 5
        })
    ));
    let mut m_ov: Matcher = (Matcher_compile(
        "foo|foobar|bar",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut p_ov: Pike = (pike_unicode("foo|foobar|bar"))?;
    assert!((Matcher_has_teddy(&(m_ov)) && Matcher_teddy_is_full(&(m_ov))));
    let mut w: PikeWork = Pike_work(&(p_ov));
    assert!(matches!(
        find(&(m_ov), "xxfoobarzz"),
        Some(Span { lo: 2, hi: 8 })
    ));
    assert!(matches!(
        find_first_bytes(&(p_ov), &mut (w), ("xxfoobarzz").as_bytes(), 0),
        Some(Span { lo: 2, hi: 5 })
    ));
    let mut ma: Vec<Span> = find_all(&(m_ov), "foobar foo bar");
    assert!(((((ma).len() == 3) && (((ma)[0]).lo == 0)) && (((ma)[0]).hi == 6)));
    let mut pa: Vec<Span> = find_all_first_bytes(&(p_ov), &mut (w), ("foobar foo bar").as_bytes());
    assert!(
        ((((((pa).len() == 4) && (((pa)[0]).lo == 0)) && (((pa)[0]).hi == 3))
            && (((pa)[1]).lo == 3))
            && (((pa)[1]).hi == 6))
    );
    let mut m_cap: Matcher = (Matcher_compile(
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
    assert!((Matcher_has_teddy(&(m_cap)) && Matcher_teddy_is_full(&(m_cap))));
    assert!(matches!(
        find(&(m_cap), "zzab"),
        Some(Span { lo: 2, hi: 4 })
    ));
    let mut c0: Captures = must_cap(Matcher_captures(&(m_cap), "zzab"));
    assert!(matches!(
        Captures_get(&(c0), 0),
        Some(Span { lo: 2, hi: 3 })
    ));
    assert!(matches!(
        Captures_get(&(c0), 1),
        Some(Span { lo: 2, hi: 3 })
    ));
    Ok(())
}

// pkg/regex/regex_teddy_tests.blood:357
/// teddy: UTF-8 multi-byte scalars and raw high-bit bytes (0x00, 0x80..0xFF)
#[test]
fn test_regex_teddy_tests_357() -> Result<(), TestError> {
    let mut pat_utf8: String = "café|naïve|über|日本語|🚀🔥|Ωmega|Привет|مرحبا|∑∏∫".to_owned();
    let mut m_u: Matcher = (Matcher_compile(
        &(pat_utf8),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut p_u: Pike = (pike_unicode(&(pat_utf8)))?;
    assert!((Matcher_has_teddy(&(m_u)) && Matcher_teddy_is_full(&(m_u))));
    let mut hay_u: String = "".to_owned();
    for _i in 0..5 {
        (hay_u).push_str("ordinary ascii padding line with numbers 1234567890 ");
    }
    let mut p_cafe: usize = hay_u.len();
    (hay_u).push_str("café");
    (hay_u).push_str("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx");
    let mut p_jp: usize = hay_u.len();
    (hay_u).push_str("日本語");
    (hay_u).push_str("yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy");
    let mut p_emoji: usize = hay_u.len();
    (hay_u).push_str("🚀🔥");
    (hay_u).push_str("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz");
    let mut p_math: usize = hay_u.len();
    (hay_u).push_str("∑∏∫");
    let mut spans_m: Vec<Span> = find_all(&(m_u), &(hay_u));
    let mut spans_p: Vec<Span> = pike_find_all_bytes(&(m_u), (hay_u).as_bytes());
    assert!(same_spans(&(spans_m), &(spans_p)));
    assert!(((spans_m).len() == 4));
    assert!(((((spans_m)[0]).lo == p_cafe) && (((spans_m)[1]).lo == p_jp)));
    assert!(((((spans_m)[2]).lo == p_emoji) && (((spans_m)[3]).lo == p_math)));
    let mut pw: PikeWork = Pike_work(&(p_u));
    assert!(same_spans(
        &(spans_m),
        &(find_all_first_bytes(&(p_u), &mut (pw), (hay_u).as_bytes()))
    ));
    let mut b0: Bytes = Vec::<u8>::new();
    (b0).push(0x00u8);
    (b0).push(0xffu8);
    (b0).push(0x80u8);
    let mut b1: Bytes = Vec::<u8>::new();
    (b1).push(0xfeu8);
    (b1).push(0xedu8);
    (b1).push(0xabu8);
    let mut b2: Bytes = Vec::<u8>::new();
    (b2).push(0x81u8);
    (b2).push(0x92u8);
    (b2).push(0xa3u8);
    let mut b3: Bytes = Vec::<u8>::new();
    (b3).push(0xf0u8);
    (b3).push(0x00u8);
    (b3).push(0x0fu8);
    let mut tb: Teddy = must_teddy(Teddy_from_bytes(
        &([b0.clone(), b1.clone(), b2.clone(), b3.clone()]),
        false,
    ));
    let mut bin: Bytes = Vec::<u8>::with_capacity(200);
    for i in 0..100 {
        (bin).push(((((i * 7) + 1) & 127) as u8));
    }
    let mut hit_off: usize = (bin).len();
    (bin).push(0x00u8);
    (bin).push(0xffu8);
    (bin).push(0x80u8);
    for i in 0..40 {
        (bin).push(0x55u8);
    }
    let mut hit_off2: usize = (bin).len();
    (bin).push(0xfeu8);
    (bin).push(0xedu8);
    (bin).push(0xabu8);
    let mut bv: &[u8] = (bin).as_slice();
    let mut mm1: MultiMatch = must_mm(Teddy_find(&(tb), bv));
    assert!((((mm1.pattern == 0) && (mm1.lo == hit_off)) && (mm1.hi == (hit_off + 3))));
    let mut mm2: MultiMatch = must_mm(Teddy_find_at(&(tb), bv, mm1.hi));
    assert!((((mm2.pattern == 1) && (mm2.lo == hit_off2)) && (mm2.hi == (hit_off2 + 3))));
    let mut vecs: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    for i in 0..12 {
        let mut v: Vec<u8> = Vec::<u8>::new();
        (v).push(((0x80 + i) as u8));
        (v).push(((0xf0 + (i & 7)) as u8));
        (v).push(0xffu8);
        (vecs).push(v.clone());
    }
    let mut tv: Teddy = must_teddy(Teddy_from_vecs(&(vecs), false));
    assert!(((Teddy_is_fat(&(tv)) && (Teddy_len(&(tv)) == 12)) && (Teddy_min_len(&(tv)) == 3)));
    let mut hbin: Bytes = Vec::<u8>::new();
    for _i in 0..70 {
        (hbin).push(0x41u8);
    }
    (hbin).push(0x8bu8);
    (hbin).push(0xf3u8);
    (hbin).push(0xffu8);
    let mut mfv: MultiMatch = must_mm(Teddy_find(&(tv), &((hbin).as_slice())));
    assert!((((mfv.pattern == 11) && (mfv.lo == 70)) && (mfv.hi == 73)));
    Ok(())
}

// pkg/regex/regex_teddy_tests.blood:430
/// teddy: case-folding (?i), (?-u), Unicode s/k soundness, and mixed-fold prefilter
#[test]
fn test_regex_teddy_tests_430() -> Result<(), TestError> {
    let mut needles: &[String] = &([
        "error".to_owned(),
        "warning".to_owned(),
        "fatal".to_owned(),
        "panic".to_owned(),
        "timeout".to_owned(),
        "refused".to_owned(),
        "corrupt".to_owned(),
        "overflow".to_owned(),
        "deadlock".to_owned(),
        "aborted".to_owned(),
    ]);
    let mut tf: Teddy = must_teddy(Teddy_from_strs(&(needles), true));
    assert!((Teddy_is_fat(&(tf)) && Teddy_is_folded(&(tf))));
    let mut hay: &[u8] = ("........................................................................TiMeOuT...DEADLOCK").as_bytes();
    let mut m1: MultiMatch = must_mm(Teddy_find(&(tf), hay));
    assert!((((m1.pattern == 4) && (m1.lo == 72)) && (m1.hi == 79)));
    let mut m2: MultiMatch = must_mm(Teddy_find_at(&(tf), hay, m1.hi));
    assert!((((m2.pattern == 8) && (m2.lo == 82)) && (m2.hi == 90)));
    let mut m_ic: Matcher = (Matcher_compile(
        "(?i)error|warning|fatal|panic|timeout",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m_ic)) && Matcher_teddy_is_full(&(m_ic))));
    assert!(same_spans(
        &(find_all(&(m_ic), "ok ERROR warn WARNING FaTaL")),
        &(pike_find_all_bytes(&(m_ic), ("ok ERROR warn WARNING FaTaL").as_bytes()))
    ));
    assert!((Matcher_matches(&(m_ic), "TiMeOuT") && !(Matcher_matches(&(m_ic), "timeout!"))));
    let mut m_sk: Matcher = (Matcher_compile(
        "(?i)error|missing|kernel",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m_sk)) && Matcher_teddy_is_full(&(m_sk))));
    assert!(is_match(&(m_sk), "xx \u{212a}ernel yy"));
    assert!(is_match(&(m_sk), "xx mi\u{017f}sing yy"));
    assert!(is_match(&(m_sk), "xx mi\u{017f}\u{017f}ing yy"));
    let mut m_ms: Matcher = (Matcher_compile(
        "(?i)error|missing",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m_ms)) && Matcher_teddy_is_full(&(m_ms))));
    assert!(is_match(
        &(m_ms),
        "..................................................................mi\u{017f}sing"
    ));
    assert!(same_spans(
        &(find_all(&(m_ms), "aa ERROR bb mi\u{017f}sing cc MISSING dd")),
        &(pike_find_all_bytes(
            &(m_ms),
            ("aa ERROR bb mi\u{017f}sing cc MISSING dd").as_bytes()
        ))
    ));
    let mut m_au: Matcher = (Matcher_compile(
        "(?i-u)error|missing|kernel|socket",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m_au)) && Matcher_teddy_is_full(&(m_au))));
    assert!(!(is_match(&(m_au), "mi\u{017f}sing")));
    assert!(is_match(
        &(m_au),
        "........................................................SOCKET"
    ));
    let mut m_mix: Matcher = (Matcher_compile(
        "(?i:error)|WARNING",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m_mix)) && !(Matcher_teddy_is_full(&(m_mix)))));
    assert!(is_match(
        &(m_mix),
        "........................................................ErRoR"
    ));
    assert!(is_match(
        &(m_mix),
        "........................................................WARNING"
    ));
    assert!(
        !(is_match(
            &(m_mix),
            "........................................................warning"
        ))
    );
    assert!(same_spans(
        &(find_all(&(m_mix), "warning ErRoR WARNING error")),
        &(pike_find_all_bytes(&(m_mix), ("warning ErRoR WARNING error").as_bytes()))
    ));
    Ok(())
}

// pkg/regex/regex_teddy_tests.blood:480
/// teddy: prefix prefilter for general regexes, word boundaries, multiline, mixed anchors, and 64-lit DFA bypass
#[test]
fn test_regex_teddy_tests_480() -> Result<(), TestError> {
    let mut p12_re: String = "(?:error|warning|fatal|panic|timeout|refused|corrupt|overflow|deadlock|aborted|invalid|missing): [0-9]+".to_owned();
    let mut m12: Matcher = (Matcher_compile(
        &(p12_re),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m12)) && !(Matcher_teddy_is_full(&(m12)))));
    let mut hay12: String = "..................................................................error: abc warning: 42 missing: 999".to_owned();
    let mut s12_m: Vec<Span> = find_all(&(m12), &(hay12));
    let mut s12_p: Vec<Span> = pike_find_all_bytes(&(m12), (hay12).as_bytes());
    assert!(same_spans(&(s12_m), &(s12_p)));
    assert!(((s12_m).len() == 2));
    let mut mw: Matcher = (Matcher_compile(
        "error|warning|fatal|panic",
        CompileOptions {
            word: true,
            unicode: true,
            ucp: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(mw)) && !(Matcher_teddy_is_full(&(mw)))));
    let mut hw: String = "..................................................................errors error_1 error fatal! panicking panic".to_owned();
    assert!(same_spans(
        &(find_all(&(mw), &(hw))),
        &(pike_find_all_bytes(&(mw), (hw).as_bytes()))
    ));
    assert!(((find_all(&(mw), &(hw))).len() == 3));
    let mut mm: Matcher = (Matcher_compile(
        "(?m)^(?:error|warning|fatal|panic)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(mm)) && !(Matcher_teddy_is_full(&(mm)))));
    let mut hm: String = "ok error\n........................................................\nwarning: 1\nx fatal\npanic!".to_owned();
    let mut sm: Vec<Span> = find_all(&(mm), &(hm));
    assert!(((sm).len() == 2));
    assert!(((&(hm)[((sm)[0]).lo..((sm)[0]).hi]) == "warning"));
    assert!(((&(hm)[((sm)[1]).lo..((sm)[1]).hi]) == "panic"));
    let mut mx: Matcher = (Matcher_compile(
        "^error|warning|fatal",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(mx)) && !(Matcher_teddy_is_full(&(mx)))));
    assert!(matches!(
        find(&(mx), "xx error yy fatal"),
        Some(Span { lo: 12, hi: 17 })
    ));
    assert!(matches!(
        find(&(mx), "error yy fatal"),
        Some(Span { lo: 0, hi: 5 })
    ));
    let mut mc: Matcher = (Matcher_compile(
        "(error|warning|fatal|panic|timeout|refused|corrupt|overflow|deadlock): ([0-9]+)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(Matcher_has_teddy(&(mc)));
    let mut caps: Vec<Captures> = Matcher_captures_all(
        &(mc),
        "pad...................................................error: 7 and deadlock: 42!",
    );
    assert!(((caps).len() == 2));
    assert!(matches!(
        (Captures_text(
            &((caps)[0]),
            "pad...................................................error: 7 and deadlock: 42!",
            1
        ))
        .as_deref(),
        Some("error")
    ));
    assert!(matches!(
        (Captures_text(
            &((caps)[0]),
            "pad...................................................error: 7 and deadlock: 42!",
            2
        ))
        .as_deref(),
        Some("7")
    ));
    assert!(matches!(
        (Captures_text(
            &((caps)[1]),
            "pad...................................................error: 7 and deadlock: 42!",
            1
        ))
        .as_deref(),
        Some("deadlock")
    ));
    assert!(matches!(
        (Captures_text(
            &((caps)[1]),
            "pad...................................................error: 7 and deadlock: 42!",
            2
        ))
        .as_deref(),
        Some("42")
    ));
    let mut v64_long: Vec<String> = make_n_needles(64, "subsystem_event_kind_", "_payload_marker");
    let mut m64_long: Matcher = (Matcher_compile(
        &(join_alt(&((v64_long).as_slice()))),
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m64_long)) && Matcher_teddy_is_full(&(m64_long))));
    let mut h64: String = "..................................................................subsystem_event_kind_3e_payload_marker...end".to_owned();
    let mut sp64: Span = must_span(find(&(m64_long), &(h64)));
    assert!(
        ((sp64.lo == 66)
            && ((&(h64)[sp64.lo..sp64.hi]) == "subsystem_event_kind_3e_payload_marker"))
    );
    assert!(Matcher_matches(
        &(m64_long),
        "subsystem_event_kind_00_payload_marker"
    ));
    assert!(!(Matcher_matches(&(m64_long), "subsystem_event_kind_00_payload_marke")));
    let mut mdist: Matcher = (Matcher_compile(
        "err_(?:timeout|refused|corrupt)_v2",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(mdist)) && Matcher_teddy_is_full(&(mdist))));
    assert!(matches!(
        find(&(mdist), "err_ok err_refused_v2"),
        Some(Span { lo: 7, hi: 21 })
    ));
    assert!(!(is_match(&(mdist), "err_refused_v1")));
    let mut m_fp: Matcher = (Matcher_compile(
        "(?:aa|bb|cc|dd|ee|ff|gg|hh|ii|jj)[0-9]+X",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m_fp)) && !(Matcher_teddy_is_full(&(m_fp)))));
    let mut h_fp: String = "".to_owned();
    for _i in 0..200 {
        (h_fp).push_str("aa ");
    }
    (h_fp).push_str("jj42X");
    assert!(same_spans(
        &(find_all(&(m_fp), &(h_fp))),
        &(pike_find_all_bytes(&(m_fp), (h_fp).as_bytes()))
    ));
    assert!(((find_all(&(m_fp), &(h_fp))).len() == 1));
    let mut m_redos: Matcher = (Matcher_compile(
        "(?:aa|bb|cc|dd|ee|ff|gg|hh|ii|jj).*Z",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m_redos)) && !(Matcher_teddy_is_full(&(m_redos)))));
    let mut h_re: String = "".to_owned();
    for _i in 0..120 {
        (h_re).push_str("aa");
    }
    assert!(!(is_match(&(m_redos), &(h_re))));
    (h_re).push_str("Z");
    assert!(same_spans(
        &(find_all(&(m_redos), &(h_re))),
        &(pike_find_all_bytes(&(m_redos), (h_re).as_bytes()))
    ));
    assert!(((find_all(&(m_redos), &(h_re))).len() == 1));
    Ok(())
}

// pkg/regex/regex_teddy_tests.blood:557
/// teddy: differential fuzz parity against non-Teddy PikeVM across ASCII, UTF-8, and invalid UTF-8
#[test]
fn test_regex_teddy_tests_557() -> Result<(), TestError> {
    let mut pats: &[String] = &(["error|warning|fatal|panic".to_owned(),"error|warning|fatal|panic|timeout|refused|corrupt|overflow|deadlock|aborted|invalid|missing".to_owned(),"a|ab|abc|bc|cd|de|ef|fg|gh|hi".to_owned(),"(?:http|https)://(?:api|www|cdn)".to_owned(),"(?i)error|warning|fatal|panic|timeout".to_owned(),"(?:foo|bar|baz|qux)[0-9]+".to_owned(),"\\b(?:cat|dog|fox|owl|bee|ant|elk|yak|emu|cod)\\b".to_owned(),"café|naïve|über|日本語".to_owned()]);
    let mut ms: Vec<Matcher> = Vec::<Matcher>::new();
    for i in 0..pats.len() {
        let mut m: Matcher = (Matcher_compile(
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
        assert!(Matcher_has_teddy(&(m)));
        (ms).push(m.clone());
    }
    let mut tokens: &[String] = &([
        "error".to_owned(),
        "WARNING".to_owned(),
        "fatal".to_owned(),
        "panic".to_owned(),
        "timeout".to_owned(),
        "missing".to_owned(),
        "abc".to_owned(),
        "ab".to_owned(),
        "a".to_owned(),
        "gh".to_owned(),
        "hi".to_owned(),
        "https://api".to_owned(),
        "http://cdn".to_owned(),
        "foo42".to_owned(),
        "bar".to_owned(),
        "qux9".to_owned(),
        "cat".to_owned(),
        "cats".to_owned(),
        "dog".to_owned(),
        "yak".to_owned(),
        "café".to_owned(),
        "naïve".to_owned(),
        "über".to_owned(),
        "日本語".to_owned(),
        " ".to_owned(),
        "\n".to_owned(),
        ".".to_owned(),
        "x".to_owned(),
        "0".to_owned(),
        "z".to_owned(),
    ]);
    let mut pats_len: usize = pats.len();
    verify_property(
        "teddy_differential_fuzz_pikevm".to_owned(),
        0x1234_5678_9abc_def1usize,
        50usize,
        128usize,
        |mut t| {
            let mut target: usize = (t).uint_span(1usize, 180usize);
            let mut hb: Bytes = Vec::<u8>::with_capacity((target + 32));
            while ((hb).len() < target) {
                let mut r: usize = (t).pick(36usize);
                if (r < tokens.len()) {
                    (hb).extend_from_slice(((tokens)[r]).as_bytes());
                } else if (r == 30) {
                    (hb).push(0x00u8);
                } else if (r == 31) {
                    (hb).push(0x80u8);
                } else if (r == 32) {
                    (hb).push(0xffu8);
                } else if (r == 33) {
                    (hb).push(0xc3u8);
                } else if (r == 34) {
                    (hb).push(0xe2u8);
                    (hb).push(0x82u8);
                } else {
                    (hb).extend_from_slice(("..........").as_bytes());
                };
            }
            let mut dv: &[u8] = (hb).as_slice();
            let mut mid: usize = (t).uint_span(0usize, dv.len());
            (t).show("hay_len".to_owned(), dv.len());
            (t).show("mid".to_owned(), mid);
            td_fuzz_check(&((ms).as_slice()), pats_len, dv, mid, &mut (t))
        },
    );
    Ok(())
}

// pkg/regex/regex_teddy_tests.blood:619
/// next_candidate is sound across Teddy and AST prefilters
#[test]
fn test_regex_teddy_tests_619() -> Result<(), TestError> {
    let mut pats: &[String] = &([
        "error|warning|fatal|panic".to_owned(),
        "(?:foo|bar|baz|qux)[0-9]+".to_owned(),
        "[0-9]{4}-[0-9]{2}-[0-9]{2}".to_owned(),
        "\\w+@\\w+\\.\\w+".to_owned(),
        "(?i)[0-9]+foo[0-9]+".to_owned(),
        "a*".to_owned(),
    ]);
    let mut hays: &[String] = &([
        "".to_owned(),
        "no matches here".to_owned(),
        "xx2024-05-03yy".to_owned(),
        "mail a@b.co trailing".to_owned(),
        "xxFOOBAR42yy".to_owned(),
        "error then warning".to_owned(),
        "foo42 and baz9".to_owned(),
        "aaaa".to_owned(),
    ]);
    for pi in 0..pats.len() {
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
        for hi in 0..hays.len() {
            let mut data: &[u8] = ((hays)[hi]).as_bytes();
            for to in 0..(data.len() + 1) {
                for from in 0..(to + 1) {
                    let mut got: usize = Matcher_next_candidate(&(m), data, from, to);
                    assert!(((got >= from) && (got <= to)));
                    let mut reference: Option<Span> = search(&(m), data, from);
                    if let Some(span) = (reference) {
                        assert!((got <= span.hi));
                    };
                }
            }
        }
    }
    let mut exact_teddy: Matcher = (Matcher_compile(
        "error|warning",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_next_candidate(&(exact_teddy), ("xxerror").as_bytes(), 0, 7) == 2));
    let mut exact_pair: Matcher = (Matcher_compile(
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
    assert!((Matcher_next_candidate(&(exact_pair), ("xx2024-05-03").as_bytes(), 0, 12) == 6));
    let mut long_data: Bytes = Vec::<u8>::new();
    for _i in 0..70 {
        (long_data).push(b'x');
    }
    (long_data).extend_from_slice(("2024-05-03").as_bytes());
    assert!(
        (Matcher_next_candidate(
            &(exact_pair),
            &((long_data).as_slice()),
            0,
            (long_data).len()
        ) == 74)
    );
    let mut exact_byte: Matcher = (Matcher_compile(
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
    assert!((Matcher_next_candidate(&(exact_byte), ("a@b.co").as_bytes(), 0, 6) == 1));
    let mut m: Matcher = (Matcher_compile(
        "error|warning",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut raw: Bytes = Vec::<u8>::new();
    (raw).extend_from_slice(("xx").as_bytes());
    (raw).push(0xffu8);
    (raw).extend_from_slice(("error").as_bytes());
    let mut hit: usize = Matcher_next_candidate(&(m), &((raw).as_slice()), 0, (raw).len());
    let mut reference: Option<Span> = search(&(m), &((raw).as_slice()), 0);
    assert!(matches!(reference, Some(_)));
    if let Some(span) = (reference) {
        assert!((hit <= span.hi));
    };
    assert!((hit == 3));
    Ok(())
}

// pkg/regex/regex_teddy_tests.blood:676
pub fn td_matches_eq(mut got: &Vec<Span>, mut want: &Vec<MultiMatch>) -> bool {
    if ((*got).len() != (*want).len()) {
        return false;
    };
    for i in 0..(*got).len() {
        let mut g: Span = (*got)[i];
        let mut w: MultiMatch = (*want)[i];
        if ((g.lo != w.lo) || (g.hi != w.hi)) {
            return false;
        };
    }
    true
}

// pkg/regex/regex_teddy_tests.blood:686
/// teddy: single-pass find_all_spans_into matches scalar find_all across Slim, Fat-merged (<=12), Fat-2col (13..16), fold, boundaries, and overlaps
#[test]
fn test_regex_teddy_tests_686() -> Result<(), TestError> {
    let mut lits6: Vec<String> = vec![
        "alpha".to_owned(),
        "beta".to_owned(),
        "gamma".to_owned(),
        "delta".to_owned(),
        "svc-07".to_owned(),
        "svc-19".to_owned(),
    ];
    let mut lits10: Vec<String> = vec![
        "ERROR".to_owned(),
        "WARN".to_owned(),
        "NEEDLE_A".to_owned(),
        "svc-07".to_owned(),
        "svc-19".to_owned(),
        "alpha".to_owned(),
        "omega".to_owned(),
        "theta".to_owned(),
        "lambda".to_owned(),
        "delta".to_owned(),
    ];
    let mut lits12: Vec<String> = vec![
        "ERROR".to_owned(),
        "WARN".to_owned(),
        "NEEDLE_A".to_owned(),
        "svc-07".to_owned(),
        "svc-19".to_owned(),
        "alpha".to_owned(),
        "omega".to_owned(),
        "theta".to_owned(),
        "lambda".to_owned(),
        "delta".to_owned(),
        "gamma".to_owned(),
        "sigma".to_owned(),
    ];
    let mut lits13: Vec<String> = vec![
        "ERROR".to_owned(),
        "WARN".to_owned(),
        "NEEDLE_A".to_owned(),
        "svc-07".to_owned(),
        "svc-19".to_owned(),
        "alpha".to_owned(),
        "omega".to_owned(),
        "theta".to_owned(),
        "lambda".to_owned(),
        "delta".to_owned(),
        "gamma".to_owned(),
        "sigma".to_owned(),
        "kappa".to_owned(),
    ];
    let mut lits_ov: Vec<String> = vec![
        "svc-0".to_owned(),
        "svc-07".to_owned(),
        "svc-079".to_owned(),
        "ab".to_owned(),
        "abc".to_owned(),
        "abcd".to_owned(),
        "abcdefg".to_owned(),
        "abcdefgh".to_owned(),
        "abcdefghi".to_owned(),
        "0123456789abcdef0123456789abcdef01234567".to_owned(),
    ];
    let mut t6: Teddy = must_teddy(Teddy_from_strs(&((lits6).as_slice()), false));
    let mut t10: Teddy = must_teddy(Teddy_from_strs(&((lits10).as_slice()), false));
    let mut t12: Teddy = must_teddy(Teddy_from_strs(&((lits12).as_slice()), false));
    let mut t13: Teddy = must_teddy(Teddy_from_strs(&((lits13).as_slice()), false));
    let mut t10f: Teddy = must_teddy(Teddy_from_strs(&((lits10).as_slice()), true));
    let mut tov: Teddy = must_teddy(Teddy_from_strs(&((lits_ov).as_slice()), false));
    assert!(
        ((((!(Teddy_is_fat(&(t6))) && Teddy_is_fat(&(t10))) && Teddy_is_fat(&(t12)))
            && Teddy_is_fat(&(t13)))
            && Teddy_is_fat(&(t10f)))
    );
    let mut got: Vec<Span> = Vec::<Span>::new();
    for len in 0..=270 {
        let mut b: Bytes = Vec::<u8>::with_capacity(len);
        for i in 0..len {
            let mut v: u8 = if ((i % 17) == 0) {
                0xffu8
            } else if ((i % 13) == 0) {
                0x00u8
            } else {
                b'x'
            };
            (b).push(v);
        }
        if (len >= 38) {
            let mut w1: &[u8] = b"NEEDLE_A";
            for j in 0..8 {
                (b)[(30 + j)] = (w1)[j];
            }
        };
        if (len >= 70) {
            let mut w2: &[u8] = b"svc-07";
            for j in 0..6 {
                (b)[(62 + j)] = (w2)[j];
            }
        };
        if (len >= 10) {
            let mut w3: &[u8] = b"lambda";
            for j in 0..6 {
                (b)[((len - 6) + j)] = (w3)[j];
            }
        };
        let mut d: &[u8] = (b).as_slice();
        (got).clear();
        teddy_find_all_spans_into(&(t6), d, true, &mut (got));
        assert!(td_matches_eq(&(got), &(Teddy_find_all_longest(&(t6), d))));
        (got).clear();
        teddy_find_all_spans_into(&(t10), d, true, &mut (got));
        assert!(td_matches_eq(&(got), &(Teddy_find_all_longest(&(t10), d))));
        (got).clear();
        teddy_find_all_spans_into(&(t12), d, true, &mut (got));
        assert!(td_matches_eq(&(got), &(Teddy_find_all_longest(&(t12), d))));
        (got).clear();
        teddy_find_all_spans_into(&(t13), d, true, &mut (got));
        assert!(td_matches_eq(&(got), &(Teddy_find_all_longest(&(t13), d))));
        (got).clear();
        teddy_find_all_spans_into(&(t10f), d, true, &mut (got));
        assert!(td_matches_eq(&(got), &(Teddy_find_all_longest(&(t10f), d))));
        if (len >= 36) {
            let mut w10: Vec<MultiMatch> = Teddy_find_all_longest(&(t10), d);
            (got).clear();
            fat_scan3_merged_all_u16(&(t10), d, true, &mut (got));
            assert!(td_matches_eq(&(got), &(w10)));
            (got).clear();
            fat_scan3_merged_all_u32(&(t10), d, true, &mut (got));
            assert!(td_matches_eq(&(got), &(w10)));
            let mut w13: Vec<MultiMatch> = Teddy_find_all_longest(&(t13), d);
            (got).clear();
            fat_scan2_all_u16(&(t13), d, true, &mut (got));
            assert!(td_matches_eq(&(got), &(w13)));
            (got).clear();
            fat_scan2_all_u32(&(t13), d, true, &mut (got));
            assert!(td_matches_eq(&(got), &(w13)));
        };
    }
    let mut ov: Bytes = Vec::<u8>::new();
    for _i in 0..28 {
        (ov).push(b'.');
    }
    (ov).extend_from_slice(("0123456789abcdef0123456789abcdef01234567").as_bytes());
    (ov).extend_from_slice(
        ("svc-079 svc-07 svc-0 abcdefghi abcdefgh abcdefg abcd abc ab ").as_bytes(),
    );
    (ov).extend_from_slice(("svc-079").as_bytes());
    let mut ovd: &[u8] = (ov).as_slice();
    (got).clear();
    teddy_find_all_spans_into(&(tov), ovd, true, &mut (got));
    assert!(td_matches_eq(
        &(got),
        &(Teddy_find_all_longest(&(tov), ovd))
    ));
    (got).clear();
    teddy_find_all_spans_into(&(tov), ovd, false, &mut (got));
    assert!(td_matches_eq(&(got), &(Teddy_find_all(&(tov), ovd))));
    if (ovd.len() >= 40) {
        let mut wt: Vec<MultiMatch> = Teddy_find_all_longest(&(tov), ovd);
        let mut wf: Vec<MultiMatch> = Teddy_find_all(&(tov), ovd);
        (got).clear();
        fat_scan2_all_u16(&(tov), ovd, true, &mut (got));
        assert!(td_matches_eq(&(got), &(wt)));
        (got).clear();
        fat_scan2_all_u32(&(tov), ovd, true, &mut (got));
        assert!(td_matches_eq(&(got), &(wt)));
        (got).clear();
        fat_scan2_all_u16(&(tov), ovd, false, &mut (got));
        assert!(td_matches_eq(&(got), &(wf)));
        (got).clear();
        fat_scan2_all_u32(&(tov), ovd, false, &mut (got));
        assert!(td_matches_eq(&(got), &(wf)));
    };
    let mut fd: Bytes = Vec::<u8>::new();
    for _i in 0..30 {
        (fd).push(b'_');
    }
    (fd).extend_from_slice(("eRrOr wArN nEeDlE_a sVc-07 LaMbDa DeLtA ").as_bytes());
    for _i in 0..30 {
        (fd).push(b'_');
    }
    let mut fdv: &[u8] = (fd).as_slice();
    (got).clear();
    teddy_find_all_spans_into(&(t10f), fdv, true, &mut (got));
    assert!(td_matches_eq(
        &(got),
        &(Teddy_find_all_longest(&(t10f), fdv))
    ));
    assert!(((got).len() == 6usize));
    Ok(())
}

// pkg/regex/regex_teddy_tests.blood:767
/// teddy: adaptive wide Slim escalation, Fat inline_c2 single-pass, and small ASCII class expansion
#[test]
fn test_regex_teddy_tests_767() -> Result<(), TestError> {
    let mut got: Vec<Span> = Vec::<Span>::new();
    let mut m_dna: Matcher = (Matcher_compile_with_unicode(
        "[cgt]gggtaaa|tttaccc[acg]",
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
    assert!((Matcher_has_teddy(&(m_dna)) && Matcher_teddy_is_full(&(m_dna))));
    let mut dna: Bytes = Vec::<u8>::with_capacity(4200);
    let mut x: usize = 12345usize;
    for i in 0..4000 {
        x = (((x * 1103515245usize) + 12345usize) & 0x7fffffffusize);
        let mut r: usize = ((x >> 16) & 3usize);
        (dna).push(if (r == 0) {
            b'a'
        } else if (r == 1) {
            b'c'
        } else if (r == 2) {
            b'g'
        } else {
            b't'
        });
        if (i == 500) {
            (dna).extend_from_slice(("cgggtaaa").as_bytes());
        };
        if (i == 1500) {
            (dna).extend_from_slice(("agggtaaa").as_bytes());
        };
        if (i == 2500) {
            (dna).extend_from_slice(("tttacccg").as_bytes());
        };
        if (i == 3500) {
            (dna).extend_from_slice(("tttacccg").as_bytes());
        };
    }
    let mut dd: &[u8] = (dna).as_slice();
    (got).clear();
    Matcher_find_all_bytes_into(&(m_dna), dd, &mut (got));
    let mut pw: Vec<Span> = pike_find_all_bytes(&(m_dna), dd);
    assert!(((got).len() == (pw).len()));
    for i in 0..(got).len() {
        assert!(((((got)[i]).lo == ((pw)[i]).lo) && (((got)[i]).hi == ((pw)[i]).hi)));
    }
    let mut m_mix_cls: Matcher = (Matcher_compile(
        "(?i:foo)[ab]|bar",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m_mix_cls)) && !(Matcher_teddy_is_full(&(m_mix_cls)))));
    assert!(
        ((is_match(&(m_mix_cls), "FOOa") && !(is_match(&(m_mix_cls), "FOOA")))
            && is_match(&(m_mix_cls), "bar"))
    );
    let mut lits_f3: Vec<String> = vec![
        "Twain".to_owned(),
        "Sherlock".to_owned(),
        "Huck".to_owned(),
        "Tom".to_owned(),
    ];
    let mut tf3: Teddy = must_teddy(Teddy_from_strs(&((lits_f3).as_slice()), true));
    let mut fhay: Bytes = Vec::<u8>::with_capacity(6000);
    for _i in 0..250 {
        (fhay).extend_from_slice(("to stone into auto total ").as_bytes());
    }
    (fhay).extend_from_slice(("Tom sherlock tWaIn hUcK ").as_bytes());
    for _i in 0..250 {
        (fhay).extend_from_slice(("to stop ").as_bytes());
    }
    let mut fhd: &[u8] = (fhay).as_slice();
    (got).clear();
    teddy_find_all_spans_into(&(tf3), fhd, true, &mut (got));
    assert!(td_matches_eq(
        &(got),
        &(Teddy_find_all_longest(&(tf3), fhd))
    ));
    let mut lits_t4: Vec<String> = vec!["agggtaaa".to_owned(), "tttaccct".to_owned()];
    let mut t4: Teddy = must_teddy(Teddy_from_strs(&((lits_t4).as_slice()), false));
    (got).clear();
    teddy_find_all_spans_into(&(t4), dd, true, &mut (got));
    assert!(td_matches_eq(&(got), &(Teddy_find_all_longest(&(t4), dd))));
    let mut lits24: Vec<String> = vec![
        "alpha".to_owned(),
        "beta".to_owned(),
        "gamma".to_owned(),
        "delta".to_owned(),
        "epsilon".to_owned(),
        "zeta".to_owned(),
        "etaa".to_owned(),
        "theta".to_owned(),
        "iota".to_owned(),
        "kappa".to_owned(),
        "lambda".to_owned(),
        "muuu".to_owned(),
        "nuuu".to_owned(),
        "xiii".to_owned(),
        "omicron".to_owned(),
        "piii".to_owned(),
        "rhoo".to_owned(),
        "sigma".to_owned(),
        "tauu".to_owned(),
        "upsilon".to_owned(),
        "phii".to_owned(),
        "chii".to_owned(),
        "psii".to_owned(),
        "omega".to_owned(),
    ];
    let mut t24: Teddy = must_teddy(Teddy_from_strs(&((lits24).as_slice()), false));
    assert!(Teddy_is_fat(&(t24)));
    let mut h24: Bytes = Vec::<u8>::with_capacity(1024);
    for _i in 0..10 {
        (h24).extend_from_slice(("xx alpha yy omega zz lambda ww theta ").as_bytes());
    }
    let mut h24d: &[u8] = (h24).as_slice();
    (got).clear();
    teddy_find_all_spans_into(&(t24), h24d, true, &mut (got));
    assert!(td_matches_eq(
        &(got),
        &(Teddy_find_all_longest(&(t24), h24d))
    ));
    (got).clear();
    fat_scan3_inline_all_u32(&(t24), h24d, false, &mut (got));
    assert!(td_matches_eq(&(got), &(Teddy_find_all(&(t24), h24d))));
    Ok(())
}

// pkg/regex/regex_teddy_tests.blood:828
/// fast paths: twin Teddy, inner pair/before mask, one-pass captures, Pike loop accel
#[test]
fn test_regex_teddy_tests_828() -> Result<(), TestError> {
    let mut mk: Matcher = (Matcher_compile(
        "(?i)k|kelvin",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut h_k: String = "\u{212a}elvin Kelvin k".to_owned();
    assert!(same_spans(
        &(find_all(&(mk), &(h_k))),
        &(find_all_bytes_raw(&(mk), (h_k).as_bytes()))
    ));
    assert!(matches!(find(&(mk), &(h_k)), Some(Span { lo: 0, hi: 8 })));
    let mut m_over: Matcher = (Matcher_compile(
        "(?i)sssssss|aaaaaaa",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(!(Matcher_has_teddy(&(m_over))));
    assert!(is_match(&(m_over), "xx s\u{017f}s\u{017f}s\u{017f}s yy"));
    let mut m_cap64: Matcher = (Matcher_compile(
        "(?i)sssss|aaaaaaa",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m_cap64)) && Matcher_teddy_is_full(&(m_cap64))));
    assert!(is_match(&(m_cap64), "xx s\u{017f}S\u{017f}s yy"));
    let mut m_em: Matcher = (Matcher_compile(
        "[\\w.+-]+@[\\w-]+\\.[\\w.-]+",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut h_em: String = "caf\u{00e9}.u@ex.io xxxxxxxxxx a@b.c".to_owned();
    assert!(same_spans(
        &(find_all(&(m_em), &(h_em))),
        &(pike_find_all_bytes(&(m_em), (h_em).as_bytes()))
    ));
    let mut m_ing: Matcher = (Matcher_compile(
        "[a-zA-Z]+ing\\b",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut h_ing: String = "caf\u{00e9}ing walking ing running".to_owned();
    assert!(same_spans(
        &(find_all(&(m_ing), &(h_ing))),
        &(pike_find_all_bytes(&(m_ing), (h_ing).as_bytes()))
    ));
    let mut m_iso: Matcher = (Matcher_compile(
        "(\\d{4})-(\\d{2})(?:\\.(\\d+))?(Z|[+-]\\d{2})",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut cs: Vec<Captures> = Matcher_captures_all(&(m_iso), "2026-12Z 2026-01.99+02");
    assert!(((cs).len() == 2));
    assert!(
        (if let None = (Captures_get(&((cs)[0]), 3))
            && let Some(Span { lo: 17, hi: 19 }) = (Captures_get(&((cs)[1]), 3))
        {
            true
        } else {
            false
        })
    );
    let mut m_amb: Matcher = (Matcher_compile(
        "(a|ab)(c|bc)",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut ca: Option<Captures> = Matcher_captures(&(m_amb), "abc");
    assert!(matches!(ca, Some(_)));
    if let Some(c) = (ca.clone()) {
        assert!(
            (if let Some(Span { lo: 0, hi: 1 }) = (Captures_get(&(c), 1))
                && let Some(Span { lo: 1, hi: 3 }) = (Captures_get(&(c), 2))
            {
                true
            } else {
                false
            })
        );
    };
    let mut m_alt: Matcher = (Matcher_compile(
        "(?s)BEGIN.*?END|WARN",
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
        find(&(m_alt), "BEGIN WARN"),
        Some(Span { lo: 6, hi: 10 })
    ));
    assert!(matches!(
        find(&(m_alt), "BEGIN WARN END"),
        Some(Span { lo: 0, hi: 14 })
    ));
    let mut m_nl: Matcher = (Matcher_compile(
        "BEGIN.*?END",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!(matches!(find(&(m_nl), "BEGIN\nEND"), None));
    let mut m_ml: Matcher = (Matcher_compile(
        "(?m)^ERROR.*$",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut bad: [u8; 9] = [69u8, 82u8, 82u8, 79u8, 82u8, 0xffu8, 10u8, 120u8, 10u8];
    assert!(((find_all_bytes(&(m_ml), &(bad))).len() == 0));
    let mut m_lazy_miss: Matcher = (Matcher_compile(
        "(?s)^.*?X",
        CompileOptions {
            unicode: true,
            ucp: false,
            word: false,
            budget: BudgetMode::ConstBounded,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    let mut big_a: Vec<u8> = vec![97u8; 65536usize];
    assert!(matches!(
        find_bytes(&(m_lazy_miss), &((big_a).as_slice())),
        None
    ));
    let mut big_line: Vec<u8> = Vec::<u8>::with_capacity(65544usize);
    (big_line).push(69u8);
    (big_line).push(82u8);
    (big_line).push(82u8);
    (big_line).push(79u8);
    (big_line).push(82u8);
    for _ in 0..65530usize {
        (big_line).push(97u8);
    }
    (big_line).push(0xc3u8);
    (big_line).push(0xa9u8);
    (big_line).push(10u8);
    assert!(matches!(
        find_bytes(&(m_ml), &((big_line).as_slice())),
        Some(Span { lo: 0, hi: 65537 })
    ));
    let mut m_cross: Matcher = (Matcher_compile(
        "(?m)^(?:a\\n.*x|c)",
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
        find(&(m_cross), "a\nc"),
        Some(Span { lo: 2, hi: 3 })
    ));
    assert!(matches!(
        find(&(m_cross), "a\nxx"),
        Some(Span { lo: 0, hi: 4 })
    ));
    let mut m_uci: Matcher = (Matcher_compile(
        "(?i)café|naïve|résumé|über|straße",
        CompileOptions {
            budget: BudgetMode::Runtime,
            unicode: true,
            ucp: false,
            word: false,
            longest: false,
            dialect: Dialect::Default,
        },
    ))?;
    assert!((Matcher_has_teddy(&(m_uci)) && Matcher_teddy_is_full(&(m_uci))));
    assert!(
        ((find_all_bytes(&(m_uci), ("CAFÉ NaÏve RÉSUMÉ ÜBER STRAẞE cafe").as_bytes())).len() == 5)
    );
    let mut m_raw_u: Matcher = (Matcher_compile(
        "(?-u)[\\x80\\x81]foo|bar",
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
        find_bytes(&(m_raw_u), &([0x80u8, 0x66u8, 0x6fu8, 0x6fu8])),
        Some(Span { lo: 0, hi: 4 })
    ));
    assert!(matches!(
        find_bytes(&(m_raw_u), &([0xc2u8, 0x80u8, 0x66u8, 0x6fu8, 0x6fu8])),
        Some(Span { lo: 1, hi: 5 })
    ));
    Ok(())
}

// pkg/regex/regex_teddy_tests.blood:887
/// Teddy rejects empty needles and u32 slab length boundaries without wrapping
#[test]
fn test_regex_teddy_tests_887() -> Result<(), TestError> {
    let mut max32: usize = (u32::MAX as usize);
    assert!(!(teddy_fits_u32(0, 0)));
    assert!(teddy_fits_u32(0, 1));
    assert!(teddy_fits_u32(0, max32));
    assert!(!(teddy_fits_u32(0, (max32 + 1))));
    assert!(!(teddy_fits_u32(1, max32)));
    assert!(teddy_fits_u32((max32 - 1), 1));
    assert!(!(teddy_fits_u32((max32 - 1), 2)));
    assert!(!(teddy_fits_u32(max32, 1)));
    assert!(!(teddy_fits_u32(usize::MAX, 1)));
    assert!(!(teddy_fits_u32(1, usize::MAX)));
    let mut b1: Bytes = Vec::<u8>::new();
    (b1).extend_from_slice(("Ab").as_bytes());
    let mut b2: Bytes = Vec::<u8>::new();
    (b2).extend_from_slice(("Cd").as_bytes());
    let mut b_empty: Bytes = Vec::<u8>::new();
    assert!(matches!(
        Teddy_from_bytes(&([(b1).clone(), b_empty.clone()]), false),
        None
    ));
    let mut tb: Teddy = must_teddy(Teddy_from_bytes(&([b1.clone(), b2.clone()]), true));
    assert!(
        (((Teddy_len(&(tb)) == 2) && Teddy_matches_whole(&(tb), ("ab").as_bytes()))
            && Teddy_matches_whole(&(tb), ("cd").as_bytes()))
    );
    let mut v1: Vec<u8> = vec![65u8, 66u8];
    let mut v2: Vec<u8> = vec![67u8, 68u8];
    let mut v_empty: Vec<u8> = vec![];
    assert!(matches!(
        Teddy_from_vecs(&(vec![(v1).clone(), v_empty.clone()]), false),
        None
    ));
    let mut tv: Teddy = must_teddy(Teddy_from_vecs(&(vec![v1.clone(), v2.clone()]), true));
    assert!(
        (((Teddy_len(&(tv)) == 2) && Teddy_matches_whole(&(tv), ("ab").as_bytes()))
            && Teddy_matches_whole(&(tv), ("cd").as_bytes()))
    );
    Ok(())
}
